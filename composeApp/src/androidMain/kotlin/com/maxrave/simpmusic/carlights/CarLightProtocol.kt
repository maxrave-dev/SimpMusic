/*
 * SimpMusic - https://github.com/maxrave-dev/SimpMusic
 * Portions adapted from Metrolist (https://github.com/MetrolistGroup/Metrolist), GPL-3.0.
 *   Their copyright stays with the original authors.
 * Modifications Copyright (C) 2023-present maxrave-dev and contributors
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

import java.util.UUID

// From Metrolist (GPL-3.0), androidApp carlights/CarLightProtocol.kt.
// Wire protocol of Magic CarLight BLE controllers (service FFF0, write characteristic FFF3).
// Zoned frame: 8E 07 05 03 RR GG BB 10 <zoneMask>. Plain frame: 7E 07 05 03 RR GG BB 10 EF.
internal object CarLightProtocol {
    val SERVICE_UUID: UUID = UUID.fromString("0000fff0-0000-1000-8000-00805f9b34fb")
    val WRITE_UUID: UUID = UUID.fromString("0000fff3-0000-1000-8000-00805f9b34fb")

    const val ZONE_CENTRAL = 0x10
    const val ZONE_DOORS = 0x20
    const val ZONE_REAR = 0x40

    private const val ZONED_HEADER = 0x8E
    private const val PLAIN_HEADER = 0x7E
    private const val PLAIN_END = 0xEF
    private const val CMD_COLOR = 0x05
    private const val COLOR_STATIC = 0x03
    private const val COLOR_TARGET_LIGHTS = 0x10

    enum class Family {
        ZONED,

        // The device has a zoned and a plain controller, write to both.
        ZONED_AND_PLAIN,
        PLAIN,
    }

    private val namePrefixes =
        listOf(
            "HRS-MBLEM" to Family.ZONED,
            "MELK-QA" to Family.ZONED_AND_PLAIN,
            "MHRS-QA" to Family.ZONED_AND_PLAIN,
            "MELK-O" to Family.PLAIN,
        )

    // Null if the advertised name is not a supported light.
    fun familyFor(name: String?): Family? {
        if (name.isNullOrEmpty()) return null
        if (name.startsWith("MELK-O") && name.contains('W')) return null
        return namePrefixes.firstOrNull { name.startsWith(it.first) }?.second
    }

    private fun colorFrame(
        header: Int,
        rgb: Int,
        last: Int,
    ): ByteArray =
        byteArrayOf(
            header.toByte(),
            0x07,
            CMD_COLOR.toByte(),
            COLOR_STATIC.toByte(),
            (rgb shr 16).toByte(),
            (rgb shr 8).toByte(),
            rgb.toByte(),
            COLOR_TARGET_LIGHTS.toByte(),
            last.toByte(),
        )

    // zoneColors maps a zone mask to a 0xRRGGBB color. Zones with the same color share one frame.
    fun colorFrames(
        family: Family,
        zoneColors: Map<Int, Int>,
    ): List<ByteArray> {
        val byColor = LinkedHashMap<Int, Int>()
        zoneColors.forEach { (zone, rgb) -> byColor.merge(rgb and 0xFFFFFF, zone, Int::or) }
        val frames = mutableListOf<ByteArray>()
        if (family != Family.PLAIN) {
            byColor.forEach { (rgb, mask) -> frames += colorFrame(ZONED_HEADER, rgb, mask) }
        }
        if (family != Family.ZONED) {
            // Plain controllers have no zones. A plain-only device follows the central role, a device that also has
            // a zoned controller mirrors the first mapped color.
            val plain = if (family == Family.PLAIN) zoneColors[ZONE_CENTRAL]?.let { it and 0xFFFFFF } else byColor.keys.firstOrNull()
            plain?.let { frames += colorFrame(PLAIN_HEADER, it, PLAIN_END) }
        }
        return frames
    }
}
