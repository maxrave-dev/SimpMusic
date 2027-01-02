package io.github.tvfork.music

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.tv.material3.Button
import androidx.tv.material3.Card
import androidx.tv.material3.ListItem
import androidx.tv.material3.MaterialTheme
import androidx.tv.material3.Text
import coil3.compose.AsyncImage
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.data.model.home.Content

@Composable
fun HomeScreen(viewModel: TvViewModel, onPlay: () -> Unit) {
    val state by viewModel.home.collectAsState()
    when {
        state.loading -> Text("Loading…")
        state.error != null || state.items.isEmpty() ->
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(state.error ?: "Nothing to show yet")
                Button(onClick = viewModel::loadHome) { Text("Try again") }
            }
        else ->
            LazyColumn(
                verticalArrangement = Arrangement.spacedBy(24.dp),
                contentPadding = PaddingValues(bottom = 48.dp),
            ) {
                items(state.items) { shelf ->
                    val playable =
                        shelf.contents.filterNotNull().filter { it.videoId != null || it.playEndpoint != null }
                    if (playable.isNotEmpty()) {
                        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Text(shelf.title, style = MaterialTheme.typography.titleLarge)
                            LazyRow(
                                horizontalArrangement = Arrangement.spacedBy(16.dp),
                                // Room for the focused card to scale up without clipping.
                                contentPadding = PaddingValues(8.dp),
                            ) {
                                items(playable) { content ->
                                    ContentCard(content) {
                                        viewModel.play(content)
                                        onPlay()
                                    }
                                }
                            }
                        }
                    }
                }
            }
    }
}

@Composable
private fun ContentCard(content: Content, onClick: () -> Unit) {
    Card(onClick = onClick, modifier = Modifier.width(168.dp)) {
        AsyncImage(
            model = content.thumbnails.lastOrNull()?.url,
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = Modifier.fillMaxWidth().aspectRatio(1f),
        )
        Text(
            content.title,
            maxLines = 2,
            minLines = 2,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.padding(8.dp),
        )
    }
}

@Composable
fun SearchScreen(viewModel: TvViewModel, onPlay: () -> Unit) {
    val state by viewModel.search.collectAsState()
    var query by rememberSaveable { mutableStateOf("") }
    val focus = LocalFocusManager.current

    Column(Modifier.fillMaxSize(), verticalArrangement = Arrangement.spacedBy(16.dp)) {
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            BasicTextField(
                value = query,
                onValueChange = { query = it },
                singleLine = true,
                textStyle = TextStyle(color = Color.White, fontSize = 22.sp),
                cursorBrush = SolidColor(Color.White),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Search),
                keyboardActions = KeyboardActions(onSearch = { viewModel.search(query) }),
                modifier =
                    Modifier
                        .width(520.dp)
                        .background(Color(0xFF262D35))
                        .padding(14.dp)
                        // A text field otherwise keeps the D-pad to itself.
                        .onPreviewKeyEvent { event ->
                            val direction =
                                when (event.key) {
                                    Key.DirectionUp -> FocusDirection.Up
                                    Key.DirectionDown -> FocusDirection.Down
                                    else -> null
                                }
                            if (direction != null && event.type == KeyEventType.KeyDown) {
                                focus.moveFocus(direction)
                            }
                            direction != null
                        },
            )
            Button(onClick = { viewModel.search(query) }) { Text("Search") }
        }
        when {
            state.loading -> Text("Searching…")
            state.error != null -> Text(state.error.orEmpty())
            else ->
                LazyColumn(contentPadding = PaddingValues(8.dp)) {
                    items(state.items) { track ->
                        TrackRow(track, selected = false) {
                            viewModel.play(track)
                            onPlay()
                        }
                    }
                }
        }
    }
}

@Composable
fun TrackRow(track: Track, selected: Boolean, onClick: () -> Unit) {
    ListItem(
        selected = selected,
        onClick = onClick,
        headlineContent = { Text(track.title, maxLines = 1, overflow = TextOverflow.Ellipsis) },
        supportingContent = {
            Text(track.artists?.joinToString { it.name }.orEmpty(), maxLines = 1, overflow = TextOverflow.Ellipsis)
        },
        leadingContent = {
            AsyncImage(
                model = track.thumbnails?.lastOrNull()?.url,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.size(48.dp),
            )
        },
    )
}
