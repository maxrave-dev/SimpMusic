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

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.maxrave.domain.data.player.CrossfeedLevel
import com.maxrave.domain.data.player.DelayEffect
import com.maxrave.domain.data.player.EightDDirection
import com.maxrave.domain.data.player.EightDEffect
import com.maxrave.domain.data.player.ModulationEffect
import com.maxrave.domain.data.player.ModulationType
import com.maxrave.domain.data.player.NightLevel
import com.maxrave.domain.data.player.ReverbPreset
import com.maxrave.simpmusic.extension.LeftToRight
import com.maxrave.simpmusic.ui.component.Chip
import com.maxrave.simpmusic.ui.component.RippleIconButton
import com.maxrave.simpmusic.ui.component.ValueSlider
import com.maxrave.simpmusic.ui.icon.Help
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.typo
import com.maxrave.simpmusic.viewModel.SettingsViewModel
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.stringResource
import org.koin.compose.viewmodel.koinViewModel
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.balance
import simpmusic.composeapp.generated.resources.balance_left
import simpmusic.composeapp.generated.resources.balance_left_short
import simpmusic.composeapp.generated.resources.balance_right
import simpmusic.composeapp.generated.resources.balance_right_short
import simpmusic.composeapp.generated.resources.channels_mono
import simpmusic.composeapp.generated.resources.channels_stereo
import simpmusic.composeapp.generated.resources.delay_preset_dub
import simpmusic.composeapp.generated.resources.delay_preset_quarter
import simpmusic.composeapp.generated.resources.delay_preset_slapback
import simpmusic.composeapp.generated.resources.effect_amount
import simpmusic.composeapp.generated.resources.effect_depth
import simpmusic.composeapp.generated.resources.effect_feedback
import simpmusic.composeapp.generated.resources.effect_level_light
import simpmusic.composeapp.generated.resources.effect_level_medium
import simpmusic.composeapp.generated.resources.effect_level_strong
import simpmusic.composeapp.generated.resources.effect_mix
import simpmusic.composeapp.generated.resources.effect_speed
import simpmusic.composeapp.generated.resources.effect_time
import simpmusic.composeapp.generated.resources.eight_d_direction
import simpmusic.composeapp.generated.resources.eight_d_left_to_right
import simpmusic.composeapp.generated.resources.eight_d_right_to_left
import simpmusic.composeapp.generated.resources.eight_d_period
import simpmusic.composeapp.generated.resources.eight_d_seconds_unit
import simpmusic.composeapp.generated.resources.modulation_chorus
import simpmusic.composeapp.generated.resources.modulation_flanger
import simpmusic.composeapp.generated.resources.ok
import simpmusic.composeapp.generated.resources.reverb_help_cathedral
import simpmusic.composeapp.generated.resources.reverb_help_damping
import simpmusic.composeapp.generated.resources.reverb_help_damping_meaning
import simpmusic.composeapp.generated.resources.reverb_help_hall
import simpmusic.composeapp.generated.resources.reverb_help_intro
import simpmusic.composeapp.generated.resources.reverb_help_mix
import simpmusic.composeapp.generated.resources.reverb_help_plate
import simpmusic.composeapp.generated.resources.reverb_help_predelay
import simpmusic.composeapp.generated.resources.reverb_help_predelay_meaning
import simpmusic.composeapp.generated.resources.reverb_help_room
import simpmusic.composeapp.generated.resources.reverb_help_rt60
import simpmusic.composeapp.generated.resources.reverb_help_rt60_meaning
import simpmusic.composeapp.generated.resources.reverb_help_title
import simpmusic.composeapp.generated.resources.reverb_preset_cathedral
import simpmusic.composeapp.generated.resources.reverb_preset_hall
import simpmusic.composeapp.generated.resources.reverb_preset_plate
import simpmusic.composeapp.generated.resources.reverb_preset_room
import kotlin.math.abs
import kotlin.math.roundToInt

/**
 * Width of the number beside each slider.
 *
 * Wider than the equalizer's own 52dp because the longest string here is `2000 ms`, not `-15 dB`.
 * Fixed rather than wrapped so the readout does not shuffle sideways as the digits change under a
 * finger that is already moving.
 */
private val EFFECT_READOUT_WIDTH = 60.dp

/**
 * Resolution the delay time is stored at.
 *
 * The slider itself stays continuous — a stepped [Slider] draws a tick per stop, and 198 of them
 * across this range is a stipple, not a scale — so the snap is applied to the value as the thumb
 * produces it. Thumb, readout and stored value therefore always agree, which they would not if the
 * rounding happened only on release.
 */
private const val DELAY_TIME_STEP_MS = 10

/** A balance this close to the middle snaps to it: a slider's exact middle is hard to land on. */
private const val BALANCE_CENTRE = 0.03f

/** Slack allowed when reading a preset back off stored floats that have been through text. */
private const val PRESET_MATCH_TOLERANCE = 0.001f

/**
 * A named echo, in the three numbers the sliders below hold.
 *
 * Deliberately not stored anywhere: which preset is on is read back off the values, the same way
 * the equalizer names its curve. Drag any slider and the highlight drops by itself; drag it back
 * and the preset re-selects itself, with nothing having to notice.
 */
private data class DelayPresetOption(
    val label: StringResource,
    val timeMs: Int,
    val feedback: Float,
    val mix: Float,
)

/**
 * The three echoes worth offering, shortest first.
 *
 * Slapback is the doubling effect that reads as a room rather than as an echo; Quarter is the
 * musical one, a repeat roughly on the beat at common tempos; Dub is the long, feeding tail the
 * effect is named for in the genre that made it.
 */
private val DELAY_PRESETS: List<DelayPresetOption> =
    listOf(
        DelayPresetOption(label = Res.string.delay_preset_slapback, timeMs = 80, feedback = 0.3f, mix = 0.25f),
        DelayPresetOption(label = Res.string.delay_preset_quarter, timeMs = 400, feedback = 0.45f, mix = 0.3f),
        DelayPresetOption(label = Res.string.delay_preset_dub, timeMs = 600, feedback = 0.7f, mix = 0.4f),
    )

/** The preset these three values sit on, or null once any of them has been dragged off every one. */
private fun delayPresetFor(
    timeMs: Int,
    feedback: Float,
    mix: Float,
): DelayPresetOption? =
    DELAY_PRESETS.firstOrNull {
        it.timeMs == timeMs &&
            abs(it.feedback - feedback) < PRESET_MATCH_TOLERANCE &&
            abs(it.mix - mix) < PRESET_MATCH_TOLERANCE
    }

/**
 * The room's name.
 *
 * A `when` over the enum rather than a label on it: [ReverbPreset] lives in `core/domain`, which
 * has no business holding UI text, and an exhaustive `when` here is what makes a room added there
 * later fail to compile until it has been named.
 */
private fun reverbPresetLabel(preset: ReverbPreset): StringResource =
    when (preset) {
        ReverbPreset.ROOM -> Res.string.reverb_preset_room
        ReverbPreset.HALL -> Res.string.reverb_preset_hall
        ReverbPreset.PLATE -> Res.string.reverb_preset_plate
        ReverbPreset.CATHEDRAL -> Res.string.reverb_preset_cathedral
    }

/**
 * The delay block, embedded in the settings list under its own switch.
 *
 * Presets first, then the three numbers behind them. Most people want a shape they recognise and
 * never touch a slider; the sliders are there for the ones who do, and they read as the *contents*
 * of the preset rather than as a separate control because dragging one drops the highlight.
 */
@Composable
fun DelaySection(viewModel: SettingsViewModel = koinViewModel()) {
    val timeMs by viewModel.delayTimeMs.collectAsStateWithLifecycle()
    val feedback by viewModel.delayFeedback.collectAsStateWithLifecycle()
    val mix by viewModel.delayMix.collectAsStateWithLifecycle()

    // Starts the collectors on THIS view model instance, the same way the equalizer block does.
    // SettingsViewModel.getData() has normally already run by the time this is on screen; the
    // effect stays so the block keeps working if it is ever hosted somewhere else.
    LaunchedEffect(Unit) { viewModel.getAudioEffects() }

    val activePreset = remember(timeMs, feedback, mix) { delayPresetFor(timeMs, feedback, mix) }

    EffectCard {
        EffectPresetRow {
            DELAY_PRESETS.forEach { preset ->
                Chip(
                    isSelected = preset == activePreset,
                    text = stringResource(preset.label),
                    onClick = { viewModel.applyDelayPreset(preset.timeMs, preset.feedback, preset.mix) },
                )
            }
        }
        EffectSlider(
            label = stringResource(Res.string.effect_time),
            value = timeMs.toFloat(),
            valueRange = DelayEffect.MIN_TIME_MS.toFloat()..DelayEffect.MAX_TIME_MS.toFloat(),
            snap = { (it / DELAY_TIME_STEP_MS).roundToInt() * DELAY_TIME_STEP_MS.toFloat() },
            readout = { "${it.roundToInt()} ms" },
            onCommit = { viewModel.setDelayTimeMs(it.roundToInt()) },
            modifier = Modifier.padding(top = 12.dp),
        )
        EffectSlider(
            label = stringResource(Res.string.effect_feedback),
            value = feedback,
            // Stops short of 1, where each repeat would come back as loud as the one before it and
            // the tail would never end. The ceiling belongs to the domain type, so the slider and
            // the two backends cannot drift apart on where "too much" is.
            valueRange = 0f..DelayEffect.MAX_FEEDBACK,
            readout = { "${(it * 100).roundToInt()} %" },
            onCommit = { viewModel.setDelayFeedback(it) },
            modifier = Modifier.padding(top = 12.dp),
        )
        EffectSlider(
            label = stringResource(Res.string.effect_mix),
            value = mix,
            valueRange = 0f..1f,
            readout = { "${(it * 100).roundToInt()} %" },
            onCommit = { viewModel.setDelayMix(it) },
            modifier = Modifier.padding(top = 12.dp),
        )
    }
}

/**
 * The reverb block: which room, how much of it, and the one-tap preset that uses it.
 *
 * There are no sliders for the room's own shape — length, pre-delay, damping are a recipe the
 * generator owns, and exposing them would mean four numbers to get wrong instead of a name to
 * recognise.
 */
@Composable
fun ReverbSection(viewModel: SettingsViewModel = koinViewModel()) {
    val preset by viewModel.reverbPreset.collectAsStateWithLifecycle()
    val mix by viewModel.reverbMix.collectAsStateWithLifecycle()

    LaunchedEffect(Unit) { viewModel.getAudioEffects() }

    // Dialog-open state lives here rather than in the view model: it is a piece of this screen's
    // scaffolding, not a setting, and nothing else ever needs to know it is open.
    var showHelp by remember { mutableStateOf(false) }

    EffectCard {
        // The help button sits OUTSIDE the scrolling chip row, pinned to the right edge, so it is
        // reachable whichever chips a narrow screen has scrolled away — a button that scrolls with
        // the chips is exactly the one you cannot find when "Cathedral" is off-screen.
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(modifier = Modifier.weight(1f)) {
                EffectPresetRow {
                    ReverbPreset.entries.forEach { option ->
                        Chip(
                            isSelected = option == preset,
                            text = stringResource(reverbPresetLabel(option)),
                            onClick = { viewModel.setReverbPreset(option) },
                        )
                    }
                }
            }
            RippleIconButton(
                imageVector = SimpIcons.Help,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                onClick = { showHelp = true },
            )
        }
        EffectSlider(
            label = stringResource(Res.string.effect_mix),
            value = mix,
            valueRange = 0f..1f,
            readout = { "${(it * 100).roundToInt()} %" },
            onCommit = { viewModel.setReverbMix(it) },
            modifier = Modifier.padding(top = 12.dp),
        )
    }

    if (showHelp) {
        ReverbHelpDialog(onDismiss = { showHelp = false })
    }
}

/** Direction and explicit seconds per turn, not a combined intensity level. */
@Composable
fun EightDSection(viewModel: SettingsViewModel = koinViewModel()) {
    val direction by viewModel.eightDDirection.collectAsStateWithLifecycle()
    val period by viewModel.eightDPeriodSeconds.collectAsStateWithLifecycle()
    val secondsUnit = stringResource(Res.string.eight_d_seconds_unit)
    val periodLabel = stringResource(Res.string.eight_d_period)
    val periodLabelStyle = typo().bodySmall.copy(textDirection = TextDirection.Content)
    EffectCard {
        Text(
            text = stringResource(Res.string.eight_d_direction),
            style = typo().bodySmall,
            modifier = Modifier.padding(bottom = 8.dp),
        )
        LeftToRight {
            EffectPresetRow {
                Chip(
                    isSelected = direction == EightDDirection.LEFT_TO_RIGHT,
                    text = stringResource(Res.string.eight_d_left_to_right),
                    onClick = { viewModel.setEightDDirection(EightDDirection.LEFT_TO_RIGHT) },
                )
                Chip(
                    isSelected = direction == EightDDirection.RIGHT_TO_LEFT,
                    text = stringResource(Res.string.eight_d_right_to_left),
                    onClick = { viewModel.setEightDDirection(EightDDirection.RIGHT_TO_LEFT) },
                )
            }
        }
        LeftToRight {
            Column {
                EffectSlider(
                    label = periodLabel,
                    labelStyle = periodLabelStyle,
                    value = period,
                    valueRange = EightDEffect.MIN_PERIOD_SECONDS..EightDEffect.MAX_PERIOD_SECONDS,
                    snap = EightDEffect::normalizePeriod,
                    readout = {
                        val seconds = EightDEffect.normalizePeriod(it)
                        "${if (seconds % 1f == 0f) seconds.toInt().toString() else seconds.toString()} $secondsUnit"
                    },
                    onCommit = viewModel::setEightDPeriodSeconds,
                    modifier = Modifier.padding(top = 12.dp),
                )
                // Match the Slider's weighted width, excluding its existing 60dp value + 12dp gap.
                Row(
                    modifier = Modifier.fillMaxWidth().padding(end = EFFECT_READOUT_WIDTH + 12.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text("${EightDEffect.MIN_PERIOD_SECONDS.toInt()} $secondsUnit", style = typo().bodySmall)
                    Text("${EightDEffect.MAX_PERIOD_SECONDS.toInt()} $secondsUnit", style = typo().bodySmall)
                }
            }
        }
    }
}

/** Chorus and flanger are one effect with two characters, so they share the three sliders. */
@Composable
fun ModulationSection(viewModel: SettingsViewModel = koinViewModel()) {
    val tone by viewModel.toneSettings.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { viewModel.getAudioEffects() }
    val modulation = tone.modulation

    EffectCard {
        EffectPresetRow {
            ModulationType.entries.forEach { type ->
                Chip(
                    isSelected = type == modulation.type,
                    text =
                        stringResource(
                            when (type) {
                                ModulationType.CHORUS -> Res.string.modulation_chorus
                                ModulationType.FLANGER -> Res.string.modulation_flanger
                            },
                        ),
                    onClick = { viewModel.setModulationType(type) },
                )
            }
        }
        EffectSlider(
            label = stringResource(Res.string.effect_speed),
            value = modulation.speedHz,
            valueRange = ModulationEffect.MIN_SPEED_HZ..ModulationEffect.MAX_SPEED_HZ,
            snap = { (it * 10).roundToInt() / 10f },
            readout = { "${(it * 10).roundToInt() / 10f} Hz" },
            onCommit = viewModel::setModulationSpeedHz,
            modifier = Modifier.padding(top = 12.dp),
        )
        EffectSlider(
            label = stringResource(Res.string.effect_depth),
            value = modulation.depth,
            valueRange = 0f..1f,
            readout = { "${(it * 100).roundToInt()} %" },
            onCommit = viewModel::setModulationDepth,
            modifier = Modifier.padding(top = 12.dp),
        )
        EffectSlider(
            label = stringResource(Res.string.effect_mix),
            value = modulation.mix,
            valueRange = 0f..1f,
            readout = { "${(it * 100).roundToInt()} %" },
            onCommit = viewModel::setModulationMix,
            modifier = Modifier.padding(top = 12.dp),
        )
    }
}

@Composable
fun DistortionSection(viewModel: SettingsViewModel = koinViewModel()) {
    val tone by viewModel.toneSettings.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { viewModel.getAudioEffects() }
    EffectCard {
        EffectSlider(
            label = stringResource(Res.string.effect_amount),
            value = tone.distortion,
            valueRange = 0f..1f,
            readout = { "${(it * 100).roundToInt()} %" },
            onCommit = viewModel::setDistortionAmount,
        )
    }
}

@Composable
fun CrossfeedSection(viewModel: SettingsViewModel = koinViewModel()) {
    val tone by viewModel.toneSettings.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { viewModel.getAudioEffects() }
    EffectCard {
        EffectPresetRow {
            CrossfeedLevel.entries.forEach { level ->
                Chip(
                    isSelected = level == tone.crossfeed,
                    text =
                        stringResource(
                            when (level) {
                                CrossfeedLevel.LIGHT -> Res.string.effect_level_light
                                CrossfeedLevel.MEDIUM -> Res.string.effect_level_medium
                                CrossfeedLevel.STRONG -> Res.string.effect_level_strong
                            },
                        ),
                    onClick = { viewModel.setCrossfeedLevel(level) },
                )
            }
        }
    }
}

@Composable
fun NightModeSection(viewModel: SettingsViewModel = koinViewModel()) {
    val tone by viewModel.toneSettings.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { viewModel.getAudioEffects() }
    EffectCard {
        EffectPresetRow {
            NightLevel.entries.forEach { level ->
                Chip(
                    isSelected = level == tone.night,
                    text =
                        stringResource(
                            when (level) {
                                NightLevel.LIGHT -> Res.string.effect_level_light
                                NightLevel.MEDIUM -> Res.string.effect_level_medium
                                NightLevel.STRONG -> Res.string.effect_level_strong
                            },
                        ),
                    onClick = { viewModel.setNightModeLevel(level) },
                )
            }
        }
    }
}

@Composable
fun MonoBalanceSection(viewModel: SettingsViewModel = koinViewModel()) {
    val tone by viewModel.toneSettings.collectAsStateWithLifecycle()
    LaunchedEffect(Unit) { viewModel.getAudioEffects() }
    val left = stringResource(Res.string.balance_left_short)
    val right = stringResource(Res.string.balance_right_short)
    val balanceLabel = stringResource(Res.string.balance)
    val balanceLabelStyle = typo().bodySmall.copy(textDirection = TextDirection.Content)

    EffectCard {
        EffectPresetRow {
            Chip(
                isSelected = !tone.outputMix.mono,
                text = stringResource(Res.string.channels_stereo),
                onClick = { viewModel.setOutputMono(false) },
            )
            Chip(
                isSelected = tone.outputMix.mono,
                text = stringResource(Res.string.channels_mono),
                onClick = { viewModel.setOutputMono(true) },
            )
        }
        // Left is the left ear in every language.
        LeftToRight {
            Column {
                EffectSlider(
                    label = balanceLabel,
                    labelStyle = balanceLabelStyle,
                    value = tone.outputMix.balance,
                    valueRange = -1f..1f,
                    // Whole percents, and a centre wide enough to land on.
                    snap = { value -> ((value * 100).roundToInt() / 100f).takeIf { abs(it) > BALANCE_CENTRE } ?: 0f },
                    readout = {
                        val percent = (it * 100).roundToInt()
                        when {
                            percent < 0 -> "$left ${-percent} %"
                            percent > 0 -> "$right $percent %"
                            else -> "0 %"
                        }
                    },
                    onCommit = viewModel::setOutputBalance,
                    centered = true,
                    modifier = Modifier.padding(top = 12.dp),
                )
                // Match the Slider's weighted width, excluding its 60dp value + 12dp gap.
                Row(
                    modifier = Modifier.fillMaxWidth().padding(end = EFFECT_READOUT_WIDTH + 12.dp),
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(stringResource(Res.string.balance_left), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Text(stringResource(Res.string.balance_right), style = typo().bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
    }
}

/**
 * What the four rooms and the mix slider actually do, in the user's language.
 *
 * The three figures under each preset are read off [ReverbPreset] itself rather than typed into
 * the strings, for the same reason the equalizer derives its band labels from the filter's own
 * centre list: a number that lives in two places drifts, and nothing catches a help text that
 * describes a room the generator no longer builds. Only the prose is a resource.
 */
@Composable
private fun ReverbHelpDialog(onDismiss: () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = {
            Text(
                text = stringResource(Res.string.reverb_help_title),
                style = typo().titleSmall,
            )
        },
        text = {
            Column(
                modifier = Modifier.verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(text = stringResource(Res.string.reverb_help_intro), style = typo().bodySmall)
                ReverbPreset.entries.forEach { preset ->
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        Text(
                            text = stringResource(reverbPresetLabel(preset)),
                            style = typo().labelMedium,
                        )
                        Text(
                            text =
                                stringResource(Res.string.reverb_help_rt60, formatSeconds(preset.rt60Ms)) + " · " +
                                    stringResource(Res.string.reverb_help_predelay, "${preset.preDelayMs} ms") + " · " +
                                    stringResource(Res.string.reverb_help_damping, formatKiloHertz(preset.dampingHz)),
                            style = typo().bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                        Text(text = stringResource(reverbPresetHelp(preset)), style = typo().bodySmall)
                    }
                }
                Text(text = stringResource(Res.string.reverb_help_rt60_meaning), style = typo().bodySmall)
                Text(text = stringResource(Res.string.reverb_help_predelay_meaning), style = typo().bodySmall)
                Text(text = stringResource(Res.string.reverb_help_damping_meaning), style = typo().bodySmall)
                Text(text = stringResource(Res.string.reverb_help_mix), style = typo().bodySmall)
            }
        },
        confirmButton = {
            TextButton(onClick = onDismiss) {
                Text(text = stringResource(Res.string.ok))
            }
        },
    )
}

private fun reverbPresetHelp(preset: ReverbPreset): StringResource =
    when (preset) {
        ReverbPreset.ROOM -> Res.string.reverb_help_room
        ReverbPreset.HALL -> Res.string.reverb_help_hall
        ReverbPreset.PLATE -> Res.string.reverb_help_plate
        ReverbPreset.CATHEDRAL -> Res.string.reverb_help_cathedral
    }

/**
 * `600` → `0.6 s`, `2200` → `2.2 s`, `4000` → `4.0 s`.
 *
 * Integer arithmetic on tenths rather than a format string: common code has no `String.format`,
 * and the one-decimal shape is the whole point — `4 s` next to `2.2 s` reads as two different
 * kinds of number.
 */
private fun formatSeconds(ms: Int): String {
    val tenths = (ms + 50) / 100
    return "${tenths / 10}.${tenths % 10} s"
}

/** `6000` → `6 kHz`, `4500` → `4.5 kHz`; the decimal only appears when it carries information. */
private fun formatKiloHertz(hz: Int): String {
    val tenths = (hz + 50) / 100
    return if (tenths % 10 == 0) "${tenths / 10} kHz" else "${tenths / 10}.${tenths % 10} kHz"
}

/**
 * The surface both blocks sit on — the equalizer card's treatment, kept identical on purpose.
 *
 * Each block is one control made of several widgets, and without a card behind it the chips, the
 * sliders and the button read as unrelated rows in the settings list.
 */
@Composable
internal fun EffectCard(content: @Composable ColumnScope.() -> Unit) {
    Surface(
        modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp),
        shape = RoundedCornerShape(12.dp),
        color = MaterialTheme.colorScheme.surfaceContainerHigh,
    ) {
        Column(
            modifier = Modifier.fillMaxWidth().padding(16.dp),
            content = content,
        )
    }
}

/**
 * A row of preset chips.
 *
 * Scrolls sideways rather than wrapping: four rooms including "Cathedral" do not fit across a phone
 * in every language, and a row that reflows to two lines moves every chip under the finger that is
 * reaching for one. Carries no label — a filled chip among empty ones is already legible as a
 * choice, and the block's own switch above says what is being chosen.
 */
@Composable
private fun EffectPresetRow(chips: @Composable () -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        chips()
    }
}

/**
 * One labelled slider with its number beside it.
 *
 * [value] is the stored setting; the thumb follows a local draft while a finger is down and only
 * [onCommit] reaches storage, on release. Every write lands in the preferences file and from there
 * in the audio chain — which on desktop drains and rebuilds mpv's whole filter graph — so applying
 * per frame would rebuild it on every pixel of a drag.
 *
 * The draft is handed back to the stored value by the [LaunchedEffect], not at release: clearing it
 * in [Slider.onValueChangeFinished] would show the pre-drag number for the length of that round
 * trip through storage.
 *
 * [centered] fills the track from its middle instead of its start, for a value that goes both ways.
 */
@Composable
private fun EffectSlider(
    label: String,
    value: Float,
    valueRange: ClosedFloatingPointRange<Float>,
    readout: (Float) -> String,
    onCommit: (Float) -> Unit,
    modifier: Modifier = Modifier,
    snap: (Float) -> Float = { it },
    labelStyle: TextStyle? = null,
    centered: Boolean = false,
) {
    var draft by remember { mutableStateOf<Float?>(null) }
    LaunchedEffect(value) { draft = null }
    val shown = draft ?: value

    Column(modifier = modifier.fillMaxWidth()) {
        Text(
            text = label,
            style = labelStyle ?: typo().bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(bottom = 4.dp),
        )
        Row(
            modifier = Modifier.fillMaxWidth(),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            val onValueChange = { moved: Float -> draft = snap(moved).coerceIn(valueRange.start, valueRange.endInclusive) }
            val onFinished = { draft?.let(onCommit) ?: Unit }
            if (centered) {
                val interactionSource = remember { MutableInteractionSource() }
                ValueSlider(
                    value = shown,
                    onValueChange = onValueChange,
                    onValueChangeFinished = onFinished,
                    thumb = { SliderDefaults.Thumb(interactionSource) },
                    track = { SliderDefaults.CenteredTrack(it) },
                    interactionSource = interactionSource,
                    valueRange = valueRange,
                    modifier = Modifier.weight(1f),
                )
            } else {
                Slider(
                    value = shown,
                    onValueChange = onValueChange,
                    onValueChangeFinished = onFinished,
                    valueRange = valueRange,
                    modifier = Modifier.weight(1f),
                )
            }
            Text(
                text = readout(shown),
                style = typo().bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                textAlign = TextAlign.End,
                modifier = Modifier.width(EFFECT_READOUT_WIDTH),
            )
        }
    }
}
