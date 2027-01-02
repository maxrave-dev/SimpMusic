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

import android.content.Context
import android.net.Uri
import com.google.android.gms.tasks.Tasks
import com.google.android.gms.wearable.Asset
import com.google.android.gms.wearable.CapabilityClient
import com.google.android.gms.wearable.DataItem
import com.google.android.gms.wearable.PutDataRequest
import com.google.android.gms.wearable.Wearable
import com.maxrave.domain.data.model.watch.WatchPeer
import com.maxrave.domain.manager.WatchPaths
import com.maxrave.domain.manager.WatchTransport
import com.maxrave.logger.Logger
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.withContext
import java.io.ByteArrayOutputStream
import java.util.zip.GZIPInputStream
import java.util.zip.GZIPOutputStream

private const val TAG = "WatchLink"

/** Declared by :wearApp (res/values/wear.xml): the devices that have it are watches with SimpMusic on them. */
private const val WATCH_APP = "simpmusic_watch"
private const val ASSET = "state"

/** The Data Layer says nothing when a device without the app connects, so it is asked, while somebody looks. */
private const val PEER_POLL_MS = 4_000L

/** Every call here blocks on Play services, so all of it stays on the IO dispatcher. */
internal class DataLayerTransport(
    private val context: Context,
) : WatchTransport {
    private val data = Wearable.getDataClient(context)
    private val messages = Wearable.getMessageClient(context)
    private val nodes = Wearable.getNodeClient(context)
    private val capabilities = Wearable.getCapabilityClient(context)
    val channels = Wearable.getChannelClient(context)

    override val peers: Flow<List<WatchPeer>> =
        flow {
            while (true) {
                emit(quietly("peers") { readPeers() } ?: emptyList())
                delay(PEER_POLL_MS)
            }
        }.distinctUntilChanged().flowOn(Dispatchers.IO)

    private fun readPeers(): List<WatchPeer> {
        val connected = Tasks.await(nodes.connectedNodes)
        val withApp = Tasks.await(capabilities.getCapability(WATCH_APP, CapabilityClient.FILTER_ALL)).nodes
        val here = Tasks.await(nodes.localNode).id
        val reported = reported()
        return (connected + withApp)
            .distinctBy { it.id }
            .filter { it.id != here }
            .map { node ->
                WatchPeer(
                    id = node.id,
                    name = node.displayName,
                    connected = connected.any { it.id == node.id },
                    // Joined over the internet and not over Bluetooth, the system does not pass on that an app was put on
                    // the watch, while what that app sends does arrive.
                    hasApp = withApp.any { it.id == node.id } || !node.isNearby && node.id in reported,
                )
            }
    }

    /** The devices whose watch app has left its state. */
    private fun reported(): Set<String> {
        val uri = Uri.Builder().scheme(PutDataRequest.WEAR_URI_SCHEME).path(WatchPaths.WATCH_STATE).build()
        val items = Tasks.await(data.getDataItems(uri))
        try {
            return items.mapNotNull { it.uri.host }.toSet()
        } finally {
            items.release()
        }
    }

    override suspend fun publish(
        path: String,
        payload: String,
    ) {
        quietly("publish $path") {
            // An asset, as a plain data item holds 100 KB at most. The same bytes again raise no event over there.
            val request = PutDataRequest.create(path).setUrgent()
            request.putAsset(ASSET, Asset.createFromBytes(payload.gzip()))
            Tasks.await(data.putDataItem(request))
        }
    }

    override suspend fun latest(path: String): String? =
        quietly("latest $path") {
            val here = Tasks.await(nodes.localNode).id
            // No host: this path from every device.
            val uri = Uri.Builder().scheme(PutDataRequest.WEAR_URI_SCHEME).path(path).build()
            val items = Tasks.await(data.getDataItems(uri))
            try {
                items.firstOrNull { it.uri.host != here }?.let { read(it) }
            } finally {
                items.release()
            }
        }

    /** The payload of [item]. Call it off the main thread. */
    fun read(item: DataItem): String? {
        val asset = item.assets[ASSET] ?: return null
        return Tasks.await(data.getFdForAsset(asset)).inputStream?.use { it.readBytes().gunzip() }
    }

    /** Whether [nodeId] is this very device: its own data items come back to it as events too. */
    fun isHere(nodeId: String?): Boolean = nodeId == Tasks.await(nodes.localNode).id

    override suspend fun send(
        path: String,
        payload: String,
        nodeId: String?,
    ): Boolean =
        quietly("send $path") {
            val targets = nodeId?.let { listOf(it) } ?: Tasks.await(nodes.connectedNodes).map { it.id }
            targets.forEach { Tasks.await(messages.sendMessage(it, path, payload.gzip())) }
            targets.isNotEmpty()
        } ?: false

    /**
     * A phone without Google Play services, or without the Wear OS app, answers every call with an
     * exception. That is the same as no watch.
     */
    private suspend fun <T> quietly(
        what: String,
        block: () -> T,
    ): T? =
        withContext(Dispatchers.IO) {
            try {
                block()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Logger.w(TAG, "$what: ${e.message}")
                null
            }
        }
}

internal fun String.gzip(): ByteArray {
    val out = ByteArrayOutputStream()
    GZIPOutputStream(out).use { it.write(encodeToByteArray()) }
    return out.toByteArray()
}

internal fun ByteArray.gunzip(): String = GZIPInputStream(inputStream()).use { it.readBytes().decodeToString() }
