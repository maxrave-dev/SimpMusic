package io.github.tvfork.music

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.tv.material3.Button
import androidx.tv.material3.MaterialTheme
import androidx.tv.material3.Text
import coil3.compose.AsyncImage
import com.maxrave.common.MERGING_DATA_TYPE
import com.maxrave.domain.mediaservice.handler.PlayerEvent
import kotlinx.coroutines.delay

@Composable
fun NowPlayingScreen(viewModel: TvViewModel) {
    val handler = viewModel.handler
    val now by handler.nowPlayingState.collectAsState()
    val controls by handler.controlState.collectAsState()
    val queue by handler.queueData.collectAsState()
    val metadata = now.mediaItem.metadata

    // Position and duration in milliseconds, polled twice a second.
    val time by produceState(0L to 0L, handler) {
        while (true) {
            value = handler.getProgress() to handler.getPlayerDuration()
            delay(500)
        }
    }

    if (!now.isNotEmpty()) {
        Text("Nothing playing. Pick a song from Home or Search.")
        return
    }

    Row(Modifier.fillMaxSize(), horizontalArrangement = Arrangement.spacedBy(40.dp)) {
        Column(Modifier.width(420.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            AsyncImage(
                model = metadata.artworkUri,
                contentDescription = null,
                contentScale = ContentScale.Crop,
                modifier = Modifier.size(220.dp),
            )
            Text(
                metadata.title.orEmpty(),
                style = MaterialTheme.typography.headlineSmall,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            Text(metadata.artist.orEmpty(), maxLines = 1, overflow = TextOverflow.Ellipsis)
            val (position, duration) = time
            val fraction = if (duration > 0) (position.toFloat() / duration).coerceIn(0f, 1f) else 0f
            Box(Modifier.fillMaxWidth().height(6.dp).background(Color(0xFF39424C))) {
                Box(Modifier.fillMaxWidth(fraction).fillMaxHeight().background(Color(0xFF5FD0C0)))
            }
            Text("${clock(position)} / ${clock(duration)}")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { viewModel.send(PlayerEvent.Previous) }) { Text("Prev") }
                Button(onClick = { viewModel.send(PlayerEvent.PlayPause) }) {
                    Text(if (controls.isPlaying) "Pause" else "Play")
                }
                Button(onClick = { viewModel.send(PlayerEvent.Next) }) { Text("Next") }
            }
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                Button(onClick = { viewModel.send(PlayerEvent.Backward) }) { Text("Rewind") }
                Button(onClick = { viewModel.send(PlayerEvent.Forward) }) { Text("Forward") }
            }
        }
        Column(Modifier.fillMaxSize()) {
            Text("Queue", style = MaterialTheme.typography.titleLarge)
            LazyColumn {
                itemsIndexed(queue?.data?.listTracks.orEmpty()) { index, track ->
                    TrackRow(track, selected = track.videoId == now.mediaItem.mediaId.removePrefix(MERGING_DATA_TYPE.VIDEO)) {
                        viewModel.playQueueItem(index)
                    }
                }
            }
        }
    }
}

private fun clock(milliseconds: Long): String {
    val seconds = (milliseconds / 1000).coerceAtLeast(0)
    return "%d:%02d".format(seconds / 60, seconds % 60)
}
