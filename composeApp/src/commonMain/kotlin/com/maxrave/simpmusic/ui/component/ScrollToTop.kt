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

package com.maxrave.simpmusic.ui.component

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow

/**
 * Broadcast bus for iOS status-bar "tap to scroll to top" events.
 * Emitted from Swift (`StatusBarTapOverlay` -> `iosNativeScrollToTop()`) and
 * observed by whichever main screen is currently composed.
 */
object ScrollToTopBus {
    private val _events = MutableSharedFlow<Unit>(extraBufferCapacity = 1)
    val events: SharedFlow<Unit> = _events.asSharedFlow()

    fun emit() {
        _events.tryEmit(Unit)
    }
}

@Composable
fun HandleStatusBarScrollToTop(
    state: LazyListState,
    onScrolledToTop: (() -> Unit)? = null,
) {
    LaunchedEffect(state) {
        ScrollToTopBus.events.collect {
            if (state.firstVisibleItemIndex > 0 || state.firstVisibleItemScrollOffset > 0) {
                if (state.firstVisibleItemIndex > 12) {
                    state.scrollToItem(12)
                }
                state.animateScrollToItem(0)
            }
            onScrolledToTop?.invoke()
        }
    }
}

@Composable
fun HandleStatusBarScrollToTop(
    state: LazyGridState,
    onScrolledToTop: (() -> Unit)? = null,
) {
    LaunchedEffect(state) {
        ScrollToTopBus.events.collect {
            if (state.firstVisibleItemIndex > 0 || state.firstVisibleItemScrollOffset > 0) {
                if (state.firstVisibleItemIndex > 16) {
                    state.scrollToItem(16)
                }
                state.animateScrollToItem(0)
            }
            onScrolledToTop?.invoke()
        }
    }
}

@Composable
fun HandleStatusBarScrollToTop(
    state: ScrollState,
    onScrolledToTop: (() -> Unit)? = null,
) {
    LaunchedEffect(state) {
        ScrollToTopBus.events.collect {
            if (state.value > 0) {
                state.animateScrollTo(0)
            }
            onScrolledToTop?.invoke()
        }
    }
}
