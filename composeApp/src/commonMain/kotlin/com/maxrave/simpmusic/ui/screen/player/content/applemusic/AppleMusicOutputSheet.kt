package com.maxrave.simpmusic.ui.screen.player.content.applemusic

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.systemBars
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.Text
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.data.player.AudioOutput
import com.maxrave.domain.data.player.AudioOutputKind
import com.maxrave.domain.data.player.OutputRef
import com.maxrave.domain.data.player.GenericCastState
import com.maxrave.domain.mediaservice.handler.MediaPlayerHandler
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.expect.ui.DeviceVolumeController
import com.maxrave.simpmusic.expect.ui.rememberCastReceivers
import com.maxrave.simpmusic.expect.ui.rememberDeviceVolumeController
import com.maxrave.simpmusic.expect.ui.rememberSystemRoutePicker
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.component.SheetSurface
import com.maxrave.simpmusic.ui.component.SurfaceDarkColors
import com.maxrave.simpmusic.ui.component.rememberSurfaceDarkColors
import com.maxrave.simpmusic.ui.icon.ArrowForwardIos
import com.maxrave.simpmusic.ui.icon.Check
import com.maxrave.simpmusic.ui.icon.Headphones
import com.maxrave.simpmusic.ui.icon.MusicCast
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.Smartphone
import com.maxrave.simpmusic.ui.icon.Speaker
import com.maxrave.simpmusic.ui.theme.SheetTheme
import com.maxrave.simpmusic.ui.theme.typo
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.koinInject
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.audio_output
import simpmusic.composeapp.generated.resources.audio_output_airplay_bluetooth
import simpmusic.composeapp.generated.resources.audio_output_bluetooth
import simpmusic.composeapp.generated.resources.audio_output_cast
import simpmusic.composeapp.generated.resources.audio_output_hdmi
import simpmusic.composeapp.generated.resources.audio_output_other_devices
import simpmusic.composeapp.generated.resources.audio_output_playing_here
import simpmusic.composeapp.generated.resources.audio_output_system_default
import simpmusic.composeapp.generated.resources.audio_output_usb
import simpmusic.composeapp.generated.resources.audio_output_wired
import com.maxrave.domain.data.model.connect.ConnectStatus
import com.maxrave.domain.repository.ConnectRepository
import com.maxrave.simpmusic.connect.ConnectPlaybackHandler
import com.maxrave.simpmusic.ui.icon.Computer
import simpmusic.composeapp.generated.resources.connect_output_playing
import simpmusic.composeapp.generated.resources.connect_output_section

/**
 * [AppleMusicOutputSheet] wired straight to the player, for the Now Playing styles that only need
 * the output list inside the sheet (Classic and M3 Expressive open it from their headphones button).
 */
@Composable
internal fun AudioOutputSheetHost(
    castState: GenericCastState,
    onDismiss: () -> Unit,
) {
    val player = koinInject<MediaPlayerHandler>().player
    val audioOutputs by player.audioOutputs.collectAsStateWithLifecycle()
    AppleMusicOutputSheet(
        outputs = audioOutputs,
        castState = castState,
        deviceVolumeController = rememberDeviceVolumeController(),
        onSelectOutput = { output -> player.selectAudioOutput(output.id) },
        onRefresh = { player.refreshAudioOutputs() },
        onDismiss = onDismiss,
    )
}

/**
 * Where the sound goes — opened from the headphones half of the action row's capsule.
 *
 * The phone's own outputs and the Cast receivers are one list, the way Apple lists AirPlay speakers
 * beside the iPhone: they answer the same question, so they belong in the same place. Picking a
 * local output while casting ends the Cast session first. Built in the app's own sheet style (the
 * same card, handle and rows as the Now Playing ⋯ sheet), not a new one.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun AppleMusicOutputSheet(
    outputs: List<AudioOutput>,
    castState: GenericCastState,
    deviceVolumeController: DeviceVolumeController?,
    onSelectOutput: (AudioOutput) -> Unit,
    onRefresh: () -> Unit,
    onDismiss: () -> Unit,
) {
    SheetTheme {
        val colors = rememberSurfaceDarkColors()
        val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        val scope = rememberCoroutineScope()
        // A pick is the whole job: the sheet slides away and the caption under the button names the new
        // output. onDismiss runs however the slide ends — waiting for a finished hide is how a sheet gets
        // left parked half-way with no scrim to close it.
        val closeSheet: () -> Unit = { scope.launch { sheetState.hide() }.invokeOnCompletion { onDismiss() } }
        val localDensity = LocalDensity.current
        // Scanning for receivers only while this is open: discovery keeps the radio busy.
        val cast = rememberCastReceivers(discover = true)
        val systemRoutePicker = rememberSystemRoutePicker()
        // Devices coming and going update the list on their own; the system's own route changing does not.
        LaunchedEffect(Unit) { onRefresh() }
        // The other devices of the SimpMusic Connect group are outputs too, as in Spotify's picker.
        val connectPlayback = koinInject<ConnectPlaybackHandler>()
        val connectState by koinInject<ConnectRepository>().state.collectAsStateWithLifecycle()
        val remoteDevice by connectPlayback.remoteDevice.collectAsStateWithLifecycle()

        ModalBottomSheet(
            onDismissRequest = onDismiss,
            sheetState = sheetState,
            containerColor = Color.Transparent,
            contentColor = Color.Transparent,
            dragHandle = null,
            scrimColor = Color.Black.copy(alpha = .5f),
            contentWindowInsets = { WindowInsets(0, 0, 0, 0) },
        ) {
            SheetSurface {
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    Spacer(modifier = Modifier.height(5.dp))
                    Box(
                        modifier =
                            Modifier
                                .width(60.dp)
                                .height(4.dp)
                                .clip(RoundedCornerShape(50))
                                .background(colors.handle),
                    )
                    Spacer(modifier = Modifier.height(5.dp))
                    Text(
                        text = stringResource(Res.string.audio_output),
                        style = typo().labelMedium,
                        color = colors.content,
                        modifier = Modifier.fillMaxWidth().padding(start = 20.dp, end = 20.dp, top = 10.dp, bottom = 6.dp),
                    )
                    outputs.forEach { output ->
                        val playingHere = output.isActive && !castState.isRemote && remoteDevice == null
                        OutputRow(
                            icon = output.icon(),
                            name = output.displayName(),
                            status = if (playingHere) stringResource(Res.string.audio_output_playing_here) else output.kindLabel(),
                            selected = playingHere,
                            colors = colors,
                            onClick = {
                                // Coming back from a receiver: end the Cast session first, or the pick
                                // would route a local player that is not the one playing.
                                if (castState.isRemote) cast.disconnect()
                                // Coming back from another Connect device: its playback moves here.
                                if (remoteDevice != null) connectPlayback.playOn(null)
                                onSelectOutput(output)
                                closeSheet()
                            },
                        )
                    }
                    // iOS only: AirPlay and Bluetooth devices are chosen in the system's own picker.
                    systemRoutePicker?.let { openPicker ->
                        OutputRow(
                            icon = SimpIcons.Speaker,
                            name = stringResource(Res.string.audio_output_other_devices),
                            status = stringResource(Res.string.audio_output_airplay_bluetooth),
                            selected = false,
                            colors = colors,
                            trailing = SimpIcons.ArrowForwardIos,
                            onClick = openPicker,
                        )
                    }
                    if (connectState.status == ConnectStatus.ONLINE && connectState.devices.isNotEmpty()) {
                        HorizontalDivider(
                            modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp),
                            thickness = 1.dp,
                            color = Color.White.copy(alpha = 0.10f),
                        )
                        Text(
                            text = stringResource(Res.string.connect_output_section),
                            style = typo().bodySmall,
                            color = colors.subtitle,
                            modifier = Modifier.fillMaxWidth().padding(start = 32.dp, end = 20.dp, top = 4.dp),
                        )
                        connectState.devices.forEach { device ->
                            val selected = remoteDevice?.id == device.id
                            OutputRow(
                                icon = if (device.platform == "android" || device.platform == "ios") SimpIcons.Smartphone else SimpIcons.Computer,
                                name = device.name,
                                status =
                                    when {
                                        selected -> stringResource(Res.string.connect_output_playing)
                                        device.track != null -> device.track?.let { "${it.title} · ${it.artist}" }
                                        else -> null
                                    },
                                selected = selected,
                                colors = colors,
                                onClick = {
                                    if (castState.isRemote) cast.disconnect()
                                    connectPlayback.playOn(device.id)
                                    closeSheet()
                                },
                            )
                        }
                    }
                    if (cast.receivers.isNotEmpty()) {
                        HorizontalDivider(
                            modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp),
                            thickness = 1.dp,
                            color = Color.White.copy(alpha = 0.10f),
                        )
                        Text(
                            text = stringResource(Res.string.audio_output_cast),
                            style = typo().bodySmall,
                            color = colors.subtitle,
                            modifier = Modifier.fillMaxWidth().padding(start = 32.dp, end = 20.dp, top = 4.dp),
                        )
                        cast.receivers.forEach { receiver ->
                            OutputRow(
                                icon = SimpIcons.MusicCast,
                                name = receiver.name,
                                status = if (receiver.isConnected) stringResource(Res.string.audio_output_playing_here) else null,
                                selected = receiver.isConnected,
                                colors = colors,
                                onClick = { if (!receiver.isConnected) cast.connect(receiver.id) },
                            )
                        }
                    }
                    deviceVolumeController?.let { controller ->
                        HorizontalDivider(
                            modifier = Modifier.padding(horizontal = 20.dp, vertical = 6.dp),
                            thickness = 1.dp,
                            color = Color.White.copy(alpha = 0.10f),
                        )
                        AppleMusicVolumeRow(controller = controller, modifier = Modifier.padding(horizontal = 32.dp, vertical = 16.dp))
                    }
                    Spacer(
                        modifier =
                            Modifier.height(
                                with(localDensity) { WindowInsets.systemBars.getBottom(localDensity).toDp() } + 12.dp,
                            ),
                    )
                }
            }
        }
    }
}

// One output: the ⋯ sheet's ActionButton metrics (48dp icon box, labelSmall), with a status line
// under the name and a tick on the one playing.
@Composable
private fun OutputRow(
    icon: ImageVector,
    name: String,
    status: String?,
    selected: Boolean,
    colors: SurfaceDarkColors,
    trailing: ImageVector? = null,
    onClick: () -> Unit,
) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .height(60.dp)
                .clickable(onClick = onClick)
                .padding(horizontal = 20.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(modifier = Modifier.size(48.dp), contentAlignment = Alignment.Center) {
            Icon(imageVector = icon, contentDescription = null, tint = colors.content, modifier = Modifier.size(24.dp))
        }
        Column(modifier = Modifier.weight(1f).padding(start = 10.dp)) {
            Text(text = name, style = typo().labelSmall, color = colors.content, maxLines = 1, overflow = TextOverflow.Ellipsis)
            if (status != null) {
                Text(text = status, style = typo().bodySmall, color = colors.subtitle, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        AnimatedVisibility(visible = selected, enter = fadeIn() + scaleIn(), exit = fadeOut() + scaleOut()) {
            Icon(imageVector = SimpIcons.Check, contentDescription = null, tint = colors.content, modifier = Modifier.size(24.dp))
        }
        trailing?.let {
            Icon(imageVector = it, contentDescription = null, tint = colors.subtitle, modifier = Modifier.size(18.dp))
        }
    }
}

/**
 * What to call an output. A backend leaves the name blank when all it has is meaningless — the
 * desktop's "auto", or a wire reporting the phone's own model — and the kind names it instead.
 */
@Composable
internal fun AudioOutput.displayName(): String = outputName(name, kind)

@Composable
internal fun OutputRef.displayName(): String = outputName(name, kind)

@Composable
private fun outputName(
    name: String,
    kind: AudioOutputKind,
): String =
    name.ifBlank {
        when (kind) {
            AudioOutputKind.DEVICE_SPEAKER -> stringResource(Res.string.audio_output_system_default)
            AudioOutputKind.WIRED -> stringResource(Res.string.audio_output_wired)
            AudioOutputKind.BLUETOOTH -> stringResource(Res.string.audio_output_bluetooth)
            AudioOutputKind.USB -> stringResource(Res.string.audio_output_usb)
            AudioOutputKind.HDMI -> stringResource(Res.string.audio_output_hdmi)
            AudioOutputKind.OTHER -> stringResource(Res.string.audio_output_system_default)
        }
    }

// The second line under a device that is not playing: what kind of connection it is, when the name
// alone does not say so.
@Composable
private fun AudioOutput.kindLabel(): String? =
    when (kind) {
        AudioOutputKind.BLUETOOTH -> stringResource(Res.string.audio_output_bluetooth)
        AudioOutputKind.USB -> if (name.isNotBlank()) stringResource(Res.string.audio_output_usb) else null
        AudioOutputKind.HDMI -> if (name.isNotBlank()) stringResource(Res.string.audio_output_hdmi) else null
        else -> null
    }

private fun AudioOutput.icon(): ImageVector =
    when (kind) {
        // The phone's own speaker on Android; the system default on desktop, which is a computer.
        AudioOutputKind.DEVICE_SPEAKER -> if (getPlatform() == Platform.Android || getPlatform() == Platform.iOS) SimpIcons.Smartphone else SimpIcons.Speaker
        AudioOutputKind.WIRED, AudioOutputKind.BLUETOOTH, AudioOutputKind.USB -> SimpIcons.Headphones
        AudioOutputKind.HDMI, AudioOutputKind.OTHER -> SimpIcons.Speaker
    }
