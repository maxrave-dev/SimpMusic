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

package com.maxrave.simpmusic.wear.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.wear.compose.material3.ColorScheme
import androidx.wear.compose.material3.MaterialTheme
import androidx.wear.compose.material3.Typography
import com.maxrave.simpmusic.wear.R

/** The phone app's default dark scheme, over the black a watch's screen saves power with. */
private val colors =
    ColorScheme(
        primary = Color(0xFF8BD0EF),
        primaryDim = Color(0xFF6FB4D2),
        onPrimary = Color(0xFF003546),
        primaryContainer = Color(0xFF354A53),
        onPrimaryContainer = Color.White,
        secondary = Color(0xFFB4CAD5),
        onSecondary = Color(0xFF1F333C),
        secondaryContainer = Color(0xFF354A53),
        onSecondaryContainer = Color.White,
        surfaceContainerLow = Color(0xFF171C1F),
        surfaceContainer = Color(0xFF1B2023),
        surfaceContainerHigh = Color(0xFF262B2D),
        onSurface = Color.White,
        onSurfaceVariant = Color(0xFFC0C8CD),
        outline = Color(0xFF8A9297),
        outlineVariant = Color(0xFF40484C),
        background = Color.Black,
        onBackground = Color.White,
    )

private val poppins = FontFamily(Font(R.font.poppins_medium))

/** Style by style: each brings a font of its own, so Typography's defaultFontFamily changes none of them. */
private val typography =
    with(Typography()) {
        copy(
            displayLarge = displayLarge.copy(fontFamily = poppins),
            displayMedium = displayMedium.copy(fontFamily = poppins),
            displaySmall = displaySmall.copy(fontFamily = poppins),
            titleLarge = titleLarge.copy(fontFamily = poppins),
            titleMedium = titleMedium.copy(fontFamily = poppins),
            titleSmall = titleSmall.copy(fontFamily = poppins),
            labelLarge = labelLarge.copy(fontFamily = poppins),
            labelMedium = labelMedium.copy(fontFamily = poppins),
            labelSmall = labelSmall.copy(fontFamily = poppins),
            bodyLarge = bodyLarge.copy(fontFamily = poppins),
            bodyMedium = bodyMedium.copy(fontFamily = poppins),
            bodySmall = bodySmall.copy(fontFamily = poppins),
            bodyExtraSmall = bodyExtraSmall.copy(fontFamily = poppins),
            numeralExtraLarge = numeralExtraLarge.copy(fontFamily = poppins),
            numeralLarge = numeralLarge.copy(fontFamily = poppins),
            numeralMedium = numeralMedium.copy(fontFamily = poppins),
            numeralSmall = numeralSmall.copy(fontFamily = poppins),
            numeralExtraSmall = numeralExtraSmall.copy(fontFamily = poppins),
        )
    }

@Composable
fun WearTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = colors, typography = typography, content = content)
}
