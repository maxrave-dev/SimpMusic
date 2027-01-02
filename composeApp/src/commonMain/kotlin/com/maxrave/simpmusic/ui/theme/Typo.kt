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

package com.maxrave.simpmusic.ui.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.isSpecified
import androidx.compose.ui.unit.sp
import org.jetbrains.compose.resources.Font
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.poppins_medium

/** The app's text font: the device's own with "Use system font" on ([LocalSystemFont]), Poppins otherwise. */
@Composable
fun fontFamily(): FontFamily = if (LocalSystemFont.current) FontFamily.Default else poppinsFontFamily()

/** Poppins whatever the setting says, for designs drawn in it, such as the listening receipt. */
@Composable
fun poppinsFontFamily(): FontFamily =
    FontFamily(
        Font(Res.font.poppins_medium, FontWeight.Normal, FontStyle.Normal),
    )

/**
 * When true, [typo] keeps the original always-light text colors (pure white titles, #A8A8A8 body)
 * regardless of theme. Immersive screens drawn over dark artwork provide `true` so their text stays
 * readable at light theme. Everything else leaves it false and gets theme-aware colors.
 */
val LocalForceDarkText = staticCompositionLocalOf { false }

/** Settings › Interface › Text size, stored as the entry's name under [TEXT_SIZE_KEY]. */
enum class TextSize(
    val scale: Float,
) {
    SMALL(0.9f),
    DEFAULT(1f),
    LARGE(1.1f),
}

const val TEXT_SIZE_KEY = "text_size"

fun String?.toTextSize(): TextSize = TextSize.entries.firstOrNull { it.name == this } ?: TextSize.DEFAULT

/**
 * How much larger or smaller than the default the app's text is, on top of the device's own font size.
 * Provided by [AppTheme], and by the Desktop mini player window, which sits outside it. [typo] applies it;
 * a size written without [typo] takes it through [scaledSp].
 */
val LocalTextScale = staticCompositionLocalOf { 1f }

/** A text size of its own, not one of [typo]'s, that still follows the Text size setting. */
@Composable
@ReadOnlyComposable
fun scaledSp(size: Number): TextUnit = (size.toFloat() * LocalTextScale.current).sp

/** Every role, the few [typo] leaves at Material's own sizes (buttons' labelLarge among them) included. */
private fun Typography.scaled(scale: Float): Typography =
    if (scale == 1f) {
        this
    } else {
        Typography(
            displayLarge = displayLarge.scaled(scale),
            displayMedium = displayMedium.scaled(scale),
            displaySmall = displaySmall.scaled(scale),
            headlineLarge = headlineLarge.scaled(scale),
            headlineMedium = headlineMedium.scaled(scale),
            headlineSmall = headlineSmall.scaled(scale),
            titleLarge = titleLarge.scaled(scale),
            titleMedium = titleMedium.scaled(scale),
            titleSmall = titleSmall.scaled(scale),
            bodyLarge = bodyLarge.scaled(scale),
            bodyMedium = bodyMedium.scaled(scale),
            bodySmall = bodySmall.scaled(scale),
            labelLarge = labelLarge.scaled(scale),
            labelMedium = labelMedium.scaled(scale),
            labelSmall = labelSmall.scaled(scale),
        )
    }

private fun TextStyle.scaled(scale: Float): TextStyle =
    copy(fontSize = fontSize * scale, lineHeight = if (lineHeight.isSpecified) lineHeight * scale else lineHeight)

private val MaterialTypography = Typography()

@Composable
fun typo(
    colorScheme: ColorScheme = MaterialTheme.colorScheme,
    forceDark: Boolean = LocalForceDarkText.current,
): Typography {
    val fontFamily = fontFamily()

    // Titles were pure white, everything else muted gray (#A8A8A8) in the old dark-only palette.
    // forceDark keeps that; otherwise both come from the scheme (theme-aware light/dark).
    val titleColor = if (forceDark) Color.White else colorScheme.onBackground
    val bodyColor = if (forceDark) Color(0xFFA8A8A8) else colorScheme.onSurfaceVariant

    // Right-to-left layouts only. Compose gives every paragraph the layout's direction unless told
    // otherwise (TextStyle.resolveTextDirection), so a Latin title or URL was laid out right-to-left:
    // its closing punctuation jumped to the front, and titles mixing Latin with Hebrew came out
    // scrambled. Content lets each paragraph take its direction from its own text. Content alone
    // would also move Latin text to the left edge, so Right keeps it on the layout's start edge,
    // where a TextView keeps it with gravity START.
    val rtl = LocalLayoutDirection.current == LayoutDirection.Rtl
    val textDirection = if (rtl) TextDirection.Content else TextDirection.Unspecified
    val textAlign = if (rtl) TextAlign.Right else TextAlign.Unspecified

    val typo =
        Typography(
            /***
             * This typo().is use for the title of the Playlist, Artist, Song, Album, etc. in Home, Mood, Genre, Playlist, etc.
             */
            titleSmall =
                TextStyle(
                    fontSize = 13.sp,
                    fontWeight = FontWeight.SemiBold,
                    fontFamily = fontFamily,
                    color = titleColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            titleMedium =
                TextStyle(
                    fontSize = 18.sp,
                    fontWeight = FontWeight.SemiBold,
                    fontFamily = fontFamily,
                    color = titleColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            titleLarge =
                TextStyle(
                    fontSize = 25.sp,
                    fontWeight = FontWeight.Bold,
                    fontFamily = fontFamily,
                    color = titleColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            bodySmall =
                TextStyle(
                    fontSize = 11.sp,
                    fontWeight = FontWeight.Normal,
                    fontFamily = fontFamily,
                    color = bodyColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            bodyMedium =
                TextStyle(
                    fontSize = 13.sp,
                    fontWeight = FontWeight.Normal,
                    fontFamily = fontFamily,
                    color = bodyColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            bodyLarge =
                TextStyle(
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Normal,
                    fontFamily = fontFamily,
                    color = bodyColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            displayLarge =
                TextStyle(
                    fontSize = 20.sp,
                    fontWeight = FontWeight.Normal,
                    fontFamily = fontFamily,
                    color = bodyColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            headlineMedium =
                TextStyle(
                    fontSize = 20.sp,
                    fontWeight = FontWeight.Bold,
                    fontFamily = fontFamily,
                    color = bodyColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            headlineLarge =
                TextStyle(
                    fontSize = 23.sp,
                    fontWeight = FontWeight.Bold,
                    fontFamily = fontFamily,
                    color = bodyColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            labelMedium =
                TextStyle(
                    fontSize = 16.sp,
                    fontWeight = FontWeight.Bold,
                    fontFamily = fontFamily,
                    color = bodyColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            labelSmall =
                TextStyle(
                    fontSize = 14.sp,
                    fontWeight = FontWeight.SemiBold,
                    fontFamily = fontFamily,
                    color = bodyColor,
                    textDirection = textDirection,
                    textAlign = textAlign,
                ),
            // Material's own size, weight and colour (none, so a button's text keeps the button's), in the app's font.
            labelLarge = MaterialTypography.labelLarge.copy(fontFamily = fontFamily),
            headlineSmall = MaterialTypography.headlineSmall.copy(fontFamily = fontFamily),
            displayMedium = MaterialTypography.displayMedium.copy(fontFamily = fontFamily),
            displaySmall = MaterialTypography.displaySmall.copy(fontFamily = fontFamily),
        )
    return typo.scaled(LocalTextScale.current)
}
