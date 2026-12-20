package com.maxrave.simpmusic.ui.navigation.graph

import com.maxrave.simpmusic.ui.navigation.destination.home.AndroidAutoDestination
import com.maxrave.simpmusic.ui.screen.home.AndroidAutoScreen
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
    screen<AndroidAutoDestination> {
        AndroidAutoScreen(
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
