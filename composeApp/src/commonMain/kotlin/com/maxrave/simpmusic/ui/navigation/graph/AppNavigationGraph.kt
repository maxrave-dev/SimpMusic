package com.maxrave.simpmusic.ui.navigation.graph

import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.Easing
import androidx.compose.animation.core.LinearEasing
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
import androidx.compose.runtime.Composable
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

internal inline fun <reified T : Any> NavGraphBuilder.screen(
    crossinline content: @Composable (NavBackStackEntry) -> Unit,
) {
    composable<T> { entry ->
        if (getPlatform() == Platform.Android) {
            // Predictive back scales the destination. Its background must move with it.
            Box(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
                content(entry)
            }
        } else {
            content(entry)
        }
    }
}

private const val PREDICTIVE_BACK_MS = 350

// androidx.navigationevent.NavigationEvent.EDGE_RIGHT (same value as BackEventCompat.EDGE_RIGHT).
private const val SWIPE_EDGE_RIGHT = 1

// Holds the page fully opaque for the first 60% of the gesture, then fades it out, so the page
// follows the finger like the system's own back preview and is already invisible when the
// transition ends.
private val LateFadeEasing = Easing { fraction -> ((fraction - 0.6f) / 0.4f).coerceIn(0f, 1f) }

/**
 * Android's predictive back between destinations. The library default only scales the page down
 * to 70% and never fades it, so once the gesture was released the shrunken page vanished in one
 * frame instead of finishing an animation. Here the page shrinks a little, moves away from the edge
 * the swipe started at and fades out at the end, while the page below slides in from that
 * side: the in-app preview Android itself shows. Linear timing so the page tracks the finger.
 */
private fun androidPredictivePopExit(swipeEdge: Int): ExitTransition {
    val towardsRight = swipeEdge != SWIPE_EDGE_RIGHT
    return scaleOut(tween(PREDICTIVE_BACK_MS, easing = LinearEasing), targetScale = 0.9f) +
        slideOutHorizontally(tween(PREDICTIVE_BACK_MS, easing = LinearEasing)) { width ->
            if (towardsRight) width / 8 else -width / 8
        } +
        fadeOut(tween(PREDICTIVE_BACK_MS, easing = LateFadeEasing))
}

private fun androidPredictivePopEnter(swipeEdge: Int): EnterTransition {
    val fromLeft = swipeEdge != SWIPE_EDGE_RIGHT
    return slideInHorizontally(tween(PREDICTIVE_BACK_MS, easing = LinearEasing)) { width ->
        if (fromLeft) -width / 10 else width / 10
    } + fadeIn(tween(PREDICTIVE_BACK_MS, easing = LinearEasing), initialAlpha = 0.6f)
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
