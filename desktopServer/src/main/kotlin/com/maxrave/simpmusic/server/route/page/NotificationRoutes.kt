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

import com.maxrave.domain.data.entities.NotificationEntity
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.simpmusic.server.http.NotificationsDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.respondJson
import com.maxrave.simpmusic.server.route.changes
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.drop
import kotlinx.coroutines.flow.emitAll
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flow
import kotlinx.serialization.Serializable

@Serializable
private data class NotificationReleaseDto(val id: String, val title: String, val artwork: String?, val album: Boolean)

@Serializable
private data class NotificationDto(
    val id: Long,
    val channelId: String,
    val thumbnail: String?,
    val name: String,
    val blog: Boolean,
    val link: String?,
    val description: String?,
    val releases: List<NotificationReleaseDto>,
    val time: String,
)

private fun List<Map<String, String>>.toReleases(album: Boolean) =
    map { NotificationReleaseDto(it["browseId"].orEmpty(), it["title"].orEmpty(), it["thumbnails"], album) }

private fun NotificationEntity.toDto() =
    NotificationDto(
        id = id,
        channelId = channelId,
        thumbnail = thumbnail,
        name = name,
        blog = type == NotificationEntity.TYPE_BLOG,
        link = link,
        description = description,
        releases = single.toReleases(false) + album.toReleases(true),
        time = time.toString(),
    )

internal fun notificationEvents(common: CommonRepository): Flow<ServerEvent> =
    flow { emitAll(common.getAllNotifications().drop(1).changes(NotificationsDto)) }

internal fun Route.notificationRoutes(common: CommonRepository) {
    get("/notifications") {
        val rows = common.getAllNotifications().first().orEmpty()
        call.respondJson(rows.sortedByDescending { it.time }.map { it.toDto() })
    }
}
