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

import java.io.IOException
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.coroutines.withTimeoutOrNull
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

/** With a shell in the place of the program, which says and hears lines as that does. */
class AppleModelProgramTest {
    private val started = AtomicInteger()
    private val made = mutableListOf<AppleModelProgram>()

    /** The shell's own variable, in the scripts below. */
    private val line = "\$line"

    private fun program(script: String) =
        AppleModelProgram("/simpmusic-apple-model") { path ->
            assertEquals("/simpmusic-apple-model", path)
            started.incrementAndGet()
            ProcessBuilder("sh", "-c", script).start()
        }.also { made += it }

    private fun says(state: String) = """echo '{"state":"$state"}'"""

    @After
    fun clean() = made.forEach { it.close() }

    @Test
    fun oneProgramAnswersOneRequestAfterAnother() =
        runBlocking {
            val model = program(says("available") + """; while read -r line; do echo "to $line"; done""")
            assertEquals(true, model.isPossible())
            assertEquals("to one", model.answer("one"))
            assertEquals("to {two: ấ}", model.answer("{two: ấ}"))
            assertEquals(1, started.get())
        }

    @Test
    fun onlyWhatCannotChangeTakesTheModelOffTheList() =
        runBlocking {
            val offered = listOf("available", "not_enabled", "not_ready", "not_eligible", "too_old").associateWith { program(says(it)).isPossible() }
            assertEquals(mapOf("available" to true, "not_enabled" to true, "not_ready" to true, "not_eligible" to false, "too_old" to false), offered)
        }

    @Test
    fun aProgramThatSaysNothingIsNotAskedAgainWhetherItIsThere() =
        runBlocking {
            val model = program("exit 1")
            assertEquals(false, model.isPossible())
            assertEquals(false, model.isPossible())
            assertEquals(1, started.get())
        }

    @Test
    fun oneThatDiedIsStartedOnceMore() {
        val model = program(says("available") + """; read -r line; echo "to $line";""")
        runBlocking {
            assertEquals("to one", model.answer("one"))
            assertEquals("to two", model.answer("two"))
        }
        started.set(0)
        val broken = program(says("available") + "; read -r line")
        assertThrows(IOException::class.java) { runBlocking { broken.answer("one") } }
        assertEquals(2, started.get())
    }

    @Test
    fun closedInTheMiddleOfAnAnswerItEndsAndIsNotStartedAgain() {
        val model = program(says("available") + "; read -r line; exec sleep 30")
        assertThrows(IOException::class.java) {
            runBlocking {
                launch(Dispatchers.Default) {
                    delay(500)
                    model.close()
                }
                withTimeout(5_000) { model.answer("one") }
            }
        }
        assertEquals(1, started.get())
    }

    @Test
    fun whatIsNoLongerWaitedForIsNotTheNextAnswer() =
        runBlocking {
            val model = program(says("available") + """; while read -r line; do [ "$line" = slow ] && sleep 1; echo "to $line"; done""")
            assertEquals("to one", model.answer("one"))
            assertEquals(null, withTimeoutOrNull(200) { model.answer("slow") })
            assertEquals("to two", model.answer("two"))
        }
}
