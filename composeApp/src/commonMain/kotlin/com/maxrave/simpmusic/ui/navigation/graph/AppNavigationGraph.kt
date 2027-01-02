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

package com.maxrave.simpmusic.ui.navigation.graph

import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.Easing
import androidx.compose.animation.EnterExitState
import androidx.compose.animation.ExperimentalAnimationApi
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.animateDp
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.Modifier
import androidx.navigation.NavBackStackEntry
import androidx.navigation.NavGraphBuilder
import androidx.navigation.NavHostController
import androidx.navigation.compose.DefaultNavTransitions
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.navigation.destination.home.AnalyticsDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.HomeDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.WrappedDestination
import com.maxrave.simpmusic.ui.theme.ForceDarkContent
import com.maxrave.simpmusic.ui.navigation.destination.library.LibraryDestination
import com.maxrave.simpmusic.ui.navigation.destination.library.MixForYouDestination
import com.maxrave.simpmusic.ui.navigation.destination.player.FullscreenDestination
import com.maxrave.simpmusic.ui.navigation.destination.search.SearchDestination
import com.maxrave.simpmusic.ui.screen.home.HomeScreen
import com.maxrave.simpmusic.ui.screen.home.analytics.AnalyticsScreen
import com.maxrave.simpmusic.ui.screen.home.wrapped.WrappedScreen
import com.maxrave.simpmusic.ui.screen.library.LibraryScreen
import com.maxrave.simpmusic.ui.screen.library.MixForYouScreen
import com.maxrave.simpmusic.ui.screen.other.SearchScreen
import com.maxrave.simpmusic.ui.screen.player.FullscreenPlayer

@OptIn(ExperimentalAnimationApi::class)
internal inline fun <reified T : Any> NavGraphBuilder.screen(
    crossinline content: @Composable (NavBackStackEntry) -> Unit,
) {
    composable<T> { entry ->
        if (getPlatform() == Platform.Android) {
            // A page leaving the screen rounds its corners as it shrinks, like the system's own
            // back preview. Driven by the same (seekable) transition, so it follows the finger.
            val corner by transition.animateDp(
                transitionSpec = { tween(PREDICTIVE_BACK_MS, easing = PreviewEasing) },
                label = "pageCorner",
            ) { state ->
                if (state == EnterExitState.PostExit) PREDICTIVE_BACK_CORNER else 0.dp
            }
            // Predictive back scales the destination. Its background must move with it.
            Box(
                Modifier
                    .fillMaxSize()
                    .then(if (corner > 0.dp) Modifier.clip(RoundedCornerShape(corner)) else Modifier)
                    .background(MaterialTheme.colorScheme.background),
            ) {
                content(entry)
            }
        } else {
            content(entry)
        }
    }
}

internal val PREDICTIVE_BACK_CORNER = 28.dp

internal const val PREDICTIVE_BACK_MS = 450

// androidx.navigationevent.NavigationEvent.EDGE_RIGHT (same value as BackEventCompat.EDGE_RIGHT).
private const val SWIPE_EDGE_RIGHT = 1

// The part of the transition the finger drives: a back swipe rarely travels past 40% of the
// screen, so the whole preview (shrink, shift, corners) happens inside it. What is left runs only
// once the finger lifts, and that is where the page leaves.
internal const val PREVIEW_END = 0.4f

// Shrinks during the preview, then holds.
internal val PreviewEasing = Easing { f -> (f / PREVIEW_END).coerceAtMost(1f) }

// A small shift during the preview (12% of the final travel), then the page accelerates off the
// screen once the gesture is committed.
private val ShiftThenLeaveEasing =
    Easing { f ->
        if (f <= PREVIEW_END) {
            0.12f * f / PREVIEW_END
        } else {
            val t = (f - PREVIEW_END) / (1f - PREVIEW_END)
            0.12f + 0.88f * t * t
        }
    }

// Fades only in the last moments, when the page is already mostly off screen: no double exposure.
private val EndFadeEasing = Easing { f -> ((f - 0.85f) / 0.15f).coerceIn(0f, 1f) }

/**
 * Android's predictive back between destinations, after the system's own back preview. While the
 * finger moves, the page shrinks to 90%, rounds its corners and shifts slightly away from the edge
 * the swipe started at; the page below sits a little behind, dimmed. When the gesture is committed
 * the page slides off the screen and the one below settles into place. Nothing cross-fades, so the
 * two pages never show through each other.
 *
 * The library default only scaled the page to 70% and never faded it, so on release the shrunken
 * page vanished in one frame.
 */
private fun androidPredictivePopExit(swipeEdge: Int): ExitTransition {
    val towardsRight = swipeEdge != SWIPE_EDGE_RIGHT
    return scaleOut(tween(PREDICTIVE_BACK_MS, easing = PreviewEasing), targetScale = 0.9f) +
        slideOutHorizontally(tween(PREDICTIVE_BACK_MS, easing = ShiftThenLeaveEasing)) { width ->
            if (towardsRight) width else -width
        } +
        fadeOut(tween(PREDICTIVE_BACK_MS, easing = EndFadeEasing))
}

private fun androidPredictivePopEnter(swipeEdge: Int): EnterTransition {
    val fromLeft = swipeEdge != SWIPE_EDGE_RIGHT
    return slideInHorizontally(tween(PREDICTIVE_BACK_MS, easing = FastOutSlowInEasing)) { width ->
        if (fromLeft) -width / 12 else width / 12
    } + fadeIn(tween(PREDICTIVE_BACK_MS, easing = FastOutSlowInEasing), initialAlpha = 0.5f)
}

@Composable
@ExperimentalMaterial3Api
@ExperimentalFoundationApi
fun AppNavigationGraph(
    innerPadding: PaddingValues,
    navController: NavHostController,
    startDestination: Any = HomeDestination,
    hideNavBar: () -> Unit = { },
    showNavBar: (shouldShowNowPlayingSheet: Boolean) -> Unit = { },
    showNowPlayingSheet: () -> Unit = {},
    onScrolling: (onTop: Boolean) -> Unit = {},
) {
    NavHost(
        navController,
        startDestination = startDestination,
        enterTransition = {
            fadeIn() + slideInHorizontally { -it }
        },
        exitTransition = {
            fadeOut() + slideOutHorizontally { it }
        },
        popEnterTransition = {
            fadeIn() + slideInHorizontally { -it }
        },
        popExitTransition = {
            fadeOut() + slideOutHorizontally { it }
        },
        predictivePopEnterTransition = { edge ->
            if (getPlatform() == Platform.Android) {
                androidPredictivePopEnter(edge)
            } else {
                DefaultNavTransitions.predictivePopEnterTransition(this, edge)
            }
        },
        predictivePopExitTransition = { edge ->
            if (getPlatform() == Platform.Android) {
                androidPredictivePopExit(edge)
            } else {
                DefaultNavTransitions.predictivePopExitTransition(this, edge)
            }
        },
    ) {
        // Bottom bar destinations
        screen<HomeDestination> {
            HomeScreen(
                onScrolling = onScrolling,
                navController = navController,
            )
        }
        screen<SearchDestination> {
            SearchScreen(
                navController = navController,
            )
        }
        screen<LibraryDestination> {
            LibraryScreen(
                innerPadding = innerPadding,
                navController = navController,
                onScrolling = onScrolling,
            )
        }
        // Only reachable as a tab while signed in to YouTube
        screen<MixForYouDestination> {
            MixForYouScreen(
                innerPadding = innerPadding,
                navController = navController,
                onScrolling = onScrolling,
            )
        }
        // Only reachable as a tab while local tracking is enabled.
        // ForceDarkContent for the same reason as album/playlist/artist: the page background comes
        // from the artwork via toImmersiveBackground(), which always lands dark, so the light
        // theme's dark-on-light text and icons would be unreadable on it.
        screen<AnalyticsDestination> {
            ForceDarkContent {
                AnalyticsScreen(
                    navController = navController,
                    innerPadding = innerPadding,
                )
            }
        }
        // Reached only from the Analytics screen's entry banner, so it inherits that screen's
        // gate on local tracking. ForceDarkContent for a different reason than Analytics: the reel
        // is drawn on its own near-black ground whatever the user's theme is, because it is an
        // event and because every card is also a share image that has to survive leaving the app.
        screen<WrappedDestination> {
            ForceDarkContent {
                WrappedScreen(
                    navController = navController,
                    hideNavBar = hideNavBar,
                    // Deliberately not the fullscreen player's `showNavBar(true)` + open sheet:
                    // leaving the reel goes back to Analytics, and raising the Now Playing sheet
                    // over it would be a screen the user never asked for.
                    showNavBar = { showNavBar(false) },
                )
            }
        }
        screen<FullscreenDestination> {
            ForceDarkContent {
                FullscreenPlayer(
                    navController,
                    hideNavBar = hideNavBar,
                    showNavBar = {
                        showNavBar.invoke(true)
                        showNowPlayingSheet.invoke()
                    },
                )
            }
        }
        // Home screen graph
        homeScreenGraph(
            innerPadding = innerPadding,
            navController = navController,
        )
        // Library screen graph
        libraryScreenGraph(
            innerPadding = innerPadding,
            navController = navController,
        )
        // List screen graph
        listScreenGraph(
            innerPadding = innerPadding,
            navController = navController,
        )
        // Login screen graph
        loginScreenGraph(
            innerPadding = innerPadding,
            navController = navController,
            hideBottomBar = hideNavBar,
            showBottomBar = {
                showNavBar(false)
            },
        )
    }
}
