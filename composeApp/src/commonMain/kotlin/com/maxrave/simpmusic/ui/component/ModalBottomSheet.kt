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

package com.maxrave.simpmusic.ui.component

import com.maxrave.simpmusic.ui.tips.FeatureTip
import com.maxrave.simpmusic.ui.tips.TipLayer
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.FastOutLinearInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.Image
import androidx.compose.foundation.MarqueeAnimationMode
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.focusable
import androidx.compose.foundation.gestures.animateScrollBy
import androidx.compose.foundation.gestures.detectDragGesturesAfterLongPress
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.exclude
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.ime
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.AlertDialogDefaults
import androidx.compose.material3.BasicAlertDialog
import androidx.compose.material3.BottomSheetDefaults
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SheetState
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import simpmusic.composeapp.generated.resources.share_as_image
import com.maxrave.simpmusic.ui.icon.Photo
import com.maxrave.simpmusic.ui.component.share.ShareItemSheet
import com.maxrave.simpmusic.ui.component.share.ShareCardItem
import simpmusic.composeapp.generated.resources.looking_up
import simpmusic.composeapp.generated.resources.genres
import kotlinx.coroutines.flow.flowOf
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ColorFilter
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.takeOrElse
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalClipboard
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.coerceAtLeast
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.lerp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import coil3.compose.AsyncImage
import coil3.compose.LocalPlatformContext
import coil3.request.CachePolicy
import coil3.request.ImageRequest
import coil3.request.crossfade
import com.kyant.backdrop.backdrops.rememberBackdrop as rememberDrawnBackdrop
import com.kyant.backdrop.highlight.Highlight
import com.kyant.backdrop.shadow.InnerShadow
import com.maxrave.data.io.readLocalImageBytes
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.domain.data.model.browse.album.Track
import com.maxrave.domain.utils.isEndlessQueueId
import com.maxrave.domain.utils.toSongEntity
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.entities.PlaylistEntity
import com.maxrave.domain.data.entities.SongEntity
import com.maxrave.domain.data.model.download.DownloadProgress
import com.maxrave.domain.data.model.searchResult.playlists.PlaylistsResult
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.mediaservice.handler.AddToQueueBlock
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.domain.mediaservice.handler.PlaylistType
import com.maxrave.domain.mediaservice.handler.QueueData
import com.maxrave.domain.mediaservice.handler.addToQueueBlock
import com.maxrave.domain.repository.LocalPlaylistRepository
import com.maxrave.domain.repository.PlaylistRepository
import com.maxrave.domain.utils.FilterState
import com.maxrave.domain.utils.connectArtists
import com.maxrave.domain.utils.toListName
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.expect.copyToClipboard
import com.maxrave.simpmusic.expect.shareUrl
import com.maxrave.simpmusic.expect.ui.LocalAppBackdrop
import com.maxrave.simpmusic.expect.ui.LocalAppWindowHeight
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.expect.ui.persistPickedImage
import com.maxrave.simpmusic.expect.ui.photoPickerResult
import com.maxrave.simpmusic.expect.ui.rememberDisplayCornerRadius
import com.maxrave.simpmusic.extension.displayNameRes
import com.maxrave.simpmusic.extension.greyScale
import com.maxrave.simpmusic.extension.titleMarquee
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.icon.AccessAlarm
import com.maxrave.simpmusic.ui.icon.Add
import com.maxrave.simpmusic.ui.icon.AddCircleOutline
import com.maxrave.simpmusic.ui.icon.AddPhotoAlternate
import com.maxrave.simpmusic.ui.icon.Album
import com.maxrave.simpmusic.ui.icon.Block
import com.maxrave.simpmusic.ui.icon.CheckCircle
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.ContentCopy
import com.maxrave.simpmusic.ui.icon.Delete
import com.maxrave.simpmusic.ui.icon.Done
import com.maxrave.simpmusic.ui.icon.DownloadForOffline
import com.maxrave.simpmusic.ui.icon.DownloadForOfflineOutlined
import com.maxrave.simpmusic.ui.icon.Downloading
import com.maxrave.simpmusic.ui.icon.Edit
import com.maxrave.simpmusic.ui.icon.FavoriteBorder
import com.maxrave.simpmusic.ui.icon.KeyboardArrowDown
import com.maxrave.simpmusic.ui.icon.KeyboardDoubleArrowDown
import com.maxrave.simpmusic.ui.icon.KeyboardDoubleArrowUp
import com.maxrave.simpmusic.ui.icon.SkipNext
import com.maxrave.simpmusic.ui.icon.Lyrics
import com.maxrave.simpmusic.ui.icon.PeopleAlt
import com.maxrave.simpmusic.ui.icon.PlayCircle
import com.maxrave.simpmusic.ui.icon.PlaylistAdd
import com.maxrave.simpmusic.ui.icon.QueueMusic
import com.maxrave.simpmusic.ui.icon.Remove
import com.maxrave.simpmusic.ui.icon.Search
import com.maxrave.simpmusic.ui.icon.Sensors
import com.maxrave.simpmusic.ui.icon.Share
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.Speed
import com.maxrave.simpmusic.ui.icon.Sync
import com.maxrave.simpmusic.ui.icon.SyncDisabled
import com.maxrave.simpmusic.ui.icon.ThumbDown
import com.maxrave.simpmusic.ui.icon.ThumbDownOutline
import com.maxrave.simpmusic.ui.icon.Tune
import com.maxrave.simpmusic.ui.icon.Update
import com.maxrave.simpmusic.ui.navigation.destination.list.AlbumDestination
import com.maxrave.simpmusic.ui.navigation.destination.list.ArtistDestination
import com.maxrave.simpmusic.ui.theme.ArtworkShape
import com.maxrave.simpmusic.ui.theme.LocalIsDarkTheme
import com.maxrave.simpmusic.ui.theme.LocalLiquidGlassEnabled
import com.maxrave.simpmusic.ui.theme.LocalSheetOverDarkScreen
import com.maxrave.simpmusic.ui.theme.SheetTheme
import com.maxrave.simpmusic.ui.theme.seed
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.NowPlayingBottomSheetUIEvent
import com.maxrave.simpmusic.viewModel.NowPlayingBottomSheetViewModel
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.SleepTimerChoice
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import multiplatform.network.cmptoast.ToastGravity
import multiplatform.network.cmptoast.showToast
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.getString
import org.jetbrains.compose.resources.painterResource
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.add_lyrics
import simpmusic.composeapp.generated.resources.add_to_a_playlist
import simpmusic.composeapp.generated.resources.add_to_queue
import simpmusic.composeapp.generated.resources.add_to_queue_disabled_endless
import simpmusic.composeapp.generated.resources.add_to_queue_disabled_radio
import simpmusic.composeapp.generated.resources.album
import simpmusic.composeapp.generated.resources.artists
import simpmusic.composeapp.generated.resources.baseline_favorite_24
import simpmusic.composeapp.generated.resources.bitrate
import simpmusic.composeapp.generated.resources.block_song_or_artist
import simpmusic.composeapp.generated.resources.bpm
import simpmusic.composeapp.generated.resources.can_not_be_empty
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.cancel_download
import simpmusic.composeapp.generated.resources.crop_cover
import simpmusic.composeapp.generated.resources.codec
import simpmusic.composeapp.generated.resources.copied_to_clipboard
import simpmusic.composeapp.generated.resources.create_new_queue_and_play
import simpmusic.composeapp.generated.resources.delete
import simpmusic.composeapp.generated.resources.delete_playlist
import simpmusic.composeapp.generated.resources.delete_song_from_playlist
import simpmusic.composeapp.generated.resources.description
import simpmusic.composeapp.generated.resources.dislike_on_youtube
import simpmusic.composeapp.generated.resources.disliking
import simpmusic.composeapp.generated.resources.download
import simpmusic.composeapp.generated.resources.download_disabled_live
import simpmusic.composeapp.generated.resources.download_speed
import simpmusic.composeapp.generated.resources.download_this_song_video_file_to_your_device
import simpmusic.composeapp.generated.resources.downloaded
import simpmusic.composeapp.generated.resources.downloading
import simpmusic.composeapp.generated.resources.downloading_audio
import simpmusic.composeapp.generated.resources.downloading_video
import simpmusic.composeapp.generated.resources.edit_thumbnail
import simpmusic.composeapp.generated.resources.edit_title
import simpmusic.composeapp.generated.resources.endless_queue
import simpmusic.composeapp.generated.resources.error_occurred
import simpmusic.composeapp.generated.resources.extract_source
import simpmusic.composeapp.generated.resources.find_other_lyrics
import simpmusic.composeapp.generated.resources.itag
import simpmusic.composeapp.generated.resources.key
import simpmusic.composeapp.generated.resources.like
import simpmusic.composeapp.generated.resources.like_and_dislike
import simpmusic.composeapp.generated.resources.liked
import simpmusic.composeapp.generated.resources.liked_songs_count
import simpmusic.composeapp.generated.resources.list_all_cookies_of_this_page
import simpmusic.composeapp.generated.resources.lyrics_sources
import simpmusic.composeapp.generated.resources.merging_audio_and_video
import simpmusic.composeapp.generated.resources.mime_type
import simpmusic.composeapp.generated.resources.move_down
import simpmusic.composeapp.generated.resources.move_up
import simpmusic.composeapp.generated.resources.move_to_play_next
import simpmusic.composeapp.generated.resources.delete_from_queue
import simpmusic.composeapp.generated.resources.delete_lyrics
import simpmusic.composeapp.generated.resources.delete_lyrics_confirm
import simpmusic.composeapp.generated.resources.no_album
import simpmusic.composeapp.generated.resources.no_description
import simpmusic.composeapp.generated.resources.no_playlist_found
import simpmusic.composeapp.generated.resources.no_results_found
import simpmusic.composeapp.generated.resources.now_playing
import simpmusic.composeapp.generated.resources.now_playing_upper
import simpmusic.composeapp.generated.resources.ok
import simpmusic.composeapp.generated.resources.pitch
import simpmusic.composeapp.generated.resources.play_next
import simpmusic.composeapp.generated.resources.playback_speed
import simpmusic.composeapp.generated.resources.playback_speed_pitch
import simpmusic.composeapp.generated.resources.playback_speed_pitch_disabled
import simpmusic.composeapp.generated.resources.playlist_name_cannot_be_empty
import simpmusic.composeapp.generated.resources.plays
import simpmusic.composeapp.generated.resources.processing
import simpmusic.composeapp.generated.resources.queue
import simpmusic.composeapp.generated.resources.radio
import simpmusic.composeapp.generated.resources.remove_dislike
import simpmusic.composeapp.generated.resources.remove_download
import simpmusic.composeapp.generated.resources.remove_from_cache
import simpmusic.composeapp.generated.resources.save
import simpmusic.composeapp.generated.resources.save_to_local_playlist
import simpmusic.composeapp.generated.resources.saved_to_local_playlist
import simpmusic.composeapp.generated.resources.scale
import simpmusic.composeapp.generated.resources.search
import simpmusic.composeapp.generated.resources.set
import simpmusic.composeapp.generated.resources.share
import simpmusic.composeapp.generated.resources.share_url
import simpmusic.composeapp.generated.resources.sleep_end_of_album
import simpmusic.composeapp.generated.resources.sleep_end_of_queue
import simpmusic.composeapp.generated.resources.sleep_minutes
import simpmusic.composeapp.generated.resources.sleep_radio_never_ends
import simpmusic.composeapp.generated.resources.sleep_songs_hint
import simpmusic.composeapp.generated.resources.sleep_timer
import simpmusic.composeapp.generated.resources.sleep_timer_end_of_queue
import simpmusic.composeapp.generated.resources.sleep_timer_end_of_song
import simpmusic.composeapp.generated.resources.sleep_timer_off
import simpmusic.composeapp.generated.resources.sleep_timer_set_error
import simpmusic.composeapp.generated.resources.sleep_timer_songs_left
import simpmusic.composeapp.generated.resources.sleep_timer_warning
import simpmusic.composeapp.generated.resources.songs
import simpmusic.composeapp.generated.resources.sort_by
import simpmusic.composeapp.generated.resources.start_radio
import simpmusic.composeapp.generated.resources.sync
import simpmusic.composeapp.generated.resources.sync_first
import simpmusic.composeapp.generated.resources.synced
import simpmusic.composeapp.generated.resources.title
import simpmusic.composeapp.generated.resources.to_download_folder
import simpmusic.composeapp.generated.resources.unknown
import simpmusic.composeapp.generated.resources.update_playlist
import simpmusic.composeapp.generated.resources.warning
import simpmusic.composeapp.generated.resources.yes
import simpmusic.composeapp.generated.resources.your_discord_token
import simpmusic.composeapp.generated.resources.your_playlists
import simpmusic.composeapp.generated.resources.your_sp_dc_param_of_spotify_cookie
import simpmusic.composeapp.generated.resources.your_youtube_cookie
import simpmusic.composeapp.generated.resources.your_youtube_playlists
import simpmusic.composeapp.generated.resources.youtube_url
import kotlin.math.sqrt

// The options of SleepTimerBottomSheet that are not a number of minutes, beside the minute presets.
private const val END_OF_SONG_PRESET = Int.MAX_VALUE
private const val END_OF_QUEUE_PRESET = Int.MAX_VALUE - 1
private const val SONGS_PRESET = Int.MAX_VALUE - 2

// One song is "End of song", which has its own button.
private const val MIN_SLEEP_SONGS = 2
private const val MAX_SLEEP_SONGS = 99

@OptIn(ExperimentalLayoutApi::class)
@ExperimentalMaterial3Api
@Composable
fun InfoPlayerBottomSheet(
    onDismiss: () -> Unit,
    // Opens the radio of a tapped genre chip; the host closes itself the way its other sheets do.
    onOpenGenreRadio: (String) -> Unit = {},
    sharedViewModel: SharedViewModel = koinInject(),
) {
    val coroutineScope = rememberCoroutineScope()
    val localDensity = LocalDensity.current
    val windowInsets = WindowInsets.systemBars
    val scrollState = rememberScrollState()
    val sheetState =
        rememberModalBottomSheetState(
            skipPartiallyExpanded = true,
        )

    val screenDataState by sharedViewModel.nowPlayingScreenData.collectAsStateWithLifecycle()
    val songEntity by sharedViewModel.nowPlayingState.map { it?.songEntity }.collectAsState(null)
    val format by sharedViewModel.format.collectAsState(null)
    val extractSource by sharedViewModel.extractSource.collectAsState()
    val downloadProgress by sharedViewModel.downloadFileProgress.collectAsStateWithLifecycle()

    SheetTheme {
        ModalBottomSheet(
            onDismissRequest = {
                onDismiss()
            },
            containerColor = rememberSurfaceDarkColors().container,
            contentColor = Color.Transparent,
            dragHandle = {},
            scrimColor = Color.Black.copy(alpha = .5f),
            sheetState = sheetState,
            modifier = Modifier.fillMaxHeight(),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
            shape = RectangleShape,
        ) {
            // This dialog MUST stay inside the sheet's content lambda. A Dialog is its own window
            // (Android ComponentDialog) / scene layer (skiko), so nothing in the layout tree orders
            // it — the layer attached LAST wins, and DisposableEffects attach in composition order.
            // Written as a sibling BEFORE ModalBottomSheet it lost to the sheet whenever both entered
            // composition in the same pass: reopening the sheet mid-download, or an Android config
            // change (downloadProgress lives in the ViewModel, so it survives this composable leaving).
            // Nested here, the sheet's layer necessarily exists first, so the dialog is always on top.
            if (downloadProgress != DownloadProgress.INIT) {
                BasicAlertDialog(
                    onDismissRequest = { },
                    modifier = Modifier.wrapContentSize(),
                ) {
                    Surface(
                        modifier = Modifier.fillMaxWidth(),
                        shape = MaterialTheme.shapes.large,
                        color = rememberSurfaceDarkColors().container,
                        tonalElevation = AlertDialogDefaults.TonalElevation,
                        shadowElevation = 1.dp,
                    ) {
                        Column(
                            Modifier.padding(
                                horizontal = 20.dp,
                                vertical = 20.dp,
                            ),
                        ) {
                            Text(
                                stringResource(Res.string.downloading),
                                style = typo().headlineMedium,
                            )
                            Row(Modifier.padding(top = 20.dp), verticalAlignment = Alignment.CenterVertically) {
                                if (!downloadProgress.isDone && !downloadProgress.isError) {
                                    CircularProgressIndicator()
                                    Spacer(Modifier.size(15.dp))
                                }
                                Crossfade(downloadProgress) {
                                    if (it.isMerging) {
                                        Text(
                                            text = stringResource(Res.string.merging_audio_and_video),
                                            modifier = Modifier.padding(vertical = 5.dp),
                                            style = typo().bodyMedium,
                                        )
                                    } else if (it.isError) {
                                        Column {
                                            Text(
                                                text = stringResource(Res.string.error_occurred),
                                                modifier = Modifier.padding(vertical = 5.dp),
                                                style = typo().bodyMedium,
                                            )
                                            Text(
                                                text = downloadProgress.errorMessage,
                                                modifier = Modifier.padding(bottom = 5.dp),
                                                maxLines = 2,
                                                style = typo().bodyMedium,
                                            )
                                        }
                                    } else if (it.isDone) {
                                        Text(
                                            text =
                                                stringResource(Res.string.downloaded) +
                                                    stringResource(Res.string.to_download_folder)
                                                        .replace("\"", ""),
                                            modifier = Modifier.padding(vertical = 5.dp),
                                            style = typo().bodyMedium,
                                        )
                                    } else {
                                        Column {
                                            if (it.audioDownloadProgress != 0f) {
                                                Text(
                                                    text =
                                                        stringResource(
                                                            Res.string.downloading_audio,
                                                            (downloadProgress.audioDownloadProgress * 100).toString() + "%",
                                                        ),
                                                    modifier = Modifier.padding(vertical = 5.dp),
                                                    style = typo().bodyMedium,
                                                )
                                            }
                                            if (it.videoDownloadProgress != 0f) {
                                                Text(
                                                    text =
                                                        stringResource(
                                                            Res.string.downloading_video,
                                                            (downloadProgress.videoDownloadProgress * 100).toString() + "%",
                                                        ),
                                                    modifier = Modifier.padding(vertical = 5.dp),
                                                    style = typo().bodyMedium,
                                                )
                                            }
                                            if (downloadProgress.downloadSpeed != 0) {
                                                Text(
                                                    text =
                                                        stringResource(
                                                            Res.string.download_speed,
                                                            downloadProgress.downloadSpeed.toString() + " kb/s",
                                                        ),
                                                    modifier = Modifier.padding(vertical = 5.dp),
                                                    style = typo().bodyMedium,
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                            Crossfade(downloadProgress) {
                                if (it.isError) {
                                    Column {
                                        Spacer(Modifier.height(10.dp))
                                        OutlinedButton(onClick = {
                                            sharedViewModel.downloadFileDone()
                                        }) { Text(stringResource(Res.string.ok)) }
                                    }
                                }
                                if (it.isDone) {
                                    Column {
                                        Spacer(Modifier.height(10.dp))
                                        OutlinedButton(onClick = {
                                            sharedViewModel.downloadFileDone()
                                        }) { Text(stringResource(Res.string.ok)) }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            Card(
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .fillMaxHeight(),
                shape = RectangleShape,
                colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().container),
            ) {
                Column(
                    modifier =
                        Modifier
                            .verticalScroll(scrollState)
                            .padding(
                                top =
                                    with(localDensity) {
                                        windowInsets.getTop(localDensity).toDp()
                                    },
                            ),
                ) {
                    TopAppBar(
                        windowInsets = WindowInsets(0, 0, 0, 0),
                        colors =
                            TopAppBarDefaults.topAppBarColors().copy(
                                containerColor = Color.Transparent,
                            ),
                        title = {
                            Column(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.Center,
                            ) {
                                Text(
                                    text = stringResource(Res.string.now_playing_upper),
                                    style = typo().bodyMedium,
                                    color = rememberSurfaceDarkColors().content,
                                )
                                Text(
                                    text = screenDataState.nowPlayingTitle,
                                    style = typo().labelMedium,
                                    color = rememberSurfaceDarkColors().content,
                                    textAlign = TextAlign.Center,
                                    maxLines = 1,
                                    modifier =
                                        Modifier
                                            .fillMaxWidth()
                                            .wrapContentHeight(align = Alignment.CenterVertically)
                                            .titleMarquee(
                                                iterations = Int.MAX_VALUE,
                                                animationMode = MarqueeAnimationMode.Immediately,
                                            ).focusable(),
                                )
                            }
                        },
                        navigationIcon = {
                            IconButton(onClick = {
                                coroutineScope.launch {
                                    sheetState.hide()
                                    onDismiss()
                                }
                            }) {
                                Icon(
                                    imageVector = SimpIcons.KeyboardArrowDown,
                                    contentDescription = "",
                                    tint = rememberSurfaceDarkColors().content,
                                )
                            }
                        },
                        actions = {
                            Box(
                                modifier = Modifier.size(48.dp),
                            )
                        },
                    )

                    Spacer(modifier = Modifier.height(10.dp))
                    Text(
                        text = stringResource(Res.string.title),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = screenDataState.nowPlayingTitle,
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .padding(horizontal = 10.dp)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.artists),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = screenDataState.artistName,
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.album),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = songEntity?.albumName ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    // Genres (database 34): YouTube's genre chips for the song. Asked now when the row
                    // has none, even with local tracking off, since the user opened this sheet.
                    val genreVideoId = songEntity?.videoId
                    val songGenres by remember(genreVideoId) {
                        genreVideoId?.let { sharedViewModel.songGenres(it) } ?: flowOf(null)
                    }.collectAsState(null)
                    var lookingUpGenres by remember(genreVideoId) { mutableStateOf(genreVideoId != null) }
                    LaunchedEffect(genreVideoId) {
                        if (genreVideoId != null) sharedViewModel.lookUpGenres(genreVideoId)
                        lookingUpGenres = false
                    }
                    Text(
                        text = stringResource(Res.string.genres),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    val shownGenres = songGenres
                    if (!shownGenres.isNullOrEmpty()) {
                        FlowRow(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
                            horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            shownGenres.forEach { genre ->
                                Chip(text = genre.label, compact = true) {
                                    sharedViewModel.genreRadioId(genre)?.let(onOpenGenreRadio)
                                }
                            }
                        }
                    } else {
                        Text(
                            text =
                                stringResource(
                                    if (shownGenres == null && lookingUpGenres) Res.string.looking_up else Res.string.unknown,
                                ),
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 10.dp),
                            style = typo().bodyMedium,
                            maxLines = 1,
                            textAlign = TextAlign.Center,
                        )
                    }
                    Text(
                        text = stringResource(Res.string.itag),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = format?.itag?.toString() ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.mime_type),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = format?.mimeType ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.codec),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = format?.codecs ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.bitrate),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = format?.bitrate?.toString() ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.bpm),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = format?.bpm?.toString() ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.key),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = format?.musicKey ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.scale),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = format?.keyScale ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )

                    Text(
                        text = stringResource(Res.string.extract_source),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = extractSource ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )

                    Text(
                        text = stringResource(Res.string.plays),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = screenDataState.songInfoData?.viewCount?.toString() ?: stringResource(Res.string.unknown),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        maxLines = 1,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.like),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text =
                            stringResource(
                                Res.string.like_and_dislike,
                                screenDataState.songInfoData?.like ?: 0,
                                screenDataState.songInfoData?.dislike ?: 0,
                            ),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable()
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.description),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text = screenDataState.songInfoData?.description ?: stringResource(Res.string.no_description),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .padding(horizontal = 10.dp),
                        style = typo().bodyMedium,
                        textAlign = TextAlign.Center,
                    )
                    Text(
                        text = stringResource(Res.string.youtube_url),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 10.dp),
                        textAlign = TextAlign.Center,
                        style = typo().labelMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                    Text(
                        text =
                            buildAnnotatedString {
                                withLink(
                                    LinkAnnotation.Url(
                                        "https://music.youtube.com/watch?v=${songEntity?.videoId}",
                                        TextLinkStyles(style = SpanStyle(textDecoration = TextDecoration.Underline)),
                                    ),
                                ) {
                                    append("https://music.youtube.com/watch?v=${songEntity?.videoId}")
                                }
                            },
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(align = Alignment.CenterVertically)
                                .titleMarquee(
                                    iterations = Int.MAX_VALUE,
                                    animationMode = MarqueeAnimationMode.Immediately,
                                ).focusable(),
                        style = typo().bodyMedium,
                        textAlign = TextAlign.Center,
                    )
                    OutlinedButton(
                        enabled = screenDataState.bitmap != null,
                        onClick = {
                            sharedViewModel.downloadFile(
                                bitmap = screenDataState.bitmap ?: return@OutlinedButton,
                            )
                        },
                        modifier =
                            Modifier
                                .wrapContentSize()
                                .align(Alignment.CenterHorizontally)
                                .padding(vertical = 10.dp),
                    ) {
                        Text(text = stringResource(Res.string.download_this_song_video_file_to_your_device))
                    }
                    Spacer(modifier = Modifier.height(10.dp))

                    EndOfModalBottomSheet()
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalCoroutinesApi::class, ExperimentalCoroutinesApi::class, ExperimentalFoundationApi::class)
@Composable
fun QueueBottomSheet(
    onDismiss: () -> Unit,
    navController: NavController,
    /** Closes whatever screen hosts this sheet, before a row's sheet opens an artist or album page. */
    onNavigateToOtherScreen: () -> Unit,
    sharedViewModel: SharedViewModel = koinInject(),
    musicServiceHandler: MediaPlayerHandler = koinInject<MediaPlayerHandler>(),
    dataStoreManager: DataStoreManager = koinInject(),
) {
    val coroutineScope = rememberCoroutineScope()
    val localDensity = LocalDensity.current
    val windowInsets = WindowInsets.systemBars
    val sheetState =
        rememberModalBottomSheetState(
            skipPartiallyExpanded = true,
        )
    val lazyListState = rememberLazyListState()
    val dragDropState =
        rememberDragDropState(lazyListState) { from, to ->
            coroutineScope.launch {
                musicServiceHandler.swap(from, to)
            }
        }
    var overscrollJob by remember { mutableStateOf<Job?>(null) }
    // The row whose ⋯ was tapped, as its queue position and the track that was there.
    var moreFor by remember { mutableStateOf<Pair<Int, Track>?>(null) }
    val screenDataState by sharedViewModel.nowPlayingScreenData.collectAsStateWithLifecycle()
    val songEntity by sharedViewModel.nowPlayingState.map { it?.songEntity }.collectAsState(null)
    val queueData by musicServiceHandler.queueData.collectAsStateWithLifecycle()
    val queue by remember {
        derivedStateOf {
            queueData?.data?.listTracks ?: emptyList()
        }
    }
    val loadMoreState by remember {
        derivedStateOf {
            queueData?.queueState ?: QueueData.StateSource.STATE_CREATED
        }
    }
    val endlessQueueEnable by dataStoreManager.endlessQueue.map { it == DataStoreManager.TRUE }.collectAsState(false)

    val shouldLoadMore =
        remember {
            derivedStateOf {
                val layoutInfo = lazyListState.layoutInfo
                val lastVisibleItem =
                    layoutInfo.visibleItemsInfo.lastOrNull()
                        ?: return@derivedStateOf true

                lastVisibleItem.index >= layoutInfo.totalItemsCount - 3 && layoutInfo.totalItemsCount > 0
            }
        }

    // Convert the state into a cold flow and collect
    LaunchedEffect(shouldLoadMore) {
        snapshotFlow { shouldLoadMore.value }
            .collect {
                // if should load more, then invoke loadMore
                if (it && loadMoreState == QueueData.StateSource.STATE_INITIALIZED) musicServiceHandler.loadMore()
            }
    }

    DisposableEffect(Unit) {
        val currentSongIndex = musicServiceHandler.currentOrderIndex().takeIf { i -> i > -1 } ?: 0
        Logger.d("QueueBottomSheet", "currentSongIndex: $currentSongIndex")
        coroutineScope.launch {
            lazyListState.requestScrollToItem(currentSongIndex)
        }
        onDispose { }
    }

    val showQueueItemBottomSheet: (Int) -> Unit = { index ->
        moreFor = queue.getOrNull(index)?.let { index to it }
    }

    // Composed before the queue's own sheet but entered later, on a tap, so it attaches on top.
    moreFor?.let { (index, track) ->
        NowPlayingBottomSheet(
            onDismiss = { moreFor = null },
            navController = navController,
            song = track.toSongEntity(),
            queuePosition = QueuePosition(index, track.videoId),
            onNavigateToOtherScreen = onNavigateToOtherScreen,
        )
    }

    SheetTheme {
        ModalBottomSheet(
            onDismissRequest = {
                onDismiss()
            },
            containerColor = rememberSurfaceDarkColors().container,
            contentColor = Color.Transparent,
            dragHandle = {},
            scrimColor = Color.Black.copy(alpha = .5f),
            sheetState = sheetState,
            modifier = Modifier.fillMaxHeight(),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
            shape = RectangleShape,
        ) {
            Card(
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .fillMaxHeight(),
                shape = RectangleShape,
                colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().container),
            ) {
                Column(
                    modifier =
                        Modifier.padding(
                            top =
                                with(localDensity) {
                                    windowInsets.getTop(localDensity).toDp()
                                },
                        ),
                ) {
                    TopAppBar(
                        windowInsets = WindowInsets(0, 0, 0, 0),
                        colors =
                            TopAppBarDefaults.topAppBarColors().copy(
                                containerColor = Color.Transparent,
                            ),
                        title = {
                            Column(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.Center,
                            ) {
                                Text(
                                    text = stringResource(Res.string.now_playing_upper),
                                    style = typo().bodyMedium,
                                    color = rememberSurfaceDarkColors().content,
                                )
                                Text(
                                    text = screenDataState.playlistName,
                                    style = typo().labelMedium,
                                    color = rememberSurfaceDarkColors().content,
                                    textAlign = TextAlign.Center,
                                    maxLines = 1,
                                    modifier =
                                        Modifier
                                            .fillMaxWidth()
                                            .wrapContentHeight(align = Alignment.CenterVertically)
                                            .titleMarquee(
                                                iterations = Int.MAX_VALUE,
                                                animationMode = MarqueeAnimationMode.Immediately,
                                            ).focusable(),
                                )
                            }
                        },
                        navigationIcon = {
                            IconButton(onClick = {
                                coroutineScope.launch {
                                    sheetState.hide()
                                    onDismiss()
                                }
                            }) {
                                Icon(
                                    imageVector = SimpIcons.KeyboardArrowDown,
                                    contentDescription = "",
                                    tint = rememberSurfaceDarkColors().content,
                                )
                            }
                        },
                        actions = {
                            Box(
                                modifier = Modifier.size(32.dp),
                            )
                        },
                    )

                    Spacer(modifier = Modifier.height(20.dp))
                    Text(
                        text = stringResource(Res.string.now_playing),
                        style = typo().titleMedium,
                        modifier = Modifier.padding(horizontal = 20.dp),
                    )
                    SongFullWidthItems(
                        songEntity = songEntity,
                        isPlaying = false,
                        onAddToQueue = null,
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(10.dp),
                    )
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Text(
                            text = stringResource(Res.string.queue),
                            style = typo().titleMedium,
                            modifier =
                                Modifier
                                    .padding(horizontal = 20.dp)
                                    .weight(1f),
                        )
                        Row(verticalAlignment = Alignment.CenterVertically) {
                            Text(
                                text = stringResource(Res.string.endless_queue),
                                style = typo().bodySmall,
                                modifier = Modifier.padding(horizontal = 8.dp),
                            )
                            Switch(
                                checked = endlessQueueEnable,
                                onCheckedChange = {
                                    coroutineScope.launch {
                                        dataStoreManager.setEndlessQueue(it)
                                    }
                                },
                            )
                            Spacer(modifier = Modifier.width(10.dp))
                        }
                    }
                    Spacer(modifier = Modifier.height(10.dp))
                    val queueRowKeys =
                        remember(queue) {
                            val seen = HashMap<String, Int>(queue.size)
                            queue.map { track ->
                                val occurrence = seen.getOrElse(track.videoId) { 0 }
                                seen[track.videoId] = occurrence + 1
                                "${track.videoId}#$occurrence"
                            }
                        }
                    // Wraps the list so the Desktop scrollbar can lie over its right edge; sized by the list alone.
                    Box {
                        LazyColumn(
                            horizontalAlignment = Alignment.Start,
                            state = lazyListState,
                            modifier =
                                Modifier
                                    .pointerInput(Unit) {
                                        detectDragGesturesAfterLongPress(
                                            onDrag = { change, offset ->
                                                Logger.d("QueueBottomSheet", "onDrag $offset")
                                                change.consume()
                                                dragDropState.onDrag(offset = offset)

                                                if (overscrollJob?.isActive == true) {
                                                    return@detectDragGesturesAfterLongPress
                                                }

                                                dragDropState
                                                    .checkForOverScroll()
                                                    .takeIf { it != 0f }
                                                    ?.let {
                                                        overscrollJob =
                                                            coroutineScope.launch {
                                                                dragDropState.state.animateScrollBy(
                                                                    it * 1.3f,
                                                                    tween(easing = FastOutLinearInEasing),
                                                                )
                                                            }
                                                    }
                                                    ?: run { overscrollJob?.cancel() }
                                            },
                                            onDragStart = { offset ->
                                                Logger.d("QueueBottomSheet", "onDragStart $offset")
                                                dragDropState.onDragStart(offset)
                                            },
                                            onDragEnd = {
                                                Logger.d("QueueBottomSheet", "onDragEnd")
                                                dragDropState.onDragInterrupted(true)
                                                overscrollJob?.cancel()
                                            },
                                            onDragCancel = {
                                                Logger.d("QueueBottomSheet", "onDragCancel")
                                                dragDropState.onDragInterrupted()
                                                overscrollJob?.cancel()
                                            },
                                        )
                                    },
                        ) {
                            itemsIndexed(
                                queue,
                                // Keyed by the track, NOT by its position: a radio queue drops played
                                // tracks off the front, and a position-based key changes for every row
                                // when that happens, so the list loses its scroll anchor and jumps under
                                // the user. The occurrence number keeps the key unique when a radio
                                // repeats a song.
                                key = { i, t -> queueRowKeys.getOrElse(i) { t.videoId } },
                            ) { index, track ->
                                if (index != -1) {
                                    DraggableItem(
                                        dragDropState = dragDropState,
                                        index = index,
                                        modifier = Modifier,
                                    ) { _ ->
                                        SongFullWidthItems(
                                            track = track,
                                            isPlaying = track.videoId == songEntity?.videoId,
                                            modifier =
                                                Modifier
                                                    .fillMaxWidth(),
                                            onClickListener = { videoId ->
                                                if (videoId == track.videoId) {
                                                    musicServiceHandler.playMediaItemInMediaSource(index)
                                                }
                                            },
                                            onMoreClickListener = {
                                                showQueueItemBottomSheet(index)
                                            },
                                            onAddToQueue = {
                                                sharedViewModel.addListToQueue(
                                                    arrayListOf(track),
                                                )
                                            },
                                        )
                                    }
                                }
                            }
                            item {
                                if (loadMoreState == QueueData.StateSource.STATE_INITIALIZING) {
                                    CenterLoadingBox(
                                        modifier =
                                            Modifier
                                                .fillMaxWidth()
                                                .height(80.dp),
                                    )
                                }
                            }
                            item {
                                EndOfPage()
                            }
                        }
                        VerticalScrollBar(
                            scrollState = lazyListState,
                            modifier = Modifier.matchParentSize(),
                        )
                    }
                }
            }
        }
    }
}

/** A queue row a song sheet was opened from: its position, and the track that sat there then. */
data class QueuePosition(
    val index: Int,
    val videoId: String,
)

/** What the YouTube Dislike action in the song sheet shows. */
enum class YouTubeDislikeState {
    DISLIKE,
    DISLIKING,
    DISLIKED,
}

/**
 * The rows only a queue track has: move it up, down or to play next, or take it out of the queue.
 *
 * They act by POSITION, and a radio trims its played history off the front while the sheet can be
 * open, which moves every row. If the track is no longer at its position they do nothing rather
 * than move or delete whatever slid into its place.
 */
@Composable
private fun QueueItemActions(
    position: QueuePosition,
    onDone: () -> Unit,
    musicServiceHandler: MediaPlayerHandler = koinInject<MediaPlayerHandler>(),
) {
    val coroutineScope = rememberCoroutineScope()
    val index = position.index
    val queueSize =
        musicServiceHandler.queueData.value
            ?.data
            ?.listTracks
            ?.size ?: 0
    val current = musicServiceHandler.currentOrderIndex()
    val act: (suspend () -> Unit) -> Unit = { action ->
        val stillThere =
            musicServiceHandler.queueData.value
                ?.data
                ?.listTracks
                ?.getOrNull(index)
                ?.videoId == position.videoId
        if (stillThere) coroutineScope.launch { action() }
        onDone()
    }
    if (index > 0) {
        ActionButton(icon = SimpIcons.KeyboardDoubleArrowUp, text = Res.string.move_up) {
            act { musicServiceHandler.moveItemUp(index) }
        }
    }
    if (index < queueSize - 1) {
        ActionButton(icon = SimpIcons.KeyboardDoubleArrowDown, text = Res.string.move_down) {
            act { musicServiceHandler.moveItemDown(index) }
        }
    }
    // Hidden on the playing track and on the one already next: there is nowhere to move them.
    if (current >= 0 && index != current && index != current + 1) {
        ActionButton(icon = SimpIcons.SkipNext, text = Res.string.move_to_play_next) {
            act { musicServiceHandler.moveItemToPlayNext(index) }
        }
    }
    ActionButton(icon = SimpIcons.Delete, text = Res.string.delete_from_queue) {
        act { musicServiceHandler.removeMediaItem(index) }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalFoundationApi::class)
@Composable
fun NowPlayingBottomSheet(
    onDismiss: () -> Unit,
    navController: NavController,
    song: SongEntity?,
    viewModel: NowPlayingBottomSheetViewModel = koinViewModel(),
    setSleepTimerEnable: Boolean = false,
    changeLyricsSourcesEnable: Boolean = false,
    onNavigateToOtherScreen: () -> Unit = {},
    onDelete: (() -> Unit)? = null,
    onLibraryDelete: (() -> Unit)? = null,
    /** Set when opened from the "Cached" list: adds a row that drops the song from the player cache. */
    onRemoveFromCache: (() -> Unit)? = null,
    /** Set for the song playing: adds Find other lyrics under Lyrics sources. */
    onFindLyrics: (() -> Unit)? = null,
    /** Set while the song playing has no lyrics: adds Add lyrics under Find other lyrics. */
    onAddLyrics: (() -> Unit)? = null,
    /** Set while lyrics are on screen: adds Delete lyrics in the same place, behind a confirm. */
    onDeleteLyrics: (() -> Unit)? = null,
    /** Set when opened from a queue row: adds that row's move and delete actions at the top. */
    queuePosition: QueuePosition? = null,
    /**
     * The now-playing track's YouTube dislike state, set only by the Now Playing screen (where the
     * rating is fetched) and only while signed in to YouTube; null hides the Dislike action.
     */
    youTubeDislike: YouTubeDislikeState? = null,
    /** Called with the videoId of the track this sheet shows, to dislike it or take its dislike back. */
    onYouTubeDislike: (videoId: String) -> Unit = {},
    dataStoreManager: DataStoreManager = koinInject<DataStoreManager>(),
) {
    val uiState by viewModel.uiState.collectAsStateWithLifecycle()
    val coroutineScope = rememberCoroutineScope()
    val modelBottomSheetState =
        rememberModalBottomSheetState(
            skipPartiallyExpanded = true,
        )
    val hideModalBottomSheet: () -> Unit =
        {
            coroutineScope.launch {
                modelBottomSheetState.hide()
                onDismiss()
            }
        }

    var addToAPlaylist by remember { mutableStateOf(false) }
    var artist by remember { mutableStateOf(false) }
    var lyricsSources by remember { mutableStateOf(false) }
    var block by remember { mutableStateOf(false) }
    var shareImage by remember { mutableStateOf(false) }
    var sleepTimer by remember { mutableStateOf(false) }
    var sleepTimerWarning by remember { mutableStateOf(false) }
    // The delete the row was tapped for, kept while its confirm is open: it names the lyrics shown then.
    var pendingDeleteLyrics by remember { mutableStateOf<(() -> Unit)?>(null) }
    var isBottomSheetVisible by rememberSaveable { mutableStateOf(false) }
    var changePlaybackSpeedPitch by remember { mutableStateOf(false) }
    val crossfadeEnabled by dataStoreManager.crossfadeEnabled.collectAsState(DataStoreManager.FALSE)

    LaunchedEffect(uiState) {
        if (uiState.songUIState.videoId.isNotEmpty() && !isBottomSheetVisible) {
            isBottomSheetVisible = true
        }
    }

    LaunchedEffect(key1 = song) {
        viewModel.setSongEntity(song)
    }

    if (changePlaybackSpeedPitch) {
        val playbackSpeed by dataStoreManager.playbackSpeed.collectAsState(1f)
        val pitch by dataStoreManager.pitch.collectAsState(0)
        PlaybackSpeedPitchBottomSheet(
            onDismiss = { changePlaybackSpeedPitch = false },
            playbackSpeed = playbackSpeed,
            pitch = pitch,
        ) { speed, p ->
            viewModel.onUIEvent(
                NowPlayingBottomSheetUIEvent.ChangePlaybackSpeedPitch(
                    speed = speed,
                    pitch = p,
                ),
            )
        }
    }

    if (addToAPlaylist) {
        AddToPlaylistModalBottomSheet(
            isBottomSheetVisible = true,
            listLocalPlaylist = uiState.listLocalPlaylist,
            listYouTubePlaylist = uiState.listYouTubePlaylist,
            onDismiss = { addToAPlaylist = false },
            onClick = {
                viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.AddToPlaylist(it.id))
            },
            onYTPlaylistClick = {
                viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.AddToYouTubePlaylist(it.browseId))
            },
            videoId = uiState.songUIState.videoId,
        )
    }
    if (artist) {
        ArtistModalBottomSheet(
            isBottomSheetVisible = true,
            artists = uiState.songUIState.listArtists,
            navController = navController,
            onNavigateToOtherScreen = onNavigateToOtherScreen,
            onDismiss = { artist = false },
        )
    }

    if (sleepTimer) {
        SleepTimerBottomSheet(onDismiss = { sleepTimer = false }) { choice ->
            if (setSleepTimerEnable) {
                viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.SetSleepTimer(choice))
            }
        }
    }

    if (sleepTimerWarning) {
        SheetTheme {
            AlertDialog(
                containerColor = rememberSurfaceDarkColors().container,
                onDismissRequest = { sleepTimerWarning = false },
                confirmButton = {
                    TextButton(onClick = {
                        sleepTimerWarning = false
                        viewModel.onUIEvent(
                            NowPlayingBottomSheetUIEvent.SetSleepTimer(choice = null),
                        )
                    }) {
                        Text(text = stringResource(Res.string.yes), style = typo().labelSmall)
                    }
                },
                dismissButton = {
                    TextButton(onClick = { sleepTimerWarning = false }) {
                        Text(text = stringResource(Res.string.cancel), style = typo().labelSmall)
                    }
                },
                title = {
                    Text(text = stringResource(Res.string.warning), style = typo().labelSmall)
                },
                text = {
                    Text(text = stringResource(Res.string.sleep_timer_warning), style = typo().bodyMedium)
                },
            )
        }
    }

    pendingDeleteLyrics?.let { delete ->
        SheetTheme {
            AlertDialog(
                containerColor = rememberSurfaceDarkColors().container,
                onDismissRequest = { pendingDeleteLyrics = null },
                confirmButton = {
                    TextButton(onClick = {
                        pendingDeleteLyrics = null
                        delete()
                        hideModalBottomSheet()
                    }) {
                        Text(text = stringResource(Res.string.delete), style = typo().labelSmall)
                    }
                },
                dismissButton = {
                    TextButton(onClick = { pendingDeleteLyrics = null }) {
                        Text(text = stringResource(Res.string.cancel), style = typo().labelSmall)
                    }
                },
                text = {
                    Text(text = stringResource(Res.string.delete_lyrics_confirm), style = typo().bodyMedium)
                },
            )
        }
    }

    if (lyricsSources) {
        LyricsSourcesSheet(onDismiss = { lyricsSources = false })
    }

    if (block) {
        BlockSongOrArtistSheet(
            videoId = uiState.songUIState.videoId,
            title = uiState.songUIState.title,
            thumbnail = uiState.songUIState.thumbnails,
            songArtists = uiState.songUIState.listArtists,
            onDismiss = { block = false },
        )
    }

    if (isBottomSheetVisible) {
        ModalBottomSheet(
            onDismissRequest = onDismiss,
            sheetState = modelBottomSheetState,
            containerColor = Color.Transparent,
            contentColor = Color.Transparent,
            dragHandle = null,
            scrimColor = Color.Black.copy(alpha = .5f),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        ) {
            SheetSurface {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    modifier = Modifier.verticalScroll(rememberScrollState()),
                ) {
                    Spacer(modifier = Modifier.height(8.dp))
                    Card(
                        modifier =
                            Modifier
                                .width(32.dp)
                                .height(4.dp),
                        colors =
                            CardDefaults.cardColors().copy(
                                containerColor = rememberSurfaceDarkColors().handle,
                            ),
                        shape = RoundedCornerShape(50),
                    ) {}
                    Spacer(modifier = Modifier.height(6.dp))
                    SheetItemHeader(
                        thumbnail = uiState.songUIState.thumbnails,
                        title = uiState.songUIState.title,
                        subtitle =
                            uiState.songUIState.listArtists
                                .toListName()
                                .connectArtists(),
                    )
                    if (queuePosition != null) {
                        QueueItemActions(position = queuePosition, onDone = hideModalBottomSheet)
                    }
                    Crossfade(targetState = onDelete != null) {
                        if (it) {
                            ActionButton(
                                icon = SimpIcons.Delete,
                                text = Res.string.delete_song_from_playlist,
                            ) {
                                hideModalBottomSheet()
                                onDelete?.invoke()
                            }
                        }
                    }
                    Crossfade(targetState = onLibraryDelete != null) {
                        if (it) {
                            ActionButton(
                                icon = SimpIcons.Delete,
                                text = Res.string.delete,
                            ) {
                                hideModalBottomSheet()
                                onLibraryDelete?.invoke()
                            }
                        }
                    }
                    if (onRemoveFromCache != null) {
                        ActionButton(
                            icon = SimpIcons.Delete,
                            text = Res.string.remove_from_cache,
                        ) {
                            hideModalBottomSheet()
                            onRemoveFromCache()
                        }
                    }
                    CheckBoxActionButton(
                        defaultChecked = uiState.songUIState.liked,
                        isHeartIcon = true,
                        onChangeListener = {
                            viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.ToggleLike)
                        },
                    )
                    if (youTubeDislike != null) {
                        val disliked = youTubeDislike == YouTubeDislikeState.DISLIKED
                        ActionButton(
                            icon = if (disliked) SimpIcons.ThumbDown else SimpIcons.ThumbDownOutline,
                            text =
                                when (youTubeDislike) {
                                    YouTubeDislikeState.DISLIKE -> Res.string.dislike_on_youtube
                                    YouTubeDislikeState.DISLIKING -> Res.string.disliking
                                    YouTubeDislikeState.DISLIKED -> Res.string.remove_dislike
                                },
                            enable = youTubeDislike != YouTubeDislikeState.DISLIKING,
                        ) {
                            onYouTubeDislike(uiState.songUIState.videoId)
                        }
                    }
                    // A live broadcast has no file to keep. The row stays visible, disabled, so the
                    // reason can be read — the same way Add to queue says why it is blocked.
                    val downloadBlockedAsLive =
                        uiState.songUIState.isLive &&
                            uiState.songUIState.downloadState == DownloadState.STATE_NOT_DOWNLOADED
                    ActionButton(
                        icon =
                            when (uiState.songUIState.downloadState) {
                                DownloadState.STATE_NOT_DOWNLOADED -> SimpIcons.DownloadForOfflineOutlined
                                DownloadState.STATE_DOWNLOADING -> SimpIcons.Downloading
                                DownloadState.STATE_DOWNLOADED -> SimpIcons.DownloadForOffline
                                DownloadState.STATE_PREPARING -> SimpIcons.Downloading
                                else -> SimpIcons.DownloadForOfflineOutlined
                            },
                        // The old baseline_downloaded.xml carried #FF00A0CB baked in; the shared
                        // symbol is neutral, so the "done" state has to say the colour out loud.
                        iconColor =
                            if (uiState.songUIState.downloadState == DownloadState.STATE_DOWNLOADED) {
                                Color(0xFF00A0CB)
                            } else {
                                Color.Unspecified
                            },
                        // The row names what a tap does rather than the state: the icon already
                        // shows the state, and a label that only repeated it hid the one place a
                        // single download could be removed (#2176).
                        text =
                            if (downloadBlockedAsLive) {
                                Res.string.download_disabled_live
                            } else {
                                when (uiState.songUIState.downloadState) {
                                    DownloadState.STATE_NOT_DOWNLOADED -> Res.string.download
                                    DownloadState.STATE_DOWNLOADING -> Res.string.cancel_download
                                    DownloadState.STATE_DOWNLOADED -> Res.string.remove_download
                                    DownloadState.STATE_PREPARING -> Res.string.cancel_download
                                    else -> Res.string.download
                                }
                            },
                        enable = !downloadBlockedAsLive,
                    ) {
                        viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.Download)
                    }
                    ActionButton(
                        icon = SimpIcons.PlaylistAdd,
                        text = Res.string.add_to_a_playlist,
                    ) {
                        viewModel.resetPlaylists()
                        addToAPlaylist = true
                    }
                    // A queue row is already in the queue: its own rows above move it instead.
                    if (queuePosition == null) {
                        ActionButton(
                            icon = SimpIcons.PlayCircle,
                            text = Res.string.play_next,
                        ) {
                            viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.PlayNext)
                        }
                        val addToQueueBlock = rememberAddToQueueBlock()
                        ActionButton(
                            icon = SimpIcons.QueueMusic,
                            text = addToQueueBlock.addToQueueLabel(),
                            enable = addToQueueBlock == null,
                        ) {
                            viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.AddToQueue)
                        }
                    }
                    ActionButton(
                        icon = SimpIcons.PeopleAlt,
                        text = Res.string.artists,
                    ) {
                        artist = true
                    }
                    ActionButton(
                        icon = SimpIcons.Album,
                        // Three states, not two. A track can carry an album ID with no title: the
                        // row it was parsed from links an album but never spells its name out.
                        // That case still navigates, so it must not read "No album" — but the name
                        // is genuinely unknown, so fall back to the generic label rather than
                        // showing a blank row. The parser deliberately leaves the name empty
                        // instead of inventing one, because a made-up title would travel out to
                        // MediaSession and into external scrobblers.
                        text =
                            when {
                                uiState.songUIState.album == null -> Res.string.no_album
                                uiState.songUIState.album
                                    ?.name
                                    .isNullOrBlank() -> Res.string.album
                                else -> null
                            },
                        textString =
                            uiState.songUIState.album
                                ?.name
                                ?.takeIf { it.isNotBlank() },
                        enable = uiState.songUIState.album != null,
                    ) {
                        uiState.songUIState.album?.id?.let { id ->
                            onNavigateToOtherScreen()
                            navController.navigate(AlbumDestination(browseId = id))
                        }
                    }
                    ActionButton(
                        icon = SimpIcons.Sensors,
                        text = Res.string.start_radio,
                    ) {
                        viewModel.onUIEvent(
                            NowPlayingBottomSheetUIEvent.StartRadio(
                                videoId = uiState.songUIState.videoId,
                                name = "\"${uiState.songUIState.title}\" ${runBlocking { getString(Res.string.radio) }}",
                            ),
                        )
                        hideModalBottomSheet()
                    }
                    Crossfade(targetState = changeLyricsSourcesEnable) {
                        if (it) {
                            ActionButton(
                                icon = SimpIcons.Lyrics,
                                text = Res.string.lyrics_sources,
                            ) {
                                lyricsSources = true
                            }
                        }
                    }
                    // No lyrics are fetched for a live broadcast, so there is nothing to pick for one.
                    if (onFindLyrics != null && !uiState.songUIState.isLive) {
                        FeatureTip("menu_find_lyrics") {
                            ActionButton(
                                icon = SimpIcons.Search,
                                text = Res.string.find_other_lyrics,
                            ) {
                                hideModalBottomSheet()
                                onFindLyrics()
                            }
                        }
                    }
                    if (onAddLyrics != null) {
                        ActionButton(
                            icon = SimpIcons.Edit,
                            text = Res.string.add_lyrics,
                        ) {
                            hideModalBottomSheet()
                            onAddLyrics()
                        }
                    }
                    if (onDeleteLyrics != null) {
                        ActionButton(
                            icon = SimpIcons.Delete,
                            text = Res.string.delete_lyrics,
                        ) {
                            pendingDeleteLyrics = onDeleteLyrics
                        }
                    }
                    Crossfade(targetState = setSleepTimerEnable) {
                        val sleepTimerState = uiState.sleepTimer
                        if (it) {
                            val isRunning =
                                sleepTimerState.timeRemaining > 0 || sleepTimerState.songsLeft > 0 || sleepTimerState.atQueueEnd
                            Crossfade(targetState = isRunning) { running ->
                                if (running) {
                                    ActionButton(
                                        icon = SimpIcons.AccessAlarm,
                                        textString =
                                            when {
                                                sleepTimerState.atQueueEnd -> stringResource(Res.string.sleep_timer_end_of_queue)
                                                sleepTimerState.songsLeft == 1 -> stringResource(Res.string.sleep_timer_end_of_song)
                                                sleepTimerState.songsLeft > 1 ->
                                                    pluralStringResource(
                                                        Res.plurals.sleep_timer_songs_left,
                                                        sleepTimerState.songsLeft,
                                                        sleepTimerState.songsLeft,
                                                    )
                                                else -> stringResource(Res.string.sleep_timer, sleepTimerState.timeRemaining.toString())
                                            },
                                        text = null,
                                        textColor = seed,
                                        iconColor = seed,
                                    ) {
                                        sleepTimerWarning = true
                                    }
                                } else {
                                    FeatureTip("menu_sleep_timer") {
                                        ActionButton(
                                            icon = SimpIcons.AccessAlarm,
                                            text = Res.string.sleep_timer_off,
                                        ) {
                                            sleepTimer = true
                                        }
                                    }
                                }
                            }
                        }
                    }
                    Crossfade(targetState = setSleepTimerEnable) {
                        if (it) {
                            ActionButton(
                                icon = SimpIcons.Speed,
                                text =
                                    if (crossfadeEnabled != DataStoreManager.TRUE) {
                                        Res.string.playback_speed_pitch
                                    } else {
                                        Res.string.playback_speed_pitch_disabled
                                    },
                                enable = crossfadeEnabled != DataStoreManager.TRUE,
                            ) {
                                changePlaybackSpeedPitch = true
                            }
                        }
                    }
                    FeatureTip("menu_block") {
                        ActionButton(
                            icon = SimpIcons.Block,
                            text = Res.string.block_song_or_artist,
                        ) {
                            block = true
                        }
                    }
                    ActionButton(
                        icon = SimpIcons.Share,
                        text = Res.string.share,
                    ) {
                        viewModel.onUIEvent(NowPlayingBottomSheetUIEvent.Share)
                    }
                    FeatureTip("menu_share_image") {
                        ActionButton(
                            icon = SimpIcons.Photo,
                            text = Res.string.share_as_image,
                        ) {
                            shareImage = true
                        }
                    }
                    EndOfModalBottomSheet()
                }
            }
        }
    }

    // Declared after the menu so it attaches last and stays on top, even when both re-enter
    // composition in one pass (a rotation). Closing it closes the menu too.
    if (shareImage) {
        val song = uiState.songUIState
        ShareItemSheet(
            item =
                ShareCardItem(
                    title = song.title,
                    subtitle = song.listArtists.joinToString(", ") { it.name },
                    artworkUrl = song.thumbnails,
                ),
            onDismiss = {
                shareImage = false
                hideModalBottomSheet()
            },
        )
    }
}

/**
 * Why Add to queue is unavailable for the queue playing now, or null when it is not; see
 * [addToQueueBlock]. Each sheet reads it itself, so every Add to queue button follows the same rule
 * without its screen having to pass anything in.
 */
@Composable
fun rememberAddToQueueBlock(): AddToQueueBlock? {
    val handler = koinInject<MediaPlayerHandler>()
    val dataStoreManager = koinInject<DataStoreManager>()
    val queueData by handler.queueData.collectAsState()
    val endlessQueueFlow =
        remember(dataStoreManager) {
            dataStoreManager.endlessQueue.map { it == DataStoreManager.TRUE }
        }
    val endlessQueue by endlessQueueFlow.collectAsState(false)
    return queueData.addToQueueBlock(endlessQueue)
}

/**
 * The Add to queue label, with the reason in brackets while it is blocked. With nothing queued it
 * reads "Create a new queue and add to play", since adding there starts a new queue and plays it (#2596).
 */
@Composable
fun AddToQueueBlock?.addToQueueLabel(): StringResource {
    val queueData by koinInject<MediaPlayerHandler>().queueData.collectAsState()
    return when (this) {
        null -> if (queueData?.data?.listTracks.isNullOrEmpty()) Res.string.create_new_queue_and_play else Res.string.add_to_queue
        AddToQueueBlock.RADIO -> Res.string.add_to_queue_disabled_radio
        AddToQueueBlock.ENDLESS_QUEUE -> Res.string.add_to_queue_disabled_endless
    }
}

/**
 * The shell every floating action sheet sits on.
 *
 * With liquid glass on it follows Apple's sheet: a partial-height one is "inset by default with a
 * Liquid Glass background", its corners nesting in the curved corners of the display, and "when
 * transitioning to a full height sheet, the glass background gradually transitions, becoming opaque
 * and anchoring to the edge of the screen" (WWDC25, Build a SwiftUI app with the new design). The
 * glass itself is iOS 27's (WWDC26): it diffuses busy content
 * more, has a darkened edge and a brighter rim. The scrim behind the sheet stays, as Apple pairs
 * glass with a dimming layer for a modal task. With glass off, or where no screen provides
 * [LocalAppBackdrop], it is the flat card the sheet always had. Full-screen sheets (Info, Queue)
 * do not use it.
 *
 * Its content runs in [SheetTheme], so a sheet follows the app theme even over a forced-dark screen.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SheetSurface(
    // Only for a sheet that fills the window and can rest half open (Comments, Add lyrics): its
    // offset tells half open, where it stays glass, from fully open.
    sheetState: SheetState? = null,
    // The sizing the sheet's card had before; the glass adds its inset outside it.
    modifier: Modifier = Modifier.fillMaxWidth().wrapContentHeight(),
    // Unspecified: the sheet colour of the app theme, resolved inside SheetTheme.
    containerColor: Color = Color.Unspecified,
    // The card's shape with glass off; the glass shape follows the display instead.
    flatShape: Shape = RoundedCornerShape(topStart = 8.dp, topEnd = 8.dp),
    content: @Composable ColumnScope.() -> Unit,
) = SheetTheme {
    // A sheet is a tooltip layer of its own: tips inside it show over the page, and the page's wait.
    val tipped: @Composable ColumnScope.() -> Unit = { TipLayer { content() } }
    val color = containerColor.takeOrElse { rememberSurfaceDarkColors().container }
    val backdrop = LocalAppBackdrop.current
    if (!LocalLiquidGlassEnabled.current || backdrop == null) {
        Card(
            modifier = modifier,
            shape = flatShape,
            colors = CardDefaults.cardColors().copy(containerColor = color),
            content = tipped,
        )
        return@SheetTheme
    }
    // The glass is tinted like the sheet's colours: white over a light theme, black over a dark one.
    val darkGlass = LocalIsDarkTheme.current
    // A light sheet over a forced-dark screen samples a near-black page; at the usual tint it came out
    // mid grey (#726d6e, secondary text at 1.8:1). This tint lifts it to #c6c4c4 (5.4:1).
    val lightOverDark = !darkGlass && LocalSheetOverDarkScreen.current
    // What sits behind the sheet on screen is the page under the sheet's dimming layer, so the glass
    // samples that: the recorded page with the same scrim drawn over it. Sampling the bare page made
    // the sheet glow brighter than everything around it.
    val dimmedBackdrop =
        rememberDrawnBackdrop(backdrop) { drawPage ->
            drawPage()
            drawRect(SheetScrim)
        }
    // 0 while the sheet floats, 1 once it fills the window, judged by the sheet's own measured height
    // against the app window's.
    val density = LocalDensity.current
    val statusBarPx = WindowInsets.statusBars.getTop(density)
    val rampPx = with(density) { SheetFullHeightRamp.toPx() }
    val windowHeightPx = LocalAppWindowHeight.current.takeIf { it > 0 } ?: LocalWindowInfo.current.containerSize.height
    var cardHeightPx by remember { mutableIntStateOf(0) }
    val fullHeight by remember(sheetState, statusBarPx, rampPx, windowHeightPx) {
        derivedStateOf {
            if (cardHeightPx == 0) return@derivedStateOf 0f
            val byHeight = (1f - ((windowHeightPx - statusBarPx) - cardHeightPx) / rampPx).coerceIn(0f, 1f)
            if (sheetState == null) return@derivedStateOf byHeight
            val top = runCatching { sheetState.requireOffset() }.getOrNull() ?: return@derivedStateOf 0f
            minOf(byHeight, (1f - (top - statusBarPx) / rampPx).coerceIn(0f, 1f))
        }
    }
    // Concentric with the screen: the display's corner minus the inset, so both corners share a centre.
    // A display whose corner is under the inset (Galaxy S24 Ultra) gets square sheet corners, never
    // negative ones, which RoundedCornerShape rejects with an exception (#2990).
    // iOS uses one corner for all four instead, see iosSheetCorner.
    val displayCorner = rememberDisplayCornerRadius()
    val radius =
        if (getPlatform() == Platform.iOS) {
            iosSheetCorner(displayCorner)
        } else {
            ((displayCorner ?: SheetFallbackDisplayCorner) - SheetInset).coerceAtLeast(0.dp)
        }
    val inset = lerp(SheetInset, 0.dp, fullHeight)
    val bottomRadius = lerp(radius, 0.dp, fullHeight)
    val shape =
        RoundedCornerShape(
            topStart = radius,
            topEnd = radius,
            bottomStart = bottomRadius,
            bottomEnd = bottomRadius,
        )
    Card(
        modifier =
            Modifier
                .padding(start = inset, end = inset, bottom = inset)
                .then(modifier)
                // Measured inside the inset, so the reading does not move as the inset does.
                .onSizeChanged { cardHeightPx = it.height }
                .drawInteractiveGlass(
                    isDark = darkGlass,
                    backdrop = dimmedBackdrop,
                    layer = null,
                    luminance = { 0.5f },
                    shape = shape,
                    interaction = null,
                    highlight = Highlight(width = 1.dp),
                    blurScale = 3f,
                    minScrim = if (lightOverDark) SheetLightOverDarkTint else 0.3f,
                    maxScrim = if (lightOverDark) SheetLightOverDarkTint else 0.5f,
                    lensHeight = 12.dp,
                    lensAmount = 24.dp,
                    innerShadow =
                        InnerShadow(
                            radius = 12.dp,
                            offset = DpOffset.Zero,
                            color = Color.Black.copy(alpha = if (darkGlass) 0.35f else 0.12f),
                        ),
                ),
        shape = shape,
        // The sheet's own colour fades in over the glass as it fills the window.
        colors = CardDefaults.cardColors().copy(containerColor = color.copy(alpha = fullHeight)),
        content = tipped,
    )
}

private val SheetInset = 8.dp

// The dimming every action sheet draws behind itself (their scrimColor).
private val SheetScrim = Color.Black.copy(alpha = .5f)
private val SheetFallbackDisplayCorner = 40.dp
private val SheetIosMinCorner = 28.dp
private val SheetIosCornerMargin = 4.dp
private val SheetFullHeightRamp = 56.dp
private const val SheetLightOverDarkTint = 0.75f

/**
 * iOS: one radius for all four corners. Concentric corners (display − inset, 54pt on a 62pt iPhone 16
 * Pro) looked far too round, and the 32pt fallback let the screen's own rounded corner hide the bottom
 * corners, which a screenshot never shows since it keeps every pixel. This takes the smallest radius
 * whose corner the screen leaves fully visible at [SheetInset] from the edges, for a screen corner R:
 * (√2·(R − inset) − R) / (√2 − 1), the point where the sheet's corner arc touches the screen's along the
 * diagonal (within 0.3pt of iOS's continuous corner curve on every iPhone corner, 39 to 62pt), plus a
 * margin, and never under [SheetIosMinCorner]. A square screen (iPhone SE) or an unreadable corner
 * gets the minimum, and the result is never negative (#2990).
 */
private fun iosSheetCorner(displayCorner: Dp?): Dp {
    val screen = displayCorner?.value ?: 0f
    val inset = SheetInset.value
    val root2 = sqrt(2f)
    val unclipped = (root2 * (screen - inset) - screen) / (root2 - 1f)
    return maxOf(SheetIosMinCorner, (unclipped + SheetIosCornerMargin.value).dp)
}

/**
 * The top of a sheet that acts on one item — artwork, title and a subtitle line — and the divider
 * under it. Every sheet that names its item uses this, so they all read the same.
 */
@Composable
fun SheetItemHeader(
    thumbnail: String?,
    title: String,
    subtitle: String?,
) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(start = 24.dp, end = 20.dp, top = 8.dp, bottom = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AsyncImage(
            model =
                ImageRequest
                    .Builder(LocalPlatformContext.current)
                    .data(thumbnail)
                    .diskCachePolicy(CachePolicy.ENABLED)
                    .diskCacheKey(thumbnail)
                    .crossfade(550)
                    .build(),
            placeholder = rememberHolderPainter(),
            error = rememberHolderPainter(),
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier =
                Modifier
                    .align(Alignment.CenterVertically)
                    // 40dp from a 24dp edge centres the artwork on the rows' icon column (20 + 12 + 12),
                    // and the 14dp gap starts the text at 78dp, where every ActionButton label starts.
                    .size(40.dp)
                    .clip(ArtworkShape),
        )
        Spacer(modifier = Modifier.width(14.dp))
        Column(verticalArrangement = Arrangement.spacedBy(1.dp)) {
            Text(
                text = title,
                // One step above the rows' titleSmall, so the header does not read as another row.
                style = typo().labelSmall,
                // typo() bakes a colour into the style, computed from the app's own scheme — on these
                // always-dark sheets that reads as washed out next to the ActionButton rows below,
                // which take their colour from here.
                color = rememberSurfaceDarkColors().content,
                maxLines = 2,
                overflow = TextOverflow.Ellipsis,
            )
            if (!subtitle.isNullOrBlank()) {
                Text(
                    text = subtitle,
                    style = typo().bodySmall,
                    color = rememberSurfaceDarkColors().subtitle,
                    maxLines = 1,
                    modifier =
                        Modifier
                            .wrapContentHeight(Alignment.CenterVertically)
                            .titleMarquee(animationMode = MarqueeAnimationMode.Immediately)
                            .focusable(),
                )
            }
        }
    }
    HorizontalDivider(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
        thickness = 1.dp,
    )
    Spacer(modifier = Modifier.height(2.dp))
}

@Composable
fun ActionButton(
    icon: ImageVector,
    text: StringResource?,
    textString: String? = null,
    textColor: Color? = null,
    iconColor: Color = Color.Unspecified,
    enable: Boolean = true,
    onClick: () -> Unit,
) {
    val c = rememberSurfaceDarkColors()
    val resolvedIconColor = if (iconColor == Color.Unspecified) c.content else iconColor
    Box(
        modifier =
            Modifier
                .fillMaxWidth()
                .wrapContentHeight(Alignment.CenterVertically)
                .then(
                    if (enable) Modifier.clickable { onClick.invoke() } else Modifier.greyScale(),
                ),
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            modifier = Modifier.padding(horizontal = 20.dp),
        ) {
            Image(
                imageVector = icon,
                contentDescription = if (text != null) stringResource(text) else textString ?: "",
                modifier =
                    Modifier
                        .wrapContentSize(Alignment.Center)
                        .padding(12.dp),
                colorFilter =
                    if (enable) {
                        ColorFilter.tint(resolvedIconColor)
                    } else {
                        ColorFilter.tint(c.disabled)
                    },
            )
            Text(
                text = if (text != null) stringResource(text) else textString ?: "",
                style = typo().titleSmall,
                color = if (enable) textColor ?: c.content else c.disabled,
                modifier =
                    Modifier
                        .padding(start = 10.dp)
                        .wrapContentHeight(Alignment.CenterVertically),
            )
        }
    }
}

@Composable
fun CheckBoxActionButton(
    defaultChecked: Boolean,
    isHeartIcon: Boolean,
    onChangeListener: (checked: Boolean) -> Unit,
) {
    var stateChecked by remember { mutableStateOf(defaultChecked) }
    Box(
        modifier =
            Modifier
                .wrapContentSize(align = Alignment.Center)
                .clickable {
                    stateChecked = !stateChecked
                    onChangeListener(stateChecked)
                },
    ) {
        Row(
            verticalAlignment = Alignment.CenterVertically,
            modifier =
                Modifier
                    .padding(horizontal = 20.dp)
                    .fillMaxWidth(),
        ) {
            Box(Modifier.padding(10.dp)) {
                if (isHeartIcon) {
                    HeartCheckBox(checked = stateChecked, size = 30)
                } else {
                    Crossfade(stateChecked) {
                        if (it) {
                            Icon(SimpIcons.CheckCircle, "")
                        } else {
                            Icon(SimpIcons.AddCircleOutline, "")
                        }
                    }
                }
            }
            Text(
                text =
                    if (stateChecked) {
                        stringResource(Res.string.liked)
                    } else {
                        stringResource(Res.string.like)
                    },
                style = typo().titleSmall,
                // Matches [ActionButton], which this sits directly above in every sheet that uses
                // both — without it the label alone falls back to the colour typo() carries.
                color = rememberSurfaceDarkColors().content,
                modifier =
                    Modifier
                        .padding(start = 10.dp)
                        .wrapContentHeight(Alignment.CenterVertically),
            )
        }
    }
}

@Composable
fun HeartCheckBox(
    size: Int = 24,
    checked: Boolean,
    tint: Color = rememberSurfaceDarkColors().content,
    onStateChange: (() -> Unit)? = null,
) {
    val burstState = rememberHeartBurstState()
    Box(
        modifier =
            Modifier
                .size(size.dp)
                // Before .clip: the burst draws outside the button bounds and the circle clip
                // would trim it to the heart's own circle.
                .heartBurst(burstState)
                .clip(CircleShape)
                .clickable {
                    // Judged at TAP time: tapping an unchecked heart is a like. Firing from the
                    // tap — not from watching `checked` — is what keeps a track change onto an
                    // already-liked song from celebrating a like nobody gave.
                    if (!checked) burstState.fire()
                    onStateChange?.invoke()
                },
    ) {
        Crossfade(targetState = checked, modifier = Modifier.fillMaxSize()) {
            if (it) {
                Image(
                    painter = painterResource(Res.drawable.baseline_favorite_24),
                    contentDescription = "Favorite checked",
                    modifier = Modifier.fillMaxSize().padding(4.dp),
                )
            } else {
                Image(
                    imageVector = SimpIcons.FavoriteBorder,
                    contentDescription = "Favorite unchecked",
                    modifier = Modifier.fillMaxSize().padding(4.dp),
                    colorFilter = ColorFilter.tint(tint),
                )
            }
        }
    }
}

@ExperimentalMaterial3Api
@Composable
fun PlaybackSpeedPitchBottomSheet(
    onDismiss: () -> Unit,
    playbackSpeed: Float,
    pitch: Int,
    onSet: (playbackSpeed: Float, pitch: Int) -> Unit,
) {
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = modelBottomSheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                modifier = Modifier.padding(horizontal = 16.dp, vertical = 12.dp),
            ) {
                Card(
                    modifier = Modifier.width(40.dp).height(4.dp),
                    colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                    shape = RoundedCornerShape(50),
                ) {}
                Spacer(modifier = Modifier.height(16.dp))
                // Playback Speed row
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Image(
                        imageVector = SimpIcons.Speed,
                        contentDescription = stringResource(Res.string.playback_speed),
                        modifier = Modifier.size(24.dp),
                        colorFilter = ColorFilter.tint(rememberSurfaceDarkColors().subtitle),
                    )
                    Spacer(modifier = Modifier.weight(1f))
                    IconButton(
                        onClick = {
                            val newSpeed = (kotlin.math.floor((playbackSpeed - 0.1f) * 10f) / 10f).coerceIn(0.2f, 2f)
                            onSet(
                                newSpeed,
                                pitch,
                            )
                        },
                    ) {
                        Icon(
                            SimpIcons.Remove,
                            contentDescription = "Decrease speed",
                            tint = rememberSurfaceDarkColors().subtitle,
                        )
                    }
                    Text(
                        text = "x${com.maxrave.simpmusic.extension.formatPlaybackSpeed(playbackSpeed)}",
                        style = typo().titleMedium,
                        color = rememberSurfaceDarkColors().subtitle,
                        modifier = Modifier.widthIn(min = 60.dp),
                        textAlign = TextAlign.Center,
                    )
                    IconButton(
                        onClick = {
                            val newSpeed = (kotlin.math.floor((playbackSpeed + 0.1f) * 10f) / 10f).coerceIn(0.2f, 2f)
                            onSet(
                                newSpeed,
                                pitch,
                            )
                        },
                    ) {
                        Icon(
                            SimpIcons.Add,
                            contentDescription = "Increase speed",
                            tint = rememberSurfaceDarkColors().subtitle,
                        )
                    }
                }
                // Shown on every platform. It used to be hidden on Desktop because LibVLC had no
                // independent pitch control, but that backend is long gone — mpv shifts pitch with
                // its rubberband filter. The control is still locked out while crossfade is on,
                // handled by the caller: crossfade owns mpv's filter chain and the two would fight
                // over it.
                run {
                    Spacer(modifier = Modifier.height(4.dp))
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Icon(
                            SimpIcons.Tune,
                            contentDescription = stringResource(Res.string.pitch),
                            modifier = Modifier.size(24.dp),
                            tint = rememberSurfaceDarkColors().subtitle,
                        )
                        Spacer(modifier = Modifier.weight(1f))
                        IconButton(
                            onClick = {
                                val newPitch = (pitch - 1).coerceIn(-12, 12)
                                onSet(playbackSpeed, newPitch)
                            },
                        ) {
                            Icon(
                                SimpIcons.Remove,
                                contentDescription = "Decrease pitch",
                                tint = rememberSurfaceDarkColors().subtitle,
                            )
                        }
                        Text(
                            text = "$pitch",
                            style = typo().titleMedium,
                            color = rememberSurfaceDarkColors().subtitle,
                            modifier = Modifier.widthIn(min = 60.dp),
                            textAlign = TextAlign.Center,
                        )
                        IconButton(
                            onClick = {
                                val newPitch = (pitch + 1).coerceIn(-12, 12)
                                onSet(playbackSpeed, newPitch)
                            },
                        ) {
                            Icon(
                                SimpIcons.Add,
                                contentDescription = "Increase pitch",
                                tint = rememberSurfaceDarkColors().subtitle,
                            )
                        }
                    }
                }
                EndOfModalBottomSheet()
            }
        }
    }
}

/** One option beside the minute presets. [note] says why a disabled one cannot be picked. */
@Composable
private fun RowScope.SleepOptionButton(
    text: String,
    selected: Boolean,
    onClick: () -> Unit,
    enabled: Boolean = true,
    note: String? = null,
) {
    val colors = rememberSurfaceDarkColors()
    val color =
        when {
            !enabled -> colors.disabled
            selected -> seed
            else -> colors.subtitle
        }
    OutlinedButton(
        onClick = onClick,
        enabled = enabled,
        modifier = Modifier.weight(1f).fillMaxHeight(),
        shape = RoundedCornerShape(12.dp),
        colors =
            ButtonDefaults.outlinedButtonColors(
                containerColor = if (selected) seed.copy(alpha = 0.15f) else Color.Transparent,
            ),
        border =
            BorderStroke(
                width = if (selected) 1.5.dp else 1.dp,
                color = if (selected) seed else colors.disabled,
            ),
        contentPadding = PaddingValues(vertical = 10.dp, horizontal = 4.dp),
    ) {
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Text(
                text = text,
                style = typo().bodySmall,
                color = color,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
            )
            if (note != null) {
                Text(text = note, style = typo().bodySmall, color = color)
            }
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// REDESIGNED SleepTimerBottomSheet
// Quick presets (5, 10, 15, 30, 45 min, 1 hour) + End of song / End of queue + Songs / Custom input
// ─────────────────────────────────────────────────────────────────────────────
@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SleepTimerBottomSheet(
    onDismiss: () -> Unit,
    mediaPlayerHandler: MediaPlayerHandler = koinInject(),
    onSetTimer: (SleepTimerChoice) -> Unit,
) {
    val coroutineScope = rememberCoroutineScope()
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = true)

    // -1 = nothing selected, one of the *_PRESET values, else = minutes
    var selectedPreset by rememberSaveable { mutableIntStateOf(-1) }
    var songCount by rememberSaveable { mutableIntStateOf(3) }
    val queueData by mediaPlayerHandler.queueData.collectAsState()
    // A radio or mix is extended without end, so there is no end of queue to wait for.
    val queueNeverEnds = queueData?.data?.playlistId?.isEndlessQueueId() == true
    val isAlbumQueue = queueData?.data?.playlistType == PlaylistType.ALBUM
    var showCustomInput by rememberSaveable { mutableStateOf(false) }
    var customMinutes by rememberSaveable { mutableStateOf("") }

    data class Preset(
        val label: String,
        val minutes: Int,
    )

    val presets =
        listOf(
            Preset("5 min", 5),
            Preset("10 min", 10),
            Preset("15 min", 15),
            Preset("30 min", 30),
            Preset("45 min", 45),
            Preset("1 hour", 60),
        )

    // Whether the Set button should be enabled
    val isSetEnabled =
        when {
            selectedPreset > 0 && !showCustomInput -> true
            showCustomInput && (customMinutes.toIntOrNull() ?: 0) > 0 -> true
            else -> false
        }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = modelBottomSheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface(
            flatShape = RoundedCornerShape(topStart = 16.dp, topEnd = 16.dp),
        ) {
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                modifier = Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 16.dp),
            ) {
                Spacer(modifier = Modifier.height(8.dp))

                // Drag handle
                Card(
                    modifier = Modifier.width(40.dp).height(4.dp),
                    colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().disabled),
                    shape = RoundedCornerShape(50),
                ) {}

                Spacer(modifier = Modifier.height(16.dp))

                // Title row with alarm icon
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Image(
                        imageVector = SimpIcons.AccessAlarm,
                        contentDescription = null,
                        colorFilter = ColorFilter.tint(seed),
                        modifier = Modifier.size(20.dp),
                    )
                    Spacer(modifier = Modifier.width(8.dp))
                    Text(
                        text = stringResource(Res.string.sleep_timer_off),
                        style = typo().titleMedium,
                        color = rememberSurfaceDarkColors().content,
                    )
                }

                Spacer(modifier = Modifier.height(16.dp))

                // ── Preset grid: 3 columns × 2 rows ──────────────────────
                val presetRows = presets.chunked(3)
                presetRows.forEach { row ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        row.forEach { preset ->
                            val isSelected = selectedPreset == preset.minutes && !showCustomInput
                            OutlinedButton(
                                onClick = {
                                    selectedPreset = preset.minutes
                                    showCustomInput = false
                                    customMinutes = ""
                                },
                                modifier = Modifier.weight(1f),
                                shape = RoundedCornerShape(12.dp),
                                colors =
                                    ButtonDefaults.outlinedButtonColors(
                                        containerColor = if (isSelected) seed.copy(alpha = 0.15f) else Color.Transparent,
                                    ),
                                border =
                                    BorderStroke(
                                        width = if (isSelected) 1.5.dp else 1.dp,
                                        color = if (isSelected) seed else rememberSurfaceDarkColors().disabled,
                                    ),
                                contentPadding = PaddingValues(vertical = 10.dp, horizontal = 4.dp),
                            ) {
                                Text(
                                    text = preset.label,
                                    style = typo().bodySmall,
                                    color = if (isSelected) seed else rememberSurfaceDarkColors().subtitle,
                                    fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Normal,
                                )
                            }
                        }
                    }
                    Spacer(modifier = Modifier.height(8.dp))
                }

                // ── End of song / End of queue, then Songs / Custom ───────
                val pick: (Int) -> Unit = {
                    selectedPreset = it
                    showCustomInput = false
                    customMinutes = ""
                }
                Row(
                    modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    SleepOptionButton(
                        text = "End of song",
                        selected = selectedPreset == END_OF_SONG_PRESET,
                        onClick = { pick(END_OF_SONG_PRESET) },
                    )
                    SleepOptionButton(
                        text = stringResource(if (isAlbumQueue) Res.string.sleep_end_of_album else Res.string.sleep_end_of_queue),
                        note = if (queueNeverEnds) stringResource(Res.string.sleep_radio_never_ends) else null,
                        selected = selectedPreset == END_OF_QUEUE_PRESET,
                        enabled = !queueNeverEnds,
                        onClick = { pick(END_OF_QUEUE_PRESET) },
                    )
                }
                Spacer(modifier = Modifier.height(8.dp))
                Row(
                    modifier = Modifier.fillMaxWidth().height(IntrinsicSize.Min),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    SleepOptionButton(
                        text = stringResource(Res.string.songs),
                        selected = selectedPreset == SONGS_PRESET,
                        onClick = { pick(SONGS_PRESET) },
                    )
                    SleepOptionButton(
                        text = "Custom",
                        selected = showCustomInput,
                        onClick = {
                            showCustomInput = true
                            selectedPreset = -1
                        },
                    )
                }

                // ── Number of songs (animated expand) ────────────────────
                AnimatedVisibility(visible = selectedPreset == SONGS_PRESET) {
                    Column(
                        modifier = Modifier.fillMaxWidth().padding(top = 12.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(20.dp),
                        ) {
                            FilledTonalIconButton(
                                onClick = { songCount-- },
                                enabled = songCount > MIN_SLEEP_SONGS,
                            ) {
                                Icon(imageVector = SimpIcons.Remove, contentDescription = null)
                            }
                            Text(
                                text = pluralStringResource(Res.plurals.liked_songs_count, songCount, songCount),
                                style = typo().titleMedium,
                                color = rememberSurfaceDarkColors().content,
                                textAlign = TextAlign.Center,
                                modifier = Modifier.widthIn(min = 92.dp),
                            )
                            FilledTonalIconButton(
                                onClick = { songCount++ },
                                enabled = songCount < MAX_SLEEP_SONGS,
                            ) {
                                Icon(imageVector = SimpIcons.Add, contentDescription = null)
                            }
                        }
                        Text(
                            text = stringResource(Res.string.sleep_songs_hint),
                            style = typo().bodySmall,
                            color = rememberSurfaceDarkColors().subtitle,
                            modifier = Modifier.padding(top = 4.dp),
                        )
                    }
                }

                // ── Custom input (animated expand) ───────────────────────
                AnimatedVisibility(visible = showCustomInput) {
                    Column {
                        Spacer(modifier = Modifier.height(12.dp))
                        OutlinedTextField(
                            value = customMinutes,
                            onValueChange = { value ->
                                if (value.all { it.isDigit() } && value.length <= 4) {
                                    customMinutes = value
                                }
                            },
                            label = {
                                Text(
                                    text = stringResource(Res.string.sleep_minutes),
                                    style = typo().bodySmall,
                                )
                            },
                            suffix = {
                                Text(
                                    text = "min",
                                    style = typo().bodySmall,
                                    color = rememberSurfaceDarkColors().disabled,
                                )
                            },
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                            singleLine = true,
                            modifier = Modifier.fillMaxWidth(),
                            shape = RoundedCornerShape(12.dp),
                        )
                    }
                }

                Spacer(modifier = Modifier.height(16.dp))

                // ── Set button ───────────────────────────────────────────
                Button(
                    onClick = {
                        val choice =
                            when {
                                showCustomInput -> customMinutes.toIntOrNull()?.takeIf { it > 0 }?.let { SleepTimerChoice.Minutes(it) }
                                selectedPreset == END_OF_SONG_PRESET -> SleepTimerChoice.Songs(1)
                                selectedPreset == END_OF_QUEUE_PRESET -> SleepTimerChoice.EndOfQueue
                                selectedPreset == SONGS_PRESET -> SleepTimerChoice.Songs(songCount)
                                selectedPreset > 0 -> SleepTimerChoice.Minutes(selectedPreset)
                                else -> null
                            }
                        if (choice != null) {
                            onSetTimer(choice)
                            coroutineScope.launch {
                                modelBottomSheetState.hide()
                                onDismiss()
                            }
                        } else {
                            showToast(
                                runBlocking { getString(Res.string.sleep_timer_set_error) },
                                ToastGravity.Bottom,
                            )
                        }
                    },
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(12.dp),
                    colors =
                        ButtonDefaults.buttonColors(
                            containerColor = seed,
                            disabledContainerColor = seed.copy(alpha = 0.3f),
                        ),
                    enabled = isSetEnabled,
                ) {
                    Text(
                        text = stringResource(Res.string.set),
                        style = typo().labelSmall,
                        color = rememberSurfaceDarkColors().content,
                        modifier = Modifier.padding(vertical = 4.dp),
                    )
                }

                Spacer(modifier = Modifier.height(8.dp))
                EndOfModalBottomSheet()
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun AddToPlaylistModalBottomSheet(
    isBottomSheetVisible: Boolean,
    listLocalPlaylist: List<LocalPlaylistEntity>,
    listYouTubePlaylist: List<PlaylistsResult>,
    videoId: String? = null,
    onClick: (LocalPlaylistEntity) -> Unit,
    onYTPlaylistClick: (PlaylistsResult) -> Unit,
    onDismiss: () -> Unit,
) {
    val coroutineScope = rememberCoroutineScope()
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = false)
    val hideModalBottomSheet: () -> Unit =
        {
            coroutineScope.launch {
                modelBottomSheetState.hide()
                onDismiss()
            }
        }
    if (isBottomSheetVisible) {
        ModalBottomSheet(
            onDismissRequest = onDismiss,
            sheetState = modelBottomSheetState,
            containerColor = Color.Transparent,
            contentColor = Color.Transparent,
            dragHandle = null,
            scrimColor = Color.Black.copy(alpha = .5f),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        ) {
            SheetSurface(
                modifier =
                    Modifier
                        .padding(top = WindowInsets.statusBars.asPaddingValues().calculateTopPadding())
                        .fillMaxWidth()
                        .wrapContentHeight(),
                flatShape = BottomSheetDefaults.ExpandedShape,
            ) {
                Column(
                    horizontalAlignment = Alignment.CenterHorizontally,
                    modifier =
                        Modifier
                            .padding(horizontal = 10.dp)
                            // The sheet is handed no insets, so nothing else lifts the list above the keyboard.
                            // Navigation bars are left out: EndOfModalBottomSheet already pads for them.
                            .windowInsetsPadding(WindowInsets.ime.exclude(WindowInsets.navigationBars)),
                ) {
                    Spacer(modifier = Modifier.height(5.dp))
                    Card(
                        modifier = Modifier.width(60.dp).height(4.dp),
                        colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                        shape = RoundedCornerShape(50),
                    ) {}
                    Spacer(modifier = Modifier.height(5.dp))

                    var query by remember { mutableStateOf("") }
                    var isSearchFocused by remember { mutableStateOf(false) }
                    BasicTextField(
                        value = query,
                        onValueChange = { query = it },
                        singleLine = true,
                        textStyle = typo().labelSmall.copy(color = rememberSurfaceDarkColors().content),
                        cursorBrush = SolidColor(MaterialTheme.colorScheme.primary),
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .padding(start = 12.dp, top = 8.dp, end = 12.dp, bottom = 4.dp)
                                .height(40.dp)
                                .clip(CircleShape)
                                .background(rememberSurfaceDarkColors().content.copy(alpha = 0.08f))
                                .onFocusChanged { focusState ->
                                    isSearchFocused = focusState.isFocused
                                    // A half-open sheet would leave the results under the keyboard.
                                    if (focusState.isFocused) coroutineScope.launch { modelBottomSheetState.expand() }
                                },
                        decorationBox = { innerTextField ->
                            Row(verticalAlignment = Alignment.CenterVertically) {
                                Spacer(modifier = Modifier.width(12.dp))
                                Icon(
                                    imageVector = SimpIcons.Search,
                                    contentDescription = null,
                                    tint = rememberSurfaceDarkColors().subtitle,
                                    modifier = Modifier.size(20.dp),
                                )
                                Spacer(modifier = Modifier.width(8.dp))
                                Box(modifier = Modifier.weight(1f)) {
                                    if (query.isEmpty()) {
                                        Text(
                                            text = stringResource(Res.string.search),
                                            style = typo().labelSmall,
                                            color = rememberSurfaceDarkColors().subtitle,
                                        )
                                    }
                                    innerTextField()
                                }
                                if (query.isEmpty()) {
                                    Spacer(modifier = Modifier.width(12.dp))
                                } else {
                                    IconButton(onClick = { query = "" }) {
                                        Icon(
                                            imageVector = SimpIcons.Close,
                                            contentDescription = null,
                                            tint = rememberSurfaceDarkColors().subtitle,
                                            modifier = Modifier.size(20.dp),
                                        )
                                    }
                                }
                            }
                        },
                    )

                    val chipRowState = rememberScrollState()
                    var isYouTubePlaylistClicked by remember { mutableStateOf(false) }
                    if (listYouTubePlaylist.isNotEmpty()) {
                        Row(
                            modifier =
                                Modifier
                                    .horizontalScroll(chipRowState)
                                    .padding(horizontal = 12.dp)
                                    .padding(vertical = 8.dp)
                                    .background(Color.Transparent),
                            horizontalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            Chip(
                                isAnimated = false,
                                isSelected = !isYouTubePlaylistClicked,
                                text = stringResource(Res.string.your_playlists),
                                onClick = { isYouTubePlaylistClicked = false },
                            )
                            Chip(
                                isAnimated = false,
                                isSelected = isYouTubePlaylistClicked,
                                text = stringResource(Res.string.your_youtube_playlists),
                                onClick = { isYouTubePlaylistClicked = true },
                            )
                        }
                    }

                    val keyword = query.trim()
                    val shownLocalPlaylist =
                        remember(listLocalPlaylist, keyword) { listLocalPlaylist.filter { it.title.contains(keyword, ignoreCase = true) } }
                    val shownYouTubePlaylist =
                        remember(listYouTubePlaylist, keyword) { listYouTubePlaylist.filter { it.title.contains(keyword, ignoreCase = true) } }
                    // While searching, the list takes the rest of the sheet. Otherwise the sheet resizes with every
                    // keystroke and drags the field along with it.
                    val listModifier = if (isSearchFocused || query.isNotEmpty()) Modifier.weight(1f) else Modifier
                    if ((shownLocalPlaylist.isEmpty() && !isYouTubePlaylistClicked) ||
                        (shownYouTubePlaylist.isEmpty() && isYouTubePlaylistClicked)
                    ) {
                        val tabHasPlaylists =
                            if (isYouTubePlaylistClicked) listYouTubePlaylist.isNotEmpty() else listLocalPlaylist.isNotEmpty()
                        Text(
                            text = stringResource(if (tabHasPlaylists) Res.string.no_results_found else Res.string.no_playlist_found),
                            style = typo().labelSmall,
                            modifier = listModifier.padding(20.dp),
                            color = rememberSurfaceDarkColors().disabled,
                        )
                    } else {
                        Crossfade(isYouTubePlaylistClicked, modifier = listModifier) { clicked ->
                            if (clicked) {
                                LazyColumn {
                                    items(shownYouTubePlaylist) { playlist ->
                                        Box(
                                            modifier =
                                                Modifier
                                                    .fillMaxWidth()
                                                    .padding(vertical = 3.dp)
                                                    .clickable(onClick = {
                                                        onYTPlaylistClick(playlist)
                                                        hideModalBottomSheet()
                                                    }),
                                        ) {
                                            Row(
                                                verticalAlignment = Alignment.CenterVertically,
                                                modifier = Modifier.padding(12.dp).align(Alignment.CenterStart),
                                            ) {
                                                Image(
                                                    imageVector = SimpIcons.PlaylistAdd,
                                                    contentDescription = "",
                                                    colorFilter = ColorFilter.tint(rememberSurfaceDarkColors().content),
                                                )
                                                Spacer(modifier = Modifier.width(10.dp))
                                                Text(
                                                    text = playlist.title,
                                                    style = typo().labelSmall,
                                                    color = rememberSurfaceDarkColors().content,
                                                )
                                            }
                                        }
                                    }
                                }
                            } else {
                                LazyColumn {
                                    items(shownLocalPlaylist) { playlist ->
                                        Box(
                                            modifier =
                                                Modifier
                                                    .fillMaxWidth()
                                                    .padding(vertical = 3.dp)
                                                    .clickable(
                                                        enabled = playlist.tracks?.contains(videoId) != true,
                                                        onClick = {
                                                            onClick(playlist)
                                                            hideModalBottomSheet()
                                                        },
                                                    ),
                                        ) {
                                            Row(
                                                verticalAlignment = Alignment.CenterVertically,
                                                modifier = Modifier.padding(12.dp).align(Alignment.CenterStart),
                                            ) {
                                                Crossfade(targetState = playlist.tracks?.contains(videoId) == true) {
                                                    if (it) {
                                                        Image(
                                                            imageVector = SimpIcons.Done,
                                                            contentDescription = "",
                                                            colorFilter = ColorFilter.tint(rememberSurfaceDarkColors().content),
                                                        )
                                                    } else {
                                                        Image(
                                                            imageVector = SimpIcons.PlaylistAdd,
                                                            contentDescription = "",
                                                            colorFilter = ColorFilter.tint(rememberSurfaceDarkColors().content),
                                                        )
                                                    }
                                                }
                                                Spacer(modifier = Modifier.width(10.dp))
                                                Text(
                                                    text = playlist.title,
                                                    style = typo().labelSmall,
                                                    color =
                                                        if (playlist.tracks?.contains(videoId) ==
                                                            true
                                                        ) {
                                                            rememberSurfaceDarkColors().disabled
                                                        } else {
                                                            rememberSurfaceDarkColors().content
                                                        },
                                                )
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                    EndOfModalBottomSheet()
                }
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ArtistModalBottomSheet(
    isBottomSheetVisible: Boolean,
    artists: List<Artist>,
    navController: NavController,
    onNavigateToOtherScreen: () -> Unit,
    onDismiss: () -> Unit,
) {
    val coroutineScope = rememberCoroutineScope()
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val hideModalBottomSheet: () -> Unit =
        {
            coroutineScope.launch {
                modelBottomSheetState.hide()
                onDismiss()
            }
        }
    if (isBottomSheetVisible) {
        ModalBottomSheet(
            onDismissRequest = onDismiss,
            sheetState = modelBottomSheetState,
            containerColor = Color.Transparent,
            contentColor = Color.Transparent,
            dragHandle = null,
            scrimColor = Color.Black.copy(alpha = .5f),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        ) {
            SheetSurface {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Spacer(modifier = Modifier.height(5.dp))
                    Card(
                        modifier = Modifier.width(60.dp).height(4.dp),
                        colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                        shape = RoundedCornerShape(50),
                    ) {}
                    Spacer(modifier = Modifier.height(5.dp))
                    LazyColumn {
                        items(artists) { artist ->
                            Box(
                                modifier =
                                    Modifier
                                        .fillMaxWidth()
                                        .clickable {
                                            val id = artist.id
                                            if (!id.isNullOrBlank()) {
                                                onNavigateToOtherScreen()
                                                navController.navigate(ArtistDestination(id))
                                            }
                                        },
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    modifier = Modifier.padding(20.dp).align(Alignment.CenterStart),
                                ) {
                                    Image(
                                        imageVector = SimpIcons.PeopleAlt,
                                        contentDescription = "",
                                        colorFilter = ColorFilter.tint(rememberSurfaceDarkColors().content),
                                    )
                                    Spacer(modifier = Modifier.width(10.dp))
                                    Text(text = artist.name, style = typo().labelSmall)
                                }
                            }
                        }
                        item { EndOfModalBottomSheet() }
                    }
                }
            }
        }
    }
}

@Composable
@ExperimentalMaterial3Api
fun PlaylistBottomSheet(
    onDismiss: () -> Unit,
    playlistId: String,
    playlistName: String,
    isYourYouTubePlaylist: Boolean = false,
    onEditTitle: (newTitle: String) -> Unit = {},
    onSaveToLocal: () -> Unit = {},
    onAddToQueue: (() -> Unit)? = null,
    // Opened from outside the playlist page (a Home card, a list row): the row to show and save.
    // Null on the page itself, which has its own header and heart.
    saveAs: PlaylistEntity? = null,
    // What "Share as image" draws; the row is shown only when the caller has it.
    shareCard: ShareCardItem? = null,
    localPlaylistRepository: LocalPlaylistRepository = koinInject(),
    playlistRepository: PlaylistRepository = koinInject(),
) {
    var shareImage by remember { mutableStateOf(false) }
    val coroutineScope = rememberCoroutineScope()
    var isSavedToLocal by remember { mutableStateOf(false) }
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val hideModalBottomSheet: () -> Unit =
        {
            coroutineScope.launch {
                modelBottomSheetState.hide()
                onDismiss()
            }
        }
    var showEditTitle by remember { mutableStateOf(false) }
    if (showEditTitle) {
        var newTitle by remember { mutableStateOf(playlistName) }
        val showEditTitleSheetState =
            rememberModalBottomSheetState(skipPartiallyExpanded = true)
        val hideEditTitleBottomSheet: () -> Unit =
            {
                coroutineScope.launch {
                    showEditTitleSheetState.hide()
                    onDismiss()
                }
            }
        ModalBottomSheet(
            onDismissRequest = { showEditTitle = false },
            sheetState = showEditTitleSheetState,
            containerColor = Color.Transparent,
            contentColor = Color.Transparent,
            dragHandle = null,
            scrimColor = Color.Black.copy(alpha = .5f),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        ) {
            SheetSurface {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Spacer(modifier = Modifier.height(5.dp))
                    Card(
                        modifier = Modifier.width(60.dp).height(4.dp),
                        colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                        shape = RoundedCornerShape(50),
                    ) {}
                    Spacer(modifier = Modifier.height(5.dp))
                    OutlinedTextField(
                        value = newTitle,
                        onValueChange = { s -> newTitle = s },
                        label = { Text(text = stringResource(Res.string.title)) },
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp),
                    )
                    Spacer(modifier = Modifier.height(5.dp))
                    val playlistNameError = stringResource(Res.string.playlist_name_cannot_be_empty)
                    TextButton(
                        onClick = {
                            if (newTitle.isBlank()) {
                                showToast(playlistNameError, ToastGravity.Bottom)
                            } else {
                                onEditTitle(newTitle)
                                hideEditTitleBottomSheet()
                                hideModalBottomSheet()
                            }
                        },
                        modifier = Modifier.fillMaxWidth().align(Alignment.CenterHorizontally),
                    ) {
                        Text(text = stringResource(Res.string.save))
                    }
                    EndOfModalBottomSheet()
                }
            }
        }
    }

    LaunchedEffect(true) {
        localPlaylistRepository.getAllLocalPlaylists().collect {
            isSavedToLocal = it.any { playlist -> playlist.youtubePlaylistId == playlistId }
        }
    }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = modelBottomSheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0) },
    ) {
        SheetSurface {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Spacer(modifier = Modifier.height(5.dp))
                Card(
                    modifier = Modifier.width(60.dp).height(4.dp),
                    colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                    shape = RoundedCornerShape(50),
                ) {}
                Spacer(modifier = Modifier.height(5.dp))
                if (saveAs != null) {
                    // Opened away from the page, so the sheet names what it acts on.
                    SheetItemHeader(thumbnail = saveAs.thumbnails, title = saveAs.title, subtitle = saveAs.author)
                    // The song sheet's own Like row, writing the playlist heart: the same `playlist` row
                    // and liked flag, so it lists in Favorite Playlists and rides Library sync like a
                    // heart tapped on the page. Drawn once the stored state is read, because the row
                    // keeps the first value it is given.
                    val liked by remember(saveAs.id) {
                        playlistRepository.getPlaylist(saveAs.id).map { it?.liked == true }
                    }.collectAsState(null)
                    liked?.let { initial ->
                        CheckBoxActionButton(defaultChecked = initial, isHeartIcon = true) { checked ->
                            // The sheet stays open, so the write finishes in this scope. IGNORE: a row
                            // the page already wrote keeps everything it holds.
                            coroutineScope.launch {
                                playlistRepository.insertPlaylist(saveAs)
                                playlistRepository.updatePlaylistLiked(saveAs.id, if (checked) 1 else 0)
                            }
                        }
                    }
                }
                if (onAddToQueue != null) {
                    val addToQueueBlock = rememberAddToQueueBlock()
                    ActionButton(
                        icon = SimpIcons.QueueMusic,
                        text = addToQueueBlock.addToQueueLabel(),
                        enable = addToQueueBlock == null,
                    ) {
                        onAddToQueue()
                        hideModalBottomSheet()
                    }
                }
                if (isYourYouTubePlaylist) {
                    ActionButton(icon = SimpIcons.Edit, text = Res.string.edit_title) {
                        showEditTitle = true
                    }
                    ActionButton(
                        icon =
                            if (isSavedToLocal) {
                                SimpIcons.SyncDisabled
                            } else {
                                SimpIcons.Sync
                            },
                        text =
                            if (isSavedToLocal) {
                                Res.string.saved_to_local_playlist
                            } else {
                                Res.string.save_to_local_playlist
                            },
                        enable = !isSavedToLocal,
                    ) {
                        onSaveToLocal.invoke()
                        hideModalBottomSheet()
                    }
                }
                val shareTitle = stringResource(Res.string.share)
                ActionButton(icon = SimpIcons.Share, text = Res.string.share) {
                    val url = "https://music.youtube.com/playlist?list=${playlistId.replaceFirst("VL", "")}"
                    shareUrl(shareTitle, url)
                }
                if (shareCard != null) {
                    ActionButton(icon = SimpIcons.Photo, text = Res.string.share_as_image) {
                        shareImage = true
                    }
                }
                EndOfModalBottomSheet()
            }
        }
    }

    // After the menu, so it attaches last and stays on top. Closing it closes the menu too.
    if (shareImage && shareCard != null) {
        ShareItemSheet(
            item = shareCard,
            onDismiss = {
                shareImage = false
                hideModalBottomSheet()
            },
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun LocalPlaylistBottomSheet(
    isBottomSheetVisible: Boolean,
    onDismiss: () -> Unit,
    title: String,
    ytPlaylistId: String? = null,
    onEditTitle: (newTitle: String) -> Unit,
    onEditThumbnail: (newThumbnailUri: String) -> Unit,
    onAddToQueue: () -> Unit,
    onSync: () -> Unit,
    onUpdatePlaylist: () -> Unit,
    onDelete: () -> Unit,
    // What "Share as image" draws. Needs no YouTube link, so it works before the playlist is synced.
    shareCard: ShareCardItem? = null,
) {
    val coroutineScope = rememberCoroutineScope()
    var showEditTitle by remember { mutableStateOf(false) }
    var shareImage by remember { mutableStateOf(false) }
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val hideModalBottomSheet: () -> Unit =
        {
            coroutineScope.launch {
                modelBottomSheetState.hide()
                onDismiss()
            }
        }
    // The picked file is cropped before it is used. A cover slot is square, so an uncropped 16:9
    // photo would be squashed to fit — which is what it used to do.
    var imageAwaitingCrop by remember { mutableStateOf<ByteArray?>(null) }
    val resultLauncher =
        photoPickerResult { pickedUri ->
            pickedUri?.let { uri ->
                coroutineScope.launch { imageAwaitingCrop = readLocalImageBytes(uri) }
            }
        }
    imageAwaitingCrop?.let { bytes ->
        SheetTheme {
            ImageCropperDialog(
                imageBytes = bytes,
                titleText = stringResource(Res.string.crop_cover),
                confirmText = stringResource(Res.string.save),
                cancelText = stringResource(Res.string.cancel),
                onDismiss = { imageAwaitingCrop = null },
                onCropped = { cropped ->
                    imageAwaitingCrop = null
                    coroutineScope.launch {
                        // Written into the app's own storage, NOT reused from the picker's uri: that
                        // one still points at the original uncropped file, and on Android the read
                        // permission granted for it does not outlive the process.
                        // Named after the CONTENT, not the clock. A fixed name would be overwritten
                        // in place and Coil, which caches by url, would keep showing the previous
                        // cover; a timestamp would leave a new file behind every time the user
                        // re-picked the same picture. Hashing gives a fresh name for a new image and
                        // the same name for the same one.
                        persistPickedImage(cropped, "cover_${cropped.contentHashCode().toUInt()}.jpg")
                            ?.let(onEditThumbnail)
                    }
                },
            )
        }
    }
    if (showEditTitle) {
        var newTitle by remember { mutableStateOf(title) }
        val showEditTitleSheetState =
            rememberModalBottomSheetState(skipPartiallyExpanded = true)
        val hideEditTitleBottomSheet: () -> Unit =
            {
                coroutineScope.launch {
                    showEditTitleSheetState.hide()
                    onDismiss()
                }
            }
        ModalBottomSheet(
            onDismissRequest = { showEditTitle = false },
            sheetState = showEditTitleSheetState,
            containerColor = Color.Transparent,
            contentColor = Color.Transparent,
            dragHandle = null,
            scrimColor = Color.Black.copy(alpha = .5f),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        ) {
            SheetSurface {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Spacer(modifier = Modifier.height(5.dp))
                    Card(
                        modifier = Modifier.width(60.dp).height(4.dp),
                        colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                        shape = RoundedCornerShape(50),
                    ) {}
                    Spacer(modifier = Modifier.height(5.dp))
                    OutlinedTextField(
                        value = newTitle,
                        onValueChange = { s -> newTitle = s },
                        label = { Text(text = stringResource(Res.string.title)) },
                        modifier = Modifier.fillMaxWidth().padding(horizontal = 8.dp),
                    )
                    Spacer(modifier = Modifier.height(5.dp))
                    val playlistNameError = stringResource(Res.string.playlist_name_cannot_be_empty)
                    TextButton(
                        onClick = {
                            if (newTitle.isBlank()) {
                                showToast(playlistNameError, ToastGravity.Bottom)
                            } else {
                                onEditTitle(newTitle)
                                hideEditTitleBottomSheet()
                                hideModalBottomSheet()
                            }
                        },
                        modifier = Modifier.fillMaxWidth().align(Alignment.CenterHorizontally),
                    ) {
                        Text(text = stringResource(Res.string.save))
                    }
                    EndOfModalBottomSheet()
                }
            }
        }
    }
    if (isBottomSheetVisible) {
        ModalBottomSheet(
            onDismissRequest = onDismiss,
            sheetState = modelBottomSheetState,
            containerColor = Color.Transparent,
            contentColor = Color.Transparent,
            dragHandle = null,
            scrimColor = Color.Black.copy(alpha = .5f),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        ) {
            SheetSurface {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Spacer(modifier = Modifier.height(5.dp))
                    Card(
                        modifier = Modifier.width(60.dp).height(4.dp),
                        colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                        shape = RoundedCornerShape(50),
                    ) {}
                    Spacer(modifier = Modifier.height(5.dp))
                    ActionButton(icon = SimpIcons.Edit, text = Res.string.edit_title) {
                        showEditTitle = true
                    }
                    ActionButton(icon = SimpIcons.AddPhotoAlternate, text = Res.string.edit_thumbnail) {
                        resultLauncher.launch()
                    }
                    val addToQueueBlock = rememberAddToQueueBlock()
                    ActionButton(
                        icon = SimpIcons.QueueMusic,
                        text = addToQueueBlock.addToQueueLabel(),
                        enable = addToQueueBlock == null,
                    ) {
                        onAddToQueue()
                    }
                    ActionButton(
                        icon =
                            if (ytPlaylistId != null) {
                                SimpIcons.SyncDisabled
                            } else {
                                SimpIcons.Sync
                            },
                        text =
                            if (ytPlaylistId != null) {
                                Res.string.synced
                            } else {
                                Res.string.sync
                            },
                    ) {
                        onSync()
                    }
                    ActionButton(
                        icon = SimpIcons.Update,
                        text = Res.string.update_playlist,
                        enable = (ytPlaylistId != null),
                    ) {
                        onUpdatePlaylist()
                    }
                    ActionButton(icon = SimpIcons.Delete, text = Res.string.delete_playlist) {
                        onDelete()
                        hideModalBottomSheet()
                    }
                    val shareTitle = stringResource(Res.string.share_url)
                    ActionButton(
                        icon = SimpIcons.Share,
                        text = if (ytPlaylistId != null) Res.string.share else Res.string.sync_first,
                        enable = (ytPlaylistId != null),
                    ) {
                        val url = "https://music.youtube.com/playlist?list=${ytPlaylistId?.replaceFirst("VL", "")}"
                        shareUrl(shareTitle, url)
                    }
                    if (shareCard != null) {
                        ActionButton(icon = SimpIcons.Photo, text = Res.string.share_as_image) {
                            shareImage = true
                        }
                    }
                    EndOfModalBottomSheet()
                }
            }
        }
    }

    // After the menu, so it attaches last and stays on top. Closing it closes the menu too.
    if (shareImage && shareCard != null) {
        ShareItemSheet(
            item = shareCard,
            onDismiss = {
                shareImage = false
                hideModalBottomSheet()
            },
        )
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SortPlaylistBottomSheet(
    selectedState: FilterState,
    onDismiss: () -> Unit,
    onSortChanged: (FilterState) -> Unit,
) {
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = true)
    val filterOptions =
        remember {
            listOf(
                FilterState.CustomOrder,
                FilterState.NewerFirst,
                FilterState.OlderFirst,
                FilterState.Title,
            )
        }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = modelBottomSheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Spacer(modifier = Modifier.height(5.dp))
                Card(
                    modifier = Modifier.width(60.dp).height(4.dp),
                    colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                    shape = RoundedCornerShape(50),
                ) {}
                Text(
                    stringResource(Res.string.sort_by),
                    style = typo().labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier =
                        Modifier
                            .padding(start = 16.dp, top = 16.dp, bottom = 24.dp)
                            .align(Alignment.Start),
                )
                LazyColumn(contentPadding = PaddingValues(horizontal = 16.dp)) {
                    items(filterOptions, key = { it.hashCode() }) { filterOption ->
                        val isSelected = filterOption == selectedState
                        Row(
                            Modifier
                                .padding(vertical = 4.dp)
                                .clickable {
                                    onSortChanged(filterOption)
                                    onDismiss()
                                }.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = stringResource(filterOption.displayNameRes()),
                                style = typo().labelMedium,
                                fontWeight = FontWeight.Medium,
                                color = if (isSelected) seed else rememberSurfaceDarkColors().content,
                            )
                            Spacer(modifier = Modifier.weight(1f))
                            if (isSelected) {
                                Image(
                                    imageVector = SimpIcons.Done,
                                    contentDescription = "Selected",
                                    colorFilter = ColorFilter.tint(seed),
                                    modifier = Modifier.size(32.dp),
                                )
                            } else {
                                Spacer(modifier = Modifier.size(32.dp))
                            }
                        }
                    }
                }
                EndOfModalBottomSheet()
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DevLogInBottomSheet(
    onDismiss: () -> Unit,
    type: DevLogInType,
    onDone: (String) -> Unit,
) {
    val coroutineScope = rememberCoroutineScope()
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = true)

    var value by rememberSaveable { mutableStateOf("") }

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = modelBottomSheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Spacer(modifier = Modifier.height(5.dp))
                Card(
                    modifier = Modifier.width(60.dp).height(4.dp),
                    colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                    shape = RoundedCornerShape(50),
                ) {}
                Spacer(modifier = Modifier.height(10.dp))
                Text(text = runBlocking { type.getTitle() }, style = typo().labelSmall)
                Spacer(modifier = Modifier.height(5.dp))
                OutlinedTextField(
                    value = value,
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
                    onValueChange = { value = it },
                    maxLines = 1,
                )
                Spacer(modifier = Modifier.height(5.dp))
                TextButton(
                    onClick = {
                        if (value.isNotEmpty() && value.isNotBlank()) {
                            showToast(runBlocking { getString(Res.string.processing) }, ToastGravity.Bottom)
                            onDismiss()
                            onDone(value)
                        } else {
                            showToast(runBlocking { getString(Res.string.can_not_be_empty) }, ToastGravity.Bottom)
                        }
                    },
                    modifier = Modifier.fillMaxWidth().padding(horizontal = 20.dp),
                ) {
                    Text(text = stringResource(Res.string.set), style = typo().labelSmall)
                }
                Spacer(modifier = Modifier.height(5.dp))
                EndOfModalBottomSheet()
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun DevCookieLogInBottomSheet(
    onDismiss: () -> Unit,
    type: DevLogInType,
    cookies: List<Pair<String, String?>>,
) {
    val clipboardManager = LocalClipboard.current
    val coroutineScope = rememberCoroutineScope()
    val modelBottomSheetState =
        rememberModalBottomSheetState(skipPartiallyExpanded = true)

    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = modelBottomSheetState,
        containerColor = Color.Transparent,
        contentColor = Color.Transparent,
        dragHandle = null,
        scrimColor = Color.Black.copy(alpha = .5f),
        contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
    ) {
        SheetSurface {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Spacer(modifier = Modifier.height(5.dp))
                Card(
                    modifier = Modifier.width(60.dp).height(4.dp),
                    colors = CardDefaults.cardColors().copy(containerColor = rememberSurfaceDarkColors().handle),
                    shape = RoundedCornerShape(50),
                ) {}
                Spacer(modifier = Modifier.height(10.dp))
                Text(
                    text = stringResource(Res.string.list_all_cookies_of_this_page),
                    style = typo().labelSmall,
                )
                cookies.forEach { cookie ->
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(12.dp),
                        modifier = Modifier.padding(12.dp),
                    ) {
                        Text(text = cookie.first, style = typo().bodyMedium, modifier = Modifier.weight(1f))
                        SelectionContainer(modifier = Modifier.weight(2f)) {
                            Text(text = cookie.second ?: "", style = typo().bodyMedium)
                        }
                        val copied = stringResource(Res.string.copied_to_clipboard)
                        IconButton(onClick = {
                            copyToClipboard(cookie.first, cookie.second ?: "")
                            showToast(copied, ToastGravity.Bottom)
                        }) {
                            Icon(imageVector = SimpIcons.ContentCopy, contentDescription = "Copy")
                        }
                    }
                }
                EndOfModalBottomSheet()
            }
        }
    }
}

@Composable
fun EndOfModalBottomSheet() {
    Box(
        modifier =
            Modifier
                .fillMaxWidth()
                .height(
                    WindowInsets.navigationBars
                        .asPaddingValues()
                        .calculateBottomPadding()
                        .value
                        .toInt()
                        .dp + 8.dp,
                ),
    ) {}
}

sealed class DevLogInType {
    data object Spotify : DevLogInType()

    data object YouTube : DevLogInType()

    data object Discord : DevLogInType()

    suspend fun getTitle(): String =
        when (this) {
            is Spotify -> getString(Res.string.your_sp_dc_param_of_spotify_cookie)
            is YouTube -> getString(Res.string.your_youtube_cookie)
            is Discord -> getString(Res.string.your_discord_token)
        }
}
