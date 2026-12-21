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

@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class, kotlinx.cinterop.BetaInteropApi::class)

package com.maxrave.simpmusic.background

import com.maxrave.domain.mediaservice.handler.DownloadHandler
import com.maxrave.domain.data.entities.DownloadState
import com.maxrave.ktorext.getEngine
import com.eygraber.uri.Uri
import com.maxrave.data.io.IOS_BACKUP_FOLDER
import com.maxrave.data.io.documentsDirectory
import com.maxrave.domain.data.entities.ArtistEntity
import com.maxrave.domain.data.entities.FollowedArtistSingleAndAlbum
import com.maxrave.domain.data.entities.NotificationEntity
import com.maxrave.domain.data.model.searchResult.albums.AlbumsResult
import com.maxrave.domain.extension.epochMillisToLocalDateTime
import com.maxrave.domain.extension.now
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.domain.repository.AlbumRepository
import com.maxrave.domain.repository.ArtistRepository
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.domain.repository.LibrarySyncRepository
import com.maxrave.logger.Logger
import com.maxrave.simpmusic.handleIosUrl
import com.maxrave.simpmusic.expect.isOnUnmeteredNetwork
import com.maxrave.simpmusic.extension.isNewRelease
import com.maxrave.simpmusic.utils.ComposeResUtils
import com.maxrave.simpmusic.viewModel.MoreAlbumsViewModel
import com.maxrave.simpmusic.viewModel.SharedViewModel
import com.maxrave.simpmusic.viewModel.writeBackupZip
import io.ktor.client.HttpClient
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.statement.bodyAsText
import kotlinx.cinterop.ObjCSignatureOverride
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.IO
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.lastOrNull
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import org.koin.mp.KoinPlatform.getKoin
import platform.BackgroundTasks.BGAppRefreshTask
import platform.BackgroundTasks.BGAppRefreshTaskRequest
import platform.BackgroundTasks.BGTaskScheduler
import platform.Foundation.NSDate
import platform.Foundation.NSDateFormatter
import platform.Foundation.NSFileManager
import platform.Foundation.NSLocale
import platform.Foundation.NSURL
import platform.Foundation.NSUserDefaults
import platform.Foundation.dateByAddingTimeInterval
import platform.Foundation.timeIntervalSince1970
import platform.UserNotifications.UNAuthorizationOptionAlert
import platform.UserNotifications.UNAuthorizationOptionBadge
import platform.UserNotifications.UNAuthorizationOptionSound
import platform.UserNotifications.UNAuthorizationStatusAuthorized
import platform.UserNotifications.UNAuthorizationStatusProvisional
import platform.UserNotifications.UNMutableNotificationContent
import platform.UserNotifications.UNNotification
import platform.UserNotifications.UNNotificationPresentationOptionBanner
import platform.UserNotifications.UNNotificationPresentationOptionList
import platform.UserNotifications.UNNotificationRequest
import platform.UserNotifications.UNNotificationResponse
import platform.UserNotifications.UNUserNotificationCenter
import platform.UserNotifications.UNUserNotificationCenterDelegateProtocol
import platform.darwin.NSObject
import kotlin.coroutines.resume
import kotlinx.coroutines.suspendCancellableCoroutine

/**
 * What Android's WorkManager jobs do, for iOS: new releases from followed artists (NotifyWork, every
 * 12 h), blog posts (RssFeedNotifyWork, every 24 h while enabled) and the scheduled backup
 * (AutoBackupWorker). They run when the app comes to the foreground and when iOS grants the app a
 * background refresh; iOS decides when that is, so "every 12 h" means "at most every 12 h".
 */
object IosBackgroundWork {
    private const val TAG = "IosBackgroundWork"
    private const val REFRESH_TASK = "com.maxrave.simpmusic.refresh"
    private const val RELEASES_KEY = "simpmusic.lastReleaseCheck"
    private const val BLOG_KEY = "simpmusic.lastBlogCheck"
    private const val RELEASES_EVERY_MS = 12L * 60 * 60 * 1000
    private const val BLOG_EVERY_MS = 24L * 60 * 60 * 1000
    private const val FEED_URL = "https://www.simpmusic.org/rss.xml"
    private const val LEGACY_POST_URL = "https://maxrave.dev/articles/"
    private const val WINDOW_MS = 48L * 60L * 60L * 1000L

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private var running: Job? = null
    private var lastLibrarySyncAt = 0L
    private const val LIBRARY_SYNC_GAP_MS = 5L * 60 * 1000
    private val notificationDelegate = NotificationDelegate()

    /** From the Swift App's init: BGTaskScheduler only accepts registrations before launch ends. */
    fun register() {
        BGTaskScheduler.sharedScheduler.registerForTaskWithIdentifier(REFRESH_TASK, usingQueue = null) { task ->
            val refresh = task as? BGAppRefreshTask ?: return@registerForTaskWithIdentifier
            scheduleRefresh()
            val job =
                scope.launch {
                    syncLibrary()
                    runDue()
                    // Waited for, or iOS may suspend the app as soon as the task reports done. The
                    // downloads it queues go on in the background URL session afterwards.
                    runCatching { getKoin().get<SharedViewModel>().runPlaylistUpdatesIfDue() }.getOrNull()?.join()
                    // A download is only in the background URL session once its stream URL is resolved:
                    // until then it lives in this app's coroutines, which a suspension stops. So the task
                    // waits for the downloads it set off (expirationHandler ends the wait if iOS cuts in).
                    runCatching {
                        getKoin().get<DownloadHandler>().downloadTask.first { tasks ->
                            tasks.values.none { it == DownloadState.STATE_DOWNLOADING || it == DownloadState.STATE_PREPARING }
                        }
                    }
                }
            refresh.expirationHandler = { job.cancel() }
            job.invokeOnCompletion { refresh.setTaskCompletedWithSuccess(it == null) }
        }
        UNUserNotificationCenter.currentNotificationCenter().delegate = notificationDelegate
        // Starts the path monitor now: its first answer arrives later on the main queue, so a monitor
        // started by the first foreground's Smart downloads check would still read "not on Wi-Fi".
        isOnUnmeteredNetwork()
    }

    /** Every return to the foreground: Smart downloads (as MainActivity.onStart) and whatever is due. */
    fun onForeground() {
        UNUserNotificationCenter.currentNotificationCenter().requestAuthorizationWithOptions(
            UNAuthorizationOptionAlert or UNAuthorizationOptionSound or UNAuthorizationOptionBadge,
        ) { _, _ -> }
        runCatching { getKoin().get<SharedViewModel>().runSmartDownloadsIfDue() }
        runCatching { getKoin().get<SharedViewModel>().runPlaylistUpdatesIfDue() }
        // ponytail: a fixed 5-minute gap between app-open rounds, MainActivity's rule; background
        // refreshes run one too, standing in for Android's 15-minute WorkManager job.
        if (nowMs() - lastLibrarySyncAt >= LIBRARY_SYNC_GAP_MS) {
            lastLibrarySyncAt = nowMs()
            scope.launch { syncLibrary() }
        }
        scheduleRefresh()
        if (running?.isActive != true) running = scope.launch { runDue() }
    }

    private fun scheduleRefresh() {
        val request = BGAppRefreshTaskRequest(identifier = REFRESH_TASK)
        request.earliestBeginDate = NSDate().dateByAddingTimeInterval(60.0 * 60)
        BGTaskScheduler.sharedScheduler.submitTaskRequest(request, null)
    }

    private suspend fun runDue() {
        val now = nowMs()
        val defaults = NSUserDefaults.standardUserDefaults
        runCatching { autoBackupIfDue() }.onFailure { Logger.e(TAG, "Auto backup failed: ${it.message}") }
        if (now - defaults.doubleForKey(RELEASES_KEY).toLong() >= RELEASES_EVERY_MS) {
            runCatching { checkReleases() }
                .onSuccess { defaults.setDouble(now.toDouble(), RELEASES_KEY) }
                .onFailure { Logger.e(TAG, "Release check failed: ${it.message}") }
        }
        val dataStore = getKoin().get<DataStoreManager>()
        if (dataStore.blogNotificationEnabled.first() == DataStoreManager.TRUE &&
            now - defaults.doubleForKey(BLOG_KEY).toLong() >= BLOG_EVERY_MS
        ) {
            runCatching { checkBlog() }
                .onSuccess { defaults.setDouble(now.toDouble(), BLOG_KEY) }
                .onFailure { Logger.e(TAG, "Blog check failed: ${it.message}") }
        }
    }

    /** Never throws: a round reports its own problems in the repository's state. */
    private suspend fun syncLibrary() {
        runCatching { getKoin().get<LibrarySyncRepository>().syncNow() }
    }

    private fun nowMs(): Long = (NSDate().timeIntervalSince1970 * 1000).toLong()

    // ---------- New releases (NotifyWork) ----------

    private class NotificationModel(
        val name: String,
        val channelId: String,
        val single: List<AlbumsResult>,
        val album: List<AlbumsResult>,
    )

    private suspend fun checkReleases() =
        withContext(Dispatchers.IO) {
            val koin = getKoin()
            val albumRepository = koin.get<AlbumRepository>()
            val artistRepository = koin.get<ArtistRepository>()
            val commonRepository = koin.get<CommonRepository>()
            val notifications = mutableListOf<NotificationModel>()
            val artistList: List<ArtistEntity> = artistRepository.getFollowedArtists().first()
            val listFollowedArtistSingleAndAlbum =
                albumRepository.getAllFollowedArtistSingleAndAlbums().first() ?: listOf()
            artistList.forEach { art ->
                combine(
                    albumRepository.getAlbumMore("MPAD${art.channelId}", MoreAlbumsViewModel.ALBUM_PARAM),
                    albumRepository.getAlbumMore("MPAD${art.channelId}", MoreAlbumsViewModel.SINGLE_PARAM),
                ) { album, single -> Pair(album, single) }.first().let { pair ->
                    val albumItem = pair.first?.second
                    val singleItem = pair.second?.second
                    val saved = listFollowedArtistSingleAndAlbum.find { it.channelId == art.channelId }
                    val known =
                        saved
                            ?.let { it.album + it.single }
                            .orEmpty()
                            .mapNotNull { it["browseId"] }
                            .toSet()
                    if (known.isNotEmpty()) {
                        notifications +=
                            NotificationModel(
                                name = art.name,
                                channelId = art.channelId,
                                single = listOf(),
                                album = albumItem.orEmpty().filter { isNewRelease(it.browseId, it.year, known) },
                            )
                        notifications +=
                            NotificationModel(
                                name = art.name,
                                channelId = art.channelId,
                                single = singleItem.orEmpty().filter { isNewRelease(it.browseId, it.year, known) },
                                album = listOf(),
                            )
                    }
                    albumRepository.insertFollowedArtistSingleAndAlbum(
                        FollowedArtistSingleAndAlbum(
                            channelId = art.channelId,
                            name = art.name,
                            single = (saved?.single.orEmpty() + singleItem.toMap()).distinctBy { it["browseId"] },
                            album = (saved?.album.orEmpty() + albumItem.toMap()).distinctBy { it["browseId"] },
                        ),
                    )
                }
            }
            notifications.forEach { noti ->
                if (noti.album.isNotEmpty() || noti.single.isNotEmpty()) {
                    val text =
                        if (noti.single.isNotEmpty()) {
                            "${ComposeResUtils.getResString(ComposeResUtils.StringType.NEW_SINGLES)}: ${noti.single.joinToString { it.title }}"
                        } else {
                            "${ComposeResUtils.getResString(ComposeResUtils.StringType.NEW_ALBUMS)}: ${noti.album.joinToString { it.title }}"
                        }
                    post("release-${noti.channelId}-${nowMs()}", noti.name, text, "simpmusic://notification")
                    commonRepository.insertNotification(
                        NotificationEntity(
                            channelId = noti.channelId,
                            thumbnail = artistList.find { it.channelId == noti.channelId }?.thumbnails,
                            name = noti.name,
                            single = noti.single.toMap(),
                            album = noti.album.toMap(),
                            time = now(),
                        ),
                    )
                }
            }
        }

    private fun List<AlbumsResult>?.toMap(): List<Map<String, String>> =
        this?.map { single ->
            mapOf(
                "browseId" to single.browseId,
                "title" to single.title,
                "thumbnails" to (single.thumbnails.lastOrNull()?.url ?: ""),
            )
        } ?: emptyList()

    // ---------- Blog posts (RssFeedNotifyWork) ----------

    private class RssItem(
        val title: String,
        val link: String,
        val description: String,
        val pubMillis: Long,
    )

    private suspend fun checkBlog() {
        // Record nothing while notifications are off, so posts still inside the window are shown
        // once the user allows them, as Android does.
        if (!notificationsAllowed()) return
        val commonRepository = getKoin().get<CommonRepository>()
        val xml =
            HttpClient(getEngine()).use { client ->
                client.get(FEED_URL) { header("User-Agent", "SimpMusic") }.bodyAsText()
            }
        val nowMillis = nowMs()
        val seenSlugs = HashSet<String>()
        parseRss(xml).sortedBy { it.pubMillis }.forEach { item ->
            val withinWindow = item.pubMillis > 0L && (nowMillis - item.pubMillis) <= WINDOW_MS
            val slug = item.link.slug()
            if (withinWindow && seenSlugs.add(slug) &&
                !commonRepository.isNotificationExists(item.link) &&
                !commonRepository.isNotificationExists(LEGACY_POST_URL + slug)
            ) {
                commonRepository.insertNotification(
                    NotificationEntity(
                        channelId = "",
                        name = item.title,
                        type = NotificationEntity.TYPE_BLOG,
                        link = item.link,
                        description = item.description,
                        time = if (item.pubMillis > 0L) epochMillisToLocalDateTime(item.pubMillis) else now(),
                    ),
                )
                post("blog-$slug", item.title, item.description, item.link)
            }
        }
    }

    private fun parseRss(xml: String): List<RssItem> {
        fun tag(
            block: String,
            name: String,
        ): String =
            Regex("<$name(?:\\s[^>]*)?>([\\s\\S]*?)</$name>").find(block)?.groupValues?.get(1)
                ?.replace(Regex("^\\s*<!\\[CDATA\\[([\\s\\S]*?)]]>\\s*$"), "$1")
                ?.trim()
                .orEmpty()
        return Regex("<item(?:\\s[^>]*)?>([\\s\\S]*?)</item>").findAll(xml).mapNotNull { match ->
            val block = match.groupValues[1]
            val link = tag(block, "link")
            if (link.isEmpty()) null else RssItem(tag(block, "title"), link, tag(block, "description"), parsePubMillis(tag(block, "pubDate")))
        }.toList()
    }

    private fun parsePubMillis(pubDate: String): Long {
        // RFC-822, e.g. "Fri, 26 Jun 2026 19:05:06 GMT"
        val formatter = NSDateFormatter()
        formatter.locale = NSLocale(localeIdentifier = "en_US_POSIX")
        formatter.dateFormat = "EEE, dd MMM yyyy HH:mm:ss zzz"
        val date = formatter.dateFromString(pubDate) ?: return 0L
        return (date.timeIntervalSince1970 * 1000).toLong()
    }

    private fun String.slug(): String =
        substringBefore('#')
            .substringBefore('?')
            .trimEnd('/')
            .substringAfterLast('/')

    // ---------- Auto backup (AutoBackupWorker) ----------

    private suspend fun autoBackupIfDue() {
        val koin = getKoin()
        val dataStore = koin.get<DataStoreManager>()
        if (dataStore.autoBackupEnabled.first() != DataStoreManager.TRUE) return
        val interval =
            when (dataStore.autoBackupFrequency.first()) {
                DataStoreManager.AUTO_BACKUP_FREQUENCY_WEEKLY -> 7L * 24 * 60 * 60 * 1000
                DataStoreManager.AUTO_BACKUP_FREQUENCY_MONTHLY -> 30L * 24 * 60 * 60 * 1000
                else -> 24L * 60 * 60 * 1000
            }
        val now = nowMs()
        if (now - dataStore.autoBackupLastTime.first() < interval) return
        // Files › SimpMusic › backup, as Download/SimpMusic is on Android. Only the archive is written:
        // backupNative would also open the export sheet, which is for the Backup button alone.
        val folder = documentsDirectory() + "/" + IOS_BACKUP_FOLDER
        NSFileManager.defaultManager.createDirectoryAtPath(folder, withIntermediateDirectories = true, attributes = null, error = null)
        val formatter = NSDateFormatter()
        formatter.locale = NSLocale(localeIdentifier = "en_US_POSIX")
        formatter.dateFormat = "yyyyMMdd_HHmmss"
        val file = "$folder/simpmusic_backup_${formatter.stringFromDate(NSDate())}.zip"
        writeBackupZip(
            koin.get<CommonRepository>(),
            Uri.parse(NSURL.fileURLWithPath(file).absoluteString ?: return),
            dataStore.backupDownloaded.first() == DataStoreManager.TRUE,
        )
        val maxFiles = dataStore.autoBackupMaxFiles.first()
        val backups =
            (NSFileManager.defaultManager.contentsOfDirectoryAtPath(folder, null) ?: emptyList<Any?>())
                .filterIsInstance<String>()
                .filter { it.startsWith("simpmusic_backup_") && it.endsWith(".zip") }
                .sortedDescending()
        if (maxFiles > 0) backups.drop(maxFiles).forEach { NSFileManager.defaultManager.removeItemAtPath("$folder/$it", null) }
        dataStore.setAutoBackupLastTime(now)
        Logger.i(TAG, "Auto backup saved to $file")
    }

    // ---------- Notifications ----------

    private suspend fun notificationsAllowed(): Boolean =
        suspendCancellableCoroutine { continuation ->
            UNUserNotificationCenter.currentNotificationCenter().getNotificationSettingsWithCompletionHandler { settings ->
                val status = settings?.authorizationStatus
                continuation.resume(status == UNAuthorizationStatusAuthorized || status == UNAuthorizationStatusProvisional)
            }
        }

    private fun post(
        id: String,
        title: String,
        body: String,
        url: String,
    ) {
        val content = UNMutableNotificationContent()
        content.setTitle(title)
        content.setBody(body)
        content.setUserInfo(mapOf<Any?, Any?>("url" to url))
        UNUserNotificationCenter.currentNotificationCenter().addNotificationRequest(
            UNNotificationRequest.requestWithIdentifier(id, content, null),
            withCompletionHandler = null,
        )
    }

    /** Shows banners while the app is open, and opens a tapped notification's link. */
    private class NotificationDelegate :
        NSObject(),
        UNUserNotificationCenterDelegateProtocol {
        @ObjCSignatureOverride
        override fun userNotificationCenter(
            center: UNUserNotificationCenter,
            willPresentNotification: UNNotification,
            withCompletionHandler: (ULong) -> Unit,
        ) {
            withCompletionHandler(UNNotificationPresentationOptionBanner or UNNotificationPresentationOptionList)
        }

        @ObjCSignatureOverride
        override fun userNotificationCenter(
            center: UNUserNotificationCenter,
            didReceiveNotificationResponse: UNNotificationResponse,
            withCompletionHandler: () -> Unit,
        ) {
            val url = didReceiveNotificationResponse.notification.request.content.userInfo["url"] as? String
            if (url != null) {
                if (url.startsWith("simpmusic://")) {
                    handleIosUrl(url)
                } else {
                    NSURL.URLWithString(url)?.let { platform.UIKit.UIApplication.sharedApplication.openURL(it, emptyMap<Any?, Any?>(), null) }
                }
            }
            withCompletionHandler()
        }
    }
}
