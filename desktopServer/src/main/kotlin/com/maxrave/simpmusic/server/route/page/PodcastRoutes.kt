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

import com.maxrave.domain.data.entities.EpisodeEntity
import com.maxrave.domain.data.entities.PodcastWithEpisodes
import com.maxrave.domain.data.entities.PodcastsEntity
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.podcast.PodcastBrowse
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.repository.PodcastRepository
import com.maxrave.domain.utils.Resource
import com.maxrave.domain.utils.toTrack
import com.maxrave.simpmusic.server.http.ArtistDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.LikeListDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.inBackground
import com.maxrave.simpmusic.server.http.listId
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.http.HttpStatusCode
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.firstOrNull
import kotlinx.serialization.Serializable

@Serializable
internal data class EpisodeDto(val track: Track, val description: String?)

@Serializable
internal data class PodcastPageDto(
    val title: String,
    val author: ArtistDto,
    val authorThumbnail: String?,
    val thumbnail: String?,
    val description: String?,
    val episodes: List<EpisodeDto>,
    val favorite: Boolean,
)

internal fun Route.podcastRoutes(scope: CoroutineScope, podcasts: PodcastRepository) {
    get("/podcast") {
        val id = call.listId()
        val stored = podcasts.getPodcast(id).firstOrNull()
        val found = podcasts.getPodcastData(id).firstOrNull()
        val data = found?.data
        val page =
            if (found is Resource.Success && data != null) {
                if (stored == null) {
                    podcasts.insertPodcast(data.toEntity(id)).firstOrNull()
                } else {
                    podcasts.updatePodcastInLibraryNow(id).firstOrNull()
                }
                scope.inBackground("Storing a podcast's episodes") {
                    podcasts.insertEpisodes(data.listEpisode.map { it.toEntity(id) }).firstOrNull()
                }
                data.toPage(stored?.isFavorite == true)
            } else {
                stored?.let { podcasts.getPodcastWithEpisodes(id).firstOrNull() }?.toPage()
                    ?: throw HttpFailure(HttpStatusCode.BadGateway, found?.message ?: "Unknown error")
            }
        call.respondJson(page)
    }
    postCommand("/podcast/favorite") { body ->
        val favorite = body.decodeBody<LikeListDto>()
        podcasts.favoritePodcast(favorite.id, favorite.liked).firstOrNull()
    }
}

private fun PodcastBrowse.toPage(favorite: Boolean) =
    PodcastPageDto(
        title = title,
        author = ArtistDto(author.id, author.name),
        authorThumbnail = authorThumbnail,
        thumbnail = thumbnail.lastOrNull()?.url,
        description = description,
        // toSongEntity takes the last picture of the list, which must then have one.
        episodes = listEpisode.map { EpisodeDto(it.toTrack().copy(thumbnails = it.thumbnail.ifEmpty { null }), it.description) },
        favorite = favorite,
    )

private fun PodcastWithEpisodes.toPage() =
    PodcastBrowse(
        title = podcast.title,
        author = Artist(podcast.authorId, podcast.authorName),
        authorThumbnail = podcast.authorThumbnail,
        thumbnail = emptyList(),
        description = podcast.description,
        listEpisode =
            episodes.map {
                PodcastBrowse.EpisodeItem(
                    title = it.title,
                    author = Artist(it.authorId, it.authorName),
                    description = it.description,
                    thumbnail = emptyList(),
                    createdDay = it.createdDay,
                    durationString = it.durationString,
                    videoId = it.videoId,
                )
            },
    ).toPage(podcast.isFavorite)

private fun PodcastBrowse.toEntity(id: String) =
    PodcastsEntity(
        podcastId = id,
        title = title,
        authorId = author.id.orEmpty(),
        authorName = author.name,
        authorThumbnail = authorThumbnail,
        description = description,
        thumbnail = thumbnail.lastOrNull()?.url,
        listEpisodes = listEpisode.map { it.videoId },
    )

private fun PodcastBrowse.EpisodeItem.toEntity(podcastId: String) =
    EpisodeEntity(
        videoId = videoId,
        podcastId = podcastId,
        title = title,
        authorName = author.name,
        authorId = author.id.orEmpty(),
        description = description,
        createdDay = createdDay,
        durationString = durationString,
        thumbnail = thumbnail.lastOrNull()?.url,
    )
