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

import com.maxrave.simpmusic.ui.navigation.destination.home.AgentMemoryDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.AndroidAutoDestination
import com.maxrave.simpmusic.ui.screen.home.AgentMemoryScreen
import com.maxrave.simpmusic.ui.screen.home.AndroidAutoScreen
import com.maxrave.simpmusic.ui.navigation.destination.home.WatchAddMusicDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.WatchDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.WatchLibraryDestination
import com.maxrave.simpmusic.ui.screen.home.watch.WatchAddMusicScreen
import com.maxrave.simpmusic.ui.screen.home.watch.WatchLibraryScreen
import com.maxrave.simpmusic.ui.screen.home.watch.WatchScreen
import com.maxrave.simpmusic.ui.navigation.destination.home.ScrobblingDestination
import com.maxrave.simpmusic.ui.screen.home.ScrobblingScreen
import androidx.compose.foundation.layout.PaddingValues
import androidx.navigation.NavController
import androidx.navigation.NavGraphBuilder
import androidx.navigation.toRoute
import com.maxrave.simpmusic.ui.navigation.destination.home.AppLogDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.CreditDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.ListenTogetherDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.ListenTogetherSettingsDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.MoodDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.NotificationDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.RadioBuilderDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.SettingsDestination
import com.maxrave.simpmusic.ui.screen.home.ListenTogetherScreen
import com.maxrave.simpmusic.ui.screen.home.ListenTogetherSettingsScreen
import com.maxrave.simpmusic.ui.screen.home.MoodScreen
import com.maxrave.simpmusic.ui.screen.home.NotificationScreen
import com.maxrave.simpmusic.ui.screen.home.SettingScreen
import com.maxrave.simpmusic.ui.screen.other.AppLogScreen
import com.maxrave.simpmusic.ui.screen.other.CreditScreen
import com.maxrave.simpmusic.ui.screen.other.RadioBuilderScreen
import com.maxrave.simpmusic.ui.navigation.destination.home.MediaQualityDestination
import com.maxrave.simpmusic.ui.screen.home.MediaQualityScreen

fun NavGraphBuilder.homeScreenGraph(
    innerPadding: PaddingValues,
    navController: NavController,
) {
    screen<CreditDestination> {
        CreditScreen(
            paddingValues = innerPadding,
            navController = navController,
        )
    }
    screen<MediaQualityDestination> {
        MediaQualityScreen(
            innerPadding = innerPadding,
            navController = navController,
        )
    }
    screen<AgentMemoryDestination> {
        AgentMemoryScreen(
            innerPadding = innerPadding,
            navController = navController,
        )
    }
    screen<AndroidAutoDestination> {
        AndroidAutoScreen(
            innerPadding = innerPadding,
            navController = navController,
        )
    }
    screen<WatchDestination> {
        WatchScreen(
            innerPadding = innerPadding,
            navController = navController,
        )
    }
    screen<WatchAddMusicDestination> {
        WatchAddMusicScreen(
            innerPadding = innerPadding,
            navController = navController,
        )
    }
    screen<WatchLibraryDestination> {
        WatchLibraryScreen(
            innerPadding = innerPadding,
            navController = navController,
        )
    }
    screen<ScrobblingDestination> {
        ScrobblingScreen(
            innerPadding = innerPadding,
            navController = navController,
        )
    }
    screen<AppLogDestination> {
        AppLogScreen(
            paddingValues = innerPadding,
            navController = navController,
        )
    }
    screen<MoodDestination> { entry ->
        val params = entry.toRoute<MoodDestination>().params
        MoodScreen(
            navController = navController,
            params = params,
        )
    }
    screen<ListenTogetherDestination> {
        ListenTogetherScreen(
            navController = navController,
            innerPadding = innerPadding,
        )
    }
    screen<RadioBuilderDestination> {
        RadioBuilderScreen(
            navController = navController,
            innerPadding = innerPadding,
        )
    }
    screen<ListenTogetherSettingsDestination> {
        ListenTogetherSettingsScreen(
            navController = navController,
            innerPadding = innerPadding,
        )
    }
    screen<NotificationDestination> {
        NotificationScreen(
            navController = navController,
        )
    }
    screen<SettingsDestination> {
        SettingScreen(
            navController = navController,
            innerPadding = innerPadding,
        )
    }
}
