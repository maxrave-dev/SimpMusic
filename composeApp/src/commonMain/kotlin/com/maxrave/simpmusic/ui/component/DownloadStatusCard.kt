package com.maxrave.simpmusic.ui.component

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import com.maxrave.simpmusic.ui.component.taste.libraryCardColor
import com.maxrave.simpmusic.ui.icon.Download
import com.maxrave.simpmusic.ui.icon.Pause
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.Refresh
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.downloading_songs
import simpmusic.composeapp.generated.resources.downloads_failed
import simpmusic.composeapp.generated.resources.downloads_paused
import simpmusic.composeapp.generated.resources.pause_all
import simpmusic.composeapp.generated.resources.resume_downloads
import simpmusic.composeapp.generated.resources.retry_failed_downloads

/**
 * The card at the top of Library › Downloaded while something is downloading, paused or failed:
 * Pause all while downloads run, Resume once paused, and Retry for the failed ones. Draws nothing
 * when there is nothing to say. Some songs can run while others are paused (Retry starts failed
 * ones even then), so Pause all and Resume can show together.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun DownloadStatusCard(
    active: Int,
    paused: Int,
    failed: Int,
    onPauseAll: () -> Unit,
    onResume: () -> Unit,
    onRetry: () -> Unit,
    modifier: Modifier = Modifier,
) {
    if (active == 0 && paused == 0 && failed == 0) return
    val title =
        when {
            paused > 0 -> pluralStringResource(Res.plurals.downloads_paused, paused, paused)
            active > 0 -> pluralStringResource(Res.plurals.downloading_songs, active, active)
            else -> pluralStringResource(Res.plurals.downloads_failed, failed, failed)
        }
    Column(
        modifier
            .fillMaxWidth()
            .padding(horizontal = 12.dp, vertical = 4.dp)
            .clip(RoundedCornerShape(20.dp))
            .background(libraryCardColor())
            .padding(horizontal = 16.dp, vertical = 14.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(
                imageVector = SimpIcons.Download,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurface,
                modifier = Modifier.size(20.dp),
            )
            Spacer(Modifier.width(12.dp))
            Column {
                Text(text = title, style = typo().titleSmall, color = MaterialTheme.colorScheme.onSurface)
                if (failed > 0 && (paused > 0 || active > 0)) {
                    Text(
                        text = pluralStringResource(Res.plurals.downloads_failed, failed, failed),
                        style = typo().bodySmall,
                        color = MaterialTheme.colorScheme.error,
                    )
                }
            }
        }
        // Wraps to a second line when three buttons do not fit a phone's width.
        FlowRow(
            modifier = Modifier.padding(top = 12.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            if (active > 0) {
                CardButton(SimpIcons.Pause, stringResource(Res.string.pause_all), tonal = true, onClick = onPauseAll)
            }
            if (paused > 0) {
                CardButton(SimpIcons.PlayArrow, stringResource(Res.string.resume_downloads), tonal = true, onClick = onResume)
            }
            if (failed > 0) {
                CardButton(SimpIcons.Refresh, stringResource(Res.string.retry_failed_downloads, failed.toString()), tonal = false, onClick = onRetry)
            }
        }
    }
}

@Composable
private fun CardButton(
    icon: ImageVector,
    text: String,
    tonal: Boolean,
    onClick: () -> Unit,
) {
    val content: @Composable () -> Unit = {
        Icon(imageVector = icon, contentDescription = null, modifier = Modifier.size(18.dp))
        Spacer(Modifier.width(6.dp))
        // M3 buttons merge a style without colour, and typo() styles carry one: pass the button's own.
        Text(text = text, color = LocalContentColor.current)
    }
    if (tonal) {
        FilledTonalButton(onClick = onClick) { content() }
    } else {
        OutlinedButton(onClick = onClick) { content() }
    }
}
