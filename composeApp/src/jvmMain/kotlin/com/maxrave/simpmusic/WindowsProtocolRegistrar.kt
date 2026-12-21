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

package com.maxrave.simpmusic

import com.maxrave.logger.Logger

internal enum class ProtocolRegistrationDecision {
    REGISTER,
    SKIP_MSIX_AND_CLEANUP,
    SKIP_DEV_OR_JAVA,
}

/**
 * Registers the "simpmusic://" custom URI protocol handler in Windows Registry
 * under HKEY_CURRENT_USER (no admin rights required).
 *
 * Registry structure:
 * ```
 * HKCU\Software\Classes\simpmusic
 *     (Default) = "URL:SimpMusic Protocol"
 *     URL Protocol = ""
 *     \DefaultIcon
 *         (Default) = "\"<exe_path>\",0"
 *     \shell\open\command
 *         (Default) = "\"<exe_path>\" \"%1\""
 * ```
 */
object WindowsProtocolRegistrar {
    private const val TAG = "WindowsProtocolRegistrar"
    private const val SCHEME = "simpmusic"

    /**
     * The Last.fm auth callback. Its scheme is fixed by the callback URL registered on the Last.fm
     * API account, so it cannot be folded into "simpmusic".
     */
    private const val LASTFM_SCHEME = "wordbyword"

    private fun regKeyOf(scheme: String) = "HKCU\\Software\\Classes\\$scheme"

    fun register() {
        if (!System.getProperty("os.name", "").contains("Windows", ignoreCase = true)) return

        val exePath = resolveExePath() ?: run {
            Logger.e(TAG, "Could not resolve executable path, skipping protocol registration")
            return
        }

        when (decideRegistration(exePath)) {
            ProtocolRegistrationDecision.SKIP_MSIX_AND_CLEANUP -> {
                Logger.d(
                    TAG,
                    "Running inside MSIX WindowsApps; AppxManifest handles $SCHEME:// and $LASTFM_SCHEME://, cleaning up stale HKCU entries",
                )
                cleanupStaleHkcuIfNeeded(SCHEME)
                cleanupStaleHkcuIfNeeded(LASTFM_SCHEME)
                return
            }

            ProtocolRegistrationDecision.SKIP_DEV_OR_JAVA -> {
                Logger.d(TAG, "Skipping protocol registration for dev/java executable: $exePath")
                cleanupStaleHkcuIfNeeded(SCHEME)
                cleanupStaleHkcuIfNeeded(LASTFM_SCHEME)
                return
            }

            ProtocolRegistrationDecision.REGISTER -> {
                register(SCHEME, "URL:SimpMusic Protocol", exePath)
                register(LASTFM_SCHEME, "URL:SimpMusic Last.fm Callback", exePath)
            }
        }
    }

    internal fun decideRegistration(
        exePath: String,
        isDevBuild: Boolean = System.getProperty("simpmusic.dev") == "true",
    ): ProtocolRegistrationDecision {
        val normalized = exePath.trim().trim('"').replace('\\', '/').lowercase()
        if (normalized.contains("/windowsapps/")) {
            return ProtocolRegistrationDecision.SKIP_MSIX_AND_CLEANUP
        }
        val exeName = normalized.substringAfterLast('/')
        if (isDevBuild || exeName == "java.exe" || exeName == "javaw.exe") {
            return ProtocolRegistrationDecision.SKIP_DEV_OR_JAVA
        }
        return ProtocolRegistrationDecision.REGISTER
    }

    internal fun shouldDeleteStaleHkcuCommand(commandValue: String?): Boolean {
        if (commandValue.isNullOrBlank()) return false
        val normalized = commandValue.replace('\\', '/').lowercase()
        return normalized.contains("/windowsapps/") ||
            normalized.contains("/java.exe") ||
            normalized.contains("/javaw.exe")
    }

    private fun cleanupStaleHkcuIfNeeded(scheme: String) {
        try {
            val existing = regQuery("${regKeyOf(scheme)}\\shell\\open\\command", null)
            if (shouldDeleteStaleHkcuCommand(existing)) {
                val regKey = regKeyOf(scheme)
                val process = ProcessBuilder("reg", "delete", regKey, "/f")
                    .redirectErrorStream(true)
                    .start()
                val output = process.inputStream.bufferedReader().readText()
                val exitCode = process.waitFor()
                if (exitCode == 0) {
                    Logger.d(TAG, "Removed stale HKCU protocol key $regKey")
                } else {
                    Logger.e(TAG, "Failed to remove stale HKCU protocol key $regKey (exit=$exitCode): $output")
                }
            }
        } catch (e: Exception) {
            Logger.e(TAG, "Failed to check/cleanup stale HKCU protocol key for $scheme://: ${e.message}")
        }
    }

    private fun register(
        scheme: String,
        description: String,
        exePath: String,
    ) {
        val regKey = regKeyOf(scheme)
        try {
            if (isAlreadyRegistered(scheme, exePath)) {
                Logger.d(TAG, "$scheme:// already registered with correct path")
                return
            }

            Logger.d(TAG, "Registering $scheme:// protocol handler -> $exePath")

            // Main key with protocol description
            regAdd(regKey, null, description)
            regAdd(regKey, "URL Protocol", "")

            // DefaultIcon
            regAdd("$regKey\\DefaultIcon", null, "\"$exePath\",0")

            // shell\open\command
            regAdd("$regKey\\shell\\open\\command", null, "\"$exePath\" \"%1\"")

            Logger.d(TAG, "$scheme:// registered successfully")
        } catch (e: Exception) {
            Logger.e(TAG, "Failed to register $scheme:// handler: ${e.message}")
        }
    }

    private fun isAlreadyRegistered(
        scheme: String,
        currentExePath: String,
    ): Boolean {
        return try {
            val result = regQuery("${regKeyOf(scheme)}\\shell\\open\\command", null)
            // Registry stores path with quotes: "C:\path\to\SimpMusic.exe" "%1"
            // Normalize both for comparison
            val normalizedExe = currentExePath.replace("\\", "/").lowercase()
            result?.replace("\\", "/")?.lowercase()?.contains(normalizedExe) == true
        } catch (_: Exception) {
            false
        }
    }

    private fun resolveExePath(): String? {
        // JPackage directory structure:
        //   <app>/runtime/...  (java.home points here)
        //   <app>/SimpMusic.exe
        // So we go: java.home → parent (runtime) → parent (app) → SimpMusic.exe
        val javaHome = System.getProperty("java.home") ?: return null
        val javaHomeDir = java.io.File(javaHome)

        // Try JPackage layout: java.home is <app>/runtime/... or <app>/runtime
        val appDir = if (javaHomeDir.name == "runtime") {
            javaHomeDir.parentFile
        } else {
            // java.home might be deeper, e.g., <app>/runtime/conf/...
            generateSequence(javaHomeDir) { it.parentFile }
                .firstOrNull { it.name == "runtime" }
                ?.parentFile
        }

        if (appDir != null) {
            val exeFile =
                listOf("SimpMusic.exe", "simpmusic.exe")
                    .map { java.io.File(appDir, it) }
                    .firstOrNull { it.exists() }
            if (exeFile != null) {
                return exeFile.absolutePath
            }
        }

        // Fallback: running from IDE/dev environment, use current process
        return ProcessHandle.current().info().command().orElse(null)
    }

    private fun regAdd(key: String, valueName: String?, data: String) {
        // Build command as a single string for cmd.exe to avoid
        // ProcessBuilder double-escaping embedded quotes in data
        val valueFlag = if (valueName != null) "/v \"$valueName\"" else "/ve"
        val escapedData = data.replace("\"", "\\\"")
        val cmdString = "reg add \"$key\" /f $valueFlag /t REG_SZ /d \"$escapedData\""

        val process = ProcessBuilder("cmd.exe", "/c", cmdString)
            .redirectErrorStream(true)
            .start()
        val exitCode = process.waitFor()
        if (exitCode != 0) {
            val output = process.inputStream.bufferedReader().readText()
            Logger.e(TAG, "reg add failed (exit=$exitCode): $output")
        }
    }

    private fun regQuery(key: String, valueName: String?): String? {
        val command = mutableListOf("reg", "query", key)
        if (valueName != null) {
            command.addAll(listOf("/v", valueName))
        } else {
            command.add("/ve")
        }

        val process = ProcessBuilder(command)
            .redirectErrorStream(true)
            .start()
        val output = process.inputStream.bufferedReader().readText()
        val exitCode = process.waitFor()
        return if (exitCode == 0) output else null
    }
}
