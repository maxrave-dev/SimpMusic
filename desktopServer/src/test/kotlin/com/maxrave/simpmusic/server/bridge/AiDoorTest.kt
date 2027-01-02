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

import com.maxrave.domain.data.model.aitools.AiCaller
import com.maxrave.domain.data.model.aitools.AiTool
import com.maxrave.domain.data.model.aitools.AiToolAccess
import com.maxrave.domain.data.model.aitools.AiToolAnswer
import com.maxrave.domain.data.model.aitools.AiToolChange
import com.maxrave.domain.data.model.aitools.AiToolUse
import com.maxrave.domain.data.model.aitools.AiToolView
import com.maxrave.domain.data.model.aitools.AiToolViewKind
import com.maxrave.domain.data.model.aitools.AiToolsSettings
import com.maxrave.domain.repository.AiToolsRepository
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.installHttp
import com.maxrave.simpmusic.server.http.serverJson
import com.maxrave.simpmusic.server.route.AI_CALL
import com.maxrave.simpmusic.server.route.AI_HELLO
import com.maxrave.simpmusic.server.route.aiGates
import com.maxrave.simpmusic.server.route.aiToolRoutes
import io.ktor.server.cio.CIO
import io.ktor.server.engine.embeddedServer
import io.ktor.server.response.respondText
import io.ktor.server.routing.get
import io.ktor.server.routing.routing
import java.io.ByteArrayOutputStream
import java.io.InputStream
import java.io.OutputStream
import java.io.PipedInputStream
import java.io.PipedOutputStream
import java.net.URI
import java.net.http.HttpClient
import java.net.http.HttpRequest
import java.net.http.HttpResponse
import java.nio.file.Files
import java.nio.file.attribute.PosixFilePermissions
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class AiDoorTest {
    private class Tools : AiToolsRepository {
        override val settings = MutableStateFlow(AiToolsSettings())
        override val uses = MutableSharedFlow<AiToolUse>()
        override val views = MutableSharedFlow<AiToolView>()
        override val reordered = MutableSharedFlow<Long>()

        override fun tools(caller: AiCaller) =
            settings.map { now ->
                listOf(AiTool("search", "Search", "Finds", JsonObject(emptyMap()), AiToolAccess.LISTEN, readOnly = true)).filter { now.of(caller).allows(it.access) }
            }

        override suspend fun update(change: (AiToolsSettings) -> AiToolsSettings) {
            settings.value = change(settings.value)
        }

        override suspend fun call(
            name: String,
            arguments: JsonObject,
            caller: String,
            from: AiCaller,
            stillOpen: () -> Boolean,
            granted: Set<AiToolAccess>,
            agreed: Boolean,
            extendsQueue: Boolean,
            onAdded: (done: Int, total: Int) -> Unit,
        ) = AiToolAnswer("$name for $caller, open: ${stillOpen()}")
    }

    /** Stands in for simpmusic-mcp --listen: says [word], then runs until its stdin closes. */
    private class Program(word: String) : Process() {
        val order = ByteArrayOutputStream()
        private val ended = CountDownLatch(1)
        private val says = PipedInputStream()

        init {
            PipedOutputStream(says).use { it.write("$word\n".encodeToByteArray()) }
        }

        override fun getOutputStream(): OutputStream =
            object : OutputStream() {
                override fun write(b: Int) = order.write(b)

                override fun close() = ended.countDown()
            }

        override fun getInputStream(): InputStream = says

        override fun getErrorStream(): InputStream = InputStream.nullInputStream()

        override fun waitFor(): Int = ended.await().let { 0 }

        override fun waitFor(timeout: Long, unit: TimeUnit) = ended.await(timeout, unit)

        override fun exitValue() = if (ended.count == 0L) 0 else throw IllegalThreadStateException()

        override fun destroy() = ended.countDown()

        val isOver get() = ended.count == 0L
    }

    private val folder = Files.createTempDirectory("ai-door")
    private val file = folder.resolve("ai-tools.json")
    private val tools = Tools()
    private val programs = mutableListOf<Program>()
    private var word = "listening"
    private val door =
        AiDoor(tools, folder, AiProgram("/simpmusic-mcp", null, appImage = null, isWindows = false), addresses = { listOf("address") }) { command ->
            assertEquals(listOf("/simpmusic-mcp", "--listen"), command)
            Program(word).also { programs += it }
        }

    @After
    fun clean() {
        door.close()
        folder.toFile().deleteRecursively()
    }

    private fun written(): JsonObject = serverJson.parseToJsonElement(Files.readString(file)).jsonObject

    private fun JsonObject.text(name: String) = get(name)?.jsonPrimitive?.content

    private suspend fun until(state: AiDoorState) = withTimeout(5_000) { while (door.read().door != state) delay(10) }

    private suspend fun choose(otherDevices: Boolean = false, enabled: Boolean = true) =
        door.choose(AiToolsChoiceDto(AiAllowanceChoiceDto(enabled), otherDevices = otherDevices))

    private suspend fun opened() {
        door.open(4321)
        withTimeout(5_000) { while (door.prove("n", isDoor = false) == null) delay(10) }
    }

    @Test
    fun theAgentAndAiAppsHaveASwitchEachAndTheSameTicks() =
        runBlocking {
            opened()
            door.choose(AiToolsChoiceDto(agent = AiAllowanceChoiceDto(enabled = true, tools = listOf("play", "queue"))))
            // The agent alone lets nobody in from outside.
            assertFalse(Files.exists(file))
            val now = door.read()
            assertTrue(now.agent.enabled)
            assertFalse(now.apps.enabled)
            assertEquals(listOf("play", "queue"), now.agent.tools.filter { it.isTicked }.map { it.access })
            assertEquals(listOf("library", "history"), now.agent.data.map { it.access })
            assertEquals(now.agent.tools, now.apps.tools)
        }

    @Test
    fun theFileIsThereWhileTheSwitchIsOnAndForThisUserAlone() =
        runBlocking {
            opened()
            assertFalse(Files.exists(file))
            choose()
            assertEquals("4321", written().text("port"))
            assertEquals("search", written().getValue("tools").jsonArray.single().jsonObject.text("name"))
            if ("posix" in folder.fileSystem.supportedFileAttributeViews()) {
                assertEquals("rw-------", PosixFilePermissions.toString(Files.getPosixFilePermissions(file)))
            }
            choose(enabled = false)
            assertFalse(Files.exists(file))
        }

    @Test
    fun aClosedAppStillTellsItsToolsButNoWayIn() =
        runBlocking {
            opened()
            choose()
            val token = written().text("token")!!
            assertTrue(door.admits(token))
            door.close()
            assertFalse(door.admits(token))
            assertEquals(setOf("run", "tools"), written().keys)
        }

    @Test
    fun theProofIsMadeWithTheTokenOfTheFile() =
        runBlocking {
            opened()
            choose()
            val proof = door.prove("abc", isDoor = false)!!
            val mac = Mac.getInstance("HmacSHA256").apply { init(SecretKeySpec(written().text("token")!!.encodeToByteArray(), "HmacSHA256")) }
            assertEquals(written().text("run"), proof.run)
            assertEquals(mac.doFinal("simpmusic-ai-tools\n${proof.run}\nabc".encodeToByteArray()).toHexString(), proof.proof)
            assertNull(door.prove("abc", isDoor = true))
        }

    @Test
    fun otherDevicesComeInWithAKeyAndANewOneEndsTheOld() =
        runBlocking {
            opened()
            choose(otherDevices = true)
            until(AiDoorState.ON)
            val order = serverJson.parseToJsonElement(programs.single().order.toString()).jsonObject
            assertEquals("2608", order.text("listen"))
            assertEquals(door.read().key, order.text("key"))
            assertTrue(order.text("key")!!.startsWith("smp_"))
            assertTrue(door.admits(order.text("token")!!))
            assertNotEquals(written().text("token"), order.text("token"))

            // Another switch leaves the program, and the switches that were not pressed, as they are.
            door.choose(AiToolsChoiceDto(AiAllowanceChoiceDto(data = emptyList())))
            assertEquals(1, programs.size)
            assertEquals(
                AiToolsSettings(isOutsideOn = true, ticked = AiToolAccess.TOOLS.toSet(), otherDevices = true),
                tools.settings.value,
            )

            door.newKey()
            assertFalse(door.admits(order.text("token")!!))
            assertTrue(programs.first().isOver)
            until(AiDoorState.ON)
            assertEquals(2, programs.size)
            assertNotEquals(order.text("key"), door.read().key)

            choose()
            assertEquals(AiDoorState.OFF, door.read().door)
            assertTrue(programs.last().isOver)
            assertNull(door.read().key)
        }

    @Test
    fun aTakenPortIsSaidAndNotTriedAgain() =
        runBlocking {
            word = "port-taken"
            opened()
            choose(otherDevices = true)
            until(AiDoorState.PORT_TAKEN)
            assertEquals(1, programs.size)
        }

    @Test
    fun aRestoreLetsNobodyInUntilItIsOver() =
        runBlocking {
            opened()
            choose()
            val token = written().text("token")!!
            door.shut()
            assertFalse(door.admits(token))
            assertNull(door.prove("abc", isDoor = false))
            choose(otherDevices = true)
            assertEquals(AiDoorState.OFF, door.read().door)
            assertTrue(programs.isEmpty())
            door.reopen()
            until(AiDoorState.ON)
            assertNotEquals(token, written().text("token"))
            assertTrue(door.admits(written().text("token")!!))
        }

    @Test
    fun eachTokenOpensItsOwnPathsOnly() =
        runBlocking {
            opened()
            choose()
            val server =
                embeddedServer(CIO, port = 0, host = "127.0.0.1") {
                    installHttp("window", aiGates(door))
                    routing {
                        aiToolRoutes(tools, door)
                        get("/library") { call.respondText("yours") }
                    }
                }.start(wait = false)
            try {
                val port = server.engine.resolvedConnectors().first().port
                val client = HttpClient.newHttpClient()

                fun ask(path: String, token: String?, body: String? = null): HttpResponse<String> {
                    val request = HttpRequest.newBuilder(URI("http://127.0.0.1:$port$path"))
                    token?.let { request.header("Authorization", "Bearer $it") }
                    if (body != null) request.POST(HttpRequest.BodyPublishers.ofString(body))
                    return client.send(request.build(), HttpResponse.BodyHandlers.ofString())
                }
                val token = written().text("token")!!
                val asked = """{"name":"search","arguments":{},"caller":"Claude"}"""
                assertEquals(200, ask("/library", "window").statusCode())
                assertEquals(401, ask("/library", token).statusCode())
                assertEquals(401, ask("/ai-tools/settings", token, "{}").statusCode())
                assertEquals(401, ask(AI_CALL, "window", asked).statusCode())
                assertEquals(401, ask(AI_CALL, null, asked).statusCode())
                val answer = serverJson.parseToJsonElement(ask(AI_CALL, token, asked).body()).jsonObject
                assertEquals("search for Claude, open: true", answer.text("text"))
                val hello = ask(AI_HELLO, null, """{"nonce":"${"0".repeat(64)}","door":false}""")
                assertEquals(written().text("run"), serverJson.parseToJsonElement(hello.body()).jsonObject.text("run"))
                assertEquals(400, ask(AI_HELLO, null, """{"nonce":"short","door":false}""").statusCode())
            } finally {
                server.stop(0, 1_000)
            }
        }

    @Test
    fun theWindowHearsOfPagesPlaylistsAndChangesButNotOfCallsThatOnlyRead() =
        runBlocking {
            val told = mutableListOf<String>()
            val window = launch(start = CoroutineStart.UNDISPATCHED) { door.events.collect { told += serverJson.encodeToString<ServerEvent>(it) } }
            withTimeout(5_000) { tools.reordered.subscriptionCount.first { it > 0 } }
            tools.views.emit(AiToolView(AiToolViewKind.MY_PLAYLIST, "7"))
            tools.views.emit(AiToolView(AiToolViewKind.LISTEN_TOGETHER))
            tools.reordered.emit(7)
            // The agent's own changes stand in its chat.
            tools.uses.emit(AiToolUse(AiCaller.AGENT, "SimpMusic", AiToolChange.QUEUE_CLEARED))
            tools.uses.emit(AiToolUse(AiCaller.OUTSIDE, "Claude", null))
            tools.uses.emit(AiToolUse(AiCaller.OUTSIDE, "Claude", AiToolChange.SOUND_CHANGED))
            withTimeout(5_000) { while (told.size < 4) delay(10) }
            window.cancel()
            assertEquals(
                setOf(
                    """{"type":"ai_view","kind":"my_playlist","id":"7"}""",
                    """{"type":"ai_view","kind":"listen_together","id":null}""",
                    """{"type":"local_order","id":7}""",
                    """{"type":"ai_change","caller":"Claude","change":"sound_changed","count":0,"name":null}""",
                ),
                told.toSet(),
            )
        }

    @Test
    fun theCommandFitsHowTheAppWasInstalled() {
        fun command(path: String?, data: String? = null, appImage: String? = null, isWindows: Boolean = false) =
            AiProgram(path, data, appImage, isWindows).command
        assertEquals("/App/simpmusic-mcp" to emptyList<String>(), command("/App/simpmusic-mcp"))
        assertEquals("simpmusic-mcp" to emptyList<String>(), command("C:\\Apps\\simpmusic-mcp.exe", isWindows = true))
        assertEquals("/SimpMusic.AppImage" to listOf("mcp"), command("/tmp/mount/simpmusic-mcp", appImage = "/SimpMusic.AppImage"))
        assertEquals("/dev/simpmusic-mcp" to listOf("--data", "/data"), command("/dev/simpmusic-mcp", "/data", "/SimpMusic.AppImage", isWindows = true))
        assertNotNull(command(null))
    }
}
