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

package com.maxrave.simpmusic.server

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Main -> route -> bridge -> core: every line of the sources is looked at, so a full name in the code counts as well. */
class LayersTest {
    private val root = File("src/main/kotlin/com/maxrave/simpmusic/server")
    private val sources = root.walk().filter { it.extension == "kt" }.associateBy { it.relativeTo(root).invariantSeparatorsPath }

    private fun nowhere(name: Regex, rule: String, within: (path: String) -> Boolean) {
        val files = sources.filterKeys(within)
        assertTrue("Nothing to look at in $root", files.isNotEmpty())
        val found =
            files.flatMap { (path, file) ->
                file.readLines().withIndex().filter { name.containsMatchIn(it.value) }.map { "$path:${it.index + 1} ${it.value.trim()}" }
            }
        assertEquals(rule, "", found.joinToString("\n"))
    }

    @Test
    fun onlyMainKnowsKoin() = nowhere(Regex("""\borg\.koin\b"""), "Only Main.kt may name Koin") { it != "Main.kt" }

    @Test
    fun nothingKnowsWhatIsAboveIt() =
        listOf("bridge/" to "route", "http/" to "route|bridge|platform", "platform/" to "route|bridge").forEach { (folder, above) ->
            nowhere(Regex("""\bsimpmusic\.server\.($above)\b"""), "$folder may not use $above") { it.startsWith(folder) }
        }

    @Test
    fun nothingComesFromTheComposeApp() =
        nowhere(Regex("""\bcom\.maxrave\.simpmusic\.(ui|viewModel|expect|extension|utils)\b"""), "The server is built without composeApp") { true }
}
