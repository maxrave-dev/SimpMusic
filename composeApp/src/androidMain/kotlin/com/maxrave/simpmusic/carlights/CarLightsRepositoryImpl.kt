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

package com.maxrave.simpmusic.carlights

import com.maxrave.simpmusic.ui.theme.HITESH_DARK
import com.maxrave.simpmusic.ui.theme.HITESH_LIGHT
import com.maxrave.simpmusic.ui.theme.hiteshSeed
import com.maxrave.simpmusic.ui.theme.isHiteshTheme
import com.maxrave.simpmusic.ui.theme.withHiteshColors
import android.content.ComponentCallbacks
import android.content.Context
import android.content.Intent
import android.content.res.Configuration
import android.location.LocationManager
import android.os.Build
import android.provider.Settings
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.ui.graphics.toArgb
import androidx.core.location.LocationManagerCompat
import com.materialkolor.PaletteStyle
import com.materialkolor.dynamicColorScheme
import com.maxrave.domain.manager.CarPrefs
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.CarLightDevice
import com.maxrave.domain.repository.CarLightStatus
import com.maxrave.domain.repository.CarLightsRepository
import com.maxrave.simpmusic.ui.theme.parseThemeColorHex
import com.maxrave.simpmusic.ui.theme.seed
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.awaitClose
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.callbackFlow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import kotlinx.coroutines.launch
import android.graphics.Color as AndroidColor

/**
 * Car lights on Android: [CarLightsController] does the Bluetooth, this keeps it in step with the
 * settings and paints the zones with the app's own theme colours (Default, Custom or Wallpaper, light or
 * dark), never with what is on screen, so they hold while the screen is off.
 */
internal class CarLightsRepositoryImpl(
    context: Context,
    private val dataStoreManager: DataStoreManager,
) : CarLightsRepository {
    private val appContext = context.applicationContext
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    private val controller =
        CarLightsController(appContext) { address, name ->
            scope.launch {
                dataStoreManager.putString(CarPrefs.LIGHTS_ADDRESS, address)
                if (name.isNotEmpty()) dataStoreManager.putString(CarPrefs.LIGHTS_NAME, name)
            }
        }

    private val _status = MutableStateFlow<CarLightStatus>(CarLightStatus.Off)
    override val status: StateFlow<CarLightStatus> = _status
    override val devices: StateFlow<List<CarLightDevice>> = controller.discovered
    override val scanning: StateFlow<Boolean> = controller.discovering

    private data class Config(
        val enabled: Boolean,
        val autoConnect: Boolean,
        val address: String,
        val name: String,
    )

    init {
        val config =
            combine(
                dataStoreManager.getString(CarPrefs.LIGHTS_ENABLED),
                dataStoreManager.getString(CarPrefs.LIGHTS_AUTO_CONNECT),
                dataStoreManager.getString(CarPrefs.LIGHTS_ADDRESS),
                dataStoreManager.getString(CarPrefs.LIGHTS_NAME),
            ) { enabled, auto, address, name ->
                Config(enabled == DataStoreManager.TRUE, auto != DataStoreManager.FALSE, address.orEmpty(), name.orEmpty())
            }.distinctUntilChanged()
        scope.launch {
            config.collect { controller.configure(it.enabled, it.autoConnect, it.address, it.name) }
        }
        scope.launch {
            combine(
                config,
                controller.link,
                controller.connectedName,
                controller.bluetoothOn,
                controller.locationOn,
            ) { cfg, link, connectedName, bluetoothOn, locationOn ->
                val name = connectedName ?: cfg.name.ifEmpty { cfg.address }
                when {
                    !cfg.enabled -> CarLightStatus.Off
                    !bluetoothOn -> CarLightStatus.NeedsBluetooth
                    !locationOn -> CarLightStatus.LocationOff
                    link == CarLightsLink.CONNECTED -> CarLightStatus.Connected(name)
                    link == CarLightsLink.CONNECTING -> CarLightStatus.Connecting(name)
                    link == CarLightsLink.WAITING -> CarLightStatus.Waiting(name)
                    else -> CarLightStatus.Off
                }
            }.collect { _status.value = it }
        }
        scope.launch {
            val theme =
                combine(
                    dataStoreManager.themeMode,
                    dataStoreManager.themeColorSource,
                    dataStoreManager.customThemeColor,
                    systemDark(),
                ) { mode, source, custom, systemDark -> palette(mode, source, custom, systemDark) }
            val roles =
                combine(
                    dataStoreManager.getString(CarPrefs.LIGHTS_ZONE_CENTRAL),
                    dataStoreManager.getString(CarPrefs.LIGHTS_ZONE_DOORS),
                    dataStoreManager.getString(CarPrefs.LIGHTS_ZONE_REAR),
                ) { central, doors, rear ->
                    Triple(central ?: CarPrefs.ROLE_PRIMARY, doors ?: CarPrefs.ROLE_SECONDARY, rear ?: CarPrefs.ROLE_OFF)
                }
            combine(theme, roles) { (primary, secondary), (central, doors, rear) ->
                fun colorFor(role: String) =
                    when (role) {
                        CarPrefs.ROLE_PRIMARY -> primary
                        CarPrefs.ROLE_SECONDARY -> secondary
                        else -> null
                    }
                buildMap {
                    colorFor(central)?.let { put(CarLightProtocol.ZONE_CENTRAL, it) }
                    colorFor(doors)?.let { put(CarLightProtocol.ZONE_DOORS, it) }
                    colorFor(rear)?.let { put(CarLightProtocol.ZONE_REAR, it) }
                }
            }.distinctUntilChanged()
                .collect { controller.setZoneColors(it) }
        }
    }

    override fun startScan() = controller.startDiscovery()

    override fun stopScan() = controller.cancelDiscovery()

    override fun bluetoothBlocksScan(): Boolean = controller.bluetoothBlocksScan()

    override fun locationBlocksScan(): Boolean {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) return false
        val locationManager = appContext.getSystemService(LocationManager::class.java) ?: return true
        return !LocationManagerCompat.isLocationEnabled(locationManager)
    }

    override fun openLocationSettings() {
        runCatching {
            appContext.startActivity(Intent(Settings.ACTION_LOCATION_SOURCE_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        }
    }

    override fun openBluetoothSettings() {
        runCatching {
            appContext.startActivity(Intent(Settings.ACTION_BLUETOOTH_SETTINGS).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
        }
    }

    override fun connect(device: CarLightDevice) {
        controller.connect(device)
    }

    override fun disconnect() = controller.disconnect()

    override fun forget() {
        controller.forget {
            scope.launch {
                dataStoreManager.putString(CarPrefs.LIGHTS_ADDRESS, "")
                dataStoreManager.putString(CarPrefs.LIGHTS_NAME, "")
            }
        }
    }

    override fun refresh() = controller.refresh()

    /** Primary and secondary as 0xRRGGBB, from the same scheme the app's theme draws with. */
    private fun palette(
        mode: String,
        source: String,
        customHex: String,
        systemDark: Boolean,
    ): Pair<Int, Int> {
        val isDark =
            when (mode) {
                HITESH_LIGHT, DataStoreManager.THEME_MODE_LIGHT -> false
                HITESH_DARK, DataStoreManager.THEME_MODE_DARK, DataStoreManager.THEME_MODE_AMOLED -> true
                else -> systemDark
            }
        val scheme =
            if (mode.isHiteshTheme()) {
                dynamicColorScheme(seedColor = hiteshSeed, isDark = isDark, style = PaletteStyle.TonalSpot)
                    .withHiteshColors(isDark)
            } else if (source == DataStoreManager.THEME_COLOR_WALLPAPER && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                if (isDark) dynamicDarkColorScheme(appContext) else dynamicLightColorScheme(appContext)
            } else {
                val seedColor = if (source == DataStoreManager.THEME_COLOR_CUSTOM) parseThemeColorHex(customHex) ?: seed else seed
                dynamicColorScheme(seedColor = seedColor, isDark = isDark, style = PaletteStyle.TonalSpot)
            }
        return boostForLed(scheme.primary.toArgb()) to boostForLed(scheme.secondary.toArgb())
    }

    /** The system's dark mode, followed live, for the System theme. */
    private fun systemDark(): Flow<Boolean> =
        callbackFlow {
            fun Configuration.isNight() = (uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES
            val callbacks =
                object : ComponentCallbacks {
                    override fun onConfigurationChanged(newConfig: Configuration) {
                        trySend(newConfig.isNight())
                    }

                    @Deprecated("Required by ComponentCallbacks before API 34")
                    override fun onLowMemory() = Unit
                }
            appContext.registerComponentCallbacks(callbacks)
            trySend(appContext.resources.configuration.isNight())
            awaitClose { appContext.unregisterComponentCallbacks(callbacks) }
        }.distinctUntilChanged()

    // From Metrolist's CarLights.kt: pale Material tones show as near white on RGB LEDs, so the hue is
    // kept and the saturation and brightness pushed up. A grey stays grey.
    private fun boostForLed(argb: Int): Int {
        val rgb = argb and 0xFFFFFF
        val hsv = FloatArray(3)
        AndroidColor.RGBToHSV((rgb shr 16) and 0xFF, (rgb shr 8) and 0xFF, rgb and 0xFF, hsv)
        if (hsv[1] < NEUTRAL_SATURATION) return rgb
        hsv[1] = maxOf(hsv[1], VIVID_SATURATION)
        hsv[2] = 1f
        return AndroidColor.HSVToColor(hsv) and 0xFFFFFF
    }

    private companion object {
        const val NEUTRAL_SATURATION = 0.08f
        const val VIVID_SATURATION = 0.85f
    }
}
