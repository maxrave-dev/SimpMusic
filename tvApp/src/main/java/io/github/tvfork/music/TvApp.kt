package io.github.tvfork.music

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.tv.material3.Button
import androidx.tv.material3.LocalContentColor
import androidx.tv.material3.MaterialTheme
import androidx.tv.material3.Text
import androidx.tv.material3.darkColorScheme
import androidx.compose.runtime.CompositionLocalProvider

private enum class Screen(val label: String) {
    HOME("Home"),
    SEARCH("Search"),
    PLAYING("Now playing"),
}

@Composable
fun TvApp(viewModel: TvViewModel) {
    var screen by rememberSaveable { mutableStateOf(Screen.HOME) }

    MaterialTheme(colorScheme = darkColorScheme()) {
        CompositionLocalProvider(LocalContentColor provides Color.White) {
            BackHandler(enabled = screen != Screen.HOME) { screen = Screen.HOME }
            Column(
                Modifier
                    .fillMaxSize()
                    .background(Color(0xFF101418))
                    // Overscan-safe margins for TVs.
                    .padding(horizontal = 48.dp, vertical = 27.dp),
                verticalArrangement = Arrangement.spacedBy(20.dp),
            ) {
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Screen.entries.forEach { target ->
                        Button(onClick = { screen = target }) {
                            Text(if (target == screen) "● ${target.label}" else target.label)
                        }
                    }
                }
                when (screen) {
                    Screen.HOME -> HomeScreen(viewModel) { screen = Screen.PLAYING }
                    Screen.SEARCH -> SearchScreen(viewModel) { screen = Screen.PLAYING }
                    Screen.PLAYING -> NowPlayingScreen(viewModel)
                }
            }
        }
    }
}
