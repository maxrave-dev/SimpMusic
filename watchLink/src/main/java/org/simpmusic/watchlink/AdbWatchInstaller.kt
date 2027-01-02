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
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.net.wifi.WifiManager
import androidx.core.net.toUri
import com.flyfishxu.kadb.Kadb
import com.flyfishxu.kadb.cert.KadbCert
import com.flyfishxu.kadb.cert.OkioFilePrivateKeyStore
import com.flyfishxu.kadb.exception.AdbPairAuthException
import com.flyfishxu.kadb.mdns.KadbMdnsAndroid
import com.flyfishxu.kadb.mdns.MdnsEndpoint
import com.google.android.gms.tasks.Tasks
import com.maxrave.domain.data.model.watch.WatchApk
import com.maxrave.domain.data.model.watch.WatchInstall
import com.maxrave.domain.data.model.watch.WatchPairing
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.WatchInstaller
import com.maxrave.domain.manager.WatchPaths
import com.maxrave.logger.Logger
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.channels.ProducerScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.channelFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.flowOn
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import okio.Buffer
import okio.ForwardingSource
import okio.Path.Companion.toPath
import okio.source
import java.io.File
import java.util.zip.ZipFile

private const val TAG = "WatchInstall"
private const val DISCOVERY_MS = 10_000L
private const val CONNECT_MS = 10_000

/** What our watch APKs are built for; the watch's own list decides which. */
private val ABIS = listOf("arm64-v8a", "armeabi-v7a")

/** "<host>|<abi>" of the watch paired last, until the app is on it: the trip to the browser needs no second code. */
private const val PAIRED_KEY = "watch_adb_paired"

private const val WATCH_ACTIVITY = "com.maxrave.simpmusic.wear.MainActivity"

/**
 * Installs the watch app from the phone. The first time it speaks adb over the watch's Wireless debugging
 * (Kadb), as `adb pair` and `adb install` would; from then on the watch app takes its own updates, which
 * reach it over the Data Layer.
 */
internal class AdbWatchInstaller(
    private val context: Context,
    private val transport: DataLayerTransport,
    private val dataStore: DataStoreManager,
) : WatchInstaller {
    /** Where the watch paired last answered. Its port changes whenever Wireless debugging is switched on again. */
    private var paired: MdnsEndpoint? = null

    init {
        // The phone's adb key stays in the app's own storage, so a watch paired once needs no second code.
        KadbCert.configure(OkioFilePrivateKeyStore(File(context.filesDir, "watch_adb_key.pem").path.toPath()))
    }

    override suspend fun pair(code: String): WatchPairing =
        withContext(Dispatchers.IO) {
            discovering { mdns ->
                val screen =
                    withTimeoutOrNull(DISCOVERY_MS) { mdns.state.first { it.pairDevices.isNotEmpty() } }?.pairDevices?.first()
                        ?: return@discovering WatchPairing.NotFound
                try {
                    Kadb.pair(screen.host, screen.port, code)
                } catch (e: CancellationException) {
                    throw e
                } catch (e: AdbPairAuthException) {
                    return@discovering WatchPairing.WrongCode
                } catch (e: Exception) {
                    // Refused or timed out: the code on the watch is no longer the one asked for.
                    Logger.w(TAG, "Pairing failed: ${e.message}")
                    return@discovering WatchPairing.NotFound
                }
                val watch = connection(mdns, screen.host) ?: return@discovering WatchPairing.NoConnection
                paired = watch
                try {
                    val list = connect(watch).use { it.shell("getprop ro.product.cpu.abilist").output }
                    // The watch lists the best one first.
                    val abi = list.trim().split(',').firstOrNull { it in ABIS } ?: ABIS.last()
                    dataStore.putString(PAIRED_KEY, "${watch.host}|$abi")
                    WatchPairing.Paired(abi)
                } catch (e: CancellationException) {
                    throw e
                } catch (e: Exception) {
                    Logger.w(TAG, "Paired, then no connection: ${e.message}")
                    WatchPairing.NoConnection
                }
            }
        }

    override suspend fun pairedAbi(): String? = dataStore.getString(PAIRED_KEY).first()?.substringAfter('|', "")?.ifEmpty { null }

    private suspend fun connection(
        mdns: KadbMdnsAndroid,
        host: String,
    ): MdnsEndpoint? =
        withTimeoutOrNull(DISCOVERY_MS) {
            mdns.state.mapNotNull { state -> state.connectDevices.firstOrNull { it.host == host } }.first()
        }

    private fun answers(watch: MdnsEndpoint): Boolean =
        try {
            connect(watch).use { it.shell("echo") }
            true
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            Logger.w(TAG, "The paired watch does not answer: ${e.message}")
            false
        }

    private fun connect(watch: MdnsEndpoint): Kadb = Kadb.create(watch.host, watch.port, connectTimeout = CONNECT_MS)

    private suspend fun <T> discovering(block: suspend (KadbMdnsAndroid) -> T): T {
        val mdns = KadbMdnsAndroid(context)
        // Some phones drop the replies unless an app holds this lock.
        val lock =
            context.getSystemService(WifiManager::class.java)?.createMulticastLock("simpmusic-watch")?.apply { setReferenceCounted(false) }
        return try {
            runCatching { lock?.acquire() }
            mdns.start()
            block(mdns)
        } finally {
            mdns.stop()
            if (lock?.isHeld == true) lock.release()
        }
    }

    override suspend fun check(
        uri: String,
        abi: String,
    ): WatchApk =
        withContext(Dispatchers.IO) {
            val copy = File(context.cacheDir, "watch.apk")
            try {
                context.contentResolver.openInputStream(uri.toUri())?.use { input -> copy.outputStream().use { input.copyTo(it) } }
                    ?: return@withContext WatchApk.NotTheWatchApp
                val picked = archiveInfo(copy)
                val own = ownInfo()
                when {
                    picked == null || picked.packageName != own.packageName -> WatchApk.NotTheWatchApp
                    picked.reqFeatures.orEmpty().none { it.name == PackageManager.FEATURE_WATCH } -> WatchApk.NotTheWatchApp
                    signers(picked) != signers(own) -> WatchApk.NotTheWatchApp
                    picked.versionName != own.versionName -> WatchApk.WrongVersion(picked.versionName.orEmpty())
                    ZipFile(copy).use { zip -> zip.entries().asSequence().none { it.name.startsWith("lib/$abi/") } } -> WatchApk.WrongAbi
                    else -> WatchApk.Ready(copy.path)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Logger.w(TAG, "Reading the picked file failed: ${e.message}")
                WatchApk.NotTheWatchApp
            }
        }

    // GET_SIGNING_CERTIFICATES reads nothing from a file on several Android versions; this one always has.
    @Suppress("DEPRECATION")
    private fun archiveInfo(apk: File): PackageInfo? =
        context.packageManager.getPackageArchiveInfo(apk.path, PackageManager.GET_SIGNATURES or PackageManager.GET_CONFIGURATIONS)

    @Suppress("DEPRECATION")
    private fun ownInfo(): PackageInfo = context.packageManager.getPackageInfo(context.packageName, PackageManager.GET_SIGNATURES)

    @Suppress("DEPRECATION")
    private fun signers(info: PackageInfo): Set<String> = info.signatures.orEmpty().map { it.toCharsString() }.toSet()

    override fun install(path: String): Flow<WatchInstall> =
        installing {
            send(WatchInstall.Sending(0f))
            discovering { mdns ->
                val host = dataStore.getString(PAIRED_KEY).first()?.substringBefore('|')?.ifEmpty { null } ?: error("No watch is paired")
                val watch = connection(mdns, host) ?: paired?.takeIf { it.host == host }
                if (watch == null || !answers(watch)) {
                    // Wireless debugging was switched off, or the watch is on another Wi-Fi: it takes a new code.
                    dataStore.putString(PAIRED_KEY, "")
                    error("The watch does not answer")
                }
                connect(watch).use { adb ->
                    val apk = File(path)
                    val size = apk.length()
                    var sent = 0L
                    val source =
                        object : ForwardingSource(apk.source()) {
                            override fun read(
                                sink: Buffer,
                                byteCount: Long,
                            ): Long =
                                super.read(sink, byteCount).also { read ->
                                    if (read > 0) {
                                        sent += read
                                        trySend(if (sent < size) WatchInstall.Sending(sent.toFloat() / size) else WatchInstall.Installing)
                                    }
                                }
                        }
                    source.use { adb.install(it, size, "-r") }
                    val name = context.packageName
                    // So the watch app can install its own updates and show the song playing, without asking.
                    adb.shell("appops set $name REQUEST_INSTALL_PACKAGES allow")
                    adb.shell("pm grant $name android.permission.POST_NOTIFICATIONS")
                    adb.shell("am start -n $name/$WATCH_ACTIVITY")
                    // Its updates go another way from now on.
                    dataStore.putString(PAIRED_KEY, "")
                    Logger.i(TAG, "Installed on the watch over Wireless debugging")
                }
            }
            send(WatchInstall.Done)
        }

    override fun update(
        nodeId: String,
        path: String,
    ): Flow<WatchInstall> =
        installing {
            send(WatchInstall.Sending(0f))
            val apk = File(path)
            val size = apk.length()
            val channel = Tasks.await(transport.channels.openChannel(nodeId, "${WatchPaths.UPDATE}/$size"))
            Tasks.await(transport.channels.getOutputStream(channel)).use { out ->
                apk.inputStream().use { input ->
                    val buffer = ByteArray(64 * 1024)
                    var sent = 0L
                    while (true) {
                        val read = input.read(buffer)
                        if (read < 0) break
                        out.write(buffer, 0, read)
                        sent += read
                        send(WatchInstall.Sending(sent.toFloat() / size))
                    }
                }
            }
            // Whether it installed shows in what the watch app reports next.
            send(WatchInstall.Installing)
        }

    private fun installing(block: suspend ProducerScope<WatchInstall>.() -> Unit): Flow<WatchInstall> =
        channelFlow {
            try {
                block()
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Logger.e(TAG, "Install failed", e)
                send(WatchInstall.Failed(e.message))
            }
        }.flowOn(Dispatchers.IO)
}
