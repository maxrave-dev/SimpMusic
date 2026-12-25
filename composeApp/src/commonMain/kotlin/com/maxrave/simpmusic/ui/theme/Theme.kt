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

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material.ripple.RippleAlpha
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.LocalRippleConfiguration
import androidx.compose.material3.RippleConfiguration
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import com.materialkolor.PaletteStyle
import com.materialkolor.rememberDynamicColorScheme
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.simpmusic.expect.ui.SystemBarAppearanceEffect
import com.maxrave.simpmusic.expect.ui.platformDynamicColorScheme

/** The one corner every rounded artwork takes — covers, thumbnails, sleeves — as Spotify's 4dp. */
val ArtworkShape = RoundedCornerShape(4.dp)

/** True in dark theme. Provided by [AppTheme] so platform glass (blur/tint) can adapt reliably. */
val LocalIsDarkTheme = staticCompositionLocalOf { true }

/**
 * Whether liquid-glass surfaces may actually draw glass.
 *
 * Provided by [AppTheme] from the user's setting; the default is true so previews and anything
 * composed outside [AppTheme] keep today's look. The setting row is Android-only, so Desktop always
 * provides true — its capsule player and detail-screen buttons are glass by design, with no switch.
 */
val LocalLiquidGlassEnabled = staticCompositionLocalOf { true }

/**
 * Whether long text may scroll ([com.maxrave.simpmusic.extension.titleMarquee]). Provided by
 * [AppTheme] from the "Scroll long text" setting, and by the Desktop mini player window, which sits
 * outside it; true elsewhere, which is today's behaviour.
 */
val LocalTitleMarquee = staticCompositionLocalOf { true }

/**
 * Whether text uses the device's font instead of Poppins ([fontFamily]). Provided by [AppTheme] from the
 * "Use system font" setting, and by the Desktop mini player window, which sits outside it; false elsewhere.
 */
val LocalSystemFont = staticCompositionLocalOf { false }

/** Whether the AMOLED theme is on: pure black pages, which the Desktop panels follow too ([desktopPanelDark]). */
val LocalIsAmoled = staticCompositionLocalOf { false }

/**
 * The dark scheme to use for immersive screens while the app itself is on the light theme.
 * Provided by [AppTheme], consumed by [ForceDarkContent]; null only outside of [AppTheme].
 */
val LocalForcedDarkColorScheme = staticCompositionLocalOf<ColorScheme?> { null }

/**
 * The app's own scheme and light/dark, as [AppTheme] resolved them, so [SheetTheme] can give a sheet
 * the app theme back inside a [ForceDarkContent] screen. Null/true only outside of [AppTheme].
 */
val LocalAppColorScheme = staticCompositionLocalOf<ColorScheme?> { null }
val LocalAppIsDark = staticCompositionLocalOf { true }

/**
 * True inside a sheet that [SheetTheme] took out of a [ForceDarkContent] screen: the sheet follows the
 * app theme while the page behind it stays dark, which the sheet's glass has to account for.
 */
val LocalSheetOverDarkScreen = staticCompositionLocalOf { false }

/** Parses "RRGGBB" or "AARRGGBB" (optionally "#"-prefixed) into a [Color]; null if malformed. */
fun parseThemeColorHex(hex: String): Color? {
    val clean = hex.trim().removePrefix("#")
    val argb =
        when (clean.length) {
            6 -> "FF$clean"
            8 -> clean
            else -> return null
        }
    return argb.toLongOrNull(16)?.let { Color(it) }
}

/**
 * Neutral surfaces for the light theme, on a pure neutral-grey ramp (R=G=B, no seed tint);
 * primary/secondary/tertiary stay seed-derived. The page background is #FAFAFA (neutral tone 98,
 * the Material 3 stance) rather than pure white: a full-bleed #FFFFFF expanse glares on a large
 * desktop window, and even Apple — who pins systemBackground to white — puts #F2F2F7 behind
 * list pages. Pure white is kept for surfaceBright/surfaceContainerLowest so cards and sheets
 * still have a brighter-than-page tier to lift onto. Dark keeps the generated neutrals (a tone-6
 * page), not AMOLED pure black.
 */
private fun ColorScheme.withNeutralLightSurfaces(): ColorScheme =
    copy(
        background = Color(0xFFFAFAFA),
        onBackground = Color(0xFF1B1B1B),
        surface = Color(0xFFFAFAFA),
        onSurface = Color(0xFF1B1B1B),
        surfaceVariant = Color(0xFFE2E2E2),
        onSurfaceVariant = Color(0xFF474747),
        surfaceTint = primary,
        surfaceBright = Color(0xFFFFFFFF),
        surfaceDim = Color(0xFFDADADA),
        surfaceContainerLowest = Color(0xFFFFFFFF),
        surfaceContainerLow = Color(0xFFF7F7F7),
        surfaceContainer = Color(0xFFF1F1F1),
        surfaceContainerHigh = Color(0xFFECECEC),
        surfaceContainerHighest = Color(0xFFE6E6E6),
        outline = Color(0xFF777777),
        outlineVariant = Color(0xFFC7C7C7),
        inverseSurface = Color(0xFF303030),
        inverseOnSurface = Color(0xFFF1F1F1),
    )

internal const val HITESH_DARK = "HITESH_DARK"
internal const val HITESH_LIGHT = "HITESH_LIGHT"

internal fun String.isHiteshTheme() = this == HITESH_DARK || this == HITESH_LIGHT

internal val LocalHiteshTheme = staticCompositionLocalOf { false }

internal val hiteshSeed = Color(0xFF008653)

internal fun ColorScheme.withHiteshColors(dark: Boolean): ColorScheme =
    copy(
        background = if (dark) Color(0xFF123524) else Color(0xFFE3FFF0),
        onBackground = if (dark) Color(0xFFE6FFF0) else Color(0xFF0C3324),
        surface = if (dark) Color(0xFF123524) else Color(0xFFE3FFF0),
        onSurface = if (dark) Color(0xFFE6FFF0) else Color(0xFF0C3324),
        surfaceVariant = if (dark) Color(0xFF305541) else Color(0xFFBDEBD4),
        onSurfaceVariant = if (dark) Color(0xFFBADAC9) else Color(0xFF345947),
        surfaceBright = if (dark) Color(0xFF365E4A) else Color(0xFFF6FFFA),
        surfaceDim = if (dark) Color(0xFF0B291D) else Color(0xFFB5DFC9),
        surfaceContainerLowest = if (dark) Color(0xFF081F16) else Color(0xFFF7FFFB),
        surfaceContainerLow = if (dark) Color(0xFF173D2C) else Color(0xFFD8F9E8),
        surfaceContainer = if (dark) Color(0xFF1C4533) else Color(0xFFCDF5DF),
        surfaceContainerHigh = if (dark) Color(0xFF254E3B) else Color(0xFFC4EFD8),
        surfaceContainerHighest = if (dark) Color(0xFF305541) else Color(0xFFBAE8CF),
        primary = if (dark) Color(0xFF83E5AE) else Color(0xFF00683E),
        onPrimary = if (dark) Color(0xFF00391F) else Color(0xFFFFFFFF),
        primaryContainer = if (dark) Color(0xFF075331) else Color(0xFF98F3BE),
        onPrimaryContainer = if (dark) Color(0xFFAFFFD0) else Color(0xFF00391F),
        outline = if (dark) Color(0xFF91B5A1) else Color(0xFF547864),
        outlineVariant = if (dark) Color(0xFF426852) else Color(0xFF97C6AC),
        inverseSurface = if (dark) Color(0xFFD9F6E6) else Color(0xFF123524),
        inverseOnSurface = if (dark) Color(0xFF123524) else Color(0xFFE6FFF0),
        inversePrimary = if (dark) Color(0xFF00683E) else Color(0xFF83E5AE),
        surfaceTint = if (dark) Color(0xFF83E5AE) else Color(0xFF00683E),
    )

@OptIn(ExperimentalMaterial3ExpressiveApi::class, ExperimentalMaterial3Api::class)
@Composable
fun AppTheme(
    themeMode: String = DataStoreManager.THEME_MODE_DARK,
    themeColorSource: String = DataStoreManager.THEME_COLOR_DEFAULT,
    customThemeColor: Color? = null,
    liquidGlassEnabled: Boolean = true,
    titleMarquee: Boolean = true,
    systemFont: Boolean = false,
    textSize: TextSize = TextSize.DEFAULT,
    content:
        @Composable()
        () -> Unit,
) {
    val isDark = isDarkTheme(themeMode)
    val hitesh = themeMode.isHiteshTheme()
    val isAmoled = themeMode == DataStoreManager.THEME_MODE_AMOLED
    val wallpaperScheme =
        if (!hitesh && themeColorSource == DataStoreManager.THEME_COLOR_WALLPAPER) {
            platformDynamicColorScheme(isDark)?.let { scheme ->
                if (isAmoled) scheme.copy(background = Color.Black, surface = Color.Black) else scheme
            }
        } else {
            null
        }
    val seedColor =
        when {
            hitesh -> hiteshSeed
            themeColorSource == DataStoreManager.THEME_COLOR_CUSTOM -> customThemeColor ?: seed
            else -> seed
        }
    val colorScheme =
        wallpaperScheme
            ?: rememberDynamicColorScheme(
                seedColor = seedColor,
                isDark = isDark,
                // AMOLED theme: MaterialKolor pins background/surface to #000 and onBackground/onSurface to #FFF.
                isAmoled = isAmoled,
                style = PaletteStyle.TonalSpot,
                modifyColorScheme = { cs ->
                    when {
                        hitesh -> cs.withHiteshColors(isDark)
                        isDark -> cs
                        else -> cs.withNeutralLightSurfaces()
                    }
                },
            )
    // Immersive screens stay dark even at light theme (see [ForceDarkContent]). Resolve their scheme
    // once here instead of letting every such subtree build a palette of its own.
    val forcedDarkScheme =
        if (isDark) {
            colorScheme
        } else {
            rememberDynamicColorScheme(
                seedColor = seedColor,
                isDark = true,
                style = PaletteStyle.TonalSpot,
                modifyColorScheme = { if (hitesh) it.withHiteshColors(true) else it },
            )
        }
    SystemBarAppearanceEffect(isDark)
    // Provided outside the theme: typo() below reads them while building the theme's typography.
    CompositionLocalProvider(LocalSystemFont provides systemFont, LocalTextScale provides textSize.scale) {
        MaterialExpressiveTheme(
            colorScheme = colorScheme,
            content = {
                CompositionLocalProvider(
                    LocalRippleConfiguration provides SoftRippleConfiguration,
                    LocalContentColor provides colorScheme.onSurfaceVariant,
                    LocalIsDarkTheme provides isDark,
                    LocalForcedDarkColorScheme provides forcedDarkScheme,
                    LocalAppColorScheme provides colorScheme,
                    LocalAppIsDark provides isDark,
                    LocalLiquidGlassEnabled provides liquidGlassEnabled,
                    LocalTitleMarquee provides titleMarquee,
                    LocalHiteshTheme provides hitesh,
                    LocalIsAmoled provides isAmoled,
                    content = content,
                )
            },
            typography = typo(colorScheme),
        )
    }
}

/**
 * A quieter ripple than the Material default, applied app-wide.
 *
 * Material 3's own alphas are tuned for light surfaces; on the near-black background this app
 * uses they read as a grey flash rather than a touch response. Each value is roughly 40% of
 * the default — enough to register the touch, not enough to wash the surface.
 *
 * The colour is left unspecified on purpose, so the ripple keeps deriving from LocalContentColor
 * and stays correct inside [ForceDarkContent] subtrees, which run a different scheme.
 *
 * This reaches bare `Modifier.clickable` too, not just Material components: MaterialTheme
 * already provides `material3.ripple()` as LocalIndication, and that is the one indication that
 * reads this configuration. Nothing extra has to be provided for it.
 *
 * The (color, rippleAlpha) constructor is deprecated in favour of one that also takes a `focus`,
 * but that three-argument version is internal to material3, and the two public replacements —
 * (color) and (focus, color) — drop rippleAlpha entirely. Adjusting ripple alpha therefore has
 * no non-deprecated path in this version, so the warning is suppressed rather than designed
 * around. Revisit once material3 opens up the full constructor.
 */
@OptIn(ExperimentalMaterial3Api::class)
@Suppress("DEPRECATION")
private val SoftRippleConfiguration =
    RippleConfiguration(
        // Colour is deliberately left alone. Ripple derives it from LocalContentColor, which is
        // light on the dark theme and dark on the light one — always contrasting with what it
        // covers. Pinning a dark grey here instead made the ripple paint *darker* than the black
        // surface underneath, so a tap read as a sooty smudge rather than a highlight.
        // Alpha is the only lever that softens without changing which way the contrast runs.
        rippleAlpha =
            RippleAlpha(
                draggedAlpha = 0.06f,
                focusedAlpha = 0.04f,
                hoveredAlpha = 0.03f,
                pressedAlpha = 0.04f,
            ),
    )

/**
 * Wraps immersive screens — artist, album, playlist, local playlist, podcast and the players — which
 * always draw over dark artwork and must therefore render dark even on the light theme.
 *
 * [LocalForceDarkText] alone is not enough: it only recolors text through [typo]. Icons, buttons and
 * every other Material default read [LocalContentColor] and [MaterialTheme.colorScheme], which at
 * light theme resolve to dark-on-light and turn grey and unreadable over the artwork. Providing the
 * dark scheme here fixes the whole subtree in one place.
 */
@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun ForceDarkContent(content: @Composable () -> Unit) {
    val darkScheme = LocalForcedDarkColorScheme.current ?: MaterialTheme.colorScheme
    MaterialExpressiveTheme(
        colorScheme = darkScheme,
        content = {
            CompositionLocalProvider(
                LocalForceDarkText provides true,
                LocalIsDarkTheme provides true,
                LocalContentColor provides darkScheme.onSurfaceVariant,
                content = content,
            )
        },
        typography = typo(darkScheme, forceDark = true),
    )
}

/**
 * Gives a sheet the app theme back. Sheets follow the app theme on every platform, even when the
 * screen that opened them is forced dark ([ForceDarkContent]: Now Playing, Artist, Album, Playlist…);
 * without this they inherit the forced scheme, because a sheet keeps its caller's CompositionLocals.
 * Dialogs opened from a sheet take it too. Outside a forced-dark screen, and nested in another
 * [SheetTheme], it changes nothing.
 *
 * [com.maxrave.simpmusic.ui.component.SheetSurface] applies it to its content. A sheet that reads the
 * theme outside that content (a colour taken before the sheet opens, a full-screen sheet without a
 * SheetSurface, a dialog declared beside the sheet) wraps that part itself.
 */
@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun SheetTheme(content: @Composable () -> Unit) {
    val appScheme = LocalAppColorScheme.current
    if (!LocalForceDarkText.current || appScheme == null) {
        content()
        return
    }
    val appIsDark = LocalAppIsDark.current
    MaterialExpressiveTheme(
        colorScheme = appScheme,
        content = {
            CompositionLocalProvider(
                LocalForceDarkText provides false,
                LocalSheetOverDarkScreen provides true,
                LocalIsDarkTheme provides appIsDark,
                LocalContentColor provides appScheme.onSurfaceVariant,
                content = content,
            )
        },
        typography = typo(appScheme, forceDark = false),
    )
}

/**
 * Resolves the stored theme mode to a plain boolean.
 *
 * Pulled out of [AppTheme] so chrome living *outside* it can ask the same question — DesktopApp
 * themes the macOS system title bar before AppTheme is entered, so it has no MaterialTheme to read
 * and would otherwise need its own copy of this `when`.
 */
@Composable
fun isDarkTheme(themeMode: String): Boolean =
    when (themeMode) {
        HITESH_LIGHT, DataStoreManager.THEME_MODE_LIGHT -> false
        DataStoreManager.THEME_MODE_SYSTEM -> isSystemInDarkTheme()
        DataStoreManager.THEME_MODE_AMOLED -> true
        else -> true
    }
