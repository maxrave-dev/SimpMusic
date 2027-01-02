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

package com.maxrave.simpmusic.wear.ui

import android.net.Uri
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.res.stringResource
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.wear.compose.foundation.pager.HorizontalPager
import androidx.wear.compose.foundation.pager.rememberPagerState
import androidx.wear.compose.material3.AnimatedPage
import androidx.wear.compose.material3.AppScaffold
import androidx.wear.compose.material3.HorizontalPagerScaffold
import androidx.wear.compose.navigation.SwipeDismissableNavHost
import androidx.wear.compose.navigation.composable
import androidx.wear.compose.navigation.rememberSwipeDismissableNavController
import com.maxrave.simpmusic.wear.R
import com.maxrave.simpmusic.wear.viewModel.LibraryViewModel
import com.maxrave.simpmusic.wear.viewModel.PlayerViewModel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import org.koin.compose.viewmodel.koinViewModel

private const val LIBRARY_PAGE = 0
private const val PLAYER_PAGE = 1

private object Route {
    const val HOME = "home"
    const val ITEM = "item"
    const val SETTINGS = "settings"
    const val STORAGE = "storage"
    const val VOLUME = "volume"
    const val MORE = "more"
    const val QUEUE = "queue"
    const val SLEEP = "sleep"
}

/**
 * Library and player side by side, everything else on top of them. Both view models belong to the
 * activity, so every screen sees the same ones.
 */
@Composable
fun WearApp(
    shuffleAsked: MutableStateFlow<Boolean>,
    itemAsked: MutableStateFlow<String?>,
    library: LibraryViewModel = koinViewModel(),
    player: PlayerViewModel = koinViewModel(),
) {
    WearTheme {
        AppScaffold {
            val locked by library.locked.collectAsStateWithLifecycle()
            // Nothing before that is known: the tile would start its music behind the lock.
            if (locked != false) {
                if (locked == true) LockScreen()
                return@AppScaffold
            }

            val navigation = rememberSwipeDismissableNavController()
            val pages = rememberPagerState { 2 }
            val scope = rememberCoroutineScope()

            fun showPlayer() {
                navigation.popBackStack(Route.HOME, inclusive = false)
                scope.launch { pages.animateScrollToPage(PLAYER_PAGE) }
            }

            val downloadsName = stringResource(R.string.downloaded)
            val shuffle by shuffleAsked.collectAsStateWithLifecycle()
            LaunchedEffect(shuffle) {
                if (shuffle) {
                    shuffleAsked.value = false
                    library.shuffleDownloads(downloadsName)
                    showPlayer()
                }
            }

            val item by itemAsked.collectAsStateWithLifecycle()
            LaunchedEffect(item) {
                item?.let { key ->
                    itemAsked.value = null
                    navigation.popBackStack(Route.HOME, inclusive = false)
                    navigation.navigate("${Route.ITEM}/${Uri.encode(key)}")
                }
            }

            SwipeDismissableNavHost(navigation, startDestination = Route.HOME) {
                composable(Route.HOME) {
                    HorizontalPagerScaffold(pages) {
                        HorizontalPager(pages) { page ->
                            AnimatedPage(page, pages) {
                                if (page == LIBRARY_PAGE) {
                                    LibraryScreen(
                                        viewModel = library,
                                        onItem = { navigation.navigate("${Route.ITEM}/${Uri.encode(it.itemKey)}") },
                                        onSettings = { navigation.navigate(Route.SETTINGS) },
                                        onPlaying = ::showPlayer,
                                    )
                                } else {
                                    PlayerScreen(
                                        viewModel = player,
                                        active = pages.currentPage == PLAYER_PAGE,
                                        // Every notch of the crown asks for it; one is enough.
                                        onVolume = { navigation.navigate(Route.VOLUME) { launchSingleTop = true } },
                                        onMore = { navigation.navigate(Route.MORE) },
                                    )
                                }
                            }
                        }
                    }
                }
                composable("${Route.ITEM}/{key}") { entry ->
                    ItemScreen(entry.arguments?.getString("key").orEmpty(), library, onPlaying = ::showPlayer)
                }
                composable(Route.SETTINGS) { SettingsScreen(library, onStorage = { navigation.navigate(Route.STORAGE) }) }
                composable(Route.STORAGE) { StorageScreen(library) }
                composable(Route.VOLUME) { VolumeScreen(player) }
                composable(Route.MORE) {
                    MoreScreen(
                        player,
                        onQueue = { navigation.navigate(Route.QUEUE) },
                        onSleepTimer = { navigation.navigate(Route.SLEEP) },
                    )
                }
                composable(Route.QUEUE) { QueueScreen(player, onPlaying = ::showPlayer) }
                composable(Route.SLEEP) { SleepTimerScreen(player, onDone = { navigation.popBackStack() }) }
            }
        }
    }
}
