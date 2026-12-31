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

package com.maxrave.simpmusic.ui.screen.home.watch

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleStartEffect
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import coil3.compose.AsyncImage
import com.maxrave.domain.data.entities.WatchDeviceEntity
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.data.entities.WatchItemKind
import com.maxrave.domain.data.model.watch.WatchApk
import com.maxrave.domain.data.model.watch.WatchInstall
import com.maxrave.domain.data.model.watch.WatchPairing
import com.maxrave.domain.repository.WatchRepository
import com.maxrave.domain.utils.isVersionBehind
import com.maxrave.simpmusic.expect.openUrl
import com.maxrave.simpmusic.expect.ui.filePickerResult
import com.maxrave.simpmusic.expect.ui.rememberLocalNetworkPermission
import com.maxrave.simpmusic.expect.ui.syncedAgo
import com.maxrave.simpmusic.ui.component.CenterLoadingBox
import com.maxrave.simpmusic.ui.component.SettingGroup
import com.maxrave.simpmusic.ui.component.SettingGroupShape
import com.maxrave.simpmusic.ui.component.SettingItem
import com.maxrave.simpmusic.ui.component.settingGroupBackground
import com.maxrave.simpmusic.ui.icon.Add
import com.maxrave.simpmusic.ui.icon.ArrowForwardIos
import com.maxrave.simpmusic.ui.icon.MoreVert
import com.maxrave.simpmusic.ui.icon.OpenInNew
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.Sync
import com.maxrave.simpmusic.ui.icon.Watch
import com.maxrave.simpmusic.ui.navigation.destination.home.WatchAddMusicDestination
import com.maxrave.simpmusic.ui.navigation.destination.home.WatchLibraryDestination
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.utils.VersionManager
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.WatchViewModel
import com.maxrave.simpmusic.viewModel.isRunning
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.library_sync_sync_now
import simpmusic.composeapp.generated.resources.local_network_denied
import simpmusic.composeapp.generated.resources.smart_downloads
import simpmusic.composeapp.generated.resources.smart_downloads_needs_local_tracking
import simpmusic.composeapp.generated.resources.smart_downloads_size
import simpmusic.composeapp.generated.resources.watch
import simpmusic.composeapp.generated.resources.watch_add_music
import simpmusic.composeapp.generated.resources.watch_app_up_to_date
import simpmusic.composeapp.generated.resources.watch_app_version
import simpmusic.composeapp.generated.resources.watch_choose_file
import simpmusic.composeapp.generated.resources.watch_code_no_connection
import simpmusic.composeapp.generated.resources.watch_code_not_found
import simpmusic.composeapp.generated.resources.watch_code_wrong
import simpmusic.composeapp.generated.resources.watch_connect_first
import simpmusic.composeapp.generated.resources.watch_downloading
import simpmusic.composeapp.generated.resources.watch_downloads
import simpmusic.composeapp.generated.resources.watch_file_not_ours
import simpmusic.composeapp.generated.resources.watch_file_wrong_abi
import simpmusic.composeapp.generated.resources.watch_file_wrong_version
import simpmusic.composeapp.generated.resources.watch_free
import simpmusic.composeapp.generated.resources.watch_install_failed
import simpmusic.composeapp.generated.resources.watch_install_failed_hint
import simpmusic.composeapp.generated.resources.watch_installed
import simpmusic.composeapp.generated.resources.watch_installed_hint
import simpmusic.composeapp.generated.resources.watch_installing
import simpmusic.composeapp.generated.resources.watch_installing_hint
import simpmusic.composeapp.generated.resources.watch_library
import simpmusic.composeapp.generated.resources.watch_library_shown
import simpmusic.composeapp.generated.resources.watch_music
import simpmusic.composeapp.generated.resources.watch_needs_abi
import simpmusic.composeapp.generated.resources.watch_no_downloads
import simpmusic.composeapp.generated.resources.watch_no_downloads_hint
import simpmusic.composeapp.generated.resources.watch_not_connected
import simpmusic.composeapp.generated.resources.watch_partly_downloaded
import simpmusic.composeapp.generated.resources.watch_phone_first
import simpmusic.composeapp.generated.resources.watch_phone_first_hint
import simpmusic.composeapp.generated.resources.watch_remove_download
import simpmusic.composeapp.generated.resources.watch_sent_later
import simpmusic.composeapp.generated.resources.watch_set_up
import simpmusic.composeapp.generated.resources.watch_smart_count_value
import simpmusic.composeapp.generated.resources.watch_smart_description
import simpmusic.composeapp.generated.resources.watch_smart_title
import simpmusic.composeapp.generated.resources.watch_songs_and_size
import simpmusic.composeapp.generated.resources.watch_step_code
import simpmusic.composeapp.generated.resources.watch_step_debugging
import simpmusic.composeapp.generated.resources.watch_step_debugging_hint
import simpmusic.composeapp.generated.resources.watch_step_developer
import simpmusic.composeapp.generated.resources.watch_step_developer_hint
import simpmusic.composeapp.generated.resources.watch_step_download
import simpmusic.composeapp.generated.resources.watch_step_download_version
import simpmusic.composeapp.generated.resources.watch_step_install
import simpmusic.composeapp.generated.resources.watch_step_paired
import simpmusic.composeapp.generated.resources.watch_synced
import simpmusic.composeapp.generated.resources.watch_update_needed
import simpmusic.composeapp.generated.resources.watch_waiting_for_wifi

/** Where both apps are downloaded; the watch's files are listed beside the phone's. */
internal const val DOWNLOAD_PAGE = "https://simpmusic.org/download"
private const val CODE_LENGTH = 6

/**
 * Settings › Devices › Watch. It is one of three pages: how to put the app on a watch that has none, how to
 * bring one that is behind up to this phone's version, or what is on it.
 */
@Composable
fun WatchScreen(
    innerPadding: PaddingValues,
    navController: NavController,
    viewModel: WatchViewModel = koinViewModel(),
    sharedViewModel: SharedViewModel = koinInject(),
) {
    val loaded by viewModel.loaded.collectAsStateWithLifecycle()
    val watch by viewModel.watch.collectAsStateWithLifecycle()
    val peers by viewModel.peers.collectAsStateWithLifecycle()
    val install by viewModel.install.collectAsStateWithLifecycle()
    val release by sharedViewModel.updateResponse.collectAsStateWithLifecycle()
    val checkingRelease by sharedViewModel.isCheckingUpdate.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    LifecycleStartEffect(Unit) {
        val looking = scope.launch { viewModel.watchPeers() }
        onStopOrDispose { looking.cancel() }
    }

    // The download page has the newest watch app, and the watch takes only the one of this phone's version.
    val newer = release?.tagName?.takeIf { VersionManager.isBehind(it) }
    // So the phone goes first, and asks each time this page opens: the last answer may be days old.
    LaunchedEffect(Unit) {
        if (newer == null && !sharedViewModel.isCheckingUpdate.value) sharedViewModel.checkForUpdate()
    }

    if (!loaded) {
        CenterLoadingBox(Modifier.fillMaxWidth().fillMaxHeight())
        return
    }

    val known = watch
    val peer = peers.firstOrNull { it.id == known?.nodeId }
    // Connected without the app: it was removed from the watch, or this is another watch.
    val hasApp = known != null && (peer == null || !peer.connected || peer.hasApp)
    val behind = known != null && isVersionBehind(known.versionName, VersionManager.getVersionName())

    val picker =
        filePickerResult { uri ->
            val abi = if (hasApp) known?.abi else (viewModel.paired.value as? WatchPairing.Paired)?.abi
            if (uri != null && abi != null) viewModel.install(uri, abi)
        }

    val onBack: () -> Unit = { navController.navigateUp() }
    when {
        // The step in progress stays on screen until it is over, whatever arrives meanwhile.
        install.isRunning() -> {
            WatchPage(stringResource(Res.string.watch), innerPadding, onBack) {
                if (known != null && hasApp) item(key = "device") { DeviceHeader(known.name, "SimpMusic ${known.versionName}") }
                item(key = "installing") { Installing(install) }
            }
        }

        newer == null && checkingRelease && install !is WatchInstall.Done && (known == null || !hasApp || behind) -> {
            WatchPage(stringResource(Res.string.watch), innerPadding, onBack) {
                item(key = "checking") { CenterLoadingBox(Modifier.fillMaxWidth().height(160.dp)) }
            }
        }

        newer != null && install !is WatchInstall.Done && (known == null || !hasApp || behind) -> {
            WatchPage(stringResource(Res.string.watch), innerPadding, onBack) {
                item(key = "phone first") {
                    Notice(stringResource(Res.string.watch_phone_first), stringResource(Res.string.watch_phone_first_hint, newer.removePrefix("v")))
                    DownloadLink()
                }
            }
        }

        known == null || !hasApp -> {
            WatchPage(stringResource(Res.string.watch_set_up), innerPadding, onBack) {
                item(key = "steps") {
                    if (install is WatchInstall.Done) {
                        Notice(stringResource(Res.string.watch_installed), stringResource(Res.string.watch_installed_hint))
                    } else {
                        SetUpSteps(viewModel, anyWatch = peers.any { it.connected }, onChooseFile = picker::launch)
                    }
                }
            }
        }

        behind && known.updateError == WatchDeviceEntity.NEEDS_DEBUGGING -> {
            WatchPage(stringResource(Res.string.watch), innerPadding, onBack) {
                item(key = "device") { DeviceHeader(known.name, "SimpMusic ${known.versionName}") }
                item(key = "steps") {
                    if (install is WatchInstall.Done) {
                        Notice(stringResource(Res.string.watch_installed), stringResource(Res.string.watch_installed_hint))
                    } else {
                        SetUpSteps(viewModel, anyWatch = true, onChooseFile = picker::launch)
                    }
                }
            }
        }

        behind -> {
            WatchPage(stringResource(Res.string.watch), innerPadding, onBack) {
                item(key = "device") { DeviceHeader(known.name, "SimpMusic ${known.versionName}") }
                item(key = "update") { UpdateSteps(viewModel, known.abi, onChooseFile = picker::launch) }
            }
        }

        else -> {
            ManagePage(viewModel, known, connected = peer?.connected == true, innerPadding, navController)
        }
    }
}

@Composable
private fun ManagePage(
    viewModel: WatchViewModel,
    watch: WatchDeviceEntity,
    connected: Boolean,
    innerPadding: PaddingValues,
    navController: NavController,
) {
    val items by viewModel.items.collectAsStateWithLifecycle()
    val localTracking by viewModel.localTracking.collectAsStateWithLifecycle()
    val smart = items.firstOrNull { it.kind == WatchItemKind.SMART.name }
    val smartCount = smart?.sourceId?.toIntOrNull() ?: WatchRepository.SMART_COUNTS[1]
    val downloads = items.filter { it.download && it.kind != WatchItemKind.SMART.name }
    var choosingCount by rememberSaveable { mutableStateOf(false) }

    WatchPage(
        title = stringResource(Res.string.watch),
        innerPadding = innerPadding,
        onBack = { navController.navigateUp() },
        actions = {
            IconButton(onClick = viewModel::sync) { Icon(SimpIcons.Sync, contentDescription = stringResource(Res.string.library_sync_sync_now)) }
        },
        bottom = {
            WideButton(stringResource(Res.string.watch_add_music), SimpIcons.Add, onClick = { navController.navigate(WatchAddMusicDestination) })
        },
    ) {
        item(key = "device") {
            DeviceHeader(
                name = watch.name,
                state = stringResource(if (connected) Res.string.watch_synced else Res.string.watch_not_connected, syncedAgo(watch.lastSyncAt)),
                artwork = downloads.firstOrNull()?.thumbnail ?: smart?.thumbnail,
            )
            StorageBar(watch)
        }
        item(key = "downloads") {
            SettingGroup(title = stringResource(Res.string.watch_downloads)) {
                downloads.forEach { item ->
                    WatchRow(
                        title = watchItemTitle(item.kind, item.title),
                        subtitle = progressText(item, connected, watch.downloading),
                        artwork = item.thumbnail,
                        below =
                            if (connected && watch.downloading && !item.isReady && item.tracks.isNotEmpty()) {
                                {
                                    LinearProgressIndicator(
                                        progress = { item.readyCount.toFloat() / item.tracks.size },
                                        modifier = Modifier.padding(top = 7.dp).fillMaxWidth().height(3.dp),
                                    )
                                }
                            } else {
                                null
                            },
                    ) { RemoveMenu { viewModel.removeDownload(item.itemKey) } }
                }
                if (downloads.isEmpty()) {
                    SettingItem(
                        title = stringResource(Res.string.watch_no_downloads),
                        subtitle = stringResource(Res.string.watch_no_downloads_hint),
                    )
                }
            }
        }
        item(key = "smart") {
            SettingGroup(title = stringResource(Res.string.smart_downloads)) {
                val on = smart?.download == true
                SettingItem(
                    title = stringResource(Res.string.watch_smart_title),
                    subtitle =
                        when {
                            on && smart != null -> progressText(smart, connected, watch.downloading)
                            !localTracking -> stringResource(Res.string.smart_downloads_needs_local_tracking)
                            else -> stringResource(Res.string.watch_smart_description)
                        },
                    // Without listening history there is nothing to choose from, but it can always be switched off.
                    isEnable = localTracking || on,
                    switch = (on to { viewModel.setSmartDownloads(it, smartCount) }),
                )
                if (on) {
                    SettingItem(
                        title = stringResource(Res.string.smart_downloads_size),
                        subtitle = stringResource(Res.string.watch_smart_count_value, smartCount, sizeText(smartCount * WatchRepository.BYTES_PER_SONG)),
                        onClick = { choosingCount = true },
                    )
                }
            }
        }
        item(key = "watch") {
            SettingGroup(title = stringResource(Res.string.watch)) {
                Box(contentAlignment = Alignment.CenterEnd) {
                    SettingItem(
                        title = stringResource(Res.string.watch_library),
                        subtitle = stringResource(Res.string.watch_library_shown, items.count { it.shown }),
                        onClick = { navController.navigate(WatchLibraryDestination) },
                    )
                    Icon(SimpIcons.ArrowForwardIos, contentDescription = null, modifier = Modifier.padding(end = 16.dp).size(14.dp))
                }
                SettingItem(
                    title = stringResource(Res.string.watch_app_version),
                    subtitle = stringResource(Res.string.watch_app_up_to_date, watch.versionName),
                )
            }
        }
    }

    if (choosingCount) {
        AlertDialog(
            onDismissRequest = { choosingCount = false },
            title = { Text(stringResource(Res.string.smart_downloads_size), style = typo().titleSmall) },
            text = {
                Column {
                    WatchRepository.SMART_COUNTS.forEach { count ->
                        Row(
                            modifier =
                                Modifier.fillMaxWidth().clickable {
                                    viewModel.setSmartDownloads(true, count)
                                    choosingCount = false
                                },
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            RadioButton(selected = count == smartCount, onClick = null, modifier = Modifier.padding(12.dp))
                            Text(
                                stringResource(Res.string.watch_smart_count_value, count, sizeText(count * WatchRepository.BYTES_PER_SONG)),
                                style = typo().bodyMedium,
                            )
                        }
                    }
                }
            },
            confirmButton = {
                TextButton(onClick = { choosingCount = false }) {
                    Text(stringResource(Res.string.cancel), color = LocalContentColor.current)
                }
            },
        )
    }
}

/** How far a download has come, as far as this phone has heard. */
@Composable
private fun progressText(
    item: WatchItemEntity,
    connected: Boolean,
    downloading: Boolean,
): String =
    when {
        item.isReady -> stringResource(Res.string.watch_songs_and_size, item.tracks.size, sizeText(item.readyBytes))
        connected && downloading && item.tracks.isNotEmpty() -> stringResource(Res.string.watch_downloading, item.readyCount, item.tracks.size)
        // Not "waiting": the ones left may be songs YouTube no longer has.
        item.readyCount > 0 -> stringResource(Res.string.watch_partly_downloaded, item.readyCount, item.tracks.size)
        connected -> stringResource(Res.string.watch_waiting_for_wifi)
        else -> stringResource(Res.string.watch_sent_later)
    }

@Composable
private fun RemoveMenu(onRemove: () -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        IconButton(onClick = { open = true }) { Icon(SimpIcons.MoreVert, contentDescription = null) }
        DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
            DropdownMenuItem(
                text = { Text(stringResource(Res.string.watch_remove_download), style = typo().bodyMedium) },
                onClick = {
                    open = false
                    onRemove()
                },
            )
        }
    }
}

@Composable
private fun DeviceHeader(
    name: String,
    state: String,
    artwork: String? = null,
) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 6.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        Box(
            modifier = Modifier.size(92.dp).background(MaterialTheme.colorScheme.surfaceContainerHighest, CircleShape).padding(4.dp),
            contentAlignment = Alignment.Center,
        ) {
            if (artwork == null) {
                Icon(SimpIcons.Watch, contentDescription = null, modifier = Modifier.size(36.dp))
            } else {
                AsyncImage(
                    model = artwork,
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.size(84.dp).clip(CircleShape),
                )
            }
        }
        Column {
            Text(name, style = typo().titleMedium)
            Text(state, style = typo().bodyMedium)
        }
    }
}

@Composable
private fun StorageBar(watch: WatchDeviceEntity) {
    val music = MaterialTheme.colorScheme.primary
    val other = MaterialTheme.colorScheme.outline
    val free = MaterialTheme.colorScheme.surfaceContainerHighest
    Column(Modifier.padding(horizontal = 6.dp).padding(top = 10.dp)) {
        Row(Modifier.fillMaxWidth().height(10.dp).clip(CircleShape), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
            StoragePart(watch.musicBytes, music)
            StoragePart(watch.totalBytes - watch.freeBytes - watch.musicBytes, other)
            StoragePart(watch.freeBytes, free)
        }
        Row(Modifier.padding(top = 8.dp), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
            Legend(music, stringResource(Res.string.watch_music, sizeText(watch.musicBytes)))
            Legend(free, stringResource(Res.string.watch_free, sizeText(watch.freeBytes)))
        }
    }
}

@Composable
private fun RowScope.StoragePart(
    bytes: Long,
    color: Color,
) {
    // A weight has to be above zero.
    Spacer(Modifier.weight(bytes.coerceAtLeast(1).toFloat()).fillMaxHeight().background(color))
}

@Composable
private fun Legend(
    color: Color,
    text: String,
) {
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        Spacer(Modifier.size(8.dp).background(color, CircleShape))
        Text(text, style = typo().bodySmall)
    }
}

@Composable
private fun Installing(install: WatchInstall?) {
    StepsCard {
        Text(stringResource(Res.string.watch_installing, VersionManager.getVersionName()), style = typo().titleMedium)
        Text(stringResource(Res.string.watch_installing_hint), style = typo().bodyMedium, modifier = Modifier.padding(top = 4.dp, bottom = 16.dp))
        if (install is WatchInstall.Sending) {
            LinearProgressIndicator(progress = { install.progress }, modifier = Modifier.fillMaxWidth())
        } else {
            LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
        }
    }
}

@Composable
private fun Notice(
    title: String,
    text: String,
) {
    Column(Modifier.padding(horizontal = 6.dp, vertical = 12.dp)) {
        Text(title, style = typo().titleMedium)
        Text(text, style = typo().bodyMedium, modifier = Modifier.padding(top = 4.dp))
    }
}

/** The settings groups' card, around what belongs to the update. */
@Composable
private fun StepsCard(
    arrangement: Arrangement.Vertical = Arrangement.Top,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(
        Modifier.padding(top = 18.dp).fillMaxWidth().background(settingGroupBackground(), SettingGroupShape).padding(16.dp),
        verticalArrangement = arrangement,
        content = content,
    )
}

/** The watch app is older than this one: download its file, hand it over. */
@Composable
private fun UpdateSteps(
    viewModel: WatchViewModel,
    abi: String,
    onChooseFile: () -> Unit,
) {
    StepsCard(Arrangement.spacedBy(18.dp)) {
        Text(stringResource(Res.string.watch_update_needed), style = typo().titleMedium)
        Step(1, stringResource(Res.string.watch_step_download_version, VersionManager.getVersionName()), stringResource(Res.string.watch_needs_abi, abi)) {
            DownloadLink()
        }
        Step(2, stringResource(Res.string.watch_step_install)) { ChooseFile(viewModel, abi, onChooseFile) }
    }
}

/** A watch without the app. Pairing comes first, since only then is it known which file it takes. */
@Composable
private fun SetUpSteps(
    viewModel: WatchViewModel,
    anyWatch: Boolean,
    onChooseFile: () -> Unit,
) {
    val paired by viewModel.paired.collectAsStateWithLifecycle()
    val pairing by viewModel.pairing.collectAsStateWithLifecycle()
    val network = rememberLocalNetworkPermission()
    var code by rememberSaveable { mutableStateOf("") }
    var networkRefused by rememberSaveable { mutableStateOf(false) }
    val abi = (paired as? WatchPairing.Paired)?.abi

    Column(Modifier.padding(horizontal = 6.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(18.dp)) {
        if (!anyWatch) Text(stringResource(Res.string.watch_connect_first), style = typo().bodyMedium)
        Step(1, stringResource(Res.string.watch_step_developer), stringResource(Res.string.watch_step_developer_hint))
        Step(2, stringResource(Res.string.watch_step_debugging), stringResource(Res.string.watch_step_debugging_hint))
        Step(3, stringResource(Res.string.watch_step_code), if (abi != null) stringResource(Res.string.watch_step_paired) else null) {
            if (abi == null) {
                val problem =
                    when {
                        networkRefused -> stringResource(Res.string.local_network_denied)
                        paired is WatchPairing.WrongCode -> stringResource(Res.string.watch_code_wrong)
                        paired is WatchPairing.NotFound -> stringResource(Res.string.watch_code_not_found)
                        paired is WatchPairing.NoConnection -> stringResource(Res.string.watch_code_no_connection)
                        else -> null
                    }
                CodeField(
                    code = code,
                    onCodeChange = { typed ->
                        code = typed.filter { it.isDigit() }.take(CODE_LENGTH)
                        if (code.length == CODE_LENGTH) {
                            network.requestForDiscovery { allowed ->
                                networkRefused = !allowed
                                if (allowed) viewModel.pair(code)
                                // The watch shows a new code next time.
                                code = ""
                            }
                        }
                    },
                    enabled = !pairing,
                )
                if (problem != null) Text(problem, style = typo().bodySmall, modifier = Modifier.padding(top = 8.dp))
                if (pairing) LinearProgressIndicator(Modifier.fillMaxWidth().padding(top = 8.dp))
            }
        }
        // Neither means anything before the watch has said which file it takes.
        Column(Modifier.alpha(if (abi == null) 0.4f else 1f), verticalArrangement = Arrangement.spacedBy(18.dp)) {
            Step(4, stringResource(Res.string.watch_step_download), abi?.let { stringResource(Res.string.watch_needs_abi, it) }) {
                DownloadLink(enabled = abi != null)
            }
            Step(5, stringResource(Res.string.watch_step_install)) { ChooseFile(viewModel, abi, onChooseFile) }
        }
    }
}

/** The six digits the watch shows, one box each; the field itself is drawn over them, unseen. */
@Composable
private fun CodeField(
    code: String,
    onCodeChange: (String) -> Unit,
    enabled: Boolean,
) {
    BasicTextField(
        value = code,
        onValueChange = onCodeChange,
        enabled = enabled,
        singleLine = true,
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.NumberPassword),
        decorationBox = { field ->
            Box {
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    repeat(CODE_LENGTH) { index ->
                        val next = enabled && index == code.length
                        Box(
                            modifier =
                                Modifier
                                    .size(width = 36.dp, height = 46.dp)
                                    .background(MaterialTheme.colorScheme.surfaceContainerHigh, RoundedCornerShape(10.dp))
                                    .then(if (next) Modifier.border(2.dp, MaterialTheme.colorScheme.primary, RoundedCornerShape(10.dp)) else Modifier),
                            contentAlignment = Alignment.Center,
                        ) { Text(code.getOrNull(index)?.toString().orEmpty(), style = typo().titleMedium) }
                    }
                }
                Box(Modifier.matchParentSize().alpha(0f)) { field() }
            }
        },
    )
}

@Composable
private fun Step(
    number: Int,
    title: String,
    hint: String? = null,
    content: @Composable () -> Unit = {},
) {
    Row(horizontalArrangement = Arrangement.spacedBy(13.dp)) {
        Box(Modifier.size(26.dp).background(MaterialTheme.colorScheme.secondaryContainer, CircleShape), contentAlignment = Alignment.Center) {
            Text(number.toString(), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSecondaryContainer)
        }
        Column(Modifier.weight(1f).padding(top = 2.dp)) {
            Text(title, style = typo().labelSmall)
            if (hint != null) Text(hint, style = typo().bodySmall, modifier = Modifier.padding(top = 2.dp))
            Box(Modifier.padding(top = 9.dp)) { Column { content() } }
        }
    }
}

@Composable
private fun DownloadLink(enabled: Boolean = true) {
    WideButton(DOWNLOAD_PAGE.removePrefix("https://"), SimpIcons.OpenInNew, onClick = { openUrl(DOWNLOAD_PAGE) }, enabled = enabled, iconAtEnd = true)
}

/** The button that ends both lists, with what went wrong the last time under it. */
@Composable
private fun ChooseFile(
    viewModel: WatchViewModel,
    abi: String?,
    onChooseFile: () -> Unit,
) {
    val refused by viewModel.refused.collectAsStateWithLifecycle()
    val install by viewModel.install.collectAsStateWithLifecycle()
    FilledTonalButton(onClick = onChooseFile, enabled = abi != null, modifier = Modifier.fillMaxWidth()) {
        Text(stringResource(Res.string.watch_choose_file), style = typo().labelSmall, color = LocalContentColor.current)
    }
    val problem =
        when (val apk = refused) {
            is WatchApk.WrongAbi -> stringResource(Res.string.watch_file_wrong_abi, abi.orEmpty())
            is WatchApk.WrongVersion -> stringResource(Res.string.watch_file_wrong_version, apk.versionName, VersionManager.getVersionName())
            is WatchApk.NotTheWatchApp -> stringResource(Res.string.watch_file_not_ours)
            else -> null
        }
    val failed = install as? WatchInstall.Failed
    if (problem != null) {
        Text(problem, style = typo().bodySmall, modifier = Modifier.padding(top = 8.dp))
    } else if (failed != null) {
        Text(stringResource(Res.string.watch_install_failed), style = typo().labelSmall, modifier = Modifier.padding(top = 8.dp))
        // The watch's own words when it gave any: they say more than a guess would.
        Text(failed.message ?: stringResource(Res.string.watch_install_failed_hint), style = typo().bodySmall)
    }
}
