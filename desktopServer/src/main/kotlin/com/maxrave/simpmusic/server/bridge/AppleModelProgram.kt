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

import com.maxrave.domain.manager.OnDeviceModel
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.serverJson
import java.io.IOException
import kotlin.concurrent.thread
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

private val STARTS_WITHIN = 10.seconds

/** How long it is kept without being asked anything. */
private val RESTS_AFTER = 5.minutes
private const val TAG = "AppleModel"

/**
 * Apple's model on a Mac, which only Swift can reach: a small program of ours is asked over its stdin and answers over its
 * stdout, one line of JSON each (desktopRust/apple-model). It runs only while there is something to ask it.
 */
internal class AppleModelProgram(
    private val path: String,
    private val start: (String) -> Process = { ProcessBuilder(it).redirectError(ProcessBuilder.Redirect.DISCARD).start() },
) : OnDeviceModel {
    private class Running(val process: Process) {
        val lines = Channel<String>(Channel.UNLIMITED)

        init {
            // A thread of its own: reading a program's output cannot be interrupted.
            thread(isDaemon = true, name = "apple-model") {
                runCatching { process.inputStream.bufferedReader().forEachLine { lines.trySend(it) } }
                lines.close()
            }
        }

        /** Null once it has ended. */
        suspend fun next(): String? = lines.receiveCatching().getOrNull()
    }

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    /** One request at a time: whose answer a line is, is told by nothing but the order. */
    private val asking = Mutex()

    @Volatile
    private var running: Running? = null

    @Volatile
    private var isClosed = false
    private var rest: Job? = null

    /** What the program said as it started. Whether a Mac can have the model does not change. */
    @Volatile
    private var hasModel: Boolean? = null

    override suspend fun isPossible(): Boolean =
        hasModel ?: asking.withLock {
            if (hasModel == null) {
                val isThere = open() != null
                restLater()
                if (!isThere) hasModel = false
            }
            hasModel == true
        }

    override suspend fun answer(request: String): String =
        asking.withLock {
            try {
                // It may have died since, so it is started once more.
                ask(request) ?: ask(request) ?: throw IOException("Apple's model gave no answer")
            } catch (cancelled: CancellationException) {
                // What it still says to this would be taken for the answer to the next request.
                end()
                throw cancelled
            } finally {
                restLater()
            }
        }

    /** The app closes. The program would see the end of its input only once it is through with an answer. */
    fun close() {
        isClosed = true
        end()
    }

    private suspend fun ask(request: String): String? {
        val program = running?.takeIf { it.process.isAlive } ?: open() ?: return null
        val answer =
            try {
                withContext(Dispatchers.IO) {
                    program.process.outputStream.write("$request\n".encodeToByteArray())
                    program.process.outputStream.flush()
                }
                program.next()
            } catch (error: IOException) {
                Logger.w(TAG, "The program took no request (${error.javaClass.simpleName})")
                null
            }
        if (answer == null) end()
        return answer
    }

    private suspend fun open(): Running? {
        end()
        if (isClosed) return null
        val program: Running
        var state: String? = null
        // Known from its first moment on: whoever waits for it can give up while it starts.
        var process: Process? = null
        try {
            program = withContext(Dispatchers.IO) { Running(start(path).also { process = it }) }
            state = withTimeoutOrNull(STARTS_WITHIN) { program.next() }?.let(::stateIn)
        } catch (error: IOException) {
            Logger.e(TAG, "The program did not start (${error.javaClass.simpleName})")
            return null
        } finally {
            // Not kept with a line that is still to come.
            if (state == null) process?.destroy()
        }
        Logger.i(TAG, "Apple's model: ${state ?: "the program said nothing"}")
        if (state == null) return null
        hasModel = state != "not_eligible" && state != "too_old"
        running = program
        if (isClosed) end()
        return running
    }

    private fun stateIn(line: String): String? = runCatching { serverJson.parseToJsonElement(line).jsonObject["state"]?.jsonPrimitive?.content }.getOrNull()

    private fun end() {
        running?.process?.destroy()
        running = null
    }

    private fun restLater() {
        rest?.cancel()
        rest =
            scope.launch {
                delay(RESTS_AFTER)
                asking.withLock { end() }
            }
    }
}
