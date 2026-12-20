package com.maxrave.simpmusic.cast

import com.maxrave.data.player.GoogleCastRemoteRenderer
import com.maxrave.data.player.IosCastDevice
import com.maxrave.domain.mediaservice.player.RemoteOutputs
import com.maxrave.data.player.IosCastHub
import com.maxrave.data.player.IosCastRemote
import com.maxrave.data.player.IosCastStatus
import kotlin.experimental.ExperimentalObjCName
import kotlin.native.ObjCName

/**
 * Google Cast, implemented in Swift (iosApp/SimpMusic/CastBridge.swift) on the GoogleCast SDK, which
 * Kotlin cannot link against directly. Swift implements this and reports back through [CastEvents].
 * Exported through :iosFramework, a module this is not part of: without an exact name Swift would see it
 * with that module's prefix.
 */
@OptIn(ExperimentalObjCName::class)
@ObjCName("CastBridge", exact = true)
interface CastBridge {
    fun startDiscovery()

    fun stopDiscovery()

    fun connect(id: String)

    fun disconnect()

    fun load(
        url: String,
        contentType: String,
        title: String,
        artist: String,
        artworkUrl: String?,
        positionMs: Long,
        autoplay: Boolean,
    )

    fun play()

    fun pause()

    fun seek(positionMs: Long)
}

/** What Swift's GoogleCast listeners report, forwarded to the player. */
object CastEvents {
    fun devicesChanged(
        ids: List<String>,
        names: List<String>,
        connectedId: String?,
    ) {
        IosCastHub.devices.value = ids.zip(names) { id, name -> IosCastDevice(id, name, id == connectedId) }
    }

    /** [deviceName] while a session is connected, null when it ends. */
    fun sessionChanged(deviceName: String?) {
        IosCastHub.session.value = deviceName
        val active = RemoteOutputs.active.value
        val remote = IosCastHub.remote
        when {
            deviceName != null && remote != null && (active as? GoogleCastRemoteRenderer)?.name != deviceName ->
                RemoteOutputs.active.value = GoogleCastRemoteRenderer(deviceName, remote)
            deviceName == null && active is GoogleCastRemoteRenderer -> RemoteOutputs.active.value = null
        }
    }

    fun statusChanged(
        playing: Boolean,
        buffering: Boolean,
        positionMs: Long,
        durationMs: Long,
        finished: Boolean,
    ) {
        val status = IosCastStatus(playing, buffering, positionMs, durationMs, finished)
        IosCastHub.status.value = status
        (RemoteOutputs.active.value as? GoogleCastRemoteRenderer)?.report(status)
    }
}

internal fun installCastBridge(bridge: CastBridge) {
    IosCastHub.remote =
        object : IosCastRemote {
            override fun startDiscovery() = bridge.startDiscovery()

            override fun stopDiscovery() = bridge.stopDiscovery()

            override fun connect(id: String) = bridge.connect(id)

            override fun disconnect() = bridge.disconnect()

            override fun load(
                url: String,
                contentType: String,
                title: String,
                artist: String,
                artworkUrl: String?,
                positionMs: Long,
                autoplay: Boolean,
            ) = bridge.load(url, contentType, title, artist, artworkUrl, positionMs, autoplay)

            override fun play() = bridge.play()

            override fun pause() = bridge.pause()

            override fun seek(positionMs: Long) = bridge.seek(positionMs)
        }
}
