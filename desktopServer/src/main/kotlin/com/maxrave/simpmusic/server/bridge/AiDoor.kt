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

import com.maxrave.domain.data.model.aitools.AiAllowance
import com.maxrave.domain.data.model.aitools.AiCaller
import com.maxrave.domain.data.model.aitools.AiToolChange
import com.maxrave.domain.data.model.aitools.AiTool
import com.maxrave.domain.data.model.aitools.AiToolAccess
import com.maxrave.domain.data.model.aitools.AiToolsSettings
import com.maxrave.domain.repository.AiToolsRepository
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.AiChangeDto
import com.maxrave.simpmusic.server.http.AiViewDto
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.http.LocalOrderDto
import com.maxrave.simpmusic.server.http.ServerEvent
import com.maxrave.simpmusic.server.http.serverJson
import io.ktor.http.HttpStatusCode
import java.io.IOException
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardCopyOption
import java.nio.file.attribute.FileAttribute
import java.nio.file.attribute.PosixFilePermissions
import java.security.MessageDigest
import java.security.SecureRandom
import java.util.Base64
import java.util.concurrent.TimeUnit
import javax.crypto.Mac
import javax.crypto.spec.SecretKeySpec
import kotlin.concurrent.thread
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.flow.mapNotNull
import kotlinx.coroutines.flow.merge
import kotlinx.coroutines.launch
import kotlinx.coroutines.runInterruptible
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.put

/** Where AI apps on other devices find SimpMusic. The owner's choice, and fixed: it stands in what users copy. */
private const val DOOR_PORT = 2608
private const val DOOR_ANSWER_MS = 5_000L
private const val DOOR_REST_MS = 5_000L
private const val DOOR_END_S = 2L
private const val TAG = "AiDoor"

@Serializable
internal data class AiToolsDto(
    /** AI apps, from outside. What is ticked is the same for both. */
    val apps: AiAllowanceDto,
    /** The agent inside the app. */
    val agent: AiAllowanceDto,
    val otherDevices: Boolean,
    val door: AiDoorState,
    /** Where other devices find it. */
    val port: Int,
    val addresses: List<String>,
    /** Null while other devices are not allowed. */
    val key: String?,
    /** What an AI app on this computer starts, and with what. */
    val command: String,
    val arguments: List<String>,
    /** Who called last in this run, and when (milliseconds since 1970). */
    val lastCaller: String?,
    val lastCallAt: Long?,
)

/** Everything there is to tick, by the names of [AiToolAccess] in lower case: what is read, and what can be done. */
@Serializable
internal data class AiAllowanceDto(val enabled: Boolean, val data: List<AiTickDto>, val tools: List<AiTickDto>)

@Serializable
internal data class AiTickDto(val access: String, val isTicked: Boolean)

private fun AiToolAccess.toWire() = name.lowercase()

private fun AiAllowance.toDto() =
    AiAllowanceDto(
        enabled,
        AiToolAccess.DATA.map { AiTickDto(it.toWire(), it in ticked) },
        AiToolAccess.TOOLS.map { AiTickDto(it.toWire(), it in ticked) },
    )

@Serializable
internal enum class AiDoorState {
    @SerialName("off")
    OFF,

    @SerialName("starting")
    STARTING,

    @SerialName("on")
    ON,

    @SerialName("port_taken")
    PORT_TAKEN,

    @SerialName("failed")
    FAILED,
}

/** The switches that were pressed. What is not named stays as it is, so two changes in a row cannot undo each other. */
@Serializable
internal data class AiToolsChoiceDto(
    val apps: AiAllowanceChoiceDto = AiAllowanceChoiceDto(),
    val agent: AiAllowanceChoiceDto = AiAllowanceChoiceDto(),
    val otherDevices: Boolean? = null,
)

/** [data] and [tools] are all that is ticked of their kind now, for AI apps and for the agent alike. */
@Serializable
internal data class AiAllowanceChoiceDto(
    val enabled: Boolean? = null,
    val data: List<String>? = null,
    val tools: List<String>? = null,
)

private fun AiToolsSettings.with(choice: AiToolsChoiceDto): AiToolsSettings {
    fun AiToolsSettings.choosing(group: List<AiToolAccess>, names: List<String>?) = if (names == null) this else ticking(group, group.filter { it.toWire() in names })
    return copy(
        isAgentOn = choice.agent.enabled ?: isAgentOn,
        isOutsideOn = choice.apps.enabled ?: isOutsideOn,
        otherDevices = choice.otherDevices ?: otherDevices,
    ).choosing(AiToolAccess.DATA, choice.agent.data ?: choice.apps.data)
        .choosing(AiToolAccess.TOOLS, choice.agent.tools ?: choice.apps.tools)
}

/** Answers a caller's nonce: only the server that wrote the file, or started the door, knows the token to do it with. */
@Serializable
internal data class AiProofDto(val run: String, val proof: String)

/** The program that speaks MCP, and how this install is to be started by an AI app. */
internal class AiProgram(
    /** SIMPMUSIC_MCP, which the app sets as it starts this server. Null: there is none to start. */
    val path: String?,
    /** Named only in a dev run, which has a folder of its own. */
    private val dataFolder: String?,
    private val appImage: String? = System.getenv("APPIMAGE"),
    private val isWindows: Boolean = System.getProperty("os.name").startsWith("Windows"),
) {
    private val data = dataFolder?.let { listOf("--data", it) }.orEmpty()

    val door: List<String>? = path?.let { listOf(it, "--listen") + data }

    /** What the user copies. An installed .msix registers the program by its name, and an AppImage carries it inside. */
    val command: Pair<String, List<String>> =
        when {
            dataFolder == null && appImage != null -> appImage to listOf("mcp")
            dataFolder == null && isWindows || path == null -> "simpmusic-mcp" to data
            else -> path to data
        }
}

/**
 * How AI apps get in: the file simpmusic-mcp reads on this computer, and the program that listens for other devices.
 * What they may do once they are in is decided by [AiToolsRepository], call by call.
 */
internal class AiDoor(
    private val tools: AiToolsRepository,
    private val folder: Path,
    private val program: AiProgram,
    private val addresses: () -> List<String>,
    private val start: (List<String>) -> Process = { command ->
        ProcessBuilder(command).redirectError(ProcessBuilder.Redirect.DISCARD).start()
    },
) {
    private val scope =
        CoroutineScope(
            SupervisorJob() + Dispatchers.IO +
                CoroutineExceptionHandler { _, error -> Logger.e(TAG, "The AI door failed (${error.javaClass.simpleName})") },
        )
    private val random = SecureRandom()
    private val run = random.hex(16)
    private val file = folder.resolve("ai-tools.json")
    private val keyFile = folder.resolve("ai-door.key")

    /** One change of the switches, the key or the file at a time. */
    private val changing = Mutex()
    private var port = 0

    /**
     * What a call must show: the first is for programs on this computer, the second for the one that listens. While the
     * first is null nobody is let in, and the door stays shut whatever the switches say.
     */
    @Volatile
    private var fileToken: String? = null

    @Volatile
    private var doorToken: String? = null

    @Volatile
    private var process: Process? = null
    private var door: Job? = null

    /** The key [door] was started with. */
    private var openKey: String? = null
    private val state = MutableStateFlow(AiDoorState.OFF)
    private val lastCall = MutableStateFlow<Pair<String, Long>?>(null)

    val changes: Flow<Any?> = merge(state, lastCall, tools.settings)

    /** For the window alone, see [AiToolsRepository.views]. */
    val events: Flow<ServerEvent> =
        merge<ServerEvent>(
            // What the agent does is told in its chat, but for what goes wrong once it has answered.
            tools.uses.filter { it.from == AiCaller.OUTSIDE || it.change == AiToolChange.PLAYLIST_NOT_ON_YOUTUBE }.mapNotNull { use -> use.change?.let { AiChangeDto(use.caller, it.name.lowercase(), use.count, use.name) } },
            tools.views.map { AiViewDto(it.kind.name.lowercase(), it.id) },
            tools.reordered.map(::LocalOrderDto),
        )

    init {
        // Not the changes: one that took long is told after calls that came later.
        scope.launch { tools.uses.filter { it.change == null && it.from == AiCaller.OUTSIDE }.collect { lastCall.value = it.caller to System.currentTimeMillis() } }
    }

    /** The server listens on [port] now. */
    fun open(port: Int) {
        this.port = port
        scope.launch { reopen() }
    }

    /** Lets AI apps in again, with new tokens. */
    suspend fun reopen() =
        changing.withLock {
            try {
                fileToken = random.hex(32)
                settle()
            } catch (error: IOException) {
                Logger.e(TAG, "The file for AI apps could not be written (${error.javaClass.simpleName})")
            }
        }

    /** Refuses every call until [reopen], and ends the program that listens. The file stays, for the tools can be listed still. */
    suspend fun shut() {
        fileToken = null
        doorToken = null
        changing.withLock { closeDoor() }
    }

    /** The app closes. Nothing is waited for: the program ends when its stdin does. */
    fun close() {
        fileToken = null
        doorToken = null
        scope.cancel()
        try {
            process?.outputStream?.close()
            if (Files.exists(file)) {
                val told = serverJson.parseToJsonElement(Files.readString(file)).jsonObject
                write(file, JsonObject(told - setOf("port", "token")).toString())
            }
        } catch (error: Exception) {
            Logger.e(TAG, "The file for AI apps could not be put away (${error.javaClass.simpleName})")
        }
    }

    suspend fun choose(choice: AiToolsChoiceDto) =
        changing.withLock {
            val before = tools.settings.first()
            val now = before.with(choice)
            // Before the switch says so, not some time after it.
            if (!now.isOutsideOn || !now.otherDevices) closeDoor()
            tools.update { now }
            // The agent does not come through the door.
            if (now.copy(isAgentOn = before.isAgentOn) == before) return@withLock
            try {
                settle()
            } catch (error: IOException) {
                Logger.e(TAG, "The file for AI apps could not be written (${error.javaClass.simpleName})")
                tools.update { it.copy(isOutsideOn = false) }
                closeDoor()
                throw HttpFailure(HttpStatusCode.InternalServerError, "SimpMusic could not write its file for AI apps")
            }
        }

    suspend fun newKey() =
        changing.withLock {
            withContext(Dispatchers.IO) { write(keyFile, makeKey()) }
            // Here and not only in settle, which may fail before it comes to the door: the old key must not go on.
            closeDoor()
            settle()
        }

    suspend fun read(): AiToolsDto {
        val now = tools.settings.first()
        val isOpen = now.isOutsideOn && now.otherDevices
        val (command, arguments) = program.command
        return AiToolsDto(
            apps = now.of(AiCaller.OUTSIDE).toDto(),
            agent = now.of(AiCaller.AGENT).toDto(),
            otherDevices = now.otherDevices,
            door = state.value,
            port = DOOR_PORT,
            addresses = if (isOpen) withContext(Dispatchers.IO) { addresses() } else emptyList(),
            key = if (isOpen) withContext(Dispatchers.IO) { readKey() } else null,
            command = command,
            arguments = arguments,
            lastCaller = lastCall.value?.first,
            lastCallAt = lastCall.value?.second,
        )
    }

    fun prove(nonce: String, isDoor: Boolean): AiProofDto? {
        val token = (if (isDoor) doorToken else fileToken) ?: return null
        val mac = Mac.getInstance(HMAC).apply { init(SecretKeySpec(token.encodeToByteArray(), HMAC)) }
        return AiProofDto(run, mac.doFinal("simpmusic-ai-tools\n$run\n$nonce".encodeToByteArray()).toHexString())
    }

    /** Whether [token] still counts. */
    fun admits(token: String): Boolean {
        val shown = token.encodeToByteArray()
        return listOfNotNull(fileToken, doorToken).count { MessageDigest.isEqual(it.encodeToByteArray(), shown) } > 0
    }

    /** Brings the file and the door to what the switches say. */
    private suspend fun settle() {
        val now = tools.settings.first()
        val allowed = tools.tools(AiCaller.OUTSIDE).first()
        withContext(Dispatchers.IO) { if (now.isOutsideOn) write(file, describe(allowed).toString()) else Files.deleteIfExists(file) }
        if (!now.isOutsideOn || !now.otherDevices || fileToken == null) return closeDoor()
        val key = withContext(Dispatchers.IO) { readKey() ?: makeKey().also { write(keyFile, it) } }
        // It takes other tools from the file by itself, and is started again only for another key.
        if (key == openKey && doorToken != null) return
        closeDoor()
        openKey = key
        state.value = AiDoorState.STARTING
        door = scope.launch { keepOpen(key) }
    }

    private suspend fun closeDoor() {
        doorToken = null
        openKey = null
        door?.cancelAndJoin()
        door = null
        state.value = AiDoorState.OFF
    }

    /** Ended without being told to, the program is started once more. A taken port waits for the user. */
    private suspend fun keepOpen(key: String) {
        repeat(2) { attempt ->
            state.value = AiDoorState.STARTING
            if (attempt > 0) delay(DOOR_REST_MS)
            if (listen(key) == AiDoorState.PORT_TAKEN) {
                state.value = AiDoorState.PORT_TAKEN
                return
            }
        }
        state.value = AiDoorState.FAILED
    }

    /** Runs the program until it ends, or until this is cancelled. */
    private suspend fun listen(key: String): AiDoorState {
        val command = program.door ?: return AiDoorState.FAILED
        val token = random.hex(32)
        val running =
            try {
                start(command)
            } catch (error: IOException) {
                Logger.e(TAG, "The program for other devices did not start (${error.javaClass.simpleName})")
                return AiDoorState.FAILED
            }
        process = running
        try {
            doorToken = token
            // Neither the key nor the token may stand in arguments or the environment, which other programs can read.
            val order =
                buildJsonObject {
                    put("listen", DOOR_PORT)
                    put("key", key)
                    put("token", token)
                    put("port", port)
                }
            val said = CompletableDeferred<String?>()
            // A thread of its own: reading a program's output cannot be interrupted. It goes on, so that nothing fills up.
            thread(isDaemon = true, name = "ai-door") {
                runCatching {
                    running.inputStream.bufferedReader().use { lines ->
                        said.complete(lines.readLine())
                        while (lines.readLine() != null) Unit
                    }
                }
                said.complete(null)
            }
            running.outputStream.write("$order\n".encodeToByteArray())
            running.outputStream.flush()
            when (withTimeoutOrNull(DOOR_ANSWER_MS) { said.await() }) {
                "listening" -> state.value = AiDoorState.ON
                "port-taken" -> return AiDoorState.PORT_TAKEN
                else -> return AiDoorState.FAILED
            }
            runInterruptible { running.waitFor() }
            Logger.w(TAG, "The program for other devices ended by itself")
        } catch (error: IOException) {
            Logger.e(TAG, "The program for other devices took no order (${error.javaClass.simpleName})")
        } finally {
            if (doorToken == token) doorToken = null
            process = null
            withContext(NonCancellable) {
                runCatching { running.outputStream.close() }
                if (!running.waitFor(DOOR_END_S, TimeUnit.SECONDS)) running.destroyForcibly().waitFor()
            }
        }
        return AiDoorState.FAILED
    }

    private fun describe(allowed: List<AiTool>): JsonObject =
        buildJsonObject {
            put("run", run)
            fileToken?.let {
                put("port", port)
                put("token", it)
            }
            put(
                "tools",
                JsonArray(
                    allowed.map { tool ->
                        buildJsonObject {
                            put("name", tool.name)
                            put("title", tool.title)
                            put("description", tool.description)
                            put("inputSchema", tool.input)
                            put("readOnly", tool.readOnly)
                            put("destructive", tool.destructive)
                        }
                    },
                ),
            )
        }

    private fun readKey(): String? = if (Files.exists(keyFile)) Files.readString(keyFile).trim().ifEmpty { null } else null

    private fun makeKey() = "smp_" + Base64.getUrlEncoder().withoutPadding().encodeToString(random.bytes(32))

    /** Written beside [target] and moved over it, so nobody reads half of it, and for this user alone. */
    private fun write(target: Path, text: String) {
        Files.createDirectories(folder)
        val isPosix = "posix" in folder.fileSystem.supportedFileAttributeViews()
        // On Windows it takes the rights of the user's own folder.
        val rights: Array<FileAttribute<*>> =
            if (isPosix) arrayOf(PosixFilePermissions.asFileAttribute(PosixFilePermissions.fromString("rw-------"))) else emptyArray()
        val written = Files.createTempFile(folder, "ai-", ".tmp", *rights)
        try {
            Files.writeString(written, text)
            repeat(MOVES) { attempt ->
                try {
                    Files.move(written, target, StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING)
                    return
                } catch (error: IOException) {
                    // Windows refuses while another program has the file open.
                    if (attempt == MOVES - 1) throw error
                    Thread.sleep(MOVE_REST_MS)
                }
            }
        } finally {
            Files.deleteIfExists(written)
        }
    }

    private companion object {
        const val HMAC = "HmacSHA256"
        const val MOVES = 5
        const val MOVE_REST_MS = 100L
    }
}

private fun SecureRandom.bytes(count: Int) = ByteArray(count).also(::nextBytes)

private fun SecureRandom.hex(count: Int) = bytes(count).toHexString()
