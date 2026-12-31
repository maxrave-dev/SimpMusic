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

package org.simpmusic.watchlink

import com.google.android.gms.tasks.Tasks
import com.google.android.gms.wearable.ChannelClient
import com.google.android.gms.wearable.DataEvent
import com.google.android.gms.wearable.DataEventBuffer
import com.google.android.gms.wearable.MessageEvent
import com.google.android.gms.wearable.WearableListenerService
import com.maxrave.domain.manager.WatchInbox
import com.maxrave.domain.manager.WatchPaths
import com.maxrave.logger.Logger
import kotlinx.coroutines.runBlocking
import org.koin.android.ext.android.getKoin
import org.koin.android.ext.android.inject
import java.io.File

private const val TAG = "WatchLink"

/** Takes the update the phone sent. Bound in :wearApp alone. */
interface WatchUpdateSink {
    /** A file is on its way: what went wrong with the last one no longer counts. */
    fun begin()

    /** Called off the main thread; [apk] is complete and the sink's to delete. */
    fun install(apk: File)

    fun failed(reason: String)
}

/**
 * What the other side sends arrives here, and starts the app's process when it is not running. The
 * callbacks come on a thread of the service's own, one at a time, and the process stays while one runs.
 */
class WatchLinkService : WearableListenerService() {
    private val transport: DataLayerTransport by inject()
    private val inbox: WatchInbox by inject()

    override fun onDataChanged(events: DataEventBuffer) {
        events.filter { it.type == DataEvent.TYPE_CHANGED }.forEach { event ->
            val uri = event.dataItem.uri
            guarded("data ${uri.path}") {
                if (!transport.isHere(uri.host)) {
                    transport.read(event.dataItem)?.let { payload ->
                        runBlocking { inbox.received(uri.host.orEmpty(), uri.path.orEmpty(), payload) }
                    }
                }
            }
        }
    }

    override fun onMessageReceived(event: MessageEvent) {
        guarded("message ${event.path}") {
            runBlocking { inbox.received(event.sourceNodeId, event.path, event.data.gunzip()) }
        }
    }

    override fun onChannelOpened(channel: ChannelClient.Channel) {
        val sink = getKoin().getOrNull<WatchUpdateSink>() ?: return
        // "/simpmusic/update/<bytes>": the length tells a complete file from one the connection cut short.
        val size = channel.path.substringAfterLast('/').toLongOrNull()
        if (!channel.path.startsWith(WatchPaths.UPDATE) || size == null) return
        val apk = File(cacheDir, "update.apk")
        try {
            sink.begin()
            Tasks.await(transport.channels.getInputStream(channel)).use { input ->
                apk.outputStream().use { input.copyTo(it) }
            }
            if (apk.length() != size) error("Only ${apk.length()} of $size bytes arrived")
            sink.install(apk)
        } catch (e: Exception) {
            Logger.e(TAG, "Receiving the update failed", e)
            apk.delete()
            sink.failed(e.message ?: "The connection was lost")
        } finally {
            transport.channels.close(channel)
        }
    }

    /** Nothing that arrives may crash the app it woke. */
    private fun guarded(
        what: String,
        block: () -> Unit,
    ) {
        try {
            block()
        } catch (e: Exception) {
            Logger.e(TAG, "$what failed", e)
        }
    }
}
