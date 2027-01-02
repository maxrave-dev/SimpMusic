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

package com.maxrave.simpmusic.viewModel

import android.app.usage.StorageStatsManager
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.os.storage.StorageManager
import androidx.appcompat.app.AppCompatDelegate
import androidx.core.os.LocaleListCompat
import coil3.imageLoader
import com.eygraber.uri.Uri
import com.eygraber.uri.toAndroidUri
import com.maxrave.common.Config
import com.maxrave.common.DB_NAME
import com.maxrave.common.DOWNLOAD_EXOPLAYER_FOLDER
import com.maxrave.common.EXOPLAYER_DB_NAME
import com.maxrave.common.SETTINGS_FILENAME
import com.maxrave.domain.repository.CacheRepository
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.logger.Logger
import com.maxrave.media3.di.stopService
import com.maxrave.simpmusic.extension.bytesToMB
import com.maxrave.simpmusic.extension.getSizeOfFile
import com.maxrave.simpmusic.extension.zipInputStream
import com.maxrave.simpmusic.extension.zipOutputStream
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import multiplatform.network.cmptoast.ToastGravity
import multiplatform.network.cmptoast.showToast
import org.jetbrains.compose.resources.getString
import org.koin.mp.KoinPlatform.getKoin
import simpmusic.composeapp.generated.resources.Res
import simpmusic.composeapp.generated.resources.restore_success
import java.io.File
import java.io.FileInputStream
import java.util.Locale
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import kotlin.concurrent.thread

actual suspend fun calculateDataFraction(cacheRepository: CacheRepository): SettingsStorageSectionFraction? {
    val application: Context = getKoin().get()
    return withContext(Dispatchers.Default) {
        val playerCache = cacheRepository.getCacheSize(Config.PLAYER_CACHE)
        val downloadCache = cacheRepository.getCacheSize(Config.DOWNLOAD_CACHE)
        val canvasCache = cacheRepository.getCacheSize(Config.CANVAS_CACHE)
        val mStorageStatsManager =
            application.getSystemService(StorageStatsManager::class.java)
        if (mStorageStatsManager != null) {
            val totalByte =
                mStorageStatsManager.getTotalBytes(StorageManager.UUID_DEFAULT).bytesToMB()
            val freeSpace =
                mStorageStatsManager.getFreeBytes(StorageManager.UUID_DEFAULT).bytesToMB()
            val usedSpace = totalByte - freeSpace
            val simpMusicSize = getSizeOfFile(application.filesDir).bytesToMB()
            val thumbSize = (application.imageLoader.diskCache?.size ?: 0L).bytesToMB()
            val otherApp = simpMusicSize.let { usedSpace.minus(it) - thumbSize }
            val databaseSize =
                simpMusicSize - playerCache.bytesToMB() - downloadCache.bytesToMB() - canvasCache.bytesToMB()
            if (totalByte ==
                freeSpace + otherApp + simpMusicSize + thumbSize
            ) {
                SettingsStorageSectionFraction(
                    otherApp = otherApp.toFloat().div(totalByte.toFloat()),
                    downloadCache =
                        downloadCache
                            .bytesToMB()
                            .toFloat()
                            .div(totalByte.toFloat()),
                    playerCache =
                        playerCache
                            .bytesToMB()
                            .toFloat()
                            .div(totalByte.toFloat()),
                    canvasCache =
                        canvasCache
                            .bytesToMB()
                            .toFloat()
                            .div(totalByte.toFloat()),
                    thumbCache = thumbSize.toFloat().div(totalByte.toFloat()),
                    freeSpace = freeSpace.toFloat().div(totalByte.toFloat()),
                    appDatabase = databaseSize.toFloat().div(totalByte.toFloat()),
                )
            } else {
                null
            }
        } else {
            null
        }
    }
}

actual suspend fun readPickedFile(uri: Uri): ByteArray {
    val application: Context = getKoin().get()
    return application.contentResolver.openInputStream(uri.toAndroidUri())?.use { it.readBytes() }
        ?: error("Cannot open $uri")
}

private const val SETTINGS_FILE = "$SETTINGS_FILENAME.preferences_pb"

/** Where a backup is unpacked. Read in full, the folder takes [pendingRestore]'s name, so that one is always whole. */
private fun unpackingRestore(context: Context) = context.filesDir / "unpacking-restore"

/** A whole backup, waiting for the next start to put it in place. */
private fun pendingRestore(context: Context) = context.filesDir / "pending-restore"

/** One at a time: a second restore would write into the folder the first is filling. */
private val restoring = Mutex()

/** Called before Koin opens the database and the settings, so nothing is replaced under a running app. */
fun applyPendingRestore(context: Context) {
    // Downloads can be thousands of files: they are moved out of the way here and deleted beside the start.
    val discarded = context.filesDir / "discarded-restore"
    fun discard(folder: File) {
        discarded.mkdirs()
        folder.renameTo(discarded / System.nanoTime().toString())
    }

    val unpacking = unpackingRestore(context)
    if (unpacking.exists()) discard(unpacking)
    val pending = pendingRestore(context)
    if (pending.exists()) {
        val targets =
            mapOf(
                SETTINGS_FILE to context.filesDir / "datastore" / SETTINGS_FILE,
                DB_NAME to context.getDatabasePath(DB_NAME),
                EXOPLAYER_DB_NAME to context.getDatabasePath(EXOPLAYER_DB_NAME),
                DOWNLOAD_EXOPLAYER_FOLDER to context.filesDir / DOWNLOAD_EXOPLAYER_FOLDER,
            )
        val moved =
            targets.all { (name, target) ->
                val source = pending / name
                if (!source.exists()) return@all true
                // A -wal left by the old database would bring its content back.
                listOf("-wal", "-shm", "-journal").forEach { File(target.path + it).delete() }
                // A file is replaced in one step, a folder has to go first.
                if (target.isDirectory) discard(target)
                target.parentFile?.mkdirs()
                source.renameTo(target)
            }
        if (moved) {
            discard(pending)
        } else {
            Logger.e("BackupRestore", "Restore not finished, trying again at the next start")
        }
    }
    if (discarded.exists()) thread { discarded.deleteRecursively() }
}

actual suspend fun restoreNative(
    commonRepository: CommonRepository,
    uri: Uri,
    getData: () -> Unit,
): Unit = restoring.withLock {
    val application: Context = getKoin().get()
    val unpacking = unpackingRestore(application)
    unpacking.deleteRecursively()
    try {
        val input = application.contentResolver.openInputStream(uri.toAndroidUri()) ?: error("Cannot open $uri")
        input.zipInputStream().use { zip ->
            // Read to the end before anything is replaced: each entry's CRC is checked as it finishes.
            generateSequence { zip.nextEntry }
                .filter { !it.isDirectory }
                .filter { it.name in setOf(SETTINGS_FILE, DB_NAME, EXOPLAYER_DB_NAME) || it.name.startsWith("$DOWNLOAD_EXOPLAYER_FOLDER/") }
                .forEach { entry ->
                    require(".." !in entry.name) { "Backup entry outside its folder" }
                    val target = unpacking / entry.name
                    target.parentFile?.mkdirs()
                    target.outputStream().use { zip.copyTo(it) }
                }
        }
        require((unpacking / DB_NAME).length() > 0) { "Backup contains no music database" }
        val pending = pendingRestore(application)
        pending.deleteRecursively()
        check(unpacking.renameTo(pending)) { "Cannot keep the unpacked backup" }
    } catch (e: Throwable) {
        unpacking.deleteRecursively()
        throw e
    }

    // Leaving Settings cancels the caller but does not take the restore back: the user picked the file and was
    // told it is in progress, so it goes on to the restart.
    withContext(NonCancellable + Dispatchers.Main) {
        showToast(getString(Res.string.restore_success), ToastGravity.Bottom)
//                        mediaPlayerHandler.stopMediaService(application)
        stopService(application)
        getData()
        val ctx = application.applicationContext
        val pm: PackageManager = ctx.packageManager
        val intent = pm.getLaunchIntentForPackage(ctx.packageName)
        val mainIntent = Intent.makeRestartActivityTask(intent?.component)
        ctx.startActivity(mainIntent)
        Runtime.getRuntime().exit(0)
    }
}

private fun backupFolder(
    folder: File,
    baseName: String,
    zipOutputStream: ZipOutputStream,
) {
    if (!folder.exists() || !folder.isDirectory) return

    Logger.d("BackupRestore", "Backing up folder: ${folder.absolutePath} as $baseName")
    folder.listFiles()?.forEach { file ->
        if (file.isFile) {
            val entryName = "$baseName/${file.name}"
            Logger.d("BackupRestore", "Backing up file: $entryName")
            zipOutputStream.putNextEntry(ZipEntry(entryName))
            file.inputStream().buffered().use { inputStream ->
                inputStream.copyTo(zipOutputStream)
            }
            zipOutputStream.closeEntry()
        } else if (file.isDirectory) {
            Logger.d("BackupRestore", "Entering subdirectory: ${file.name}")
            backupFolder(file, "$baseName/${file.name}", zipOutputStream)
        }
    }
}

private fun debugFolderContents(
    folder: File,
    level: Int = 0,
) {
    if (!folder.exists()) {
        Logger.d("BackupRestore", "${"  ".repeat(level)}Folder does not exist: ${folder.absolutePath}")
        return
    }

    Logger.d("BackupRestore", "${"  ".repeat(level)}Folder: ${folder.name} (${folder.absolutePath})")
    folder.listFiles()?.forEach { file ->
        if (file.isFile) {
            Logger.d("BackupRestore", "${"  ".repeat(level + 1)}File: ${file.name} (${file.length()} bytes)")
        } else if (file.isDirectory) {
            debugFolderContents(file, level + 1)
        }
    }
}

operator fun File.div(child: String): File = File(this, child)

actual suspend fun backupNative(
    commonRepository: CommonRepository,
    uri: Uri,
    backupDownloaded: Boolean,
) {
    val application: Context = getKoin().get()
    application.applicationContext.contentResolver.openOutputStream(uri.toAndroidUri())?.use {
        it.buffered().zipOutputStream().use { outputStream ->
            (application.filesDir / "datastore" / "$SETTINGS_FILENAME.preferences_pb")
                .inputStream()
                .buffered()
                .use { inputStream ->
                    outputStream.putNextEntry(ZipEntry("$SETTINGS_FILENAME.preferences_pb"))
                    inputStream.copyTo(outputStream)
                }
            runBlocking(Dispatchers.IO) {
                commonRepository.databaseDaoCheckpoint()
            }
            FileInputStream(commonRepository.getDatabasePath()).use { inputStream ->
                outputStream.putNextEntry(ZipEntry(DB_NAME))
                inputStream.copyTo(outputStream)
            }
            if (backupDownloaded) {
                (application.getDatabasePath(EXOPLAYER_DB_NAME))
                    .inputStream()
                    .buffered()
                    .use { inputStream ->
                        outputStream.putNextEntry(ZipEntry(EXOPLAYER_DB_NAME))
                        inputStream.copyTo(outputStream)
                    }
                // Backup download folder
                val downloadFolder = application.filesDir / DOWNLOAD_EXOPLAYER_FOLDER
                Logger.d("BackupRestore", "=== BACKUP: Download folder contents BEFORE backup ===")
                debugFolderContents(downloadFolder)
                backupFolder(downloadFolder, DOWNLOAD_EXOPLAYER_FOLDER, outputStream)
            }
        }
    }
}

actual fun getPackageName(): String {
    val application: Context = getKoin().get()
    return application.packageName
}

actual fun getFileDir(): String {
    val application: Context = getKoin().get()
    return application.filesDir.absolutePath
}

actual fun changeLanguageNative(code: String) {
    try {
        val localeList =
            LocaleListCompat.forLanguageTags(code)
        Logger.d("Language", localeList.toString())
        AppCompatDelegate.setApplicationLocales(localeList)
    } catch (e: Exception) {
        e.printStackTrace()
    }
}