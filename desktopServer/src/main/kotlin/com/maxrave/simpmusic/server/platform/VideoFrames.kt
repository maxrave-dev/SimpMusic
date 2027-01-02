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

import com.maxrave.domain.data.player.AppOnScreen
import com.maxrave.logger.Logger
import com.simpmusic.media_jvm.mpv.MpvPlayer
import com.simpmusic.media_jvm.mpv.MpvPlayerAdapter
import com.simpmusic.media_jvm.mpv.MpvVideoFrameSource
import java.io.Closeable
import java.io.IOException
import java.lang.invoke.VarHandle
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.nio.MappedByteBuffer
import java.nio.channels.FileChannel
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardOpenOption
import java.util.concurrent.ConcurrentHashMap
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.SendChannel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.channelFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.conflate
import kotlinx.coroutines.launch
import kotlinx.serialization.Serializable
import sun.misc.Unsafe

// The file the frames are in; desktopRust/src/ui/video/ring.rs reads the same layout.
private const val FRAME_MAGIC = 0x56504D53
private const val FRAME_LAYOUT = 1
private const val FRAME_LATEST = 16
private const val FRAME_SLOTS = 3
private const val FRAME_SLOT_HEADERS = 64
private const val FRAME_SLOT_HEADER = 64
private const val FRAME_PIXELS = 4096
private const val FRAME_ROOM_STEP = 1024 * 1024
private const val FRAME_PREFIX = "frames-"
private const val TAG = "VideoFrames"

/** The file the frames are in, the newest of them (0 while there is none) and the shape of the video itself. */
@Serializable
internal data class VideoStateDto(val path: String?, val frame: Int, val aspect: Float?)

internal data class VideoSize(val width: Int, val height: Int)

internal class VideoWatch(val size: MutableStateFlow<VideoSize>, val showing: Job)

/** One watcher: its states until it closes, or until its connection does. */
internal fun watching(
    watches: ConcurrentHashMap<String, VideoWatch>,
    id: String,
    first: VideoSize,
    show: suspend (StateFlow<VideoSize>, FrameFile, SendChannel<VideoStateDto>) -> Unit,
): Flow<VideoStateDto> =
    channelFlow<VideoStateDto> {
        val out: SendChannel<VideoStateDto> = this
        val size = MutableStateFlow(first)
        val showing =
            launch(Dispatchers.IO, CoroutineStart.LAZY) {
                try {
                    FrameFile().use { file -> show(size, file, out) }
                } catch (e: IOException) {
                    Logger.w(TAG, "A video ends, its frames cannot be written: ${e.message}")
                }
            }
        watches[id] = VideoWatch(size, showing)
        try {
            showing.join()
        } finally {
            watches.remove(id)
        }
    }.conflate()

/** The video of what is playing, on whichever handle plays it. */
internal suspend fun MpvPlayerAdapter.show(
    size: StateFlow<VideoSize>,
    file: FrameFile,
    out: SendChannel<VideoStateDto>,
): Unit =
    currentVideoFrames.collectLatest { source ->
        if (source == null) return@collectLatest out.send(VideoStateDto(file.path, 0, null))
        try {
            source.show(size, file, out)
        } catch (e: IOException) {
            // This video goes without a picture and keeps its shape; the next one tries again.
            Logger.w(TAG, "The frames of a video cannot be written: ${e.message}")
            file.close()
            out.send(VideoStateDto(null, 0, source.aspectRatio.value))
        }
    }

/** MediaPlayerViewWithUrl: a handle of its own, which repeats the clip and stands still while no window shows it. */
internal suspend fun loop(
    url: String,
    crop: Boolean,
    size: StateFlow<VideoSize>,
    file: FrameFile,
    out: SendChannel<VideoStateDto>,
) {
    val player = MpvPlayer.create(audioOnly = false) ?: return
    try {
        player.setLooping(true)
        player.setPanscan(if (crop) 1.0 else 0.0)
        player.loadFile(url, startPaused = !AppOnScreen.onScreen.value)
        coroutineScope {
            launch { AppOnScreen.onScreen.collect { onScreen -> if (onScreen) player.play() else player.pause() } }
            player.videoFrames?.show(size, file, out)
        }
    } finally {
        player.release()
    }
}

private suspend fun MpvVideoFrameSource.show(
    size: StateFlow<VideoSize>,
    file: FrameFile,
    out: SendChannel<VideoStateDto>,
): Unit =
    coroutineScope {
        launch { size.collect { setTargetSize(it.width, it.height) } }
        val written = MutableStateFlow(file.path to 0)
        val failure = CompletableDeferred<Nothing>()
        launch { failure.await() }
        val reader =
            object : MpvVideoFrameSource.Reader {
                override fun frame(
                    pixels: ByteBuffer,
                    width: Int,
                    height: Int,
                    stride: Int,
                ) {
                    try {
                        file.write(pixels, width, height, stride)
                        written.value = file.path to file.latest
                    } catch (e: IOException) {
                        fail(e)
                    } catch (e: InternalError) {
                        // How Java tells that a page of a mapped file found no room on the disk.
                        fail(e)
                    }
                }

                // Every other frame would end the same.
                private fun fail(cause: Throwable) = failure.completeExceptionally(IOException(cause))

                override fun ended() {
                    written.value = file.path to 0
                }
            }
        read(reader)
        try {
            written
                .combine(aspectRatio) { (path, frame), aspect -> VideoStateDto(path, frame, aspect) }
                .conflate()
                .collect(out::send)
        } finally {
            // Before the file is closed, or written by the frames of another player.
            stopReading(reader)
        }
    }

/**
 * The frames of one watcher, in a file both processes map: owner only, a name nobody can guess, in the user's own
 * cache folder. A frame is written over the oldest of three, and counts only once its number is back in its header.
 */
internal class FrameFile : Closeable {
    private var file: Path? = null
    private var memory: MappedByteBuffer? = null
    private var room = 0

    val path: String? get() = file?.toString()
    var latest = 0
        private set

    fun write(
        pixels: ByteBuffer,
        width: Int,
        height: Int,
        stride: Int,
    ) {
        val row = width * Int.SIZE_BYTES
        val bytes = row * height
        val memory = memory?.takeIf { bytes <= room } ?: renew(bytes)
        latest = if (latest == Int.MAX_VALUE) 1 else latest + 1
        val slot = latest % FRAME_SLOTS
        val header = FRAME_SLOT_HEADERS + slot * FRAME_SLOT_HEADER
        memory.putInt(header, 0)
        VarHandle.releaseFence()
        memory.putInt(header + 4, width)
        memory.putInt(header + 8, height)
        memory.putInt(header + 12, row)
        val start = FRAME_PIXELS + slot * room
        if (stride == row) {
            memory.put(start, pixels, 0, bytes)
        } else {
            for (y in 0 until height) memory.put(start + y * row, pixels, y * stride, row)
        }
        VarHandle.releaseFence()
        memory.putInt(header, latest)
        VarHandle.releaseFence()
        memory.putInt(FRAME_LATEST, latest)
    }

    private fun renew(bytes: Int): MappedByteBuffer {
        close()
        room = (bytes + FRAME_ROOM_STEP - 1) / FRAME_ROOM_STEP * FRAME_ROOM_STEP
        val fresh = Files.createTempFile(frameFolder, FRAME_PREFIX, ".bin")
        file = fresh
        fresh.toFile().deleteOnExit()
        val mapped =
            FileChannel.open(fresh, StandardOpenOption.READ, StandardOpenOption.WRITE).use {
                it.map(FileChannel.MapMode.READ_WRITE, 0L, FRAME_PIXELS + FRAME_SLOTS.toLong() * room)
            }
        mapped.order(ByteOrder.LITTLE_ENDIAN)
        mapped.putInt(4, FRAME_LAYOUT)
        mapped.putInt(8, room)
        mapped.putInt(12, FRAME_SLOTS)
        mapped.putInt(0, FRAME_MAGIC)
        memory = mapped
        return mapped
    }

    override fun close() {
        // Left to the collector, the pages of every size a window passed through would stay mapped.
        memory?.let { unsafe.invokeCleaner(it) }
        memory = null
        try {
            file?.let { Files.deleteIfExists(it) }
        } catch (_: IOException) {
            // Windows keeps a file its reader still maps; the reader deletes it when it lets go.
        }
        file = null
    }
}

private val unsafe: Unsafe by lazy {
    Unsafe::class.java
        .getDeclaredField("theUnsafe")
        .apply { isAccessible = true }
        .get(null) as Unsafe
}

private val frameFolder: Path by lazy {
    val home = System.getProperty("user.home")
    val os = System.getProperty("os.name")
    val cache =
        when {
            os.startsWith("Mac") -> Path.of(home, "Library", "Caches")
            os.startsWith("Windows") -> Path.of(System.getenv("LOCALAPPDATA") ?: home)
            else -> System.getenv("XDG_CACHE_HOME")?.let { Path.of(it) }?.takeIf { it.isAbsolute } ?: Path.of(home, ".cache")
        }
    val folder = Files.createDirectories(cache.resolve("simpmusic-video"))
    // What a server that was killed left behind: only one runs at a time.
    Files.newDirectoryStream(folder, "$FRAME_PREFIX*").use { left ->
        for (file in left) runCatching { Files.deleteIfExists(file) }
    }
    folder
}
