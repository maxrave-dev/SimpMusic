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

package com.maxrave.simpmusic.server.bridge

import com.maxrave.common.SUPPORTED_LANGUAGE
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.DEFAULT_THEME_COLOR_HEX
import com.maxrave.domain.manager.DataStoreManager.Values.FALSE
import com.maxrave.domain.manager.DataStoreManager.Values.THEME_COLOR_CUSTOM
import com.maxrave.domain.manager.DataStoreManager.Values.THEME_COLOR_DEFAULT
import com.maxrave.domain.manager.DataStoreManager.Values.THEME_COLOR_WALLPAPER
import com.maxrave.domain.manager.DataStoreManager.Values.THEME_MODE_AMOLED
import com.maxrave.domain.manager.DataStoreManager.Values.THEME_MODE_DARK
import com.maxrave.domain.manager.DataStoreManager.Values.THEME_MODE_LIGHT
import com.maxrave.domain.manager.DataStoreManager.Values.THEME_MODE_SYSTEM
import com.maxrave.domain.manager.DataStoreManager.Values.TRUE
import com.maxrave.domain.manager.NetworkPrefs
import com.maxrave.ktorext.network.AppNetwork
import com.maxrave.simpmusic.server.http.PreferencesDto
import java.util.Locale
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.flow.emitAll
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.flow.map

internal const val MINI_WINDOW_BOUNDS = "desktop_mini_window_bounds"

/** Whether the agent is there as a pet, as in composeApp's AgentPet.kt, and where in the window it stands. */
internal const val AGENT_PET = "agent_pet"
internal const val PET_PLACE = "desktop_pet_place"

internal fun DataStoreManager.uiPreferences(): Flow<PreferencesDto> =
    combine<String?, PreferencesDto>(
        themeMode,
        themeColorSource,
        customThemeColor,
        getString("text_size"),
        getString("system_font"),
        getString("title_marquee"),
        enableLiquidGlass,
        getString("liquid_glass_tint"),
        language,
        getString(NetworkPrefs.OFFLINE_ONLY),
        lyricsOffsetMs.map(Int::toString),
        getString(MINI_WINDOW_BOUNDS),
        localTrackingEnabled,
        loggedIn,
        getString("animated_lyrics_background"),
        getString("lyrics_background_pulse"),
        flow {
            AppNetwork.awaitLoaded()
            emitAll(AppNetwork.settings.map { if (it.proxy != null || it.dohUrl != null) TRUE else FALSE })
        },
        getString(AGENT_PET),
        getString(PET_PLACE),
    ) { values ->
        parseUiPreferences(
            themeMode = values[0],
            themeColorSource = values[1],
            customThemeColor = values[2],
            textSize = values[3],
            systemFont = values[4],
            titleMarquee = values[5],
            liquidGlass = values[6],
            liquidGlassTint = values[7],
            language = values[8],
            downloadedOnly = values[9],
            lyricsOffsetMs = values[10]?.toIntOrNull() ?: 0,
            miniWindowBounds = values[11].orEmpty(),
            localTracking = values[12] == TRUE,
            signedIn = values[13] == TRUE,
            animatedLyricsBackground = values[14] == TRUE,
            lyricsBackgroundPulse = values[15] == TRUE,
            relayCovers = values[16] == TRUE,
            pet = values[17] == TRUE,
            petPlace = values[18].orEmpty(),
        )
    }.distinctUntilChanged()

internal fun parseUiPreferences(
    themeMode: String? = null,
    themeColorSource: String? = null,
    customThemeColor: String? = null,
    textSize: String? = null,
    systemFont: String? = null,
    titleMarquee: String? = null,
    liquidGlass: String? = null,
    liquidGlassTint: String? = null,
    language: String? = SUPPORTED_LANGUAGE.codes.first(),
    downloadedOnly: String? = null,
    lyricsOffsetMs: Int = 0,
    miniWindowBounds: String = "",
    localTracking: Boolean = false,
    signedIn: Boolean = false,
    animatedLyricsBackground: Boolean = false,
    lyricsBackgroundPulse: Boolean = false,
    relayCovers: Boolean = false,
    pet: Boolean = false,
    petPlace: String = "",
): PreferencesDto =
    PreferencesDto(
        themeMode =
            when (val mode = themeMode.orEmpty()) {
                THEME_MODE_SYSTEM, THEME_MODE_LIGHT, THEME_MODE_AMOLED -> mode
                else -> THEME_MODE_DARK
            },
        themeColorSource =
            when (val source = themeColorSource.orEmpty()) {
                THEME_COLOR_WALLPAPER, THEME_COLOR_CUSTOM -> source
                else -> THEME_COLOR_DEFAULT
            },
        customThemeColor = customThemeColor ?: DEFAULT_THEME_COLOR_HEX,
        textSize =
            when (val size = textSize.orEmpty()) {
                "SMALL", "LARGE" -> size
                else -> "DEFAULT"
            },
        systemFont = systemFont == TRUE,
        titleMarquee = titleMarquee != FALSE,
        liquidGlass = liquidGlass == TRUE,
        liquidGlassTint = liquidGlassTint?.toFloatOrNull()?.takeIf { it.isFinite() }?.coerceIn(0f, 1f) ?: 0.5f,
        language = resolveDesktopLocale(language).toLanguageTag(),
        downloadedOnly = downloadedOnly == TRUE,
        lyricsOffsetMs = lyricsOffsetMs,
        miniWindowBounds = miniWindowBounds,
        localTracking = localTracking,
        signedIn = signedIn,
        animatedLyricsBackground = animatedLyricsBackground,
        lyricsBackgroundPulse = lyricsBackgroundPulse,
        relayCovers = relayCovers,
        pet = pet,
        petPlace = petPlace,
    )

private val INITIAL_SYSTEM_LOCALE: Locale = Locale.getDefault()
private val ANDROID_REGION_SUBTAG_REGEX = Regex("-r([A-Za-z]{2})(?=-|$)")

internal fun resolveDesktopLocale(
    storedLanguage: String?,
    systemDefault: Locale = INITIAL_SYSTEM_LOCALE,
): Locale {
    val primaryTag =
        storedLanguage
            ?.substringBefore(',')
            ?.trim()
            .orEmpty()
    if (primaryTag.isEmpty()) {
        return systemDefault
    }
    val normalized =
        primaryTag
            .replace('_', '-')
            .replace(ANDROID_REGION_SUBTAG_REGEX, "-$1")
    val mapped =
        if (normalized.equals("id-ID", ignoreCase = true)) {
            "in-ID"
        } else {
            normalized
        }
    val parsed = Locale.forLanguageTag(mapped)
    if (parsed.language.isBlank() || parsed.language.equals("und", ignoreCase = true)) {
        return systemDefault
    }
    return parsed
}
