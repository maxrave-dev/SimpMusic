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

import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.repeatOnLifecycle
import com.maxrave.domain.data.player.EQUALIZER_PRESETS
import com.maxrave.domain.data.player.EqualizerPreset
import com.maxrave.domain.data.player.EqualizerSettings
import com.maxrave.domain.data.player.autoEqLabelFor
import com.maxrave.domain.data.player.equalizerPresetFor
import com.maxrave.domain.data.player.savedPresetFor
import com.maxrave.simpmusic.Platform
import com.maxrave.simpmusic.extension.LeftToRight
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.ui.icon.Check
import com.maxrave.simpmusic.ui.icon.Close
import com.maxrave.simpmusic.ui.icon.KeyboardArrowDown
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.screen.player.content.applemusic.displayName
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.EQUALIZER_BAND_LABELS
import com.maxrave.simpmusic.viewModel.SettingsViewModel
import com.maxrave.simpmusic.viewModel.allEqualizerBands
import kotlin.math.roundToInt
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.cancel
import simpmusic.composeapp.generated.resources.delete
import simpmusic.composeapp.generated.resources.equalizer_autoeq
import simpmusic.composeapp.generated.resources.equalizer_delete_preset
import simpmusic.composeapp.generated.resources.equalizer_editing_output
import simpmusic.composeapp.generated.resources.equalizer_output_unknown
import simpmusic.composeapp.generated.resources.equalizer_per_output
import simpmusic.composeapp.generated.resources.equalizer_preamp
import simpmusic.composeapp.generated.resources.equalizer_preset_custom
import simpmusic.composeapp.generated.resources.equalizer_preset_name
import simpmusic.composeapp.generated.resources.equalizer_presets
import simpmusic.composeapp.generated.resources.equalizer_presets_yours
import simpmusic.composeapp.generated.resources.equalizer_reset
import simpmusic.composeapp.generated.resources.equalizer_save_preset
import simpmusic.composeapp.generated.resources.save

/** Gain limits, in dB. Past this it stops being tone shaping and starts being distortion. */
private const val BAND_RANGE_DB = 12f

/**
 * The preamp only cuts — see the note where it is drawn.
 *
 * Deeper than the ±12 dB the bands span, because an AutoEq profile's own preamp is computed from
 * the summed response rather than from its tallest band, and so goes past −12: the lowest across a
 * sample of sixty published profiles was −12.1 dB. A stored value outside a [Slider]'s range is
 * pinned to the end of the track, which would have shown those profiles sitting at the limit while
 * holding a different number.
 *
 * Down to −30 rather than −15 (#2577): on Android a screen recorder or a live stream captures media
 * at full digital level whatever the system volume is, so turning the music down under game audio
 * can only happen here, at the source, and −15 was still too loud for that.
 */
private const val PREAMP_MIN_DB = -30f

private val CURVE_HEIGHT = 240.dp

/** Material's own alpha for a disabled control. */
private const val LOCKED_ALPHA = 0.38f
private const val OUTPUT_REFRESH_MS = 2_000L

/** Keeps the Presets and AutoEq triggers on one column instead of each starting at its own label. */
private val LABEL_COLUMN_WIDTH = 72.dp

/**
 * The equalizer block, embedded in the settings list rather than pushed as its own screen.
 *
 * It is one control: a preamp, a curve, and a reset. Sending the user to a separate destination
 * for that puts a navigation step between them and the thing they came to adjust — and they
 * adjust it while listening, so the fewer screens between the curve and the music the better.
 */
@Composable
fun EqualizerSection(viewModel: SettingsViewModel = koinViewModel()) {
    // One snapshot of the curve, the output it belongs to and the switch: every edit below goes back to `target`.
    val equalizer by viewModel.equalizer.collectAsStateWithLifecycle()
    val bands = equalizer.bandsDb
    val preamp = equalizer.preampDb
    val target = equalizer.target
    val editable = equalizer.editable
    val perOutput = equalizer.perOutput
    val curveColor = MaterialTheme.colorScheme.primary
    val gridColor = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.25f)
    val lockable = Modifier.alpha(if (editable) 1f else LOCKED_ALPHA)

    // Starts the collectors on THIS view model instance. They are normally kicked off from
    // SettingsViewModel.getData(); embedded here that call has already happened, but the effect
    // stays so the block keeps working if it is ever hosted somewhere else.
    LaunchedEffect(Unit) { viewModel.getEqualizer() }

    // Android tells nobody when its route moves between two connected devices with nothing playing, and
    // the curve below has to be the one of the device in use.
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    LaunchedEffect(perOutput, lifecycle) {
        if (!perOutput || getPlatform() != Platform.Android) return@LaunchedEffect
        lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) {
            while (isActive) {
                viewModel.refreshAudioOutputs()
                delay(OUTPUT_REFRESH_MS)
            }
        }
    }

    // The preamp under the finger, or null while the slider is at rest. Nothing is stored until the
    // thumb is released, so the readout has to follow this or the number sits still as it moves.
    var preampDraft by remember { mutableStateOf<Draft<Float>?>(null) }
    var draggingPreamp by remember { mutableStateOf(false) }
    // Handed back to the stored value once the commit has been through storage. Clearing it
    // in onValueChangeFinished instead would show the pre-drag level for the length of that round trip.
    // A finger still down keeps it, and with it the output the drag began on.
    LaunchedEffect(preamp, target) { if (!draggingPreamp) preampDraft = null }
    // While the finger is down the slider has to be fed its own value, even when the output changes: it
    // reports a move only against the value it was given, and would swallow the last one.
    val shownPreamp = preampDraft?.takeIf { draggingPreamp || it.target == target }?.value ?: preamp

    val savedPresets by viewModel.equalizerPresets.collectAsStateWithLifecycle()
    val ownPresets =
        remember(savedPresets) {
            savedPresets.map { EqualizerPreset(it.name, allEqualizerBands(EqualizerSettings.parseBands(it.bandsDb)), it.preampDb) }
        }
    val activeOwn = remember(ownPresets, bands, preamp) { savedPresetFor(ownPresets, bands, preamp) }
    val activeBuiltIn = remember(activeOwn, bands) { if (activeOwn == null) equalizerPresetFor(bands) else null }
    // Read back off the curve, the same way the preset name is: drag a band and the headphone
    // name goes on its own, with nothing having to notice and clear it.
    val autoEqLabel = remember(equalizer) { autoEqLabelFor(equalizer.autoEqProfile, bands) }

    var presetMenuOpen by remember { mutableStateOf(false) }
    // The curve as it was when Save was tapped, and the preset whose × was.
    var saving by remember { mutableStateOf<EqualizerSettings?>(null) }
    var deleting by remember { mutableStateOf<EqualizerPreset?>(null) }
    // With the output unknown there is nowhere for a pick to go.
    LaunchedEffect(editable) { if (!editable) presetMenuOpen = false }

    // A surface of its own, a step off the settings card it sits in. The block is a single
    // control made of several widgets; without a card behind it the curve, the preamp slider and
    // the reset button read as three unrelated rows in the list.
    Surface(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
        shape = RoundedCornerShape(12.dp),
        color = MaterialTheme.colorScheme.surfaceContainerHigh,
    ) {
        Column(modifier = Modifier.fillMaxWidth().padding(16.dp)) {
            // Two questions, two rows: what the music should sound like, and what this pair of
            // headphones gets wrong. Both write the same curve, which is why either one going out
            // of date is visible immediately in the other's label.
            Row(
                modifier = Modifier.fillMaxWidth().heightIn(min = 34.dp).then(lockable),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = stringResource(Res.string.equalizer_presets),
                    style = typo().bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.width(LABEL_COLUMN_WIDTH),
                )
                // Takes what Save leaves, so a long preset name is cut instead of pushing Save out.
                Box(modifier = Modifier.weight(1f)) {
                    Row(
                        modifier =
                            Modifier
                                .clip(RoundedCornerShape(8.dp))
                                .clickable(enabled = editable) { presetMenuOpen = true }
                                .padding(horizontal = 8.dp, vertical = 6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(4.dp),
                    ) {
                        Text(
                            // Nothing on disk records which preset is on: the name is read back off the
                            // curve, so dragging a band drops it to Custom by itself and a preset
                            // re-selects itself if the curve is ever put back on it.
                            text = (activeOwn ?: activeBuiltIn)?.name ?: stringResource(Res.string.equalizer_preset_custom),
                            style = typo().bodyMedium,
                            color = MaterialTheme.colorScheme.onSurface,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f, fill = false),
                        )
                        Icon(
                            imageVector = SimpIcons.KeyboardArrowDown,
                            contentDescription = null,
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(20.dp),
                        )
                    }
                    DropdownMenu(expanded = presetMenuOpen, onDismissRequest = { presetMenuOpen = false }) {
                        val pick = { preset: EqualizerPreset ->
                            if (editable) viewModel.applyEqualizerPreset(target, preset.bandsDb, preset.preampDb)
                            presetMenuOpen = false
                        }
                        if (ownPresets.isNotEmpty()) {
                            Text(
                                text = stringResource(Res.string.equalizer_presets_yours),
                                style = typo().bodySmall,
                                color = MaterialTheme.colorScheme.primary,
                                // Starts where the names do: the item's padding, its tick and the gap after it.
                                modifier = Modifier.padding(start = 42.dp, top = 6.dp, end = 12.dp, bottom = 2.dp),
                            )
                            ownPresets.forEach { preset ->
                                PresetMenuItem(
                                    preset = preset,
                                    selected = preset == activeOwn,
                                    onClick = { pick(preset) },
                                    onDelete = {
                                        presetMenuOpen = false
                                        deleting = preset
                                    },
                                )
                            }
                            HorizontalDivider(modifier = Modifier.padding(vertical = 8.dp))
                        }
                        EQUALIZER_PRESETS.forEach { preset ->
                            PresetMenuItem(preset = preset, selected = preset == activeBuiltIn, onClick = { pick(preset) })
                        }
                    }
                }
                // A flat curve sits on the Flat preset, so this covers it too.
                if (activeOwn == null && activeBuiltIn == null) {
                    // Without the 48dp touch slot Material puts round a button: it would make the row taller,
                    // and the curve below would jump every time a drag brings Save up.
                    CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
                        OutlinedButton(
                            onClick = { saving = equalizer },
                            enabled = editable,
                            contentPadding = PaddingValues(horizontal = 14.dp),
                            modifier = Modifier.height(32.dp),
                        ) {
                            Text(text = stringResource(Res.string.save), style = typo().labelMedium, color = LocalContentColor.current)
                        }
                    }
                }
            }
            Row(
                modifier = Modifier.fillMaxWidth().then(lockable),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = stringResource(Res.string.equalizer_autoeq),
                    style = typo().bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.width(LABEL_COLUMN_WIDTH),
                )
                AutoEqPicker(label = autoEqLabel, target = target, enabled = editable)
            }
            Row(
                modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = stringResource(Res.string.equalizer_per_output),
                        style = typo().bodyMedium,
                        color = MaterialTheme.colorScheme.onSurface,
                    )
                    val output = equalizer.output
                    val status =
                        when {
                            !perOutput -> null
                            !editable -> stringResource(Res.string.equalizer_output_unknown)
                            output != null -> stringResource(Res.string.equalizer_editing_output, output.displayName())
                            else -> null
                        }
                    if (status != null) {
                        Text(text = status, style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                }
                Switch(checked = perOutput, onCheckedChange = viewModel::setEqualizerPerOutput)
            }
            Column(modifier = lockable) {
                Text(
                    text = stringResource(Res.string.equalizer_preamp),
                    style = typo().bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(bottom = 4.dp),
                )
                // Cut only. Ten boosted bands sum well past full scale long before any single one looks
                // extreme, so the preamp is there to make room for them — letting it boost as well would
                // only move the clipping somewhere else.
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Slider(
                        value = shownPreamp,
                        // Whole dB, like the bands: the label already reads in whole dB, and a free value
                        // made the number it shows hard to land on.
                        onValueChange = {
                            val db = it.roundToInt().toFloat()
                            preampDraft = preampDraft?.takeIf { draggingPreamp }?.copy(value = db) ?: Draft(target, db)
                            draggingPreamp = true
                        },
                        // Applied on release rather than per frame. Every write lands in storage and from
                        // there in mpv, which drains and re-creates its whole audio filter graph to take it.
                        onValueChangeFinished = {
                            draggingPreamp = false
                            preampDraft?.let { viewModel.setEqualizerPreamp(it.target, it.value) }
                        },
                        // A drag already under way is finished and saved even if the panel locks meanwhile:
                        // it knows where it belongs.
                        enabled = editable || draggingPreamp,
                        valueRange = PREAMP_MIN_DB..0f,
                        modifier = Modifier.weight(1f),
                    )
                    Text(
                        text = "${shownPreamp.roundToInt()} dB",
                        style = typo().bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        textAlign = TextAlign.End,
                        modifier = Modifier.width(52.dp),
                    )
                }

                // The dB scale sits beside the plot, not inside it: drawing text into the canvas would
                // put it under the curve the user is dragging.
                LeftToRight {
                    Row(modifier = Modifier.fillMaxWidth()) {
                        Column(
                            modifier = Modifier.width(44.dp).height(CURVE_HEIGHT).padding(vertical = 8.dp),
                            verticalArrangement = Arrangement.SpaceBetween,
                            horizontalAlignment = Alignment.End,
                        ) {
                            Text(
                                text = "+${BAND_RANGE_DB.roundToInt()}dB",
                                style = typo().bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                            Text(
                                text = "-${BAND_RANGE_DB.roundToInt()}dB",
                                style = typo().bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                        EqualizerCurve(
                            bands = bands,
                            target = target,
                            enabled = editable,
                            curveColor = curveColor,
                            gridColor = gridColor,
                            onBandsChange = viewModel::setEqualizerBands,
                            modifier =
                                Modifier
                                    .weight(1f)
                                    .height(CURVE_HEIGHT)
                                    .padding(start = 8.dp, top = 8.dp, bottom = 8.dp),
                        )
                    }
                }

                // Aligned to the plot, not to the block: the 44dp gutter above holds the dB scale, so the
                // labels have to start where the curve does or every frequency sits off its own gridline.
                LeftToRight {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(start = 44.dp + 8.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        EQUALIZER_BAND_LABELS.forEach { label ->
                            Text(
                                text = label,
                                style = typo().bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                }

                // Bottom right, the way a dialog puts its action — it applies to the whole block above.
                Row(
                    modifier = Modifier.fillMaxWidth().padding(top = 8.dp),
                    horizontalArrangement = Arrangement.End,
                ) {
                    OutlinedButton(onClick = { viewModel.resetEqualizer(target) }, enabled = editable) {
                        Text(text = stringResource(Res.string.equalizer_reset), style = typo().labelMedium)
                    }
                }
            }
        }
    }

    saving?.let { curve ->
        SavePresetDialog(
            onSave = { name ->
                viewModel.saveEqualizerPreset(name, curve.bandsDb, curve.preampDb)
                saving = null
            },
            onDismiss = { saving = null },
        )
    }
    deleting?.let { preset ->
        AlertDialog(
            onDismissRequest = { deleting = null },
            text = {
                Text(text = stringResource(Res.string.equalizer_delete_preset, preset.name), style = typo().bodyMedium)
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        viewModel.deleteEqualizerPreset(preset.name)
                        deleting = null
                    },
                ) {
                    Text(text = stringResource(Res.string.delete), color = LocalContentColor.current)
                }
            },
            dismissButton = {
                TextButton(onClick = { deleting = null }) {
                    Text(text = stringResource(Res.string.cancel), color = LocalContentColor.current)
                }
            },
        )
    }
}

/** One line of the preset menu; the user's own ones also carry a × to delete them. */
@Composable
private fun PresetMenuItem(
    preset: EqualizerPreset,
    selected: Boolean,
    onClick: () -> Unit,
    onDelete: (() -> Unit)? = null,
) {
    DropdownMenuItem(
        text = { Text(text = preset.name, style = typo().bodyMedium) },
        onClick = onClick,
        leadingIcon = {
            // The slot is filled either way, so the names hold one column
            // instead of shifting sideways as the tick moves.
            if (selected) {
                Icon(
                    imageVector = SimpIcons.Check,
                    contentDescription = null,
                    tint = MaterialTheme.colorScheme.onSurface,
                    modifier = Modifier.size(18.dp),
                )
            } else {
                Box(modifier = Modifier.size(18.dp))
            }
        },
        trailingIcon =
            onDelete?.let {
                {
                    IconButton(onClick = it) {
                        Icon(
                            imageVector = SimpIcons.Close,
                            contentDescription = stringResource(Res.string.delete),
                            tint = MaterialTheme.colorScheme.onSurfaceVariant,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                }
            },
    )
}

/** Asks for a name. One already in use is overwritten, which is how a preset is changed. */
@Composable
private fun SavePresetDialog(
    onSave: (String) -> Unit,
    onDismiss: () -> Unit,
) {
    var name by remember { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(text = stringResource(Res.string.equalizer_save_preset), style = typo().titleSmall) },
        text = {
            OutlinedTextField(
                value = name,
                onValueChange = { name = it },
                singleLine = true,
                textStyle = typo().bodyMedium,
                label = { Text(text = stringResource(Res.string.equalizer_preset_name)) },
                modifier = Modifier.fillMaxWidth(),
            )
        },
        confirmButton = {
            TextButton(onClick = { onSave(name.trim()) }, enabled = name.isNotBlank()) {
                Text(text = stringResource(Res.string.save), color = LocalContentColor.current)
            }
        },
        dismissButton = {
            TextButton(onClick = onDismiss) {
                Text(text = stringResource(Res.string.cancel), color = LocalContentColor.current)
            }
        },
    )
}

/**
 * A value under the finger, and the output whose curve it was taken from: the output can change while the
 * finger is down, and on release the value still goes back to the one it belongs to.
 */
private data class Draft<T>(
    val target: String?,
    val value: T,
)

/**
 * The curve itself: one handle per band, joined by a smooth line over a filled area.
 *
 * A graph rather than ten sliders because the thing being edited is a *shape*. Sliders show ten
 * unrelated numbers and make you picture the result; here the result is the control.
 *
 * Dragging picks the band nearest the touch on the x axis and follows the finger on y, so a whole
 * curve can be drawn in one gesture instead of ten separate grabs. It is applied once, on release.
 */
@Composable
private fun EqualizerCurve(
    bands: List<Float>,
    target: String?,
    enabled: Boolean,
    curveColor: Color,
    gridColor: Color,
    onBandsChange: (target: String?, bandsDb: List<Float>) -> Unit,
    modifier: Modifier = Modifier,
) {
    val count = EQUALIZER_BAND_LABELS.size

    // The curve being dragged, or null when no pointer is down. It exists so the line can follow
    // the finger without any of it reaching storage on the way: applying per event wrote the
    // preferences file and rebuilt mpv's filter graph on every frame of a drag.
    var draft by remember { mutableStateOf<Draft<List<Float>>?>(null) }
    val shown = draft?.takeIf { it.target == target }?.value ?: bands

    // The gesture handler is installed once, so it would otherwise keep the bands from the
    // composition that installed it — the flat placeholder, before the stored curve has loaded. A
    // drag started from that stale copy would commit it and wipe the saved shape.
    val currentBands by rememberUpdatedState(bands)
    val currentTarget by rememberUpdatedState(target)
    val canStart by rememberUpdatedState(enabled)
    val commit by rememberUpdatedState(onBandsChange)

    // Hands the curve back to the stored value once the commit has been through storage. Dropping
    // the draft at release instead would snap back to the pre-drag shape until that returns.
    LaunchedEffect(bands, target) { draft = null }

    Box(
        modifier =
            modifier.pointerInput(count) {
                // Raw event loop rather than detectDragGestures: that one waits for the pointer to
                // travel past a slop threshold before it reports anything, so a plain click set no
                // band at all and the first few pixels of every drag were swallowed. Here the
                // press itself already moves the band it lands on.
                awaitEachGesture {
                    val down = awaitFirstDown(requireUnconsumed = false)
                    // Asked only here: a drag under way when the panel locks is still finished and saved.
                    if (!canStart) return@awaitEachGesture
                    // The curve this gesture edits, to the end, whatever device is in use by then.
                    val owner = currentTarget
                    var working = currentBands.withBandAt(down.position, size.width, size.height, count)
                    draft = Draft(owner, working)
                    down.consume()
                    while (true) {
                        val event = awaitPointerEvent()
                        val change = event.changes.firstOrNull() ?: break
                        if (!change.pressed) break
                        working = working.withBandAt(change.position, size.width, size.height, count)
                        draft = Draft(owner, working)
                        change.consume()
                    }
                    // One write per gesture. A sweep across the plot moves several bands, so the
                    // whole curve goes down rather than the band the finger happened to leave on.
                    commit(owner, working)
                }
            }.drawBehind {
                val step = size.width / (count - 1)
                val midY = size.height / 2f

                drawLine(gridColor, Offset(0f, midY), Offset(size.width, midY), strokeWidth = 1f)
                repeat(count) { i ->
                    val x = step * i
                    drawLine(gridColor, Offset(x, 0f), Offset(x, size.height), strokeWidth = 1f)
                }

                val points = List(count) { i -> Offset(step * i, gainToY(shown.getOrElse(i) { 0f }, size.height)) }
                val line = smoothPath(points)

                // Filled underneath, the way a spectrum reads — the area says "this much of this range",
                // which a bare line does not.
                val area = Path().apply {
                    addPath(line)
                    lineTo(size.width, size.height)
                    lineTo(0f, size.height)
                    close()
                }
                drawPath(
                    area,
                    Brush.verticalGradient(
                listOf(curveColor.copy(alpha = 0.35f), curveColor.copy(alpha = 0.02f)),
                    ),
                )
                drawPath(line, curveColor, style = Stroke(width = 3f))
                points.forEach { drawCircle(curveColor, radius = 7f, center = it) }
            },
    )
}

/** Map a gain in dB to a y coordinate, +12 dB at the top and −12 dB at the bottom. */
private fun gainToY(
    gainDb: Float,
    height: Float,
): Float = height / 2f - (gainDb / BAND_RANGE_DB) * (height / 2f)

/**
 * Inverse of [gainToY], in whole dB — a continuous drag was too fine to land on a value by hand —
 * and clamped so a drag past the edge parks at the limit instead of overshooting.
 */
private fun yToGain(
    y: Float,
    height: Float,
): Float = (((height / 2f - y) / (height / 2f)) * BAND_RANGE_DB).roundToInt().toFloat().coerceIn(-BAND_RANGE_DB, BAND_RANGE_DB)

/**
 * This curve with the band nearest [position] on the x axis moved to the gain [position] sits at.
 *
 * A new list rather than an edit in place: the draft it produces is read by the draw pass on a
 * later frame, and a mutated list would change underneath it. Its length is normalised to [count]
 * on the way, so a stored curve from a build with fewer bands still drags.
 */
private fun List<Float>.withBandAt(
    position: Offset,
    width: Int,
    height: Int,
    count: Int,
): List<Float> {
    if (width <= 0 || height <= 0) return this
    val step = width.toFloat() / (count - 1)
    val index = (position.x / step).roundToInt().coerceIn(0, count - 1)
    val gain = yToGain(position.y, height.toFloat())
    return List(count) { i -> if (i == index) gain else getOrElse(i) { 0f } }
}

/**
 * A smooth curve through [points], Catmull-Rom converted to cubic Bézier.
 *
 * The previous version placed both control points on the current point's own y, which flattened
 * the line at every handle and pushed the whole climb into the gap between two handles — a row of
 * bevelled steps rather than a curve. Catmull-Rom aims each control point along the direction set
 * by a point's *neighbours*, so the line arrives and leaves at the slope the shape implies.
 *
 * Control points are clamped to the span of their own segment. Catmull-Rom otherwise overshoots
 * after a steep change and dips past a handle the user placed, which on an equalizer reads as the
 * curve disobeying them.
 */
private fun smoothPath(points: List<Offset>): Path =
    Path().apply {
        if (points.isEmpty()) return@apply
        moveTo(points.first().x, points.first().y)
        for (i in 0 until points.size - 1) {
            val p0 = points[(i - 1).coerceAtLeast(0)]
            val p1 = points[i]
            val p2 = points[i + 1]
            val p3 = points[(i + 2).coerceAtMost(points.size - 1)]
            val lo = minOf(p1.y, p2.y)
            val hi = maxOf(p1.y, p2.y)
            cubicTo(
                p1.x + (p2.x - p0.x) / 6f,
                (p1.y + (p2.y - p0.y) / 6f).coerceIn(lo, hi),
                p2.x - (p3.x - p1.x) / 6f,
                (p2.y - (p3.y - p1.y) / 6f).coerceIn(lo, hi),
                p2.x,
                p2.y,
            )
        }
    }
