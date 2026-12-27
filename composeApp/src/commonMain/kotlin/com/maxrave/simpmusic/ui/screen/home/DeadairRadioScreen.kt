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

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.navigation.NavController
import com.maxrave.simpmusic.expect.ui.DesktopMiniPlayerClearance
import com.maxrave.simpmusic.ui.icon.ArrowBackIosNew
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.DeadairViewModel
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.deadair_api_key
import simpmusic.composeapp.generated.resources.deadair_api_key_description
import simpmusic.composeapp.generated.resources.deadair_host
import simpmusic.composeapp.generated.resources.deadair_listen_live
import simpmusic.composeapp.generated.resources.deadair_listeners
import simpmusic.composeapp.generated.resources.deadair_my_requests
import simpmusic.composeapp.generated.resources.deadair_needs_key
import simpmusic.composeapp.generated.resources.deadair_no_requests
import simpmusic.composeapp.generated.resources.deadair_now_playing
import simpmusic.composeapp.generated.resources.deadair_off_air
import simpmusic.composeapp.generated.resources.deadair_on_air
import simpmusic.composeapp.generated.resources.deadair_request
import simpmusic.composeapp.generated.resources.deadair_request_aired
import simpmusic.composeapp.generated.resources.deadair_request_approved
import simpmusic.composeapp.generated.resources.deadair_request_declined
import simpmusic.composeapp.generated.resources.deadair_request_expired
import simpmusic.composeapp.generated.resources.deadair_request_waiting
import simpmusic.composeapp.generated.resources.deadair_requests
import simpmusic.composeapp.generated.resources.deadair_save
import simpmusic.composeapp.generated.resources.deadair_search
import simpmusic.composeapp.generated.resources.deadair_search_hint
import simpmusic.composeapp.generated.resources.deadair_station
import simpmusic.composeapp.generated.resources.deadair_station_address
import simpmusic.composeapp.generated.resources.deadair_station_address_hint
import simpmusic.composeapp.generated.resources.deadair_title
import simpmusic.composeapp.generated.resources.deadair_toggle_description

/**
 * The optional deadair AI radio station page: its settings, what is on air now, and listener song
 * requests. Reachable from Settings and from the Home "AI Radio" chip, which only appears while
 * the setting is on.
 */
@Composable
fun DeadairRadioScreen(
    navController: NavController,
    innerPadding: PaddingValues,
    viewModel: DeadairViewModel = koinViewModel(),
) {
    val enabled by viewModel.enabled.collectAsStateWithLifecycle()
    val storedUrl by viewModel.stationUrl.collectAsStateWithLifecycle()
    val apiKey by viewModel.apiKey.collectAsStateWithLifecycle()
    val state by viewModel.state.collectAsStateWithLifecycle()

    var urlDraft by remember(storedUrl) { mutableStateOf(storedUrl) }
    var keyDraft by remember(apiKey) { mutableStateOf(apiKey) }

    LaunchedEffect(Unit) { viewModel.startPolling() }

    val scrollState = rememberScrollState()
    Column(
        modifier =
            Modifier
                .fillMaxSize()
                .background(MaterialTheme.colorScheme.background)
                .verticalScroll(scrollState)
                .padding(innerPadding)
                .padding(horizontal = 16.dp, vertical = 8.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            IconButton(onClick = { navController.navigateUp() }) {
                Icon(
                    imageVector = SimpIcons.ArrowBackIosNew,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.onBackground,
                )
            }
            Text(
                text = stringResource(Res.string.deadair_title),
                style = typo().titleLarge,
                color = MaterialTheme.colorScheme.onBackground,
            )
        }

        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
            shape = RoundedCornerShape(20.dp),
        ) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(stringResource(Res.string.deadair_title), style = typo().titleMedium, color = MaterialTheme.colorScheme.onSurface)
                        Text(
                            stringResource(Res.string.deadair_toggle_description),
                            style = typo().bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    Switch(checked = enabled, onCheckedChange = { viewModel.setEnabled(it) })
                }
                Spacer(Modifier.height(2.dp))
                OutlinedTextField(
                    value = urlDraft,
                    onValueChange = { urlDraft = it },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                    label = { Text(stringResource(Res.string.deadair_station_address)) },
                    placeholder = { Text(stringResource(Res.string.deadair_station_address_hint)) },
                )
                if (urlDraft.trim().trimEnd('/') != storedUrl) {
                    Button(onClick = { viewModel.setStationUrl(urlDraft) }) { Text(stringResource(Res.string.deadair_save)) }
                }
                OutlinedTextField(
                    value = keyDraft,
                    onValueChange = { keyDraft = it },
                    modifier = Modifier.fillMaxWidth(),
                    singleLine = true,
                    label = { Text(stringResource(Res.string.deadair_api_key)) },
                    supportingText = { Text(stringResource(Res.string.deadair_api_key_description)) },
                )
                if (keyDraft.trim() != apiKey) {
                    Button(onClick = { viewModel.setApiKey(keyDraft) }) { Text(stringResource(Res.string.deadair_save)) }
                }
            }
        }

        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
            shape = RoundedCornerShape(20.dp),
        ) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(stringResource(Res.string.deadair_now_playing), style = typo().titleMedium, color = MaterialTheme.colorScheme.onSurface)
                val now = state.nowPlaying
                if (now != null) {
                    Text(
                        text = now.station.ifBlank { stringResource(Res.string.deadair_station) } + " · " +
                            stringResource(if (now.onAir) Res.string.deadair_on_air else Res.string.deadair_off_air),
                        style = typo().labelLarge,
                        color = if (now.onAir) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    if (now.listeners > 0) {
                        Text(
                            stringResource(Res.string.deadair_listeners, now.listeners),
                            style = typo().bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                    now.show?.let { show ->
                        if (show.name.isNotBlank()) {
                            Text(show.name, style = typo().titleSmall, color = MaterialTheme.colorScheme.onSurface)
                        }
                        show.host?.takeIf { it.isNotBlank() }?.let {
                            Text(stringResource(Res.string.deadair_host, it), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                    val track = now.track
                    if (track != null) {
                        Text(
                            text = if (track.kind == "break") track.title else track.artist.ifBlank { track.title },
                            style = typo().titleMedium,
                            fontWeight = FontWeight.SemiBold,
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                        if (track.kind != "break" && track.artist.isNotBlank()) {
                            Text(track.title, style = typo().bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                } else if (state.loadingNowPlaying) {
                    CircularProgressIndicator(modifier = Modifier.size(22.dp))
                }
                state.nowPlayingError?.let {
                    Text(it, style = typo().bodySmall, color = MaterialTheme.colorScheme.error)
                }
                Button(
                    onClick = { viewModel.playStation() },
                    enabled = storedUrl.isNotBlank(),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(stringResource(Res.string.deadair_listen_live))
                }
            }
        }

        Card(
            modifier = Modifier.fillMaxWidth(),
            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
            shape = RoundedCornerShape(20.dp),
        ) {
            Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text(stringResource(Res.string.deadair_requests), style = typo().titleMedium, color = MaterialTheme.colorScheme.onSurface)
                if (apiKey.isBlank()) {
                    Text(
                        stringResource(Res.string.deadair_needs_key),
                        style = typo().bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    OutlinedTextField(
                        value = state.query,
                        onValueChange = { viewModel.onQueryChange(it) },
                        modifier = Modifier.weight(1f),
                        singleLine = true,
                        enabled = apiKey.isNotBlank(),
                        placeholder = { Text(stringResource(Res.string.deadair_search_hint)) },
                    )
                    Button(
                        onClick = { viewModel.search() },
                        enabled = apiKey.isNotBlank() && state.query.isNotBlank() && !state.searching,
                    ) {
                        Text(stringResource(Res.string.deadair_search))
                    }
                }
                if (state.searching) CircularProgressIndicator(modifier = Modifier.size(20.dp))
                state.searchError?.let {
                    Text(it, style = typo().bodySmall, color = MaterialTheme.colorScheme.error)
                }
                state.notice?.let {
                    Text(it, style = typo().bodySmall, color = MaterialTheme.colorScheme.primary)
                }
                state.searchResults.forEach { track ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Column(Modifier.weight(1f)) {
                            Text(track.title, style = typo().bodyMedium, color = MaterialTheme.colorScheme.onSurface)
                            Text(
                                track.artist + (track.album?.takeIf { it.isNotBlank() }?.let { " · $it" } ?: ""),
                                style = typo().bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                        OutlinedButton(
                            onClick = { viewModel.sendRequest(track) },
                            enabled = !state.sending,
                        ) {
                            Text(stringResource(Res.string.deadair_request))
                        }
                    }
                }
                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                Text(stringResource(Res.string.deadair_my_requests), style = typo().titleSmall, color = MaterialTheme.colorScheme.onSurface)
                state.requestsError?.let {
                    Text(it, style = typo().bodySmall, color = MaterialTheme.colorScheme.error)
                }
                if (state.myRequests.isEmpty() && !state.loadingRequests) {
                    Text(
                        stringResource(Res.string.deadair_no_requests),
                        style = typo().bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                state.myRequests.forEach { request ->
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Column(Modifier.weight(1f)) {
                            Text(request.title, style = typo().bodyMedium, color = MaterialTheme.colorScheme.onSurface)
                            val detail = buildString {
                                if (request.artist.isNotBlank()) append(request.artist)
                                request.reason?.takeIf { it.isNotBlank() }?.let {
                                    if (isNotEmpty()) append(" · ")
                                    append(it)
                                }
                            }
                            if (detail.isNotBlank()) {
                                Text(detail, style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                        }
                        Text(
                            text = requestStatusLabel(request.status),
                            style = typo().labelMedium,
                            color = statusColor(request.status),
                        )
                    }
                }
            }
        }
        Spacer(Modifier.height(DesktopMiniPlayerClearance + 16.dp))
    }
}

@Composable
private fun requestStatusLabel(status: String): String =
    when (status) {
        "waiting" -> stringResource(Res.string.deadair_request_waiting)
        "pending", "queued" -> stringResource(Res.string.deadair_request_approved)
        "declined" -> stringResource(Res.string.deadair_request_declined)
        "aired" -> stringResource(Res.string.deadair_request_aired)
        "expired" -> stringResource(Res.string.deadair_request_expired)
        else -> status
    }

@Composable
private fun statusColor(status: String) =
    when (status) {
        "declined", "expired" -> MaterialTheme.colorScheme.error
        "pending", "queued", "aired" -> MaterialTheme.colorScheme.primary
        else -> MaterialTheme.colorScheme.onSurfaceVariant
    }

