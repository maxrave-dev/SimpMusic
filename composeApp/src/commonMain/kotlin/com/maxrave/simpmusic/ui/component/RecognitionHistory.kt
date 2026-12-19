package com.maxrave.simpmusic.ui.component

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import coil3.compose.AsyncImage
import com.maxrave.domain.data.model.recognition.RecognizedSong
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.screen.home.analytics.monthShortName
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.typo
import kotlinx.datetime.TimeZone
import kotlinx.datetime.toLocalDateTime
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.recognize_history_empty
import kotlin.time.Clock
import kotlin.time.Instant

/** The songs recognized before, newest first. A tap looks one up, the way "Find in SimpMusic" does. */
@Composable
fun RecognitionHistoryList(
    songs: List<RecognizedSong>,
    colors: SurfaceDarkColors,
    onFind: (String) -> Unit,
    onRemove: (RecognizedSong) -> Unit,
    modifier: Modifier = Modifier,
) {
    if (songs.isEmpty()) {
        Box(modifier = modifier.fillMaxSize(), contentAlignment = Alignment.Center) {
            Text(
                text = stringResource(Res.string.recognize_history_empty),
                style = typo().bodyMedium,
                color = colors.subtitle,
                textAlign = TextAlign.Center,
                modifier = Modifier.padding(28.dp),
            )
        }
        return
    }
    LazyColumn(modifier = modifier.fillMaxSize()) {
        items(songs, key = { it.title + "\n" + it.artist }) { song ->
            Row(
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .clickable { onFind("${song.title} ${song.artist}".trim()) }
                        .padding(start = 20.dp, end = 8.dp, top = 8.dp, bottom = 8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                AsyncImage(
                    model = song.coverArt,
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.size(40.dp).clip(ArtworkShape).background(colors.handle),
                )
                Spacer(modifier = Modifier.width(14.dp))
                Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(1.dp)) {
                    Text(text = song.title, style = typo().titleSmall, color = colors.content, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(
                        text = listOf(song.artist, recognizedAtLabel(song.recognizedAt)).filter { it.isNotEmpty() }.joinToString(" • "),
                        style = typo().bodySmall,
                        color = colors.subtitle,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                IconButton(onClick = { onRemove(song) }) {
                    Icon(imageVector = SimpIcons.Close, contentDescription = null, tint = colors.subtitle, modifier = Modifier.size(20.dp))
                }
            }
        }
        item(key = "end") { EndOfModalBottomSheet() }
    }
}

/** The time for a song recognized today, the date for an older one. */
@Composable
private fun recognizedAtLabel(epochMillis: Long): String {
    val zone = remember { TimeZone.currentSystemDefault() }
    val at = Instant.fromEpochMilliseconds(epochMillis).toLocalDateTime(zone)
    val today = Clock.System.now().toLocalDateTime(zone).date
    return if (at.date == today) {
        "${at.hour.toString().padStart(2, '0')}:${at.minute.toString().padStart(2, '0')}"
    } else {
        "${monthShortName(at.month)} ${at.day}"
    }
}
