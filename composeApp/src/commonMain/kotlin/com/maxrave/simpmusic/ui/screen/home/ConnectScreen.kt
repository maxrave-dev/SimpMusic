package com.maxrave.simpmusic.ui.screen.home

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBars
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import coil3.compose.AsyncImage
import com.maxrave.domain.data.model.connect.ConnectCommand
import com.maxrave.domain.data.model.connect.ConnectDevice
import com.maxrave.domain.data.model.connect.ConnectState
import com.maxrave.domain.data.model.connect.ConnectStatus
import com.maxrave.simpmusic.ui.icon.ArrowBackIosNew
import com.maxrave.simpmusic.ui.icon.Computer
import com.maxrave.simpmusic.ui.icon.ContentCopy
import com.maxrave.simpmusic.ui.icon.Edit
import com.maxrave.simpmusic.ui.icon.Pause
import com.maxrave.simpmusic.ui.icon.PlayArrow
import com.maxrave.simpmusic.ui.icon.QueueMusic
import com.maxrave.simpmusic.ui.icon.Refresh
import com.maxrave.simpmusic.ui.icon.Repeat
import com.maxrave.simpmusic.ui.icon.RepeatOne
import com.maxrave.simpmusic.ui.icon.Shuffle
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.icon.SkipNext
import com.maxrave.simpmusic.ui.icon.SkipPrevious
import com.maxrave.simpmusic.ui.icon.Smartphone
import com.maxrave.simpmusic.ui.icon.VolumeUp
import com.maxrave.simpmusic.viewModel.ConnectViewModel
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.connect_cancel
import simpmusic.composeapp.generated.resources.connect_code_desc
import simpmusic.composeapp.generated.resources.connect_code_hint
import simpmusic.composeapp.generated.resources.connect_code_label
import simpmusic.composeapp.generated.resources.connect_create
import simpmusic.composeapp.generated.resources.connect_device_name
import simpmusic.composeapp.generated.resources.connect_have_code
import simpmusic.composeapp.generated.resources.connect_intro
import simpmusic.composeapp.generated.resources.connect_invalid_code
import simpmusic.composeapp.generated.resources.connect_join
import simpmusic.composeapp.generated.resources.connect_leave
import simpmusic.composeapp.generated.resources.connect_no_devices
import simpmusic.composeapp.generated.resources.connect_nothing_playing
import simpmusic.composeapp.generated.resources.connect_play_here
import simpmusic.composeapp.generated.resources.connect_queue
import simpmusic.composeapp.generated.resources.connect_rename
import simpmusic.composeapp.generated.resources.connect_save
import simpmusic.composeapp.generated.resources.connect_server
import simpmusic.composeapp.generated.resources.connect_status_connecting
import simpmusic.composeapp.generated.resources.connect_status_no_server
import simpmusic.composeapp.generated.resources.connect_status_online
import simpmusic.composeapp.generated.resources.connect_this_device
import simpmusic.composeapp.generated.resources.connect_title
import simpmusic.composeapp.generated.resources.connect_transfer_to

/**
 * SimpMusic Connect's Devices page: link this device, see the others, drive them, move playback.
 */
@Composable
fun ConnectScreen(
    navController: NavController,
    innerPadding: PaddingValues,
    viewModel: ConnectViewModel = koinViewModel(),
) {
    val state by viewModel.state.collectAsStateWithLifecycle()
    val now by viewModel.now.collectAsStateWithLifecycle()
    val hasLocalPlayback by viewModel.hasLocalPlayback.collectAsStateWithLifecycle()
    val codeError by viewModel.codeError.collectAsStateWithLifecycle()

    var renaming by remember { mutableStateOf(false) }
    var editingServer by remember { mutableStateOf(false) }

    Column(
        Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.background)
            .windowInsetsPadding(WindowInsets.statusBars),
    ) {
        Row(
            Modifier.fillMaxWidth().padding(horizontal = 8.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = { navController.navigateUp() }) {
                Icon(SimpIcons.ArrowBackIosNew, contentDescription = null)
            }
            Text(
                stringResource(Res.string.connect_title),
                style = MaterialTheme.typography.titleLarge,
                modifier = Modifier.weight(1f),
            )
            if (state.status != ConnectStatus.OFF) {
                IconButton(onClick = viewModel::refresh) { Icon(SimpIcons.Refresh, contentDescription = null) }
            }
        }

        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding =
                PaddingValues(
                    start = 16.dp,
                    end = 16.dp,
                    top = 8.dp,
                    bottom = innerPadding.calculateBottomPadding() + 96.dp,
                ),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            if (state.status == ConnectStatus.OFF) {
                item {
                    SetupCard(
                        codeError = codeError,
                        onCreate = viewModel::createGroup,
                        onJoin = viewModel::joinGroup,
                        onTyping = viewModel::clearCodeError,
                    )
                }
                return@LazyColumn
            }

            item {
                ThisDeviceCard(
                    state = state,
                    hasLocalPlayback = hasLocalPlayback,
                    onRename = { renaming = true },
                    onEditServer = { editingServer = true },
                    onTransfer = { target -> viewModel.transfer(state.selfId, target) },
                )
            }

            if (state.devices.isEmpty()) {
                item {
                    Text(
                        stringResource(Res.string.connect_no_devices),
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        modifier = Modifier.padding(8.dp),
                    )
                }
            }

            items(state.devices, key = { it.id }) { device ->
                DeviceCard(
                    device = device,
                    now = now,
                    onCommand = { viewModel.command(device.id, it) },
                    onPlayHere = { viewModel.transfer(device.id, state.selfId) },
                )
            }

            item {
                TextButton(onClick = viewModel::leaveGroup, modifier = Modifier.padding(top = 8.dp)) {
                    Text(stringResource(Res.string.connect_leave), color = MaterialTheme.colorScheme.error)
                }
            }
        }
    }

    if (renaming) {
        TextDialog(
            title = stringResource(Res.string.connect_device_name),
            initial = state.selfName,
            onDismiss = { renaming = false },
            onSave = {
                viewModel.rename(it)
                renaming = false
            },
        )
    }
    if (editingServer) {
        TextDialog(
            title = stringResource(Res.string.connect_server),
            initial = state.serverUrl,
            placeholder = "wss://simpmusic-connect-relay.<nome>.workers.dev",
            onDismiss = { editingServer = false },
            onSave = {
                viewModel.setServer(it)
                editingServer = false
            },
        )
    }
}

@Composable
private fun SetupCard(
    codeError: Boolean,
    onCreate: () -> Unit,
    onJoin: (String) -> Unit,
    onTyping: () -> Unit,
) {
    var code by remember { mutableStateOf("") }
    var joining by remember { mutableStateOf(false) }
    Card(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(16.dp)) {
            Text(stringResource(Res.string.connect_intro), style = MaterialTheme.typography.bodyLarge)
            Button(onClick = onCreate, modifier = Modifier.fillMaxWidth()) {
                Text(stringResource(Res.string.connect_create))
            }
            if (!joining) {
                OutlinedButton(onClick = { joining = true }, modifier = Modifier.fillMaxWidth()) {
                    Text(stringResource(Res.string.connect_have_code))
                }
            } else {
                OutlinedTextField(
                    value = code,
                    onValueChange = {
                        code = it.uppercase().take(19)
                        onTyping()
                    },
                    label = { Text(stringResource(Res.string.connect_code_hint)) },
                    placeholder = { Text("ABCD-EFGH-JKMN-PQRS") },
                    isError = codeError,
                    supportingText = { if (codeError) Text(stringResource(Res.string.connect_invalid_code)) },
                    singleLine = true,
                    textStyle = MaterialTheme.typography.bodyLarge.copy(fontFamily = FontFamily.Monospace),
                    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Characters),
                    modifier = Modifier.fillMaxWidth(),
                )
                FilledTonalButton(onClick = { onJoin(code) }, modifier = Modifier.fillMaxWidth()) {
                    Text(stringResource(Res.string.connect_join))
                }
            }
        }
    }
}

@Composable
private fun ThisDeviceCard(
    state: ConnectState,
    hasLocalPlayback: Boolean,
    onRename: () -> Unit,
    onEditServer: () -> Unit,
    onTransfer: (String) -> Unit,
) {
    val clipboard = LocalClipboardManager.current
    Card(
        Modifier.fillMaxWidth(),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.secondaryContainer),
    ) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            Text(
                stringResource(Res.string.connect_this_device),
                style = MaterialTheme.typography.labelLarge,
                color = MaterialTheme.colorScheme.onSecondaryContainer,
            )
            Row(verticalAlignment = Alignment.CenterVertically) {
                Text(
                    state.selfName,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.Bold,
                    modifier = Modifier.weight(1f),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                IconButton(onClick = onRename) {
                    Icon(SimpIcons.Edit, contentDescription = stringResource(Res.string.connect_rename))
                }
            }
            val statusText =
                when (state.status) {
                    ConnectStatus.ONLINE -> stringResource(Res.string.connect_status_online)
                    ConnectStatus.NO_SERVER -> stringResource(Res.string.connect_status_no_server)
                    else -> stringResource(Res.string.connect_status_connecting)
                }
            Text(
                statusText,
                style = MaterialTheme.typography.bodyMedium,
                color =
                    if (state.status == ConnectStatus.ONLINE) {
                        MaterialTheme.colorScheme.primary
                    } else {
                        MaterialTheme.colorScheme.error
                    },
                modifier = Modifier.clickable(onClick = onEditServer),
            )

            state.code?.let { code ->
                HorizontalDivider()
                Text(stringResource(Res.string.connect_code_label), style = MaterialTheme.typography.labelLarge)
                Row(verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        code,
                        style = MaterialTheme.typography.titleLarge.copy(fontFamily = FontFamily.Monospace),
                        modifier = Modifier.weight(1f),
                    )
                    IconButton(onClick = { clipboard.setText(AnnotatedString(code)) }) {
                        Icon(SimpIcons.ContentCopy, contentDescription = null)
                    }
                }
                Text(
                    stringResource(Res.string.connect_code_desc),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }

            TextButton(onClick = onEditServer, contentPadding = PaddingValues(0.dp)) {
                Text(
                    stringResource(Res.string.connect_server) + ": " + state.serverUrl.ifBlank { "—" },
                    style = MaterialTheme.typography.bodySmall,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
        }
    }
}

@Composable
private fun DeviceCard(
    device: ConnectDevice,
    now: Long,
    onCommand: (ConnectCommand) -> Unit,
    onPlayHere: () -> Unit,
) {
    Card(Modifier.fillMaxWidth()) {
        Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Icon(
                    device.icon(),
                    contentDescription = null,
                    tint = if (device.isPlaying) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                )
                Spacer(Modifier.size(10.dp))
                Text(
                    device.name,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.Bold,
                    color = if (device.isPlaying) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface,
                    modifier = Modifier.weight(1f),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (device.track != null) {
                    FilledTonalButton(onClick = onPlayHere) { Text(stringResource(Res.string.connect_play_here)) }
                }
            }

            val track = device.track
            if (track == null) {
                Text(
                    stringResource(Res.string.connect_nothing_playing),
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                return@Column
            }

            Row(verticalAlignment = Alignment.CenterVertically) {
                AsyncImage(
                    model = track.thumbnail,
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier.size(56.dp).clip(RoundedCornerShape(8.dp)),
                )
                Spacer(Modifier.size(12.dp))
                Column(Modifier.weight(1f)) {
                    Text(track.title, style = MaterialTheme.typography.bodyLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(
                        track.artist,
                        style = MaterialTheme.typography.bodyMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}

@Composable
private fun TextDialog(
    title: String,
    initial: String,
    placeholder: String? = null,
    onDismiss: () -> Unit,
    onSave: (String) -> Unit,
) {
    var text by remember { mutableStateOf(initial) }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title) },
        text = {
            OutlinedTextField(
                value = text,
                onValueChange = { text = it },
                singleLine = true,
                placeholder = { placeholder?.let { Text(it, maxLines = 1, overflow = TextOverflow.Ellipsis) } },
                modifier = Modifier.widthIn(min = 280.dp),
            )
        },
        confirmButton = { TextButton(onClick = { onSave(text) }) { Text(stringResource(Res.string.connect_save)) } },
        dismissButton = { TextButton(onClick = onDismiss) { Text(stringResource(Res.string.connect_cancel)) } },
    )
}

private fun ConnectDevice.icon() =
    when (platform) {
        "android", "ios" -> SimpIcons.Smartphone
        else -> SimpIcons.Computer
    }
