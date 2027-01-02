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

package com.maxrave.simpmusic.wear

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.net.NetworkRequest
import androidx.work.CoroutineWorker
import androidx.wear.tiles.TileService
import androidx.work.WorkerParameters
import com.maxrave.domain.repository.WatchLibraryRepository
import com.maxrave.logger.Logger
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.async
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import org.koin.core.component.KoinComponent
import org.koin.core.component.inject

private const val TAG = "WatchDownloads"
private const val WIFI_WAIT_MS = 60_000L

/** Songs added while a pass runs, or that failed once, get another go right away. */
private const val PASSES = 3

/** After this many tries in a row the next one waits until the app is opened or the phone sends something. */
private const val MAX_ATTEMPTS = 8

/**
 * Downloads what the phone put on the list, on the watch's own Wi-Fi. The system runs it with the app
 * closed, for at most ten minutes at a time; what is left goes on in the next run, from the bytes there are.
 */
class DownloadWorker(
    context: Context,
    params: WorkerParameters,
) : CoroutineWorker(context, params),
    KoinComponent {
    private val library: WatchLibraryRepository by inject()

    override suspend fun doWork(): Result {
        val done =
            try {
                library.cleanDownloads()
                if (!library.hasMissingDownloads()) return Result.success()
                onWifi {
                    var missing = true
                    repeat(PASSES) { if (missing) missing = !library.downloadMissing() }
                    !missing
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                Logger.e(TAG, "Downloading failed", e)
                false
            }
        // Its covers and its button depend on what is here.
        TileService.getUpdater(applicationContext).requestUpdate(ShuffleTileService::class.java)
        return if (done == true || runAttemptCount >= MAX_ATTEMPTS) Result.success() else Result.retry()
    }

    /** Runs [block] over Wi-Fi, ending it when the Wi-Fi goes. Null when there was none, or it went. */
    private suspend fun onWifi(block: suspend () -> Boolean): Boolean? =
        coroutineScope {
            val connectivity = applicationContext.getSystemService(ConnectivityManager::class.java)
            val wifi = MutableStateFlow<Network?>(null)
            val callback =
                object : ConnectivityManager.NetworkCallback() {
                    override fun onAvailable(network: Network) {
                        wifi.value = network
                    }

                    override fun onLost(network: Network) {
                        wifi.value = null
                    }
                }
            val request =
                NetworkRequest
                    .Builder()
                    .addTransportType(NetworkCapabilities.TRANSPORT_WIFI)
                    .addCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
                    .build()
            connectivity.requestNetwork(request, callback)
            try {
                val network = withTimeoutOrNull(WIFI_WAIT_MS) { wifi.filterNotNull().first() }
                if (network == null) {
                    Logger.i(TAG, "No Wi-Fi")
                    return@coroutineScope null
                }
                // Everything this process opens from here on goes over Wi-Fi, not through the phone. A VPN on the watch
                // refuses that, and itself goes over the best network there is, which is the Wi-Fi asked for above.
                if (!connectivity.bindProcessToNetwork(network) && !connectivity.isBehindVpn()) {
                    Logger.i(TAG, "The Wi-Fi went before it could be used")
                    return@coroutineScope null
                }
                val work = async { block() }
                val watcher =
                    launch {
                        // Also when another takes its place: the next run uses that one.
                        wifi.first { it != network }
                        work.cancel()
                    }
                try {
                    work.await()
                } catch (e: CancellationException) {
                    // Ours to answer only when it was the Wi-Fi; a stopped worker goes on being cancelled.
                    currentCoroutineContext().ensureActive()
                    Logger.i(TAG, "The Wi-Fi went")
                    null
                } finally {
                    watcher.cancel()
                    // A stopped worker gets here before the pass has ended, and the Wi-Fi is let go of right after.
                    withContext(NonCancellable) { work.cancelAndJoin() }
                }
            } finally {
                connectivity.bindProcessToNetwork(null)
                connectivity.unregisterNetworkCallback(callback)
            }
        }

    private fun ConnectivityManager.isBehindVpn(): Boolean =
        getNetworkCapabilities(activeNetwork)?.hasTransport(NetworkCapabilities.TRANSPORT_VPN) == true

    companion object {
        const val NAME = "watch_downloads"
    }
}
