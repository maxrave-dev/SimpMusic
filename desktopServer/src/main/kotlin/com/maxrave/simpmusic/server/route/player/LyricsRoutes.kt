/*
 * SimpMusic - https://github.com/maxrave-dev/SimpMusic
 * Copyright (C) 2023-present maxrave-dev and contributors
 *
 * Licensed under the GNU General Public License v3.0 with additional terms
 * under section 7 (see the LICENSE file). In short:
 * - Do not use this code in closed-source or non-GPL software. Any software
 *   that includes it and is distributed must be released, with its full
 *   source code, under the GPL v3.
 * - Keep this notice intact and show "Based on SimpMusic by maxrave-dev"
 *   in the app's About or Credits screen.
 * - Give modified versions a different name, application ID and icon, and do
 *   not use the SimpMusic name or logo.
 * - Do not use this code to train, fine-tune or evaluate AI models.
 *
 * Violations will be reported, including DMCA takedown notices to the
 * hosting service or app store.
 */

package com.maxrave.simpmusic.server.route.player

import com.maxrave.domain.data.entities.TranslatedLyricsEntity
import com.maxrave.domain.data.model.lyrics.LyricsSource
import com.maxrave.domain.data.model.lyrics.RomanizationLanguage
import com.maxrave.domain.data.model.metadata.Lyrics
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.FALSE
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.repository.LyricsCanvasRepository
import com.maxrave.domain.repository.LyricsRomanizerRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.toLyrics
import com.maxrave.domain.utils.toLyricsEntity
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.LyricsSettingsDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.ApplicationCall
import io.ktor.server.application.call
import io.ktor.server.application.install
import io.ktor.server.http.HttpRequestLifecycle
import io.ktor.server.request.receiveText
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import io.ktor.server.routing.post
import io.ktor.server.routing.route
import kotlin.math.roundToInt
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.Serializable

// The keys SettingsViewModel keeps the two switches of the lyrics background under.

private const val SOURCE_TIMEOUT_MS = 12_000L

/** How far apart the bass of a song is told, which is one slot of BassEnvelope. */
private const val BASS_STEP_MS = 25L
private const val BASS_LIMIT_MS = 60L * 60L * 1_000L

@Serializable
private data class LyricsPreferencesDto(
    val sources: List<LyricsSourceDto>,
    val preferWordSynced: Boolean,
    val transcriptForVideos: Boolean,
    val autoCaptions: Boolean,
    val style: String,
    val language: String,
    val aiTranslation: Boolean,
    val romanization: Boolean,
    val romanizationLanguages: String,
    val contributes: Boolean,
)

@Serializable
private data class LyricsSourceDto(val id: String, val enabled: Boolean)

@Serializable
private data class LyricsLookupDto(
    val source: String,
    val videoId: String,
    val title: String,
    val artist: String,
    val artists: List<String> = emptyList(),
    val duration: Int? = null,
)

@Serializable
private data class LyricsLookupAnswer(val lyrics: Lyrics, val translation: Lyrics? = null)

@Serializable
private data class LyricsSearchDto(val candidates: List<LyricsCandidateDto>, val failed: Boolean)

@Serializable
private data class LyricsCandidateDto(val title: String, val artist: String, val durationSeconds: Int?, val lyrics: Lyrics)

@Serializable
private data class TranslateLyricsDto(val lyrics: Lyrics, val language: String)

@Serializable
private data class CachedLyricsDto(val lyrics: Lyrics, val pickedFrom: String?)

@Serializable
private data class WriteLyricsDto(val videoId: String, val lyrics: Lyrics, val pickedFrom: String? = null)

@Serializable
private data class LyricsVideoDto(val videoId: String)

@Serializable
private data class DeleteLyricsDto(val videoId: String, val copies: List<LyricsCopyDto> = emptyList())

@Serializable
private data class LyricsCopyDto(val source: String, val id: String)

@Serializable
private data class LyricsRomanizeDto(val text: List<String>)

@Serializable
private data class WriteTranslationDto(val videoId: String, val language: String, val lyrics: Lyrics)

/** Without a [language], the translations in all of them. */
@Serializable
private data class ForgetTranslationDto(val videoId: String, val language: String? = null)

@Serializable
private data class VoteLyricsDto(val id: String, val translated: Boolean, val up: Boolean)

@Serializable
private data class VotedLyricsDto(val error: String?)

@Serializable
private data class WithdrawLyricsDto(val id: String, val translated: Boolean)

@Serializable
private data class WithdrawnLyricsDto(val withdrawn: Boolean)

@Serializable
private data class ContributeLyricsDto(val videoId: String, val durationSeconds: Int, val lyrics: Lyrics)

private fun ApplicationCall.query(name: String): String =
    request.queryParameters[name]?.takeIf(String::isNotBlank)
        ?: throw HttpFailure(HttpStatusCode.BadRequest, "Missing $name")

private fun sourceFor(id: String): LyricsSource =
    LyricsSource.entries.firstOrNull { it.id == id }
        ?: throw HttpFailure(HttpStatusCode.BadRequest, "Unknown lyrics source")

private fun Flow<Any?>.changed(): Flow<Any?> = distinctUntilChanged().drop(1)

internal fun lyricsEvents(settings: DataStoreManager): Flow<ServerEvent> =
    merge<Any?>(
        settings.lyricsSources.changed(),
        settings.preferWordSyncedLyrics.changed(),
        settings.youtubeTranscriptForVideos.changed(),
        settings.youtubeAutoCaptions.changed(),
        settings.lyricsStyle.changed(),
        settings.translationLanguage.changed(),
        settings.useAITranslation.changed(),
        settings.enableTranslateLyric.changed(),
        settings.aiProvider.changed(),
        settings.aiApiKey.changed(),
        settings.romanizationLanguages.changed(),
        settings.helpBuildLyricsDatabase.changed(),
    ).map { LyricsSettingsDto }

/** Each route is one call of the repository. Which source to ask and which copy to show is decided by the client. */
internal fun Route.lyricsRoutes(
    settings: DataStoreManager,
    lyrics: LyricsCanvasRepository,
    romanizer: LyricsRomanizerRepository,
    handler: MediaPlayerHandler,
) {
    route("/lyrics") {
        install(HttpRequestLifecycle) { cancelCallOnClose = true }
        get("/preferences") {
            val languages = settings.romanizationLanguages.first()
            call.respondJson(
                LyricsPreferencesDto(
                    sources = settings.lyricsSources.first().map { LyricsSourceDto(it.source.id, it.enabled) },
                    preferWordSynced = settings.preferWordSyncedLyrics.first(),
                    transcriptForVideos = settings.youtubeTranscriptForVideos.first(),
                    autoCaptions = settings.youtubeAutoCaptions.first(),
                    style = settings.lyricsStyle.first(),
                    language = settings.translationLanguage.first(),
                    aiTranslation = settings.aiTranslationEnabled(),
                    romanization = languages.isNotBlank(),
                    romanizationLanguages = languages,
                    contributes = settings.helpBuildLyricsDatabase.first() == TRUE,
                ),
            )
        }
        get("/saved") {
            call.respondJson(lyrics.getSavedLyrics(call.query("videoId")).first()?.let { CachedLyricsDto(it.toLyrics(), it.pickedFrom) })
        }
        post("/source") {
            val request = call.receiveText().decodeBody<LyricsLookupDto>()
            val source = sourceFor(request.source)
            val found =
                withTimeoutOrNull(SOURCE_TIMEOUT_MS) { loadLyrics(lyrics, settings, source, request) }
                    ?.takeUnless { it.lyrics.lines.isNullOrEmpty() }
            val id = found?.lyrics?.id
            val deleted = id != null && lyrics.isLyricsDeleted(request.videoId, source.name, id)
            call.respondJson(found.takeUnless { deleted })
        }
        post("/search") {
            val request = call.receiveText().decodeBody<LyricsLookupDto>()
            val answer =
                lyrics
                    .searchLyrics(settings, listOf(sourceFor(request.source)), request.videoId, request.title, request.artist, request.duration)
                    .first()
            val candidates = answer.candidates.map { LyricsCandidateDto(it.title, it.artist, it.durationSeconds, it.lyrics) }
            call.respondJson(LyricsSearchDto(candidates, answer.failed))
        }
        postCommand("/saved") { body ->
            val request = body.decodeBody<WriteLyricsDto>()
            val entity = request.lyrics.toLyricsEntity(request.videoId)
            val source = request.pickedFrom?.let(::sourceFor)
            if (source == null) {
                lyrics.insertLyrics(entity)
            } else {
                lyrics.insertPickedLyrics(entity.copy(pickedFrom = source.id, pickedId = request.lyrics.id))
            }
        }
        postCommand("/automatic") { body -> lyrics.clearPickedLyrics(body.decodeBody<LyricsVideoDto>().videoId) }
        postCommand("/delete") { body ->
            val request = body.decodeBody<DeleteLyricsDto>()
            lyrics.deleteLyrics(request.videoId, request.copies.map { sourceFor(it.source).name to it.id })
        }
        post("/romanize") {
            val request = call.receiveText().decodeBody<LyricsRomanizeDto>()
            val languages = RomanizationLanguage.parse(settings.romanizationLanguages.first())
            if (RomanizationLanguage.JAPANESE in languages) romanizer.ensureJapaneseDictionary()
            call.respondJson(request.text.map { line -> romanizer.romanize(line, languages) })
        }
        get("/translation/simpmusic") {
            val videoId = call.query("videoId")
            val found = lyrics.getSimpMusicTranslatedLyrics(videoId, call.query("language")).firstOrNull { it is Resource.Success }?.data
            val id = found?.id
            val deleted = id != null && lyrics.isLyricsDeleted(videoId, LyricsSource.SIMPMUSIC.name, id)
            call.respondJson(found.takeUnless { deleted })
        }
        post("/translation/ai") {
            val request = call.receiveText().decodeBody<TranslateLyricsDto>()
            call.respondJson(lyrics.getAITranslationLyrics(request.lyrics, request.language).firstOrNull { it is Resource.Success }?.data)
        }
        get("/translation/saved") {
            call.respondJson(lyrics.getSavedTranslatedLyrics(call.query("videoId"), call.query("language")).first()?.toLyrics())
        }
        postCommand("/translation/saved") { body ->
            val request = body.decodeBody<WriteTranslationDto>()
            lyrics.insertTranslatedLyrics(
                TranslatedLyricsEntity(
                    videoId = request.videoId,
                    language = request.language,
                    error = false,
                    lines = request.lyrics.lines,
                    syncType = request.lyrics.syncType,
                ),
            )
        }
        postCommand("/translation/forget") { body ->
            val request = body.decodeBody<ForgetTranslationDto>()
            val language = request.language
            if (language == null) {
                lyrics.removeAllTranslatedLyrics(request.videoId)
            } else {
                lyrics.removeTranslatedLyrics(request.videoId, language)
            }
        }
        post("/vote") {
            val request = call.receiveText().decodeBody<VoteLyricsDto>()
            val vote =
                if (request.translated) {
                    lyrics.voteSimpMusicTranslatedLyrics(request.id, request.up)
                } else {
                    lyrics.voteSimpMusicLyrics(request.id, request.up)
                }
            val answer = vote.first()
            call.respondJson(VotedLyricsDto(if (answer is Resource.Error) answer.message ?: "Unknown error" else null))
        }
        // The server of the lyrics takes them down only for who contributed them, which the e-mail address says.
        post("/withdraw") {
            val request = call.receiveText().decodeBody<WithdrawLyricsDto>()
            val email = settings.contributorEmail.first().trim()
            val withdrawn =
                when {
                    email.isEmpty() -> false
                    request.translated -> lyrics.deleteSimpMusicTranslatedLyrics(request.id, email).first() is Resource.Success
                    else -> lyrics.deleteSimpMusicLyrics(request.id, email).first() is Resource.Success
                }
            call.respondJson(WithdrawnLyricsDto(withdrawn))
        }
        postCommand("/contribute") { body ->
            val request = body.decodeBody<ContributeLyricsDto>()
            handler.playing(request.videoId)?.let { track ->
                lyrics.insertSimpMusicLyrics(settings, track, request.durationSeconds, request.lyrics).firstOrNull()
            }
        }
        postCommand("/translation/contribute") { body ->
            val request = body.decodeBody<WriteTranslationDto>()
            handler.playing(request.videoId)?.let { track ->
                lyrics.insertSimpMusicTranslatedLyrics(settings, track, request.lyrics, request.language).firstOrNull()
            }
        }
        // How hard the bass hits, in hundredths and a step apart; nothing but zeros while it has not been measured yet.
        get("/bass") {
            val videoId = call.query("videoId")
            val length = call.query("durationMs").toLongOrNull()?.coerceIn(0L, BASS_LIMIT_MS) ?: 0L
            call.respondJson((0L until length step BASS_STEP_MS).map { (handler.player.bassPulse(videoId, it) * 100f).roundToInt() })
        }
    }
}

private fun MediaPlayerHandler.playing(videoId: String) = nowPlayingState.value.track?.takeIf { it.videoId == videoId }

/** Whether what has no translation yet gets one from an AI. Kilo is the one provider that needs no key for it. */
private suspend fun DataStoreManager.aiTranslationEnabled(): Boolean =
    useAITranslation.first() == TRUE &&
        enableTranslateLyric.first() == FALSE &&
        (aiApiKey.first().isNotEmpty() || aiProvider.first() == DataStoreManager.AI_PROVIDER_KILO)

private suspend fun loadLyrics(
    lyrics: LyricsCanvasRepository,
    settings: DataStoreManager,
    source: LyricsSource,
    request: LyricsLookupDto,
): LyricsLookupAnswer? {
    if (source == LyricsSource.YOUTUBE) {
        val captions =
            lyrics
                .getYouTubeCaption(settings.youtubeSubtitleLanguage.first(), request.videoId, settings.youtubeAutoCaptions.first())
                .firstOrNull()
                ?.data ?: return null
        return LyricsLookupAnswer(captions.first, captions.second)
    }
    val asked =
        when (source) {
            LyricsSource.SIMPMUSIC -> lyrics.getSimpMusicLyrics(request.videoId)
            LyricsSource.SPOTIFY ->
                lyrics.getSpotifyLyrics(settings, "${request.title} ${request.artist}", request.duration, request.title, request.artists)
            LyricsSource.LRCLIB -> lyrics.getLrclibLyricsData(request.artist, request.title, request.duration)
            LyricsSource.BETTER_LYRICS -> lyrics.getBetterLyrics(request.artist, request.title, request.duration)
            else -> lyrics.getLyricsFrom(source, request.title, request.artist, request.duration)
        }
    return asked.firstOrNull { it is Resource.Success }?.data?.let { LyricsLookupAnswer(it) }
}
