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

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import com.maxrave.simpmusic.ui.theme.SheetTheme
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.ui.tips.TipLayer
import org.jetbrains.compose.resources.stringResource
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.cancel

/**
 * Asks for one line of text. A dialog and not a sheet: Android moves a dialog's window above the keyboard by
 * itself, while a sheet given no insets stays under it (#3193). [onConfirm] gets the text trimmed and never
 * blank; the caller closes the dialog.
 */
@Composable
fun TextFieldDialog(
    title: String,
    confirmText: String,
    onConfirm: (String) -> Unit,
    onDismiss: () -> Unit,
    label: String? = null,
    initialValue: String = "",
) {
    var value by rememberSaveable { mutableStateOf(initialValue) }
    SheetTheme {
        // A layer like a sheet: whatever comes up on its own waits until it is closed.
        TipLayer {
            AlertDialog(
                onDismissRequest = onDismiss,
                title = { Text(text = title, style = typo().titleSmall) },
                text = {
                    OutlinedTextField(
                        value = value,
                        onValueChange = { value = it },
                        singleLine = true,
                        textStyle = typo().bodyMedium,
                        label = label?.let { { Text(text = it) } },
                        modifier = Modifier.fillMaxWidth(),
                    )
                },
                confirmButton = {
                    TextButton(onClick = { onConfirm(value.trim()) }, enabled = value.isNotBlank()) {
                        Text(text = confirmText, color = LocalContentColor.current)
                    }
                },
                dismissButton = {
                    TextButton(onClick = onDismiss) {
                        Text(text = stringResource(Res.string.cancel), color = LocalContentColor.current)
                    }
                },
            )
        }
    }
}
