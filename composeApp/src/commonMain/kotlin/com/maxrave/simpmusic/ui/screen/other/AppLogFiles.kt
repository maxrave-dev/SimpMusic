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

package com.maxrave.simpmusic.ui.screen.other

import com.maxrave.domain.extension.epochMillisToLocalDateTime
import com.maxrave.domain.extension.now
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.expect.shareImage
import com.maxrave.simpmusic.getPlatform
import com.maxrave.simpmusic.utils.VersionManager
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.withContext
import kotlinx.datetime.number
import kotlin.time.Clock
import kotlin.time.Instant

// Reading back the files Logger.enableFileLogging writes: parsing, tailing and exporting.
// The screen that shows them is AppLogScreen.

/** One entry of the on-disk log: its head line, plus whatever followed it (a stack trace). */
internal data class LogLine(
    val id: Long,
    val epochMillis: Long,
    val level: Char,
    val tag: String,
    val message: String,
    val detail: String,
) {
    val isError get() = level == 'E' || level == 'A'

    fun matches(query: String): Boolean =
        query.isBlank() || tag.contains(query, ignoreCase = true) || message.contains(query, ignoreCase = true)

    fun render(): String =
        buildString {
            append(clockTime(epochMillis)).append(' ').append(level).append('/').append(tag).append(": ").append(message)
            if (detail.isNotEmpty()) append('\n').append(detail)
        }
}

internal fun levelRank(level: Char): Int = "VDIWEA".indexOf(level)

/**
 * Follows one rolling log ([Logger.logFiles]) the way `tail -f` follows a file: the first call
 * reads every file of it, later calls only what was appended to the live file since. Not
 * thread-safe; one caller at a time.
 */
internal class LogTail(
    private val name: String,
    private val keep: Int,
) {
    private var liveOffset = -1L
    private var nextId = 0L

    var lines: List<LogLine> = emptyList()
        private set

    /** Forgets what was read; the next [poll] takes every file again from the top. */
    fun reset() {
        liveOffset = -1L
        lines = emptyList()
    }

    /** True when [lines] changed. */
    fun poll(): Boolean {
        val files = Logger.logFiles(name)
        val live = files.lastOrNull() ?: return false
        val size = logFileLength(live)
        return when {
            // First read, or the live file rolled over and started again from empty.
            liveOffset < 0 || size < liveOffset -> {
                reload(files)
                true
            }

            size == liveOffset -> false

            else -> {
                val (text, end) = readCompleteLines(live, liveOffset)
                liveOffset = end
                if (text.isEmpty()) return false
                append(text)
                true
            }
        }
    }

    private fun reload(files: List<String>) {
        nextId = 0
        val text = StringBuilder()
        files.dropLast(1).filter(::logFileExists).forEach { text.append(readLogFileText(it)) }
        val (liveText, end) = readCompleteLines(files.last(), 0)
        text.append(liveText)
        liveOffset = end
        lines = emptyList()
        append(text.toString())
    }

    private fun append(text: String) {
        val parsed = parseLog(text, nextId)
        nextId += parsed.lines.size
        var current = lines
        // A read can end between a head line and its stack trace; the rest belongs to the last entry.
        if (parsed.leading.isNotEmpty() && current.isNotEmpty()) {
            val last = current.last()
            val detail = listOf(last.detail, parsed.leading).filter(String::isNotEmpty).joinToString("\n")
            current = current.dropLast(1) + last.copy(detail = detail)
        }
        lines = (current + parsed.lines).takeLast(keep)
    }
}

// File access: java.io on Android and Desktop (AppLogFiles.android.kt / AppLogFiles.jvm.kt), okio on iOS.
internal expect fun logFileExists(path: String): Boolean

internal expect fun logFileLength(path: String): Long

internal expect fun readLogFileText(path: String): String

/** Everything from [from] to the last complete line, and the offset just past it. */
internal expect fun readCompleteLines(
    path: String,
    from: Long,
): Pair<String, Long>

private class ParsedLog(
    val leading: String,
    val lines: List<LogLine>,
)

// "2026-10-06T07:02:31.802Z I/Tag: message" — RollingFileLogWriter's timestamp, then the
// "L/Tag: message" that Logger's LogLineFormatter writes.
private val HEAD_LINE = Regex("""^(\S+) ([VDIWEA])/([^:]*): (.*)$""")

private fun parseLog(
    text: String,
    firstId: Long,
): ParsedLog {
    val leading = StringBuilder()
    val lines = ArrayList<LogLine>()
    var head: MatchResult? = null
    var time = 0L
    val detail = StringBuilder()

    fun close() {
        val match = head ?: return
        lines +=
            LogLine(
                id = firstId + lines.size,
                epochMillis = time,
                level = match.groupValues[2].first(),
                tag = match.groupValues[3],
                message = match.groupValues[4],
                detail = detail.toString().trimEnd(),
            )
        detail.clear()
    }

    for (raw in text.lineSequence()) {
        val match = HEAD_LINE.matchEntire(raw)
        val millis = match?.let { runCatching { Instant.parse(it.groupValues[1]).toEpochMilliseconds() }.getOrNull() }
        if (match != null && millis != null) {
            close()
            head = match
            time = millis
        } else if (raw.isNotBlank()) {
            (if (head == null) leading else detail).appendLine(raw)
        }
    }
    close()
    return ParsedLog(leading.toString().trimEnd(), lines)
}

/** `HH:mm:ss.SSS` for today, with the date in front for anything older. */
internal fun clockTime(epochMillis: Long): String {
    val time = epochMillisToLocalDateTime(epochMillis)
    val today = now().date
    val clock =
        "${time.hour.pad()}:${time.minute.pad()}:${time.second.pad()}.${(time.nanosecond / 1_000_000).toString().padStart(3, '0')}"
    return if (time.date == today) clock else "${time.day.pad()}/${time.month.number.pad()} $clock"
}

private fun Int.pad(): String = toString().padStart(2, '0')

internal fun nowEpochMillis(): Long = Clock.System.now().toEpochMilliseconds()

/**
 * Cookies, tokens and auth headers never leave the device in an export, even though the files on
 * it are the app's own. Patterns, not a parser: a log line has no grammar to parse.
 */
private val SECRETS =
    listOf(
        Regex("""(?i)\b(authorization|cookie|set-cookie)(\s*[:=]\s*)[^\r\n]+""") to "$1$2[redacted]",
        Regex("""\b(SAPISID|APISID|HSID|SSID|SID|SIDCC|LOGIN_INFO|sp_dc|sp_key|__Secure-[\w-]+)=[^;\s&"']+""") to "$1=[redacted]",
        Regex("""(?i)([?&](?:key|token|access_token|refresh_token|api_key|sig|signature)=)[^&\s"']+""") to "$1[redacted]",
        Regex("""(?i)\b(bearer\s+)[\w.~+/=-]+""") to "$1[redacted]",
        // AI provider keys: OpenAI, OpenRouter, Anthropic and most compatible routers start with sk-.
        Regex("""\bsk-[\w-]{16,}""") to "sk-[redacted]",
        // Netscape cookie-file rows (domain, flag, path, secure, expiry, name, value), tab separated.
        Regex("""((?:TRUE|FALSE)\t\d+\t[^\t\r\n]+\t)[^\t\r\n]+""") to "$1[redacted]",
        // A googlevideo URL carries the listener's IP, as ip=… or as an /ip/… path segment.
        Regex("""(?i)([?&/]ip[=/])[0-9a-f:.]+""") to "$1[redacted]",
    )

private fun redactSecrets(text: String): String = SECRETS.fold(text) { acc, (pattern, replacement) -> pattern.replace(acc, replacement) }

/** Every log file, oldest first, as one redacted text file handed to [shareImage]. */
internal suspend fun exportLog(chooserTitle: String): Boolean {
    val bytes =
        withContext(Dispatchers.IO) {
            runCatching {
                buildString {
                    appendLine("SimpMusic ${VersionManager.getVersionName()} · ${getPlatform().osName()}")
                    for (name in listOf(Logger.APP_LOG, Logger.ERROR_LOG)) {
                        appendLine()
                        appendLine("===== $name.log =====")
                        Logger.logFiles(name).filter(::logFileExists).forEach { append(readLogFileText(it)) }
                    }
                }.let(::redactSecrets).encodeToByteArray()
            }.getOrNull()
        } ?: return false
    val stamp = now()
    val fileName =
        "simpmusic-log-${stamp.year}${stamp.month.number.pad()}${stamp.day.pad()}-" +
            "${stamp.hour.pad()}${stamp.minute.pad()}${stamp.second.pad()}.txt"
    return shareImage(bytes, fileName, chooserTitle, mimeType = "text/plain")
}
