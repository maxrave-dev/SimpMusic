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

package com.maxrave.simpmusic.ui.screen.login

import com.maxrave.simpmusic.ui.component.OfflineOnlyGate
import com.maxrave.simpmusic.ui.navigation.destination.library.LibraryDynamicPlaylistDestination
import com.maxrave.simpmusic.ui.screen.library.LibraryDynamicPlaylistType
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.navigation.NavController
import com.maxrave.common.Config
import com.maxrave.domain.repository.BrowserLoginTarget
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.expect.openUrl
import com.maxrave.simpmusic.expect.ui.PlatformWebView
import com.maxrave.simpmusic.expect.ui.createWebViewCookieManager
import com.maxrave.simpmusic.expect.ui.rememberWebViewState
import com.maxrave.simpmusic.extension.getStringBlocking
import com.maxrave.simpmusic.extension.ultraThinBarStyle
import com.maxrave.simpmusic.ui.component.DevCookieLogInBottomSheet
import com.maxrave.simpmusic.ui.component.DevLogInBottomSheet
import com.maxrave.simpmusic.ui.component.DevLogInType
import com.maxrave.simpmusic.ui.component.RippleIconButton
import com.maxrave.simpmusic.ui.icon.ArrowBackIosNew
import com.maxrave.simpmusic.ui.icon.Cookie
import com.maxrave.simpmusic.ui.icon.LogoDev
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.LogInViewModel
import com.maxrave.simpmusic.viewModel.SettingsViewModel
import com.maxrave.simpmusic.viewModel.BrowserLoginViewModel
import dev.chrisbanes.haze.HazeInput
import dev.chrisbanes.haze.blur.hazeBlur
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import org.jetbrains.compose.resources.getString
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.log_in_to_spotify
import simpmusic.composeapp.generated.resources.login_success

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SpotifyLoginScreen(
    innerPadding: PaddingValues,
    navController: NavController,
    viewModel: LogInViewModel = koinViewModel(),
    settingsViewModel: SettingsViewModel = koinViewModel(),
    hideBottomNavigation: () -> Unit,
    showBottomNavigation: () -> Unit,
) {
    val hazeState = rememberHazeState()
    val spotifyStatus by viewModel.spotifyStatus.collectAsStateWithLifecycle()

    val fullSpotifyCookies by viewModel.fullSpotifyCookies.collectAsStateWithLifecycle()

    var devLoginSheet by rememberSaveable {
        mutableStateOf(false)
    }

    var showCookiesBottomSheet by rememberSaveable {
        mutableStateOf(false)
    }

    // Hide bottom navigation when entering this screen
    LaunchedEffect(Unit) {
        hideBottomNavigation()
    }

    // Show bottom navigation when leaving this screen
    DisposableEffect(Unit) {
        onDispose {
            showBottomNavigation()
        }
    }

    // Handle login success
    LaunchedEffect(spotifyStatus) {
        if (spotifyStatus) {
            settingsViewModel.setSpotifyLogIn(true)
            viewModel.makeToast(getString(Res.string.login_success))
            navController.navigateUp()
        }
    }

    val state = rememberWebViewState()
    val cookieManager = createWebViewCookieManager()
    val browserViewModel = if (getPlatform() == Platform.Desktop) koinViewModel<BrowserLoginViewModel>() else null
    val browserState = browserViewModel?.state?.collectAsStateWithLifecycle()?.value
    val isMacOS = browserViewModel != null && getPlatform().osName().lowercase().let { "mac" in it || "darwin" in it }

    LaunchedEffect(browserViewModel) {
        browserViewModel?.refresh(BrowserLoginTarget.SPOTIFY)
    }
    if (browserViewModel != null && isMacOS) {
        LifecycleEventEffect(Lifecycle.Event.ON_RESUME) {
            browserViewModel.onResumeAfterFileAccess()
        }
    }

    val loginOverlays: @Composable BoxScope.() -> Unit = {
        FloatingActionButton(
            onClick = { showCookiesBottomSheet = true },
            containerColor = Color(0xFF40D96A),
            modifier = Modifier.align(Alignment.BottomStart).padding(innerPadding).padding(25.dp),
        ) {
            Icon(SimpIcons.Cookie, "Cookies")
        }
        if (devLoginSheet) {
            DevLogInBottomSheet(
                onDismiss = { devLoginSheet = false },
                onDone = { spdc ->
                    devLoginSheet = false
                    val spdcText = "sp_dc=$spdc"
                    viewModel.saveSpotifySpdc(spdcText)
                    viewModel.makeToast(getStringBlocking(Res.string.login_success))
                    navController.navigateUp()
                },
                type = DevLogInType.Spotify,
            )
        }
        if (showCookiesBottomSheet) {
            DevCookieLogInBottomSheet(
                onDismiss = { showCookiesBottomSheet = false },
                type = DevLogInType.Spotify,
                cookies = fullSpotifyCookies,
            )
        }
    }

    Box(modifier = Modifier.fillMaxSize().hazeSource(state = hazeState)) {
        Column(if (browserViewModel != null) Modifier.fillMaxSize() else Modifier) {
            Spacer(
                Modifier
                    .size(
                        innerPadding.calculateTopPadding() + 64.dp,
                    ),
            )
            val desktopState = browserState
            if (browserViewModel != null && desktopState != null) {
                if (!desktopState.loading && desktopState.profiles.isEmpty() && desktopState.error == null) {
                    PlatformWebView(state, Config.SPOTIFY_LOG_IN_URL, aboveContent = {}, clearCookies = false, onPageFinished = {})
                } else {
                    BrowserLoginPanel(
                        state = desktopState,
                        target = BrowserLoginTarget.SPOTIFY,
                        bottomPadding = innerPadding.calculateBottomPadding(),
                        isMacOS = isMacOS,
                        onRefresh = browserViewModel::refresh,
                        onOpenFileAccess = {
                            browserViewModel.onFileAccessRequested()
                            openUrl("x-apple.systempreferences:com.apple.preference.security?Privacy_AllFiles")
                        },
                        onSelect = { profile ->
                            browserViewModel.importProfile(profile, BrowserLoginTarget.SPOTIFY) { cookies ->
                                val save = viewModel.saveSpotifySpdc(cookies.cookie)
                                save.join()
                                !save.isCancelled && viewModel.spotifyStatus.value
                            }
                        },
                    )
                }
            } else {
                // Android keeps the original WebView and its sign-in callback.
                OfflineOnlyGate(onOpenDownloaded = { navController.navigate(LibraryDynamicPlaylistDestination(type = LibraryDynamicPlaylistType.Downloaded.toStringParams())) }) {
                    PlatformWebView(
                        state,
                        Config.SPOTIFY_LOG_IN_URL,
                        aboveContent = loginOverlays,
                    ) { url ->
                        val cookie = cookieManager.getCookie(url)
                        cookie.takeIf {
                            it.isNotEmpty()
                        }?.let { cookie ->
                            val cookies =
                                cookie.split("; ").map {
                                    val (key, value) = it.split("=")
                                    key to value
                                }
                            viewModel.setFullSpotifyCookies(cookies)
                        }
                        // Some login flows land on the status page with a query string appended
                        // (e.g. /en/status?flow_ctx=...). Anchoring right after `status` made those
                        // URLs fail the match silently, so sp_dc was never saved and auto-login
                        // appeared to do nothing.
                        val statusUrl = Regex("^https://accounts\\.spotify\\.com/(?:[^/]+/)?status(?:\\?.*)?$")
                        if (statusUrl.matches(url)) {
                            cookie
                                .takeIf {
                                    it.isNotEmpty()
                                }?.let {
                                    viewModel.saveSpotifySpdc(it)
                                }
                            cookieManager.removeAllCookies()
                        }
                    }
                }
            }
        }

        if (browserViewModel != null) loginOverlays()

        // Top App Bar with haze effect
        TopAppBar(
            modifier =
                Modifier
                    .align(Alignment.TopCenter)
                    .hazeBlur(HazeInput.Sources(hazeState), ultraThinBarStyle()),
            title = {
                Text(
                    text = stringResource(Res.string.log_in_to_spotify),
                    style = typo().titleMedium,
                )
            },
            navigationIcon = {
                Box(Modifier.padding(horizontal = 5.dp)) {
                    RippleIconButton(
                        SimpIcons.ArrowBackIosNew,
                        Modifier.size(32.dp),
                        true,
                        tint = MaterialTheme.colorScheme.onSurface,
                    ) {
                        navController.navigateUp()
                    }
                }
            },
            actions = {
                IconButton(
                    enabled = browserState?.importingId == null,
                    onClick = {
                        devLoginSheet = true
                    },
                ) {
                    Icon(
                        SimpIcons.LogoDev,
                        "Developer Mode",
                    )
                }
            },
            colors =
                TopAppBarDefaults.topAppBarColors(
                    containerColor = Color.Transparent,
                ),
        )
    }
}
