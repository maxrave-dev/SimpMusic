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

import com.maxrave.domain.data.entities.SearchHistory
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.mood.Mood
import com.maxrave.domain.data.model.searchResult.albums.AlbumsResult
import com.maxrave.domain.data.model.searchResult.artists.ArtistsResult
import com.maxrave.domain.data.model.searchResult.playlists.PlaylistsResult
import com.maxrave.domain.data.model.searchResult.songs.SongsResult
import com.maxrave.domain.data.model.searchResult.videos.VideosResult
import com.maxrave.domain.data.type.PlaylistType
import com.maxrave.domain.data.type.SearchResultType
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.HomeRepository
import com.maxrave.domain.repository.SearchRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.domain.repository.StreamRepository
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.server.bridge.PlayerBridge
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.requireData
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.http.serverJson
import io.ktor.http.HttpStatusCode
import io.ktor.server.application.ApplicationCall
import io.ktor.server.application.call
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.coroutines.flow.last
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable

@Serializable
internal sealed interface FoundDto

@Serializable
@SerialName("song")
internal data class FoundSongDto(val track: Track) : FoundDto

@Serializable
@SerialName("video")
internal data class FoundVideoDto(val track: Track) : FoundDto

@Serializable
@SerialName("album")
internal data class FoundAlbumDto(
    val id: String,
    val title: String,
    val artists: List<String>,
    val year: String,
    val artwork: String?,
) : FoundDto

@Serializable
@SerialName("artist")
internal data class FoundArtistDto(val id: String, val name: String, val artwork: String?) : FoundDto

@Serializable
@SerialName("playlist")
internal data class FoundPlaylistDto(
    val id: String,
    val title: String,
    val author: String,
    val artwork: String?,
    val radio: Boolean,
) : FoundDto

@Serializable
@SerialName("podcast")
internal data class FoundPodcastDto(
    val id: String,
    val title: String,
    val author: String,
    val artwork: String?,
    val radio: Boolean,
) : FoundDto

@Serializable
internal data class SuggestionsDto(val queries: List<String>, val items: List<FoundDto>)

@Serializable
internal data class HistoryEntryDto(val query: String)

@Serializable
internal data class CategoryCoverDto(val url: String?)

@Serializable
internal data class OpenLinkDto(val videoId: String, val name: String)

internal fun AlbumsResult.toAlbum() =
    FoundAlbumDto(
        id = browseId,
        title = title,
        artists = artists.map { it.name },
        year = year,
        artwork = thumbnails.lastOrNull()?.url,
    )

internal fun PlaylistsResult.toPlaylist() =
    FoundPlaylistDto(
        id = browseId,
        title = title,
        author = author,
        artwork = thumbnails.lastOrNull()?.url,
        radio = playlistType() == PlaylistType.Type.RADIO,
    )

private fun SearchResultType.toFound(): FoundDto? =
    when (this) {
        is SongsResult -> FoundSongDto(toTrack())
        is VideosResult -> FoundVideoDto(toTrack())
        is AlbumsResult -> toAlbum()
        is ArtistsResult -> FoundArtistDto(id = browseId, name = artist, artwork = thumbnails.lastOrNull()?.url)
        is PlaylistsResult ->
            if (resultType == "Podcast") {
                FoundPodcastDto(id = browseId, title = title, author = author, artwork = thumbnails.lastOrNull()?.url, radio = false)
            } else {
                toPlaylist()
            }
        else -> null
    }

private fun List<SearchResultType>.toFound(): List<FoundDto> = mapNotNull { it.toFound() }

// A search for blanks is still a search, so only a missing or empty text is refused.
private fun ApplicationCall.searchText(): String =
    request.queryParameters["q"]?.takeUnless { it.isEmpty() }
        ?: throw HttpFailure(HttpStatusCode.BadRequest, "Search text is required")

internal fun Route.searchRoutes(
    search: SearchRepository,
    home: HomeRepository,
    songs: SongRepository,
    streams: StreamRepository,
    dataStore: DataStoreManager,
    bridge: PlayerBridge,
) {
    get("/search/songs") { call.respondJson(search.getSearchDataSong(call.searchText()).first().requireData().toFound()) }
    get("/search/videos") { call.respondJson(search.getSearchDataVideo(call.searchText()).first().requireData().toFound()) }
    get("/search/albums") { call.respondJson(search.getSearchDataAlbum(call.searchText()).first().requireData().toFound()) }
    get("/search/artists") { call.respondJson(search.getSearchDataArtist(call.searchText()).first().requireData().toFound()) }
    get("/search/playlists") { call.respondJson(search.getSearchDataPlaylist(call.searchText()).first().requireData().toFound()) }
    get("/search/featured-playlists") {
        call.respondJson(search.getSearchDataFeaturedPlaylist(call.searchText()).first().requireData().toFound())
    }
    get("/search/podcasts") { call.respondJson(search.getSearchDataPodcast(call.searchText()).first().requireData().toFound()) }
    get("/search/suggestions") {
        val suggestions = search.getSuggestQuery(call.searchText()).first().requireData()
        call.respondJson(SuggestionsDto(suggestions.queries, suggestions.recommendedItems.toFound()))
    }
    get("/search/history") {
        val queries: List<String> = search.getSearchHistory().first().map { it.query }
        call.respondJson(queries.asReversed().toList())
    }
    postCommand("/search/history") { body ->
        search.insertSearchHistory(SearchHistory(query = body.decodeBody<HistoryEntryDto>().query)).first()
    }
    postCommand("/search/history/clear") { search.deleteSearchHistory() }
    // The repository keeps its own copy of both of these after it has given the answer, so its flows are read to the end.
    get("/search/categories") { call.respondJson(home.getMoodAndMomentsData().last().requireData()) }
    get("/search/category-cover") {
        val params = call.request.queryParameters["params"].orEmpty()
        call.respondJson(CategoryCoverDto(home.getMoodCategoryArtwork(params).last()))
    }
    get("/search/categories/kept") {
        val kept: Mood? =
            dataStore.moodAndGenresCache.first()?.let { runCatching { serverJson.decodeFromString<Mood>(it) }.getOrNull() }
        call.respondJson(kept)
    }
    postCommand("/search/open-link") { body ->
        val link = body.decodeBody<OpenLinkDto>()
        val track =
            songs.getSongById(link.videoId).firstOrNull()?.toTrack()
                ?: streams.getFullMetadata(link.videoId).first().requireData()
        bridge.playTrack(track, link.name)
    }
}
