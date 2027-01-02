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

package com.maxrave.simpmusic

import com.maxrave.domain.data.model.aitools.AiLibraryList
import com.maxrave.domain.data.model.siri.SiriFailure
import com.maxrave.domain.data.model.siri.SiriItem
import com.maxrave.domain.data.player.AppOnScreen
import com.maxrave.domain.mediaservice.player.MediaPlayerInterface
import com.maxrave.domain.repository.SiriRepository
import com.maxrave.logger.Logger
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import org.jetbrains.compose.resources.getString
import org.koin.mp.KoinPlatform.getKoin
import platform.UIKit.UIApplication
import platform.UIKit.UIApplicationState
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.downloaded
import simpmusic.composeapp.generated.resources.favorite
import simpmusic.composeapp.generated.resources.most_played
import simpmusic.composeapp.generated.resources.replay_mix
import kotlin.experimental.ExperimentalObjCName
import kotlin.native.ObjCName
import kotlin.time.Duration.Companion.seconds
import kotlin.time.TimeSource

private val HEARD_WITHIN = 10.seconds

/** A song, album, artist or playlist for Swift. [id] begins with what it is: `song:`, `album:`, `artist:`, `playlist:`, `my_playlist:`, `library:`. */
@OptIn(ExperimentalObjCName::class)
@ObjCName("SiriItem", exact = true)
class IosSiriItem(
    val id: String,
    val title: String,
    val by: String,
)

/**
 * What came of a request, or in [failure] the name of the [SiriFailure.Reason] for which nothing was done. Swift says it
 * (SiriIntents.swift), in the language Siri speaks.
 */
@OptIn(ExperimentalObjCName::class)
@ObjCName("SiriAnswer", exact = true)
class IosSiriAnswer(
    val items: List<IosSiriItem>,
    val failure: String?,
)

// The functions Swift's intents call, on the main thread, each through a forwarder in :iosFramework.

suspend fun iosSiriFind(words: String) = answer { listOfNotNull(find(words)) }

suspend fun iosSiriSearch(
    words: String,
    kind: String,
) = answer { search(words, kind) }

suspend fun iosSiriItem(id: String) = answer { listOf(item(id)) }

/** Also asked by iOS itself, several times whenever the app leaves the screen, so it is not in the log. */
suspend fun iosSiriPlaylists() = answer(isLogged = false) { playlists() }

suspend fun iosSiriPlay(
    id: String,
    shuffle: Boolean,
    repeat: Boolean,
) = heard { play(id, shuffle, repeat) }

suspend fun iosSiriResume(
    shuffle: Boolean,
    repeat: Boolean,
) = heard { resume(shuffle, repeat) }

suspend fun iosSiriRadio() = heard { radio() }

suspend fun iosSiriPause() = done { pause() }

suspend fun iosSiriNext() = done { next() }

suspend fun iosSiriPrevious() = done { previous() }

suspend fun iosSiriSleep(minutes: Int) = done { sleep(minutes) }

suspend fun iosSiriNowPlaying() = answer { listOf(nowPlaying()) }

suspend fun iosSiriQueue(
    id: String,
    next: Boolean,
) = done { queue(id, next) }

suspend fun iosSiriSave(
    id: String,
    saved: Boolean,
) = done { save(id, saved) }

suspend fun iosSiriDislike(id: String) = done { dislike(id) }

suspend fun iosSiriUnrate(id: String) = done { unrate(id) }

/** No items when all of the songs were in the playlist already. */
suspend fun iosSiriAddToPlaylist(
    playlist: String,
    id: String,
) = answer { if (addToPlaylist(playlist, id)) listOf(SiriItem(id, "")) else emptyList() }

/** iOS may put the app back to sleep once an intent has answered, so one that starts music answers when it can be heard. */
private suspend fun heard(start: suspend SiriRepository.() -> SiriItem?) =
    answer {
        val song = start()
        // The player itself: for a moment the handler still tells of the song before.
        val player = getKoin().get<MediaPlayerInterface>()
        withTimeoutOrNull(HEARD_WITHIN) { while (!player.isPlaying) delay(100) } ?: throw SiriFailure(SiriFailure.Reason.LOADING)
        listOfNotNull(song)
    }

private suspend fun done(work: suspend SiriRepository.() -> Unit) =
    answer {
        work()
        emptyList()
    }

/** On the main thread to the end: Swift starts it there, and nothing would bring it back after its first wait. */
private suspend fun answer(
    isLogged: Boolean = true,
    work: suspend SiriRepository.() -> List<SiriItem>,
): IosSiriAnswer =
    withContext(Dispatchers.Main) {
        val start = TimeSource.Monotonic.markNow()
        val answer =
            try {
                wakeForSiri()
                val items = getKoin().get<SiriRepository>().work()
                IosSiriAnswer(items.map { IosSiriItem(it.id, libraryTitle(it.id) ?: it.title, it.by) }, failure = null)
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (failure: SiriFailure) {
                IosSiriAnswer(emptyList(), failure.reason.name)
            } catch (error: Exception) {
                Logger.e("Siri", "failed (${error::class.simpleName})", error)
                IosSiriAnswer(emptyList(), SiriFailure.Reason.FAILED.name)
            }
        if (isLogged) Logger.i("Siri", "answered ${answer.failure ?: "well"} after ${start.elapsedNow().inWholeMilliseconds} ms")
        answer
    }

/** What the Library calls a list it makes itself, null for anything else. */
private suspend fun libraryTitle(id: String): String? =
    when (id.removePrefix("library:")) {
        AiLibraryList.REPLAY_MIX.word -> getString(Res.string.replay_mix)
        AiLibraryList.LIKED_SONGS.word -> getString(Res.string.favorite)
        AiLibraryList.MOST_PLAYED.word -> getString(Res.string.most_played)
        AiLibraryList.DOWNLOADED_SONGS.word -> getString(Res.string.downloaded)
        else -> null
    }

/** Siri starts the app without its screen, so what the screen sets up as it opens is set up here. */
private suspend fun wakeForSiri() {
    if (UIApplication.sharedApplication.applicationState == UIApplicationState.UIApplicationStateBackground) AppOnScreen.set(false)
    initializeIosApp()
    applyIosLocale()
}
