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

@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)
package com.maxrave.simpmusic.expect.ui

import kotlinx.cinterop.useContents
import androidx.compose.foundation.layout.*
import androidx.compose.ui.layout.ContentScale
import coil3.compose.AsyncImage
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import androidx.compose.material3.Text
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.interop.UIKitViewController
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import com.maxrave.data.player.AvPlayerAdapter
import com.maxrave.data.player.IosStreamRelay
import com.maxrave.domain.data.model.metadata.Lyrics
import com.maxrave.domain.data.model.streams.TimeLine
import com.maxrave.domain.manager.DataStoreManager
import kotlinx.coroutines.awaitCancellation
import kotlinx.coroutines.delay
import org.koin.compose.koinInject
import platform.AVFoundation.*
import platform.AVKit.AVPlayerViewController
import platform.CoreMedia.CMTimeMakeWithSeconds
import platform.Foundation.NSNotificationCenter
import platform.Foundation.NSOperationQueue
import platform.Foundation.NSURL

// Word-synced lines carry a <mm:ss.cc> time before each word; the subtitle shows the words alone,
// as Android's and Desktop's video subtitles do.
private val RICH_SYNC_TIMESTAMP_REGEX = Regex("""<\d{2}:\d{2}\.\d{2,3}>\s*""")

@Composable
actual fun MediaPlayerView(url: String, modifier: Modifier, cropToBounds: Boolean, onFirstFrame: () -> Unit) {
    val player = remember(url) {
        // The clip is set below, once IosStreamRelay has said which URL to open.
        AVPlayer().apply {
            // Held at the end instead of paused there; the observer below starts the clip over, as
            // Android's REPEAT_MODE_ONE and Desktop's loop-file do.
            actionAtItemEnd = AVPlayerActionAtItemEndNone
            // The clip stays on this screen: with AirPlay picked it would otherwise take over the receiver's
            // screen, and closing it there ends the AirPlay route the song is playing on.
            allowsExternalPlayback = false
        }
    }
    val controller = remember(player) { AVPlayerViewController().apply {
        this.player = player
        showsPlaybackControls = false
        // Default YES: the controller would publish this clip to the Lock Screen over the song,
        // with AVKit's own ±10 s buttons, no title and the clip's length.
        updatesNowPlayingInfoCenter = false
        // Default YES: iOS carried the canvas clip into Picture in Picture when the app left the screen.
        // Only the fullscreen video player (MediaPlayerViewWithSubtitle, shouldPip) offers PiP.
        allowsPictureInPicturePlayback = false
        videoGravity = if (cropToBounds) AVLayerVideoGravityResizeAspectFill else AVLayerVideoGravityResizeAspect
    } }
    val callback by rememberUpdatedState(onFirstFrame)
    LaunchedEffect(controller) {
        // Through IosStreamRelay while a proxy, Secure DNS or "Downloaded music only" is set, like the songs.
        val item = AVPlayerItem.playerItemWithURL(NSURL.URLWithString(IosStreamRelay.wrap(url)) ?: return@LaunchedEffect)
        player.replaceCurrentItemWithPlayerItem(item)
        // Observes this item only: with no object it would hear every item in the app end.
        val loop =
            NSNotificationCenter.defaultCenter.addObserverForName(
                AVPlayerItemDidPlayToEndTimeNotification, item, NSOperationQueue.mainQueue,
            ) { _ ->
                player.seekToTime(CMTimeMakeWithSeconds(0.0, 1000))
                player.play()
            }
        try {
            player.play()
            while (!controller.readyForDisplay) delay(50)
            callback()
            awaitCancellation()
        } finally {
            NSNotificationCenter.defaultCenter.removeObserver(loop)
        }
    }
    DisposableEffect(player) {
        onDispose {
            player.pause()
            player.replaceCurrentItemWithPlayerItem(null)
        }
    }
    UIKitViewController(factory = { controller }, modifier = modifier)
}

@Composable
actual fun rememberVideoAspectRatio(playerName: String): Float? {
    val player by koinInject<AvPlayerAdapter>().currentPlayer.collectAsState()
    var ratio by remember { mutableStateOf<Float?>(null) }
    LaunchedEffect(player) {
        while (true) {
            ratio = player.currentItem?.presentationSize?.let {
                it.useContents { if (height > 0) (width / height).toFloat() else null }
            }
            delay(500)
        }
    }
    return ratio
}

@Composable
actual fun MediaPlayerViewWithSubtitle(modifier: Modifier, playerName: String, shouldPip: Boolean,
    shouldShowSubtitle: Boolean, shouldScaleDownSubtitle: Boolean, isInPipMode: Boolean,
    timelineState: TimeLine, lyricsData: Lyrics?, translatedLyricsData: Lyrics?,
    mainTextStyle: TextStyle, translatedTextStyle: TextStyle) {
    // Follows the deck a crossfade hands over to.
    val player by koinInject<AvPlayerAdapter>().currentPlayer.collectAsState()
    val offset by koinInject<DataStoreManager>().lyricsOffsetMs.collectAsState(0)
    val controller = remember(player) { AVPlayerViewController().apply {
        this.player = player
        showsPlaybackControls = false
        // The Lock Screen is SystemMediaBridge's; AVKit would replace it with its own, untitled.
        updatesNowPlayingInfoCenter = false
        allowsPictureInPicturePlayback = shouldPip
        // Leaving the app while a video plays carries it on in Picture in Picture, as Android does.
        canStartPictureInPictureAutomaticallyFromInline = shouldPip
    } }
    val ratio = rememberVideoAspectRatio(playerName)
    val nowPlaying by koinInject<MediaPlayerHandler>().nowPlayingState.collectAsState()
    Box(modifier) {
        if (ratio != null) key(controller) { UIKitViewController(factory = { controller }, modifier = Modifier.fillMaxSize()) }
        else AsyncImage(model = nowPlaying.songEntity?.thumbnails, contentDescription = null,
            contentScale = ContentScale.Fit, modifier = Modifier.fillMaxSize())
        if (shouldShowSubtitle) {
            val time = timelineState.current - offset
            val line = lyricsData?.lines?.lastOrNull { (it.startTimeMs.toLongOrNull() ?: Long.MAX_VALUE) <= time }
            val translation = translatedLyricsData?.lines?.lastOrNull { (it.startTimeMs.toLongOrNull() ?: Long.MAX_VALUE) <= time }
            Column(Modifier.align(Alignment.BottomCenter).padding(16.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                line?.let { Text(it.words.replace(RICH_SYNC_TIMESTAMP_REGEX, ""), style = mainTextStyle, color = Color.White) }
                translation?.let { Text(it.words.replace(RICH_SYNC_TIMESTAMP_REGEX, ""), style = translatedTextStyle, color = Color.White) }
            }
        }
    }
}
