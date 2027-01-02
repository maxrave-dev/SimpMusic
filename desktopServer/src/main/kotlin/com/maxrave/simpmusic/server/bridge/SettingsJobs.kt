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

import com.maxrave.common.DB_NAME
import com.maxrave.common.SELECTED_LANGUAGE
import com.maxrave.common.SETTINGS_FILENAME
import com.maxrave.data.io.getHomeFolderPath
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.manager.DataStoreManager.Values.AI_KILO_MODEL
import com.maxrave.domain.manager.DataStoreManager.Values.AI_PROVIDER_KILO
import com.maxrave.domain.manager.isKeylessAi
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.domain.repository.ImportProgress
import com.maxrave.domain.repository.ImportRepository
import com.maxrave.domain.repository.LibrarySyncRepository
import com.maxrave.domain.repository.PlaybackPositionRepository
import com.maxrave.domain.repository.SongRepository
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.server.http.HttpFailure
import com.maxrave.simpmusic.server.platform.savesWhenEnded
import io.ktor.http.HttpStatusCode
import java.io.File
import java.io.IOException
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardCopyOption
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter
import java.util.Locale
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream
import kotlin.system.exitProcess
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.NonCancellable
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable

/** The app starts the server again when it ends with this (server.rs, RESTART). */
private const val RESTART_EXIT_CODE = 10
private const val TAG = "SettingsJobs"

/** [invalidFileMessage] is what the import says about a file it cannot read, in the app's language. */
@Serializable
internal data class ImportFileDto(val path: String, val invalidFileMessage: String)

/** Ends the server for the app to start it again. */
internal fun CoroutineScope.restartServer() {
    // A backup's queue and settings may lie there now, and are not to be written over.
    savesWhenEnded = false
    launch {
        // Give the HTTP response time to reach the app before closing the server.
        delay(500)
        exitProcess(RESTART_EXIT_CODE)
    }
}

/** What a settings row does beyond storing a value. */
internal class SettingsJobs(
    private val dataStore: DataStoreManager,
    private val songs: SongRepository,
    private val artists: ArtistRepository,
    private val common: CommonRepository,
    private val imports: ImportRepository,
    private val librarySync: LibrarySyncRepository,
    private val positions: PlaybackPositionRepository,
    private val aiDoor: AiDoor,
) {
    private val scope =
        CoroutineScope(
            SupervisorJob() + Dispatchers.IO +
                CoroutineExceptionHandler { _, error -> Logger.e(TAG, "Settings job failed (${error.javaClass.simpleName})") },
        )

    private val currentImport = MutableStateFlow<ImportProgress?>(null)
    val importing: StateFlow<ImportProgress?> = currentImport
    private var importJob: Job? = null
    private val restoring = Mutex()

    init {
        // Kilo is keyless with its own model, and every provider shares one key and one model: whatever is
        // stored while Kilo is the provider gives way, picked just now or already there.
        scope.launch {
            dataStore.aiProvider.collect { provider ->
                if (provider == AI_PROVIDER_KILO) {
                    if (dataStore.aiApiKey.first().isNotEmpty()) dataStore.setAIApiKey("")
                    if (dataStore.customModelId.first() != AI_KILO_MODEL) dataStore.setCustomModelId(AI_KILO_MODEL)
                }
            }
        }
    }

    suspend fun setLanguage(code: String) {
        dataStore.putString(SELECTED_LANGUAGE, code)
        Locale.setDefault(resolveDesktopLocale(code))
    }

    /** Switching it on also downloads everything liked before; returns how many songs that queued. */
    suspend fun setAutoDownloadLikedSongs(enabled: Boolean): Int {
        dataStore.setAutoDownloadLikedSongs(enabled)
        return if (enabled) songs.downloadAllLikedSongs() else 0
    }

    suspend fun setSyncFollowToYouTube(enabled: Boolean) {
        dataStore.setSyncFollowToYouTube(enabled)
        if (enabled) scope.launch { artists.syncFollowedArtistsToYouTube().collect { } }
    }

    /** An empty key is the sign-out, and takes AI translation with it, unless the provider translates without one. */
    suspend fun setAiKey(key: String) {
        dataStore.setAIApiKey(key)
        if (key.isEmpty() && !isKeylessAi(dataStore.aiProvider.first())) dataStore.setUseAITranslation(false)
    }

    /** Leaves the library sync first, so other devices keep their history. Returns how many songs were removed. */
    suspend fun clearHistory(): Int =
        withContext(NonCancellable) {
            unpair()
            val removed = songs.clearHistoryAndOrphanedSongs()
            dataStore.setTasteProfile(null)
            removed
        }

    /** Written straight into the home folder, as the Compose app's Desktop backup is. */
    suspend fun backup() =
        withContext(Dispatchers.IO) {
            val stamp = LocalDateTime.now().format(DateTimeFormatter.ofPattern("yyyyMMddHHmmss"))
            ZipOutputStream(File(System.getProperty("user.home"), "SimpMusic_$stamp.backup").outputStream().buffered()).use { zip ->
                zip.putNextEntry(ZipEntry(SETTINGS_ENTRY))
                settingsFile().inputStream().use { it.copyTo(zip) }
                common.databaseDaoCheckpoint()
                zip.putNextEntry(ZipEntry(DB_NAME))
                databaseFile().inputStream().use { it.copyTo(zip) }
            }
        }

    /** Replaces the settings and the database with a backup's, then ends the process for the app to start it again. */
    suspend fun restore(path: String) =
        restoring.withLock {
            withContext(NonCancellable + Dispatchers.IO) {
                val targets = mapOf(SETTINGS_ENTRY to settingsFile().toPath(), DB_NAME to databaseFile().toPath())
                val staged = mutableMapOf<String, Path>()
                try {
                    // Reading the entire archive verifies its entries before any live file is touched.
                    try {
                        ZipInputStream(File(path).inputStream().buffered()).use { zip ->
                            generateSequence { zip.nextEntry }.forEach { entry ->
                                val target = targets[entry.name] ?: return@forEach
                                if (entry.isDirectory || entry.name in staged) throw badBackup()
                                val file = Files.createTempFile(target.parent, "simpmusic-restore-", ".tmp")
                                staged[entry.name] = file
                                Files.newOutputStream(file).buffered().use { zip.copyTo(it) }
                                zip.closeEntry()
                                if (entry.name == DB_NAME && Files.size(file) == 0L) throw badBackup()
                            }
                        }
                    } catch (_: IOException) {
                        throw badBackup()
                    }
                    if (staged.isEmpty()) throw badBackup()
                    // No AI app may change what is about to be replaced.
                    aiDoor.shut()
                    unpair()
                    positions.setSavingPaused(true)
                    var databaseClosed = false
                    try {
                        if (DB_NAME in staged) {
                            common.databaseDaoCheckpoint()
                            common.closeDatabase()
                            databaseClosed = true
                        }
                        staged.forEach { (name, file) ->
                            Files.move(file, targets.getValue(name), StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING)
                        }
                    } catch (error: Exception) {
                        if (databaseClosed) {
                            restart()
                        } else {
                            positions.setSavingPaused(false)
                            aiDoor.reopen()
                        }
                        throw error
                    }
                    restart()
                } finally {
                    staged.values.forEach { Files.deleteIfExists(it) }
                }
            }
        }

    private fun badBackup() = HttpFailure(HttpStatusCode.BadRequest, "Cannot read the backup")

    private fun restart() = scope.restartServer()

    fun startImport(file: ImportFileDto) {
        importJob?.cancel()
        currentImport.value = ImportProgress.Preparing
        importJob =
            scope.launch {
                val json =
                    try {
                        File(file.path).readBytes().decodeToString()
                    } catch (cancelled: CancellationException) {
                        throw cancelled
                    } catch (error: Exception) {
                        Logger.w(TAG, "Import: cannot read the picked file (${error.javaClass.simpleName})")
                        currentImport.value = ImportProgress.Error(file.invalidFileMessage)
                        return@launch
                    }
                imports.import(json, file.invalidFileMessage).collect { currentImport.value = it }
            }
    }

    fun dismissImport() {
        importJob?.cancel()
        importJob = null
        currentImport.value = null
    }

    private suspend fun unpair() {
        try {
            librarySync.unpairAll()
        } catch (error: Exception) {
            Logger.e(TAG, "Library sync: unpairing failed (${error.javaClass.simpleName})")
        }
    }

    private fun settingsFile() = File(getHomeFolderPath(listOf(".simpmusic")), SETTINGS_ENTRY)

    private fun databaseFile() = File(checkNotNull(common.getDatabasePath()) { "No database path" })

    private companion object {
        const val SETTINGS_ENTRY = "$SETTINGS_FILENAME.preferences_pb"
    }
}
