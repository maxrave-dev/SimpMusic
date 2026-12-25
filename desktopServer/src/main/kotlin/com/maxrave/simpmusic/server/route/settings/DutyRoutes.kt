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

package com.maxrave.simpmusic.server.route.settings

import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.FALSE
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.simpmusic.server.bridge.Duties
import com.maxrave.simpmusic.server.bridge.TIP_BASELINE_KEY
import com.maxrave.simpmusic.server.bridge.badSetting
import com.maxrave.simpmusic.server.http.SettingValueDto
import com.maxrave.simpmusic.server.http.decodeBody
import com.maxrave.simpmusic.server.http.postCommand
import com.maxrave.simpmusic.server.http.respondJson
import io.ktor.server.application.call
import io.ktor.server.routing.Route
import io.ktor.server.routing.get
import kotlinx.coroutines.flow.first
import kotlinx.serialization.Serializable

/** NucleusDesktopNotificationManager's key: the user does not want to be reminded that notifications are off. */
private const val NOTIFICATION_REMINDER_OFF_KEY = "desktop_notification_permission_do_not_ask"

internal const val TIPS_ENABLED_KEY = "feature_tips_enabled"

internal fun tipSeenKey(id: String) = "feature_tip_seen_$id"

@Serializable
internal data class NotificationReminderDto(val off: Boolean)

/** [baseline] is the version this install was updated from when tips first came, "0" for a new one. */
@Serializable
internal data class TipsDto(val enabled: Boolean, val baseline: String, val seen: List<String>)

internal fun Route.dutyRoutes(duties: Duties, dataStore: DataStoreManager) {
    // Answers once the check the app starts with is over, however long that takes.
    get("/launch/release") { call.respondJson(ReleaseCheckDto(duties.release.await())) }

    get("/tips") {
        duties.opened.join()
        call.respondJson(
            TipsDto(
                enabled = dataStore.getString(TIPS_ENABLED_KEY).first() != FALSE,
                baseline = dataStore.getString(TIP_BASELINE_KEY).first() ?: "0",
                seen = tipIds.filter { dataStore.getString(tipSeenKey(it)).first() == TRUE },
            ),
        )
    }
    postCommand("/tips/seen") { body ->
        val id = body.decodeBody<SettingValueDto>().value
        if (id !in tipIds) throw badSetting()
        dataStore.putString(tipSeenKey(id), TRUE)
    }

    get("/system-notifications/reminder") {
        call.respondJson(NotificationReminderDto(dataStore.getString(NOTIFICATION_REMINDER_OFF_KEY).first() == TRUE))
    }
    postCommand("/system-notifications/reminder-off") { dataStore.putString(NOTIFICATION_REMINDER_OFF_KEY, TRUE) }
}
