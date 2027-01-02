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

import androidx.lifecycle.viewModelScope
import com.maxrave.domain.repository.BrowserCookies
import com.maxrave.domain.repository.BrowserLoginException
import com.maxrave.domain.repository.BrowserLoginFailure
import com.maxrave.domain.repository.BrowserLoginRepository
import com.maxrave.domain.repository.BrowserLoginTarget
import com.maxrave.domain.repository.BrowserProfile
import com.maxrave.domain.repository.BrowserProfileStatus
import com.maxrave.logger.LogLevel
import com.maxrave.simpmusic.viewModel.base.BaseViewModel
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Job
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

class BrowserLoginViewModel(
    private val repository: BrowserLoginRepository,
) : BaseViewModel() {
    private val _state = MutableStateFlow(BrowserLoginUiState())
    val state = _state.asStateFlow()
    private var operation: Job? = null

    fun refresh() = refresh(_state.value.target)

    fun refresh(target: BrowserLoginTarget) {
        if (_state.value.importingId != null || _state.value.completed && _state.value.target == target) return
        operation?.cancel()
        _state.value = _state.value.copy(
            loading = true,
            error = null,
            rejectedSession = false,
            failedProfileId = null,
            awaitingFileAccess = false,
            profiles = if (_state.value.target == target) _state.value.profiles else emptyList(),
            target = target,
            completed = false,
        )
        operation = viewModelScope.launch {
            try {
                val profiles = repository.profiles(target)
                ensureActive()
                _state.value = _state.value.copy(loading = false, profiles = profiles)
            } catch (error: CancellationException) {
                throw error
            } catch (error: Exception) {
                val location = error.browserLoginSite()
                // Never pass the throwable/message: native file errors can contain private paths.
                log("Browser discovery failed: ${error::class.simpleName} at $location", LogLevel.WARN)
                _state.value = _state.value.copy(loading = false, error = BrowserLoginFailure.INVALID_DATA)
            }
        }
    }

    fun importProfile(profile: BrowserProfile, target: BrowserLoginTarget, addAccount: suspend (BrowserCookies) -> Boolean) {
        if (_state.value.target != target || _state.value.loading || _state.value.importingId != null || _state.value.completed) return
        _state.value = _state.value.copy(importingId = profile.id, error = null, rejectedSession = false, failedProfileId = null)
        operation = viewModelScope.launch {
            try {
                val cookies = repository.cookies(profile, target)
                ensureActive()
                // Keep credentials local to this call, never in StateFlow, SavedState or a log.
                val accepted = addAccount(cookies)
                ensureActive()
                _state.value = _state.value.copy(completed = accepted, rejectedSession = !accepted)
            } catch (error: CancellationException) {
                throw error
            } catch (error: BrowserLoginException) {
                _state.value = _state.value.copy(error = error.reason, failedProfileId = profile.id)
            } catch (_: Exception) {
                _state.value = _state.value.copy(error = BrowserLoginFailure.INVALID_DATA, failedProfileId = profile.id)
            } finally {
                _state.value = _state.value.copy(importingId = null)
            }
        }
    }

    fun onFileAccessRequested() {
        _state.value = _state.value.copy(awaitingFileAccess = true)
    }

    fun onResumeAfterFileAccess() {
        if (_state.value.awaitingFileAccess) refresh()
    }
}

data class BrowserLoginUiState(
    val loading: Boolean = true,
    val profiles: List<BrowserProfile> = emptyList(),
    val importingId: String? = null,
    val error: BrowserLoginFailure? = null,
    val rejectedSession: Boolean = false,
    val completed: Boolean = false,
    val failedProfileId: String? = null,
    val awaitingFileAccess: Boolean = false,
    val target: BrowserLoginTarget = BrowserLoginTarget.YOUTUBE,
)

internal fun BrowserLoginUiState.requiresFileAccess(profile: BrowserProfile, isMacOS: Boolean): Boolean =
    isMacOS && (profile.status == BrowserProfileStatus.PERMISSION_REQUIRED ||
        error == BrowserLoginFailure.FILE_ACCESS_DENIED && failedProfileId == profile.id)
