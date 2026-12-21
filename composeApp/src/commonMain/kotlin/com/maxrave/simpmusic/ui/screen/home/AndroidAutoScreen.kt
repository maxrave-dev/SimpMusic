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

package com.maxrave.simpmusic.ui.screen.home

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.domain.data.entities.CarPinSource
import com.maxrave.domain.data.entities.CarPinnedPlaylistEntity
import com.maxrave.domain.manager.CarPrefs
import com.maxrave.domain.repository.CarLightDevice
import com.maxrave.domain.repository.CarLightStatus
import com.maxrave.domain.repository.CarRepository
import com.maxrave.simpmusic.expect.ui.DesktopMiniPlayerClearance
import com.maxrave.simpmusic.expect.ui.VerticalScrollBar
import com.maxrave.simpmusic.expect.ui.rememberBluetoothPermission
import com.maxrave.simpmusic.extension.barBlurStyle
import com.maxrave.simpmusic.ui.component.EndOfPage
import com.maxrave.simpmusic.ui.component.SettingGroup
import com.maxrave.simpmusic.ui.component.SettingItem
import com.maxrave.simpmusic.ui.icon.Check
import com.maxrave.simpmusic.ui.icon.KeyboardDoubleArrowUp
import com.maxrave.simpmusic.ui.icon.PushPin
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.AndroidAutoViewModel
import dev.chrisbanes.haze.HazeInput
import dev.chrisbanes.haze.blur.hazeBlur
import dev.chrisbanes.haze.hazeSource
import dev.chrisbanes.haze.rememberHazeState
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.android_auto
import simpmusic.composeapp.generated.resources.android_auto_add_pin
import simpmusic.composeapp.generated.resources.android_auto_car_screen
import simpmusic.composeapp.generated.resources.android_auto_pinned
import simpmusic.composeapp.generated.resources.android_auto_pinned_count
import simpmusic.composeapp.generated.resources.android_auto_quick_add
import simpmusic.composeapp.generated.resources.android_auto_quick_add_none
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.car_lights
import simpmusic.composeapp.generated.resources.car_lights_auto_connect
import simpmusic.composeapp.generated.resources.car_lights_auto_connect_info
import simpmusic.composeapp.generated.resources.car_lights_enable
import simpmusic.composeapp.generated.resources.car_lights_enable_info
import simpmusic.composeapp.generated.resources.car_lights_forget
import simpmusic.composeapp.generated.resources.car_lights_bluetooth_off
import simpmusic.composeapp.generated.resources.car_lights_bluetooth_off_info
import simpmusic.composeapp.generated.resources.car_lights_location_off
import simpmusic.composeapp.generated.resources.car_lights_location_off_info
import simpmusic.composeapp.generated.resources.car_lights_no_devices
import simpmusic.composeapp.generated.resources.car_lights_permission_needed
import simpmusic.composeapp.generated.resources.car_lights_role_off
import simpmusic.composeapp.generated.resources.car_lights_role_primary
import simpmusic.composeapp.generated.resources.car_lights_role_secondary
import simpmusic.composeapp.generated.resources.car_lights_search
import simpmusic.composeapp.generated.resources.car_lights_search_info
import simpmusic.composeapp.generated.resources.car_lights_searching
import simpmusic.composeapp.generated.resources.car_lights_status
import simpmusic.composeapp.generated.resources.car_lights_status_connected
import simpmusic.composeapp.generated.resources.car_lights_status_connecting
import simpmusic.composeapp.generated.resources.car_lights_status_off
import simpmusic.composeapp.generated.resources.car_lights_status_waiting
import simpmusic.composeapp.generated.resources.car_lights_zone_all
import simpmusic.composeapp.generated.resources.car_lights_zone_central
import simpmusic.composeapp.generated.resources.car_lights_zone_doors
import simpmusic.composeapp.generated.resources.car_lights_zone_rear
import simpmusic.composeapp.generated.resources.downloaded
import simpmusic.composeapp.generated.resources.favorite
import simpmusic.composeapp.generated.resources.most_played

/**
 * Android Auto, one page opened from a row in Settings as Media quality is: playlists pinned to the
 * car's Home tab, the playlist the car's Quick add fills, and the car lights.
 */
@Composable
fun AndroidAutoScreen(
    innerPadding: PaddingValues,
    navController: NavController,
    viewModel: AndroidAutoViewModel = koinViewModel(),
) {
    val pinned by viewModel.pinned.collectAsStateWithLifecycle()
    val localPlaylists by viewModel.localPlaylists.collectAsStateWithLifecycle()
    val savedPlaylists by viewModel.savedPlaylists.collectAsStateWithLifecycle()
    val quickAdd by viewModel.quickAddPlaylist.collectAsStateWithLifecycle()
    var showPinPicker by rememberSaveable { mutableStateOf(false) }
    var showQuickAddPicker by rememberSaveable { mutableStateOf(false) }

    val title = stringResource(Res.string.android_auto)
    val listState = rememberLazyListState()
    val hazeState = rememberHazeState()
    val showPinnedBar by remember { derivedStateOf { listState.firstVisibleItemIndex > 0 } }
    val listSidePadding = 16.dp
    val autoTitles =
        mapOf(
            CarPinSource.FAVORITE to stringResource(Res.string.favorite),
            CarPinSource.DOWNLOADED to stringResource(Res.string.downloaded),
            CarPinSource.MOST_PLAYED to stringResource(Res.string.most_played),
        )

    Box(Modifier.fillMaxSize()) {
        LazyColumn(
            state = listState,
            contentPadding = innerPadding,
            modifier = Modifier.padding(horizontal = listSidePadding).hazeSource(hazeState),
        ) {
            item(key = "top") {
                SettingTopBar(
                    onBack = { navController.navigateUp() },
                    title = title,
                    windowInsets = WindowInsets(0),
                    modifier =
                        Modifier.layout { measurable, constraints ->
                            val bleed = listSidePadding.roundToPx()
                            val width = constraints.maxWidth + 2 * bleed
                            val placeable = measurable.measure(constraints.copy(minWidth = width, maxWidth = width))
                            layout(constraints.maxWidth, placeable.height) { placeable.place(-bleed, 0) }
                        },
                )
            }
            item(key = "car_screen") {
                SettingGroup(title = stringResource(Res.string.android_auto_car_screen)) {
                    SettingItem(
                        title = stringResource(Res.string.android_auto_quick_add),
                        subtitle =
                            localPlaylists.firstOrNull { it.id == quickAdd }?.title
                                ?: stringResource(Res.string.android_auto_quick_add_none),
                        onClick = { showQuickAddPicker = true },
                    )
                }
            }
            item(key = "pinned") {
                SettingGroup(title = stringResource(Res.string.android_auto_pinned)) {
                    pinned.forEachIndexed { index, pin ->
                        PinRow(
                            title = pin.title,
                            onMoveUp = if (index > 0) ({ viewModel.movePin(index, index - 1) }) else null,
                            onUnpin = { viewModel.togglePin(pin) },
                        )
                    }
                    SettingItem(
                        title = stringResource(Res.string.android_auto_add_pin),
                        subtitle = stringResource(Res.string.android_auto_pinned_count, pinned.size, CarRepository.MAX_PINNED),
                        onClick = { showPinPicker = true },
                    )
                }
            }
            viewModel.carLights?.let { carLights ->
                item(key = "car_lights") { CarLightsGroup(viewModel, carLights) }
            }
            item(key = "end") { EndOfPage() }
        }
        VerticalScrollBar(
            scrollState = listState,
            modifier = Modifier.padding(top = innerPadding.calculateTopPadding(), bottom = DesktopMiniPlayerClearance),
        )
        val barTint = MaterialTheme.colorScheme.background
        AnimatedVisibility(
            visible = showPinnedBar,
            enter = fadeIn() + slideInVertically(),
            exit = fadeOut() + slideOutVertically(),
        ) {
            SettingTopBar(
                onBack = { navController.navigateUp() },
                title = title,
                modifier = Modifier.hazeBlur(HazeInput.Sources(hazeState), barBlurStyle(barTint, 0.3f)),
            )
        }
    }

    if (showPinPicker) {
        val candidates =
            autoTitles.map { (source, name) -> AndroidAutoViewModel.autoPin(source, name) } +
                localPlaylists.map(AndroidAutoViewModel::localPin) +
                savedPlaylists.map(AndroidAutoViewModel::savedPin)
        PickerDialog(
            title = stringResource(Res.string.android_auto_add_pin),
            items = candidates,
            label = { it.title },
            selected = { candidate -> pinned.any { it.pinKey == candidate.pinKey } },
            // Unpinning always works; pinning stops at ten.
            enabled = { candidate -> pinned.any { it.pinKey == candidate.pinKey } || pinned.size < CarRepository.MAX_PINNED },
            onPick = { viewModel.togglePin(it) },
            onDismiss = { showPinPicker = false },
        )
    }
    if (showQuickAddPicker) {
        PickerDialog(
            title = stringResource(Res.string.android_auto_quick_add),
            items = localPlaylists,
            label = { it.title },
            selected = { it.id == quickAdd },
            onPick = {
                viewModel.setQuickAddPlaylist(it.id)
                showQuickAddPicker = false
            },
            onDismiss = { showQuickAddPicker = false },
        )
    }
}

@Composable
private fun PinRow(
    title: String,
    onMoveUp: (() -> Unit)?,
    onUnpin: () -> Unit,
) {
    Row(
        modifier = Modifier.fillMaxWidth().heightIn(min = 56.dp).padding(start = 16.dp, end = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = title, style = typo().labelSmall, maxLines = 1, modifier = Modifier.weight(1f))
        if (onMoveUp != null) {
            IconButton(onClick = onMoveUp) { Icon(SimpIcons.KeyboardDoubleArrowUp, contentDescription = null) }
        }
        IconButton(onClick = onUnpin) { Icon(SimpIcons.PushPin, contentDescription = null, tint = MaterialTheme.colorScheme.primary) }
    }
}

@Composable
private fun <T> PickerDialog(
    title: String,
    items: List<T>,
    label: (T) -> String,
    selected: (T) -> Boolean,
    enabled: (T) -> Boolean = { true },
    onPick: (T) -> Unit,
    onDismiss: () -> Unit,
) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title, style = typo().titleSmall) },
        text = {
            LazyColumn {
                items(items) { item ->
                    Row(
                        modifier =
                            Modifier
                                .fillMaxWidth()
                                .clickable(enabled = enabled(item)) { onPick(item) }
                                .padding(vertical = 12.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text(label(item), style = typo().bodyMedium, maxLines = 1, modifier = Modifier.weight(1f))
                        if (selected(item)) Icon(SimpIcons.Check, contentDescription = null, tint = MaterialTheme.colorScheme.primary)
                    }
                }
            }
        },
        confirmButton = { TextButton(onClick = onDismiss) { Text(stringResource(Res.string.cancel)) } },
    )
}

@Composable
private fun CarLightsGroup(
    viewModel: AndroidAutoViewModel,
    carLights: com.maxrave.domain.repository.CarLightsRepository,
) {
    val enabled by viewModel.lightsEnabled.collectAsStateWithLifecycle()
    val autoConnect by viewModel.lightsAutoConnect.collectAsStateWithLifecycle()
    val zones by viewModel.zones.collectAsStateWithLifecycle()
    val savedLight by viewModel.savedLight.collectAsStateWithLifecycle()
    val status by carLights.status.collectAsStateWithLifecycle()
    val devices by carLights.devices.collectAsStateWithLifecycle()
    val scanning by carLights.scanning.collectAsStateWithLifecycle()
    val permission = rememberBluetoothPermission()
    var showScan by rememberSaveable { mutableStateOf(false) }
    var showSearchHelp by rememberSaveable { mutableStateOf(false) }
    var zonePicker by rememberSaveable { mutableStateOf<String?>(null) }
    var permissionDenied by remember { mutableStateOf(false) }
    // Plain controllers (MELK-O…) light one zone, driven by the central role.
    val singleZone = savedLight?.let { com.maxrave.domain.repository.isSingleZoneCarLight(it) } == true

    SettingGroup(title = stringResource(Res.string.car_lights)) {
        SettingItem(
            title = stringResource(Res.string.car_lights_enable),
            subtitle = stringResource(if (permissionDenied) Res.string.car_lights_permission_needed else Res.string.car_lights_enable_info),
            switch = (
                enabled to { on: Boolean ->
                    if (!on) {
                        viewModel.setLightsEnabled(false)
                    } else {
                        permission.request { granted ->
                            permissionDenied = !granted
                            if (granted) viewModel.setLightsEnabled(true)
                        }
                    }
                }
            ),
        )
        SettingItem(
            title = stringResource(Res.string.car_lights_auto_connect),
            subtitle = stringResource(Res.string.car_lights_auto_connect_info),
            switch = (autoConnect to { viewModel.setLightsAutoConnect(it) }),
            isEnable = enabled,
        )
        SettingItem(
            title = stringResource(Res.string.car_lights_status),
            subtitle =
                when (val s = status) {
                    CarLightStatus.Off, CarLightStatus.NeedsBluetooth -> stringResource(Res.string.car_lights_status_off)
                    CarLightStatus.LocationOff -> stringResource(Res.string.car_lights_location_off)
                    is CarLightStatus.Waiting -> stringResource(Res.string.car_lights_status_waiting, s.name)
                    is CarLightStatus.Connecting -> stringResource(Res.string.car_lights_status_connecting, s.name)
                    is CarLightStatus.Connected -> stringResource(Res.string.car_lights_status_connected, s.name)
                },
            isEnable = enabled,
        )
        val zoneRows =
            if (singleZone) {
                listOf(CarPrefs.LIGHTS_ZONE_CENTRAL to Res.string.car_lights_zone_all)
            } else {
                listOf(
                    CarPrefs.LIGHTS_ZONE_CENTRAL to Res.string.car_lights_zone_central,
                    CarPrefs.LIGHTS_ZONE_DOORS to Res.string.car_lights_zone_doors,
                    CarPrefs.LIGHTS_ZONE_REAR to Res.string.car_lights_zone_rear,
                )
            }
        zoneRows.forEach { (key, name) ->
            val role =
                when (key) {
                    CarPrefs.LIGHTS_ZONE_CENTRAL -> zones.first
                    CarPrefs.LIGHTS_ZONE_DOORS -> zones.second
                    else -> zones.third
                }
            SettingItem(
                title = stringResource(name),
                subtitle = stringResource(roleLabel(role)),
                onClick = { zonePicker = key },
                isEnable = enabled,
            )
        }
        SettingItem(
            title = stringResource(Res.string.car_lights_search),
            subtitle = stringResource(Res.string.car_lights_search_info),
            onClick = {
                permission.request { granted ->
                    permissionDenied = !granted
                    if (granted) {
                        carLights.refresh()
                        // Bluetooth off, or Location off on Android 8-11: the scan would find nothing.
                        val blocked = carLights.bluetoothBlocksScan() || carLights.locationBlocksScan()
                        showSearchHelp = blocked
                        showScan = !blocked
                    }
                }
            },
            isEnable = enabled,
        )
        // One row for the blocker in the way now; the status checks Bluetooth before Location.
        if (showSearchHelp && status == CarLightStatus.NeedsBluetooth) {
            SettingItem(
                title = stringResource(Res.string.car_lights_bluetooth_off),
                subtitle = stringResource(Res.string.car_lights_bluetooth_off_info),
                onClick = { carLights.openBluetoothSettings() },
            )
        }
        if (showSearchHelp && status == CarLightStatus.LocationOff) {
            SettingItem(
                title = stringResource(Res.string.car_lights_location_off),
                subtitle = stringResource(Res.string.car_lights_location_off_info),
                onClick = {
                    carLights.openLocationSettings()
                    carLights.refresh()
                },
            )
        }
        if (savedLight != null) {
            SettingItem(
                title = stringResource(Res.string.car_lights_forget),
                subtitle = savedLight.orEmpty(),
                onClick = { carLights.forget() },
            )
        }
    }

    if (showScan) {
        DisposableEffect(Unit) {
            carLights.startScan()
            onDispose { carLights.stopScan() }
        }
        PickerDialog(
            title =
                stringResource(
                    when {
                        scanning -> Res.string.car_lights_searching
                        devices.isEmpty() -> Res.string.car_lights_no_devices
                        else -> Res.string.car_lights_search
                    },
                ),
            items = devices,
            label = { "${it.name} · ${it.rssi} dBm" },
            selected = { it.name == savedLight },
            onPick = { device: CarLightDevice ->
                carLights.connect(device)
                showScan = false
            },
            onDismiss = { showScan = false },
        )
    }
    val roleNames =
        mapOf(
            CarPrefs.ROLE_PRIMARY to stringResource(Res.string.car_lights_role_primary),
            CarPrefs.ROLE_SECONDARY to stringResource(Res.string.car_lights_role_secondary),
            CarPrefs.ROLE_OFF to stringResource(Res.string.car_lights_role_off),
        )
    zonePicker?.let { key ->
        PickerDialog(
            title = stringResource(Res.string.car_lights),
            items = listOf(CarPrefs.ROLE_PRIMARY, CarPrefs.ROLE_SECONDARY, CarPrefs.ROLE_OFF),
            label = { role -> roleNames.getValue(role) },
            selected = { role ->
                role ==
                    when (key) {
                        CarPrefs.LIGHTS_ZONE_CENTRAL -> zones.first
                        CarPrefs.LIGHTS_ZONE_DOORS -> zones.second
                        else -> zones.third
                    }
            },
            onPick = { role ->
                viewModel.setZoneRole(key, role)
                zonePicker = null
            },
            onDismiss = { zonePicker = null },
        )
    }
}

private fun roleLabel(role: String): StringResource =
    when (role) {
        CarPrefs.ROLE_PRIMARY -> Res.string.car_lights_role_primary
        CarPrefs.ROLE_SECONDARY -> Res.string.car_lights_role_secondary
        else -> Res.string.car_lights_role_off
    }
