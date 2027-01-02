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

package com.maxrave.simpmusic.viewModel

import androidx.lifecycle.ViewModel
import androidx.lifecycle.viewModelScope
import com.maxrave.domain.data.model.loginsync.LoginSyncHostState
import com.maxrave.domain.data.model.loginsync.NetAddress
import com.maxrave.domain.repository.LoginSyncHostRepository
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.launch
import kotlin.time.Duration.Companion.minutes

// Counted from the QR appearing, and again from the phone connecting, so picking services on the
// phone never races the code's expiry.
private val SessionTimeout = 5.minutes

/** Desktop: shows the pairing QR and receives the phone's sign-ins. */
class LoginSyncHostViewModel(
    private val repository: LoginSyncHostRepository,
) : ViewModel() {
    val state: StateFlow<LoginSyncHostState> = repository.state

    private var session: Job? = null

    /** A fresh code — new key, new port. Also what "New code" does. */
    fun open() {
        session?.cancel()
        session =
            viewModelScope.launch {
                repository.start()
                // collectLatest restarts the timer on every change: a phone connecting, a new address.
                repository.state.collectLatest { state ->
                    when (state) {
                        is LoginSyncHostState.Waiting, LoginSyncHostState.Connected -> {
                            delay(SessionTimeout)
                            repository.expire()
                        }

                        is LoginSyncHostState.Done -> {
                            repository.stop()
                        }

                        else -> {}
                    }
                }
            }
    }

    fun select(address: NetAddress) = repository.select(address)

    fun close() {
        session?.cancel()
        session = null
        repository.stop()
    }

    override fun onCleared() {
        close()
    }
}
