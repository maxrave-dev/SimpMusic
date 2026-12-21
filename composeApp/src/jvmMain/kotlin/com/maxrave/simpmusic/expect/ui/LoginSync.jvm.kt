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

package com.maxrave.simpmusic.expect.ui

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.data.model.loginsync.LoginSyncHostState
import com.maxrave.simpmusic.ui.component.QrCodeImage
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.LoginSyncHostViewModel
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.login_sync_android_title
import simpmusic.composeapp.generated.resources.login_sync_desktop_instructions
import simpmusic.composeapp.generated.resources.login_sync_desktop_title
import simpmusic.composeapp.generated.resources.login_sync_expired
import simpmusic.composeapp.generated.resources.login_sync_new_code
import simpmusic.composeapp.generated.resources.login_sync_no_network
import simpmusic.composeapp.generated.resources.login_sync_phone_connected
import simpmusic.composeapp.generated.resources.login_sync_pick_address
import simpmusic.composeapp.generated.resources.login_sync_receive_failed
import simpmusic.composeapp.generated.resources.login_sync_received
import simpmusic.composeapp.generated.resources.login_sync_start_failed
import simpmusic.composeapp.generated.resources.ok

@Composable
actual fun LoginSyncDialog(onDismiss: () -> Unit) {
    val viewModel: LoginSyncHostViewModel = koinViewModel()
    val state by viewModel.state.collectAsStateWithLifecycle()

    LaunchedEffect(viewModel) { viewModel.open() }
    DisposableEffect(viewModel) { onDispose { viewModel.close() } }

    val canRestart =
        state is LoginSyncHostState.Expired ||
            state is LoginSyncHostState.NoNetwork ||
            state is LoginSyncHostState.Failed ||
            state is LoginSyncHostState.Rejected
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(text = stringResource(Res.string.login_sync_desktop_title), style = typo().titleSmall) },
        text = {
            Column(
                modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                when (val s = state) {
                    LoginSyncHostState.Starting -> {
                        CircularProgressIndicator()
                    }

                    is LoginSyncHostState.Waiting -> {
                        QrCodeImage(s.invite, Modifier.size(240.dp))
                        Text(
                            text = stringResource(Res.string.login_sync_desktop_instructions, stringResource(Res.string.login_sync_android_title)),
                            style = typo().bodyMedium,
                            textAlign = TextAlign.Center,
                        )
                        Text(
                            text = stringResource(Res.string.login_sync_pick_address),
                            style = typo().bodySmall,
                            textAlign = TextAlign.Center,
                        )
                        Column(Modifier.fillMaxWidth()) {
                            s.addresses.forEach { address ->
                                Row(
                                    modifier =
                                        Modifier
                                            .fillMaxWidth()
                                            .selectable(
                                                selected = address == s.selected,
                                                role = Role.RadioButton,
                                                onClick = { viewModel.select(address) },
                                            ).padding(vertical = 8.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    RadioButton(selected = address == s.selected, onClick = null)
                                    Spacer(Modifier.width(8.dp))
                                    Text(text = address.ip, style = typo().bodyMedium)
                                    Spacer(Modifier.width(8.dp))
                                    Text(text = address.interfaceName, style = typo().bodySmall, maxLines = 1)
                                }
                            }
                        }
                    }

                    LoginSyncHostState.Connected -> {
                        CircularProgressIndicator()
                        Text(text = stringResource(Res.string.login_sync_phone_connected), textAlign = TextAlign.Center)
                    }

                    is LoginSyncHostState.Done -> {
                        Text(text = stringResource(Res.string.login_sync_received, s.services.joinToString { it.label }))
                    }

                    LoginSyncHostState.Expired -> {
                        Text(text = stringResource(Res.string.login_sync_expired))
                    }

                    LoginSyncHostState.NoNetwork -> {
                        Text(text = stringResource(Res.string.login_sync_no_network))
                    }

                    is LoginSyncHostState.Failed -> {
                        Text(text = stringResource(Res.string.login_sync_start_failed, s.message))
                    }

                    is LoginSyncHostState.Rejected -> {
                        Text(text = stringResource(Res.string.login_sync_receive_failed, s.reason), textAlign = TextAlign.Center)
                    }
                }
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text(
                    text = stringResource(if (state is LoginSyncHostState.Done) Res.string.ok else Res.string.cancel),
                    color = LocalContentColor.current,
                )
            }
        },
        dismissButton =
            if (canRestart) {
                {
                    TextButton(onClick = viewModel::open) {
                        Text(text = stringResource(Res.string.login_sync_new_code), color = LocalContentColor.current)
                    }
                }
            } else {
                null
            },
    )
}
