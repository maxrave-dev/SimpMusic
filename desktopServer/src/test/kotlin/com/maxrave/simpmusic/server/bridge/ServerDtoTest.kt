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

package com.maxrave.simpmusic.server.bridge

import com.maxrave.domain.data.model.home.Content
import com.maxrave.domain.data.model.searchResult.songs.Album
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.data.model.searchResult.songs.Thumbnail
import com.maxrave.domain.data.model.streams.YouTubeWatchEndpoint
import com.maxrave.domain.mediaservice.handler.SimpleMediaState
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.server.http.AddToQueueDto
import com.maxrave.simpmusic.server.http.CardDto
import com.maxrave.simpmusic.server.http.MenuSleepDto
import com.maxrave.simpmusic.server.http.PositionsDto
import com.maxrave.simpmusic.server.http.PreferencesDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.SongsDto
import com.maxrave.simpmusic.server.http.TimelineDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.serverJson
import com.maxrave.simpmusic.server.http.toContent
import com.maxrave.simpmusic.server.http.toDto
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

class ServerDtoTest {
    @Test
    fun preferencesEventKeepsTheClientFieldNamesAndValues() {
        val preferences =
            parseUiPreferences(
                themeMode = "AMOLED",
                themeColorSource = "CUSTOM",
                customThemeColor = "1a2b3c",
                textSize = "LARGE",
                systemFont = "TRUE",
                titleMarquee = "FALSE",
                liquidGlass = "TRUE",
                liquidGlassTint = "0.25",
                language = "vi",
                downloadedOnly = "TRUE",
                animatedLyricsBackground = true,
            )
        val expected =
            """
            {
              "type": "preferences",
              "themeMode": "AMOLED",
              "themeColorSource": "CUSTOM",
              "customThemeColor": "1a2b3c",
              "textSize": "LARGE",
              "systemFont": true,
              "titleMarquee": false,
              "liquidGlass": true,
              "liquidGlassTint": 0.25,
              "language": "vi",
              "downloadedOnly": true,
              "lyricsOffsetMs": 0,
              "miniWindowBounds": "",
              "localTracking": false,
              "signedIn": false,
              "animatedLyricsBackground": true,
              "lyricsBackgroundPulse": false,
              "relayCovers": false
            }
            """.trimIndent()

        assertEquals(
            serverJson.parseToJsonElement(expected),
            serverJson.parseToJsonElement(serverJson.encodeToString<ServerEvent>(preferences)),
        )
    }

    @Test
    fun songEventsKeepTheClientNames() {
        assertEquals("""{"type":"songs"}""", serverJson.encodeToString<ServerEvent>(SongsDto))
        assertEquals("""{"type":"positions"}""", serverJson.encodeToString<ServerEvent>(PositionsDto))
        assertEquals("""{"type":"add_to_queue","playsNext":true}""", serverJson.encodeToString<ServerEvent>(AddToQueueDto(true)))
    }

    @Test
    fun sleepEventAndChoiceKeepTheClientNames() {
        val timer = MenuSleepDto(isDone = false, minutes = 0, songs = 3, atQueueEnd = false)

        assertEquals(
            serverJson.parseToJsonElement("""{"type":"sleep","isDone":false,"minutes":0,"songs":3,"atQueueEnd":false}"""),
            serverJson.parseToJsonElement(serverJson.encodeToString<ServerEvent>(timer)),
        )
        assertEquals(MenuSleepChoiceDto(MenuSleepKind.QUEUE_END), """{"kind":"queueEnd"}""".decodeBody<MenuSleepChoiceDto>())
    }

    @Test
    fun absentPreferencesUseTheAppDefaults() {
        val defaults = parseUiPreferences()

        assertEquals(
            PreferencesDto("DARK", "DEFAULT", "FF8ECAE6", "DEFAULT", false, true, false, 0.5f, "en-US", false),
            defaults,
        )
    }

    @Test
    fun malformedPreferencesUseTheAppDefaults() {
        assertEquals(
            parseUiPreferences(),
            parseUiPreferences(
                themeMode = "invalid",
                themeColorSource = "invalid",
                textSize = "invalid",
                systemFont = "true",
                titleMarquee = "false",
                liquidGlass = "true",
                liquidGlassTint = "NaN",
                downloadedOnly = "true",
            ),
        )
        assertEquals(0.5f, parseUiPreferences(liquidGlassTint = "Infinity").liquidGlassTint, 0f)
        assertEquals(0.5f, parseUiPreferences(liquidGlassTint = "invalid").liquidGlassTint, 0f)
        assertEquals(0f, parseUiPreferences(liquidGlassTint = "-0.1").liquidGlassTint, 0f)
        assertEquals(1f, parseUiPreferences(liquidGlassTint = "1.1").liquidGlassTint, 0f)
    }

    @Test
    fun languageTagsResolveThePrimaryLocaleAndFallBackToSystemDefault() {
        val fallback = Locale.forLanguageTag("en-US")

        assertEquals("vi-VN", resolveDesktopLocale("vi-VN,en-US", fallback).toLanguageTag())
        assertEquals("zh-TW", resolveDesktopLocale("zh-rTW", fallback).toLanguageTag())
        assertEquals("en-US", resolveDesktopLocale("", fallback).toLanguageTag())
        assertEquals("en-US", resolveDesktopLocale("und", fallback).toLanguageTag())
    }

    @Test
    fun cardJsonPreservesTheTrackAndPlayEndpoint() {
        val original =
            Content(
                album = Album("album-1", "Album"),
                artists = listOf(Artist(null, "Artist")),
                description = "Description",
                isExplicit = true,
                playlistId = null,
                browseId = null,
                thumbnails = listOf(Thumbnail(height = 180, url = "https://example.com/art.jpg", width = 320)),
                title = "Broadcast",
                videoId = "video-1",
                views = "24 views",
                durationSeconds = 123,
                radio = "RDAMVMvideo-1",
                videoType = "MUSIC_VIDEO_TYPE_UGC",
                isLive = true,
                playEndpoint =
                    YouTubeWatchEndpoint(
                        videoId = "video-1",
                        playlistId = "playlist-1",
                        playlistSetVideoId = "entry-1",
                        params = "a%3D%3D",
                        index = 3,
                    ),
            )
        val rebuilt = serverJson.decodeFromString<CardDto>(serverJson.encodeToString(original.toDto())).toContent()

        assertEquals(original.toTrack(), rebuilt.toTrack())
        assertEquals(original, rebuilt)
    }

    @Test
    fun readyWithoutDurationKeepsSeededLength() {
        val buffering = reduceTimeline(TimelineDto(durationMs = 123_000L), SimpleMediaState.Loading(20, -1L))
        val ready = reduceTimeline(buffering, SimpleMediaState.Ready(-1L), readyPositionMs = 4_200L)

        assertEquals(123_000L, ready.durationMs)
        assertEquals(4_200L, ready.positionMs)
        assertFalse(ready.loading)
    }

    @Test
    fun liveProgressWithoutDurationIsNotLoading() {
        val progress = reduceTimeline(TimelineDto(), SimpleMediaState.Progress(1_000L), isLive = true)

        assertEquals(-1L, progress.durationMs)
        assertEquals(1_000L, progress.positionMs)
        assertFalse(progress.loading)
    }
}
