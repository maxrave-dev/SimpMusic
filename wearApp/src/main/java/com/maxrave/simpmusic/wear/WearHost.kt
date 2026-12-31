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

package com.maxrave.simpmusic.wear

import android.content.Context
import android.os.Build
import android.os.StatFs
import android.provider.Settings
import androidx.work.BackoffPolicy
import androidx.work.Constraints
import androidx.work.ExistingWorkPolicy
import androidx.work.NetworkType
import androidx.work.OneTimeWorkRequestBuilder
import androidx.work.WorkInfo
import androidx.work.WorkManager
import com.maxrave.domain.manager.WatchHost
import java.util.concurrent.TimeUnit

/** The APKs there are; the watch lists the best one it takes first. */
private val ABIS = listOf("arm64-v8a", "armeabi-v7a")

internal class WearHost(
    private val context: Context,
) : WatchHost {
    override val name: String
        get() = Settings.Global.getString(context.contentResolver, Settings.Global.DEVICE_NAME) ?: Build.MODEL

    override val abi: String = Build.SUPPORTED_ABIS.firstOrNull { it in ABIS } ?: ABIS.last()

    override fun totalBytes(): Long = StatFs(context.filesDir.path).totalBytes

    override fun freeBytes(): Long = StatFs(context.filesDir.path).availableBytes

    override fun scheduleDownloads() {
        val work = WorkManager.getInstance(context)
        val states = work.getWorkInfosForUniqueWork(DownloadWorker.NAME).get().map { it.state }
        val policy =
            when {
                // Waiting out a failure, or for a network: starts over now.
                WorkInfo.State.RUNNING !in states -> ExistingWorkPolicy.REPLACE
                // One runs and another already comes after it.
                WorkInfo.State.BLOCKED in states -> return
                // The one running may be past its last look at the list, so another comes after it.
                else -> ExistingWorkPolicy.APPEND_OR_REPLACE
            }
        val request =
            OneTimeWorkRequestBuilder<DownloadWorker>()
                .setConstraints(
                    Constraints
                        .Builder()
                        // Any network: the worker itself asks for Wi-Fi, which a watch keeps off until somebody does.
                        .setRequiredNetworkType(NetworkType.CONNECTED)
                        .setRequiresStorageNotLow(true)
                        .build(),
                ).setBackoffCriteria(BackoffPolicy.EXPONENTIAL, 10, TimeUnit.MINUTES)
                .build()
        work.enqueueUniqueWork(DownloadWorker.NAME, policy, request)
    }

    override fun stopDownloads() {
        WorkManager.getInstance(context).cancelUniqueWork(DownloadWorker.NAME)
    }
}
