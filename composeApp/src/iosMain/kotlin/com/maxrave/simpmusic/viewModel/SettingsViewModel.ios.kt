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

@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class, kotlinx.cinterop.UnsafeNumber::class)
package com.maxrave.simpmusic.viewModel

import com.eygraber.uri.Uri
import com.maxrave.common.Config
import coil3.SingletonImageLoader
import coil3.PlatformContext
import com.maxrave.common.DB_NAME
import com.maxrave.common.SETTINGS_FILENAME
import com.maxrave.data.io.appDataDirectory
import com.maxrave.data.io.fileDir
import com.maxrave.domain.repository.CacheRepository
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.expect.topViewController
import com.maxrave.simpmusic.restartIosApp
import multiplatform.network.cmptoast.ToastGravity
import multiplatform.network.cmptoast.showToast
import org.jetbrains.compose.resources.getString
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.restore_success
import kotlinx.cinterop.UByteVar
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.convert
import kotlinx.cinterop.reinterpret
import kotlinx.cinterop.usePinned
import kotlinx.coroutines.IO
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import okio.*
import okio.Path.Companion.toPath
import platform.Foundation.*
import platform.UIKit.*
import platform.zlib.crc32

private val fs = FileSystem.SYSTEM
private val settingsName = "$SETTINGS_FILENAME.preferences_pb"
private val pendingRoot get() = (fileDir() + "/pending-restore").toPath()
private fun path(uri: Uri) = (NSURL.URLWithString(uri.toString())?.path ?: uri.toString()).toPath()

// Same split as Android (SettingsViewModel.android.kt): the device's used space minus this app,
// then the app's own folder broken into downloads, player cache, canvas cache, thumbnails and the
// rest (database, settings, logs). Sizes come from the file system the way StorageStatsManager does.
actual suspend fun calculateDataFraction(cacheRepository: CacheRepository): SettingsStorageSectionFraction? =
    withContext(Dispatchers.Default) {
        runCatching {
            val attributes = NSFileManager.defaultManager.attributesOfFileSystemForPath(NSHomeDirectory(), null)
                ?: return@runCatching null
            val totalBytes = (attributes[NSFileSystemSize] as? NSNumber)?.longLongValue ?: return@runCatching null
            val freeBytes = (attributes[NSFileSystemFreeSize] as? NSNumber)?.longLongValue ?: return@runCatching null
            if (totalBytes <= 0L) return@runCatching null
            val playerCache = cacheRepository.getCacheSize(Config.PLAYER_CACHE)
            val downloadCache = cacheRepository.getCacheSize(Config.DOWNLOAD_CACHE)
            val canvasCache = cacheRepository.getCacheSize(Config.CANVAS_CACHE)
            val thumbSize = SingletonImageLoader.get(PlatformContext.INSTANCE).diskCache?.size ?: 0L
            // The whole sandbox; the thumbnail cache lives inside it, so it is counted once, as thumbnails.
            val appSize = (sizeOf(NSHomeDirectory().toPath()) - thumbSize).coerceAtLeast(0L)
            val otherApp = (totalBytes - freeBytes - appSize - thumbSize).coerceAtLeast(0L)
            val database = (appSize - playerCache - downloadCache - canvasCache).coerceAtLeast(0L)
            val total = totalBytes.toFloat()
            SettingsStorageSectionFraction(
                otherApp = otherApp / total,
                downloadCache = downloadCache / total,
                playerCache = playerCache / total,
                canvasCache = canvasCache / total,
                thumbCache = thumbSize / total,
                appDatabase = database / total,
                freeSpace = freeBytes / total,
            )
        }.onFailure { Logger.e("SettingsViewModel", "Could not measure storage: ${it.message}", it) }
            .getOrNull()
    }

// An entry that cannot be read counts as nothing: the sandbox holds a SystemData folder iOS keeps to
// itself, and the cache deletes files meanwhile. listRecursively throws on either and loses the total.
private fun sizeOf(path: Path): Long =
    runCatching {
        val metadata = fs.metadataOrNull(path)
        when {
            metadata == null -> 0L
            metadata.isRegularFile -> metadata.size ?: 0L
            metadata.isDirectory -> fs.listOrNull(path).orEmpty().sumOf { sizeOf(it) }
            else -> 0L
        }
    }.getOrDefault(0L)

actual suspend fun readPickedFile(uri: Uri): ByteArray = withContext(Dispatchers.IO) { fs.read(path(uri)) { readByteArray() } }
actual fun getPackageName(): String = "com.maxrave.simpmusic"
actual fun getFileDir(): String = fileDir()
actual fun changeLanguageNative(code: String) {
    NSUserDefaults.standardUserDefaults.setObject(listOf(code), forKey = "AppleLanguages")
}

/** Applied before Koin opens Room/DataStore, so no live database or preferences are overwritten. */
internal fun applyPendingIosRestore() {
    val root = pendingRoot
    if (!fs.exists(root / "ready")) return
    for (name in listOf(DB_NAME, settingsName)) {
        val source = root / name
        if (fs.exists(source)) {
            val target = appDataDirectory().toPath() / name
            if (name == DB_NAME) {
                fs.delete((target.toString() + "-wal").toPath(), mustExist = false)
                fs.delete((target.toString() + "-shm").toPath(), mustExist = false)
            }
            fs.atomicMove(source, target)
        }
    }
    val downloads = root / "downloads"
    if (fs.exists(downloads)) {
        val target = (fileDir() + "/downloads").toPath()
        fs.createDirectories(target)
        fs.list(downloads).forEach { fs.atomicMove(it, target / it.name) }
    }
    fs.deleteRecursively(root)
}

actual suspend fun restoreNative(commonRepository: CommonRepository, uri: Uri, getData: () -> Unit) {
    val root = pendingRoot
    fs.deleteRecursively(root, mustExist = false)
    fs.createDirectories(root)
    try {
        fs.openZip(path(uri)).use { zip ->
            val archiveRoot = "/".toPath()
            require(zip.exists(archiveRoot / DB_NAME)) { "Backup contains no music database" }
            for (name in listOf(DB_NAME, settingsName)) {
                val source = archiveRoot / name
                if (zip.exists(source)) zip.source(source).use { input -> fs.sink(root / name).buffer().use { it.writeAll(input) } }
            }
            val downloads = archiveRoot / "downloads"
            if (zip.exists(downloads)) {
                fs.createDirectories(root / "downloads")
                zip.list(downloads).filter { it.name.endsWith(".m4a") && zip.metadata(it).isRegularFile }.forEach { source ->
                    zip.source(source).use { input -> fs.sink(root / "downloads" / source.name).buffer().use { it.writeAll(input) } }
                }
            }
        }
        fs.write(root / "ready") { writeUtf8("ready") }
    } catch (error: Throwable) {
        fs.deleteRecursively(root, mustExist = false)
        throw error
    }
    // As Android: say it worked, then restart into the restored library. The files are swapped while
    // the app is down (applyPendingIosRestore), the same step a cold launch takes.
    withContext(Dispatchers.Main) {
        showToast(getString(Res.string.restore_success), ToastGravity.Bottom)
        restartIosApp { applyPendingIosRestore() }
    }
}

private data class ZipEntry(val name: ByteArray, val crc: Int, val packedSize: Long, val size: Long, val offset: Long)

// Counts an entry's compressed bytes, and keeps the archive open when that entry's deflater closes.
private class EntrySink(private val out: BufferedSink) : Sink {
    var count = 0L
        private set

    override fun write(source: Buffer, byteCount: Long) {
        out.write(source, byteCount)
        count += byteCount
    }

    override fun flush() = out.flush()

    override fun timeout() = out.timeout()

    override fun close() = Unit
}

// The Backup button: write the archive to the temporary file fileSaverResult handed out, then let the
// user pick where it goes with the system export sheet.
actual suspend fun backupNative(commonRepository: CommonRepository, uri: Uri, backupDownloaded: Boolean) {
    writeBackupZip(commonRepository, uri, backupDownloaded)
    withContext(Dispatchers.Main) {
        val picker = UIDocumentPickerViewController(uRLs = listOf(NSURL.fileURLWithPath(path(uri).toString())), inMode = UIDocumentPickerMode.UIDocumentPickerModeExportToService)
        topViewController()?.presentViewController(picker, true, null)
    }
}

/** The archive alone, with no sheet: what the automatic backup writes into SimpMusic › backup. */
internal suspend fun writeBackupZip(commonRepository: CommonRepository, uri: Uri, backupDownloaded: Boolean) {
    commonRepository.databaseDaoCheckpoint()
    val entries = mutableListOf(DB_NAME to requireNotNull(commonRepository.getDatabasePath()).toPath(), settingsName to (appDataDirectory().toPath() / settingsName))
    val downloadRoot = (fileDir() + "/downloads").toPath()
    if (backupDownloaded) fs.listOrNull(downloadRoot).orEmpty().filter { it.name.endsWith(".m4a") }.forEach { entries += "downloads/${it.name}" to it }
    // The layout java.util.zip.ZipOutputStream writes on Android and the Desktop: deflated entries, with
    // the checksum and both sizes after the data (flag bit 3). Each file is read once, so the checksum
    // always matches the bytes written even while the app keeps writing to the database.
    fs.sink(path(uri)).buffer().use { out ->
        val index = mutableListOf<ZipEntry>()
        val chunk = ByteArray(64 * 1024)
        var written = 0L
        for ((name, file) in entries) {
            if (!fs.exists(file)) continue
            val bytes = name.encodeToByteArray()
            require((fs.metadata(file).size ?: 0L) <= 0xffffffffL) { "Backup entry is too large" }
            out.writeIntLe(0x04034b50).writeShortLe(20).writeShortLe(0x808).writeShortLe(8)
                .writeShortLe(0).writeShortLe(0).writeIntLe(0).writeIntLe(0).writeIntLe(0)
                .writeShortLe(bytes.size).writeShortLe(0).write(bytes)
            val packed = EntrySink(out)
            var crc = crc32(0u, null, 0u)
            var size = 0L
            DeflaterSink(packed, Deflater(-1, true)).buffer().use { deflated ->
                fs.source(file).buffer().use { input ->
                    while (true) {
                        val read = input.read(chunk, 0, chunk.size)
                        if (read == -1) break
                        crc = chunk.usePinned { crc32(crc, it.addressOf(0).reinterpret<UByteVar>(), read.convert()) }
                        deflated.write(chunk, 0, read)
                        size += read
                    }
                }
            }
            out.writeIntLe(0x08074b50).writeIntLe(crc.toInt()).writeIntLe(packed.count.toInt()).writeIntLe(size.toInt())
            index += ZipEntry(bytes, crc.toInt(), packed.count, size, written)
            written += 30 + bytes.size + packed.count + 16
        }
        val centralStart = written
        for (entry in index) {
            with(entry) {
                out.writeIntLe(0x02014b50).writeShortLe(20).writeShortLe(20).writeShortLe(0x808).writeShortLe(8)
                    .writeShortLe(0).writeShortLe(0).writeIntLe(crc).writeIntLe(packedSize.toInt()).writeIntLe(size.toInt())
                    .writeShortLe(name.size).writeShortLe(0).writeShortLe(0).writeShortLe(0).writeShortLe(0)
                    .writeIntLe(0).writeIntLe(offset.toInt()).write(name)
                written += 46 + entry.name.size
            }
        }
        out.writeIntLe(0x06054b50).writeShortLe(0).writeShortLe(0).writeShortLe(index.size).writeShortLe(index.size)
            .writeIntLe((written - centralStart).toInt()).writeIntLe(centralStart.toInt()).writeShortLe(0)
    }
}
