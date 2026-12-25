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

package com.maxrave.simpmusic.server.platform

import com.maxrave.common.AppIdentity
import com.maxrave.data.io.getHomeFolderPath
import com.maxrave.domain.data.player.PlayerError
import com.maxrave.domain.utils.Telemetry
import com.maxrave.domain.utils.TelemetrySink
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.serverJson
import io.sentry.ScopeCallback
import io.sentry.ScopeType
import io.sentry.Sentry
import io.sentry.SentryLevel
import io.sentry.metrics.SentryMetricsParameters
import io.sentry.protocol.OperatingSystem
import io.sentry.protocol.User
import java.io.File
import java.security.MessageDigest
import java.util.UUID
import kotlin.system.exitProcess
import kotlinx.serialization.Serializable

private const val SENTRY_APP_OPEN = "app.open"
private const val CRASH_EXIT_CODE = 1
private const val LOG_WRITE_MS = 300L

/** Not when the process ends to start again with other files under it, or on a crash. */
@Volatile
internal var savesWhenEnded = true

/** The version as releases are named (VersionManager.getVersionName). */
internal fun AppIdentity.releaseName(): String = versionName.removeSuffix("-dev")

/** What this process ended on, for the app to show (server.rs). */
@Serializable
internal data class ServerCrashDto(val thread: String, val trace: String)

/** One line whatever the trace holds: the app reads this process line by line. */
internal fun crashLine(thread: String, error: Throwable): String =
    "SIMPMUSIC_SERVER crash=" + serverJson.encodeToString(ServerCrashDto(thread, error.stackTraceToString()))

/** An exception nobody caught ends the server, as it ends the Compose app (CrashDialog.install). */
internal fun installCrashHandler() {
    Thread.setDefaultUncaughtExceptionHandler { thread, error ->
        try {
            // Nothing happens here in a build that reports nowhere.
            Sentry.captureException(error)
        } catch (_: Exception) {
            // Sentry might not be initialized
        }
        // The app shows the trace only when it does not start this again by itself.
        Logger.e("DesktopServer", "Uncaught exception in ${thread.name}", error)
        println(crashLine(thread.name, error))
        System.out.flush()
        // The log is written on a thread of its own.
        Thread.sleep(LOG_WRITE_MS)
        // The thread that would save may be this one.
        savesWhenEnded = false
        exitProcess(CRASH_EXIT_CODE)
    }
}

/** Crash reports, and somewhere for the usage statistics to go. [dsn] is empty in every build but a Full one. */
internal fun startReporting(dsn: String, identity: AppIdentity) {
    if (dsn.isEmpty()) return
    val installationId = machineId()
    Sentry.init { options ->
        options.dsn = dsn
        options.release = "simpmusic-desktop@${identity.releaseName()}"
        options.environment = if (identity.isDevBuild) "development" else "production"
        options.setDiagnosticLevel(SentryLevel.ERROR)
        options.distinctId = installationId
        options.isSendDefaultPii = true
        options.setTracesSampler { context -> if (context.transactionContext.name == SENTRY_APP_OPEN) 1.0 else 0.0 }
        // On the JVM the SDK adds the computer's hostname to every metric as server.address.
        options.metrics.setBeforeSend { metric, _ ->
            metric.attributes?.remove("server.address")
            metric
        }
    }
    // sentry-java fills in no OS context on the JVM (only sentry-android does). The global scope reaches
    // every event and the app.open transaction, on every thread.
    val os = desktopOs()
    Sentry.configureScope(ScopeType.GLOBAL) { it.contexts.setOperatingSystem(os) }
    if (installationId != null) Sentry.setUser(User().apply { id = installationId })
    Sentry.startSession()
    Sentry.startTransaction(SENTRY_APP_OPEN, SENTRY_APP_OPEN).finish()
    // The JVM SDK adds no OS to metrics; same keys as Android's, values as Sentry shows them on crashes.
    Telemetry.devicePersona =
        buildMap {
            os.name?.let { put("os.name", it) }
            os.version?.let { put("os.version", it) }
        }
    Telemetry.sink = SentryTelemetrySink
}

private object SentryTelemetrySink : TelemetrySink {
    override fun count(
        name: String,
        attributes: Map<String, String>,
    ) = Sentry.metrics().count(name, 1.0, null, SentryMetricsParameters.create(attributes))

    override fun add(
        name: String,
        value: Double,
        attributes: Map<String, String>,
    ) = Sentry.metrics().distribution(name, value, null, SentryMetricsParameters.create(attributes))

    override fun flush() = Sentry.flush(2_000)
}

/**
 * The OS's own machine id, hashed so the raw value never leaves the machine: stable across launches
 * and reinstalls without storing anything. When the OS will not say, a random id kept in ~/.simpmusic
 * (see [storedInstallationId]). Blocking (runs a process on Windows and macOS).
 */
private fun machineId(): String? {
    val os = System.getProperty("os.name").orEmpty()
    val raw =
        runCatching {
            when {
                os.startsWith("Windows") -> {
                    // /reg:64: MachineGuid exists only in the 64-bit registry view.
                    runCommand("reg", "query", "HKLM\\SOFTWARE\\Microsoft\\Cryptography", "/v", "MachineGuid", "/reg:64")
                        .substringAfter("REG_SZ", "")
                        .trim()
                }

                os.startsWith("Mac") -> {
                    Regex("\"IOPlatformUUID\" = \"([^\"]+)\"")
                        .find(runCommand("ioreg", "-rd1", "-c", "IOPlatformExpertDevice"))
                        ?.groupValues
                        ?.get(1)
                }

                else -> {
                    listOf("/etc/machine-id", "/var/lib/dbus/machine-id")
                        .firstNotNullOfOrNull { path -> File(path).takeIf { it.canRead() }?.readText()?.trim() }
                }
            }
        }.getOrNull()
    if (raw.isNullOrBlank()) return storedInstallationId()
    return MessageDigest.getInstance("SHA-256").digest(raw.toByteArray()).joinToString("") { "%02x".format(it) }
}

/** A random id written once to ~/.simpmusic/installation_id, so a machine whose OS gives no id still has one. Null only if the file cannot be written. */
private fun storedInstallationId(): String? =
    runCatching {
        val file = File(getHomeFolderPath(listOf(".simpmusic")), "installation_id")
        file.takeIf { it.exists() }?.readText()?.trim()?.takeIf { it.isNotEmpty() }
            ?: UUID.randomUUID().toString().also {
                file.parentFile?.mkdirs()
                file.writeText(it)
            }
    }.getOrNull()

/**
 * The OS as Sentry shows it ("Windows 11 24H2", "macOS 27.0.1", "Ubuntu 24.04"). Name and version are set
 * explicitly, so Sentry does not guess from a raw description — its Windows table stops at build 22999.
 * Falls back to the JDK's own values when anything fails. Blocking (runs `reg` on Windows).
 */
private fun desktopOs(): OperatingSystem {
    val osName = System.getProperty("os.name").orEmpty()
    val osVersion = System.getProperty("os.version")
    return runCatching {
        OperatingSystem().apply {
            when {
                osName.startsWith("Windows") -> {
                    // The JDK's os.version is "10.0" on both Windows 10 and 11; the build lives in the registry.
                    val reg = runCommand("reg", "query", "HKLM\\SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion", "/reg:64")

                    fun value(key: String) = Regex("^\\s+$key\\s+REG_\\w+\\s+(\\S+)", RegexOption.MULTILINE).find(reg)?.groupValues?.get(1)
                    val ubr = value("UBR")?.removePrefix("0x")?.toIntOrNull(16)
                    name = "Windows"
                    // ReleaseId is what Windows 10 had before DisplayVersion arrived in 20H2.
                    version = listOfNotNull(osName.removePrefix("Windows "), value("DisplayVersion") ?: value("ReleaseId")).joinToString(" ")
                    build = value("CurrentBuild")?.let { if (ubr != null) "$it.$ubr" else it }
                }

                osName.startsWith("Mac") -> {
                    // Not os.version: JDKs without JDK-8359830 (the bundled runtime is 21.0.2) report macOS 26 as
                    // "16.0". The hidden link is the file that fix reads, unaffected by SYSTEM_VERSION_COMPAT.
                    val plist = File("/System/Library/CoreServices/.SystemVersionPlatform.plist").readText()

                    fun value(key: String) = Regex("<key>$key</key>\\s*<string>([^<]+)</string>").find(plist)?.groupValues?.get(1)
                    name = "macOS"
                    version = value("ProductVersion")
                    build = value("ProductBuildVersion")
                }

                else -> {
                    // os-release(5): /etc/os-release wins, /usr/lib/os-release is the fallback.
                    val release =
                        listOf("/etc/os-release", "/usr/lib/os-release")
                            .firstNotNullOfOrNull { path -> File(path).takeIf { it.canRead() }?.readLines() }
                            .orEmpty()
                            .associate { it.substringBefore('=') to it.substringAfter('=').trim('"', '\'') }
                    name = release["NAME"] ?: osName
                    version = release["VERSION_ID"]
                    kernelVersion = osVersion
                }
            }
        }
    }.getOrElse {
        OperatingSystem().apply {
            name = osName
            version = osVersion
        }
    }
}

private fun runCommand(vararg command: String): String =
    ProcessBuilder(*command)
        .start()
        .inputStream
        .bufferedReader()
        .use { it.readText() }

/** A stack trace when there is one (mpv's own errors have none); otherwise a message, so those issues keep grouping. */
internal fun reportPlayerError(error: PlayerError) {
    val tags = ScopeCallback { scope -> Telemetry.playerErrorTags(error).forEach { (key, value) -> scope.setTag(key, value) } }
    val cause = error.cause
    if (cause != null) {
        Sentry.captureException(cause, tags)
    } else {
        Sentry.captureMessage("Player Error: ${error.message}, code: ${error.errorCode}, code name: ${error.errorCodeName}", tags)
    }
}
