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

package com.maxrave.simpmusic.expect.ui

import androidx.compose.foundation.layout.BoxScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember

interface WebViewCookieManager {
    fun getCookie(url: String): String

    fun removeAllCookies()
}

expect fun createWebViewCookieManager(): WebViewCookieManager

sealed class WebViewState {
    data class Loading(
        val progress: Int,
    ) : WebViewState()

    object Finished : WebViewState()
}

@Composable
fun rememberWebViewState(): MutableState<WebViewState> =
    remember {
        mutableStateOf(WebViewState.Loading(0))
    }

@Composable
expect fun PlatformWebView(
    state: MutableState<WebViewState> = rememberWebViewState(),
    initUrl: String,
    aboveContent: @Composable (BoxScope.() -> Unit) = {},
    // Wipes WebView cookies just before initUrl loads. Done here rather than by the caller because
    // touching CookieManager before the WebView has started loads WebView on the main thread.
    clearCookies: Boolean = false,
    onPageFinished: (String) -> Unit,
)

@Composable
expect fun DiscordWebView(
    state: MutableState<WebViewState> = rememberWebViewState(),
    aboveContent: @Composable (BoxScope.() -> Unit) = {},
    onLoginDone: (token: String) -> Unit
)