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

package com.maxrave.simpmusic.server.route.page

import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.searchResult.playlists.PlaylistsResult
import com.maxrave.simpmusic.server.http.serverJson
import org.junit.Assert.assertEquals
import org.junit.Test

class SearchDtoTest {
    @Test
    fun everyResultSaysWhatItIs() {
        val radio =
            PlaylistsResult(
                author = "SimpMusic",
                browseId = "RDTMAK5uy_mix",
                category = "",
                itemCount = "",
                resultType = "Playlist",
                thumbnails = emptyList(),
                title = "Supermix",
            ).toPlaylist()
        val song =
            Track(
                album = null,
                artists = null,
                duration = null,
                durationSeconds = null,
                isAvailable = true,
                isExplicit = false,
                likeStatus = null,
                thumbnails = null,
                title = "Song",
                videoId = "video-1",
                videoType = null,
                category = null,
                feedbackTokens = null,
                resultType = null,
            )
        val sent = serverJson.encodeToString(SuggestionsDto(listOf("supermix"), listOf(radio, FoundSongDto(song))))
        val expected =
            """
            {
              "queries": ["supermix"],
              "items": [
                {"type": "playlist", "id": "RDTMAK5uy_mix", "title": "Supermix", "author": "SimpMusic", "artwork": null, "radio": true},
                {"type": "song", "track": ${serverJson.encodeToString(song)}}
              ]
            }
            """.trimIndent()

        assertEquals(serverJson.parseToJsonElement(expected), serverJson.parseToJsonElement(sent))
    }
}
