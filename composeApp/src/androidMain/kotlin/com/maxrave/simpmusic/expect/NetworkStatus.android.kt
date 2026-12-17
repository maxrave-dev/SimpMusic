package com.maxrave.simpmusic.expect

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import com.maxrave.logger.Logger
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import org.koin.mp.KoinPlatform.getKoin

private val status: MutableStateFlow<NetworkStatus> by lazy { watchNetwork() }

actual fun networkStatus(): StateFlow<NetworkStatus> = status.asStateFlow()

/**
 * Follows the default network for the life of the process. Online means the network can reach the
 * internet at all (NET_CAPABILITY_INTERNET), not that Android has validated it: on networks where
 * validation never passes, an "offline" reading would stop every retry for good. Validation coming
 * back is still used, as the sign that a Wi-Fi which had lost the internet has it again.
 */
private fun watchNetwork(): MutableStateFlow<NetworkStatus> {
    val context: Context = getKoin().get()
    val connectivityManager =
        context.getSystemService(ConnectivityManager::class.java)
            ?: return MutableStateFlow(NetworkStatus(online = true, generation = 0))
    // With no network at all the callback below never fires, so start from what is there now. The
    // callback also starts from it, or its first report would read as a connection coming back.
    val startNetwork = runCatching { connectivityManager.activeNetwork }.getOrNull()
    val startRead = runCatching { connectivityManager.getNetworkCapabilities(startNetwork) }
    val startCapabilities = startRead.getOrNull()
    // A read that throws says nothing about the network: assume online, as everything else here does.
    val startsOnline =
        startRead.isFailure || startCapabilities?.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) == true
    val flow = MutableStateFlow(NetworkStatus(online = startsOnline, generation = 0))
    val callback =
        object : ConnectivityManager.NetworkCallback() {
            // Only touched from the callback thread.
            private var current: Network? = startNetwork
            private var validated =
                startCapabilities?.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED) == true

            override fun onCapabilitiesChanged(
                network: Network,
                capabilities: NetworkCapabilities,
            ) {
                val online = capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
                val nowValidated = capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_VALIDATED)
                val cameBack = network != current || (nowValidated && !validated)
                current = network
                validated = nowValidated
                flow.update { old ->
                    val regained = online && (!old.online || cameBack)
                    NetworkStatus(online, if (regained) old.generation + 1 else old.generation)
                }
            }

            override fun onLost(network: Network) {
                // Switching networks can report the old one lost after the new one is in use.
                if (network != current) return
                current = null
                validated = false
                flow.update { it.copy(online = false) }
            }
        }
    // Some devices throw SecurityException here (b/163342798), and an app may hold only so many
    // callbacks. Unwatched, the flow reads online for good, so retries fall back to their timer
    // rather than waiting for a connection nobody would report.
    runCatching { connectivityManager.registerDefaultNetworkCallback(callback) }
        .onFailure {
            Logger.w("NetworkStatus", "Could not watch the network: ${it.message}")
            flow.update { status -> status.copy(online = true) }
        }
    return flow
}

actual fun reportNetworkProblem() {
    val context: Context = getKoin().get()
    val connectivityManager = context.getSystemService(ConnectivityManager::class.java) ?: return
    runCatching { connectivityManager.reportNetworkConnectivity(connectivityManager.activeNetwork, false) }
        .onFailure { Logger.w("NetworkStatus", "Could not report the network: ${it.message}") }
}
