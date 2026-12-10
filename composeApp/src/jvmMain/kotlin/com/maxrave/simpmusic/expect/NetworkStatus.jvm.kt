package com.maxrave.simpmusic.expect

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

// The JVM has no network-change signal, so Desktop always reads as online and retries run on their timer.
private val status: StateFlow<NetworkStatus> = MutableStateFlow(NetworkStatus(online = true, generation = 0))

actual fun networkStatus(): StateFlow<NetworkStatus> = status

actual fun reportNetworkProblem() = Unit
