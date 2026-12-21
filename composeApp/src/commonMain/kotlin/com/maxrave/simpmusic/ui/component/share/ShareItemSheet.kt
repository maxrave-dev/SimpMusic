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

package com.maxrave.simpmusic.ui.component.share

import com.maxrave.simpmusic.expect.ui.toImageBitmap
import com.maxrave.simpmusic.expect.ui.toReadableBitmap
import androidx.compose.ui.graphics.ImageBitmap
import kotlin.coroutines.cancellation.CancellationException
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.ui.component.painterPlaylistThumbnail
import com.maxrave.logger.Logger
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import coil3.compose.AsyncImage
import com.kmpalette.rememberDominantColorState
import com.maxrave.simpmusic.ui.component.ShareImageSheet
import com.maxrave.simpmusic.ui.component.lyrics.ShareCardSignature
import com.maxrave.simpmusic.ui.component.lyrics.ShareLyricsCardMaxWidth
import com.maxrave.simpmusic.ui.component.lyrics.ShareLyricsPalette
import com.maxrave.simpmusic.ui.component.lyrics.shareCardContentColor
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.share_as_image

/**
 * What a share card shows: a song, an album, a playlist or an artist. [circle] draws the picture
 * round, as artists are drawn everywhere else in the app.
 */
data class ShareCardItem(
    val title: String,
    val subtitle: String,
    val artworkUrl: String?,
    val circle: Boolean = false,
)

/**
 * A song, album, playlist or artist as an image to save or send, in the shared [ShareImageSheet]:
 * the lyrics card's frame, palette and pills with the artwork in place of the lines. The existing
 * Share rows keep sharing the link; this is a separate "Share as image" row.
 */
@Composable
fun ShareItemSheet(
    item: ShareCardItem,
    onDismiss: () -> Unit,
) {
    // The palette is read from the artwork the card itself loaded, so a local playlist's own cover
    // (a file, not a URL) tints the card too, and nothing is downloaded twice.
    var artwork by remember(item.artworkUrl) { mutableStateOf<ImageBitmap?>(null) }
    // Save and Share wait until the artwork has loaded or failed: capturing earlier would export the
    // placeholder.
    var artworkSettled by remember(item.artworkUrl) { mutableStateOf(item.artworkUrl.isNullOrBlank()) }
    val dominantColorState =
        rememberDominantColorState(
            defaultColor = FALLBACK_SEED,
            defaultOnColor = FALLBACK_SEED,
        )
    LaunchedEffect(artwork) {
        val bitmap = artwork ?: return@LaunchedEffect
        try {
            // Coil hands back HARDWARE bitmaps on Android, which throw when their pixels are read;
            // a small readable copy is also all the palette needs.
            dominantColorState.updateFrom(bitmap.toReadableBitmap(PALETTE_SAMPLE, PALETTE_SAMPLE))
        } catch (error: CancellationException) {
            throw error
        } catch (error: Exception) {
            Logger.w("ShareItemSheet", "Artwork colour failed: ${error.message}")
        }
    }
    val seedColor = dominantColorState.color
    // Null follows the seed, which only arrives once the picture has been read; a swatch picked in
    // the meantime is not overwritten by it.
    var picked by remember { mutableStateOf<Color?>(null) }
    val cardBackground = picked ?: seedColor

    ShareImageSheet(
        title = stringResource(Res.string.share_as_image),
        seedColor = seedColor,
        fileNamePrefix = "SimpMusic_share",
        onDismiss = onDismiss,
        belowImage = { content ->
            ShareLyricsPalette(
                seedColor = seedColor,
                selected = cardBackground,
                content = content,
                onSelect = { picked = it },
            )
        },
        ready = artworkSettled,
    ) { captureModifier ->
        ShareItemCard(
            item = item,
            background = cardBackground,
            onArtwork = { bitmap ->
                artwork = bitmap
                artworkSettled = true
            },
            onArtworkFailed = { artworkSettled = true },
            modifier = captureModifier,
        )
    }
}

/** The image that gets shared: the artwork, its name, one line under it, and the app's signature. */
@Composable
private fun ShareItemCard(
    item: ShareCardItem,
    background: Color,
    onArtwork: (ImageBitmap) -> Unit,
    onArtworkFailed: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val content = background.shareCardContentColor()
    Column(
        modifier =
            modifier
                // Capped first: fillMaxWidth before widthIn would fix the width to the container's.
                .widthIn(max = ShareLyricsCardMaxWidth)
                .fillMaxWidth()
                .clip(RoundedCornerShape(20.dp))
                .background(Brush.verticalGradient(listOf(background, lerp(background, Color.Black, 0.28f))))
                .padding(24.dp),
    ) {
        // A playlist with no cover gets the generated one with its name, as everywhere else in the app.
        val fallback =
            painterPlaylistThumbnail(
                title = item.title,
                style = typo().bodyLarge,
                sizeDp = ShareLyricsCardMaxWidth to ShareLyricsCardMaxWidth,
            )
        AsyncImage(
            model = item.artworkUrl,
            contentDescription = null,
            placeholder = fallback,
            error = fallback,
            fallback = fallback,
            onSuccess = { onArtwork(it.result.image.toImageBitmap()) },
            onError = { onArtworkFailed() },
            contentScale = ContentScale.Crop,
            modifier =
                Modifier
                    .fillMaxWidth()
                    .aspectRatio(1f)
                    .clip(if (item.circle) CircleShape else ArtworkShape),
        )
        Spacer(modifier = Modifier.height(18.dp))
        Text(
            text = item.title,
            color = content,
            fontSize = 22.sp,
            lineHeight = 28.sp,
            fontWeight = FontWeight.Bold,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
        if (item.subtitle.isNotBlank()) {
            Text(
                text = item.subtitle,
                color = content.copy(alpha = 0.72f),
                fontSize = 13.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier = Modifier.padding(top = 4.dp),
            )
        }
        Spacer(modifier = Modifier.height(20.dp))
        ShareCardSignature(content = content, background = background)
    }
}

private const val PALETTE_SAMPLE = 128

/** The first fixed swatch of the palette, so a picture that cannot be read still lands on a choice. */
private val FALLBACK_SEED = Color(0xFF1F1F1F)
