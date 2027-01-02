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

package com.maxrave.simpmusic.wear.update

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.os.Build
import com.maxrave.domain.data.entities.WatchDeviceEntity
import com.maxrave.domain.repository.WatchLibraryRepository
import com.maxrave.logger.Logger
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.koin.core.component.KoinComponent
import org.koin.core.component.inject
import org.simpmusic.watchlink.WatchUpdateSink
import java.io.File

private const val TAG = "WatchUpdate"

/**
 * Installs the file the phone sent over this very app. Android lets an app update itself without asking
 * (12 and later), and closes it the moment it does; nothing here can show progress, so the phone does.
 */
internal class UpdateInstaller(
    private val context: Context,
    private val library: WatchLibraryRepository,
) : WatchUpdateSink {
    override fun begin() = runBlocking { library.setUpdateError(null) }

    override fun install(apk: File) {
        val installer = context.packageManager.packageInstaller
        val params =
            PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply {
                setAppPackageName(context.packageName)
                setSize(apk.length())
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
                    setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
                }
            }
        val id = installer.createSession(params)
        installer.openSession(id).use { session ->
            session.openWrite("update", 0, apk.length()).use { out ->
                apk.inputStream().use { it.copyTo(out) }
                session.fsync(out)
            }
            apk.delete()
            Logger.i(TAG, "Installing the update")
            session.commit(
                PendingIntent
                    .getBroadcast(
                        context,
                        id,
                        Intent(context, InstallStatusReceiver::class.java),
                        // The installer writes the outcome into it.
                        PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE,
                    ).intentSender,
            )
        }
    }

    override fun failed(reason: String) = runBlocking { library.setUpdateError(reason) }
}

/** What Android says about the install, unless it went through: this process is gone by then. */
class InstallStatusReceiver :
    BroadcastReceiver(),
    KoinComponent {
    private val library: WatchLibraryRepository by inject()

    override fun onReceive(
        context: Context,
        intent: Intent,
    ) {
        when (intent.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_SUCCESS -> {
                Unit
            }

            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                // This watch wants a yes on its own screen. Nothing is asked here: the phone installs over
                // Wireless debugging instead, as it did the first time.
                Logger.i(TAG, "The watch does not take an update from the app itself")
                val session = intent.getIntExtra(PackageInstaller.EXTRA_SESSION_ID, -1)
                runCatching { context.packageManager.packageInstaller.abandonSession(session) }
                inBackground { library.setUpdateError(WatchDeviceEntity.NEEDS_DEBUGGING) }
            }

            else -> {
                val reason = intent.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE) ?: "The watch refused the update"
                Logger.e(TAG, "Update refused: $reason")
                inBackground { library.setUpdateError(reason) }
            }
        }
    }
}

/** The new version's first breath: tells the phone it is there. */
class UpdatedReceiver :
    BroadcastReceiver(),
    KoinComponent {
    private val library: WatchLibraryRepository by inject()

    override fun onReceive(
        context: Context,
        intent: Intent,
    ) {
        if (intent.action != Intent.ACTION_MY_PACKAGE_REPLACED) return
        inBackground {
            library.setUpdateError(null)
            // Unlocked now: what waited meanwhile goes on.
            library.refresh()
        }
    }
}

/** Keeps the process while [work] runs, for the few seconds a broadcast is given. */
private fun BroadcastReceiver.inBackground(work: suspend () -> Unit) {
    val pending = goAsync()
    CoroutineScope(Dispatchers.IO).launch {
        try {
            work()
        } catch (e: Exception) {
            Logger.e(TAG, "Reporting to the phone failed", e)
        } finally {
            pending.finish()
        }
    }
}
