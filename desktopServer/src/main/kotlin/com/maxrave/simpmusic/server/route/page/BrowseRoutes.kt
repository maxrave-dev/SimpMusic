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
import com.maxrave.domain.data.model.mood.MoodItem
import com.maxrave.domain.data.model.mood.moodmoments.Content
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.HomeRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.simpmusic.server.http.CardDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.requireData
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.http.toDto
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.ApplicationCall
import io.ktor.server.application.call
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.flow.first
import kotlinx.serialization.Serializable

// MoreAlbumsViewModel's two pages of an artist.
private const val ALBUM_PARAM = "ggMIegYIARoCAQI%3D"
private const val SINGLE_PARAM = "ggMIegYIAhoCAQI%3D"

@Serializable
internal data class BrowsePageDto(val title: String?, val contents: List<CardDto>, val moods: List<MoodItem>)

@Serializable
internal data class MoodCardDto(
    val id: String,
    val title: String,
    val subtitle: String,
    val artwork: String?,
    val track: Track?,
)

@Serializable
internal data class MoodShelfDto(val title: String, val cards: List<MoodCardDto>)

@Serializable
internal data class MoodPageDto(val title: String, val shelves: List<MoodShelfDto>)

@Serializable
internal data class AlbumsPageDto(val title: String, val albums: List<FoundAlbumDto>)

private fun Content.toMoodCard() =
    MoodCardDto(
        id = playlistBrowseId,
        title = title,
        subtitle = subtitle,
        artwork = thumbnails?.lastOrNull()?.url,
        // The "Songs" shelf mixes tracks into a list that is otherwise all playlists.
        track = videoId?.let { toTrack(it) },
    )

private fun Content.toTrack(videoId: String) =
    Track(
        album = null,
        artists = listOf(Artist(id = null, name = subtitle)),
        duration = null,
        durationSeconds = null,
        isAvailable = true,
        isExplicit = false,
        likeStatus = null,
        thumbnails = thumbnails,
        title = title,
        videoId = videoId,
        videoType = null,
        category = null,
        feedbackTokens = null,
        resultType = null,
    )

private fun ApplicationCall.required(name: String): String =
    request.queryParameters[name]?.takeUnless { it.isBlank() }
        ?: throw HttpFailure(HttpStatusCode.BadRequest, "$name is required")

internal fun Route.browseRoutes(home: HomeRepository, albums: AlbumRepository, playlists: PlaylistRepository) {
    get("/browse/page") {
        val query = call.request.queryParameters
        val song = query["song"]?.takeUnless { it.isBlank() } ?: "Song"
        val page = home.getBrowsePage(call.required("id"), query["params"], song).first().requireData()
        call.respondJson(BrowsePageDto(page.title, page.contents.map { it.toDto() }, page.moods))
    }
    get("/browse/mood") {
        val page = home.getMoodData(call.required("params")).first().requireData()
        call.respondJson(
            MoodPageDto(page.header, page.items.map { shelf -> MoodShelfDto(shelf.header, shelf.contents.map { it.toMoodCard() }) }),
        )
    }
    get("/browse/albums") {
        val params = if (call.request.queryParameters["singles"] == "true") SINGLE_PARAM else ALBUM_PARAM
        val (title, found) =
            albums.getAlbumMore(call.required("id"), params).first()
                ?: throw HttpFailure(HttpStatusCode.BadGateway, "Upstream request failed")
        call.respondJson(AlbumsPageDto(title, found.map { it.toAlbum() }))
    }
    get("/browse/mixes") { call.respondJson(playlists.getMixedForYou().first().requireData().map { it.toPlaylist() }) }
}
