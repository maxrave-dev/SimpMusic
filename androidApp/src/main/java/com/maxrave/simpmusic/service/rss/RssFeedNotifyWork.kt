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

package com.maxrave.simpmusic.service.rss

import android.content.Context
import android.util.Xml
import androidx.core.app.NotificationManagerCompat
import androidx.work.CoroutineWorker
import androidx.work.WorkerParameters
import com.maxrave.domain.data.entities.NotificationEntity
import com.maxrave.domain.extension.epochMillisToLocalDateTime
import com.maxrave.domain.extension.now
import com.maxrave.domain.repository.CommonRepository
import com.maxrave.ktorext.getEngine
import com.maxrave.logger.Logger
import io.ktor.client.HttpClient
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.statement.bodyAsText
import io.ktor.http.HttpHeaders
import com.maxrave.simpmusic.service.test.notification.NotificationHandler
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.koin.core.component.KoinComponent
import org.koin.core.component.inject
import org.xmlpull.v1.XmlPullParser
import java.text.SimpleDateFormat
import java.util.Locale

/**
 * Periodically scans the personal blog RSS feed and pushes a local notification for each
 * post that is (a) published within the [WINDOW_MS] window relative to the run time AND
 * (b) not already stored in the notification DB.
 *
 * The DB is the source of truth for "already pushed" — see [isPushed].
 * The time window is intentionally wider than the scheduling interval so a delayed WorkManager
 * run (Doze, constraints) does not skip a post; the DB check still guarantees one push per post.
 */
class RssFeedNotifyWork(
    context: Context,
    params: WorkerParameters,
) : CoroutineWorker(context, params),
    KoinComponent {
    private val commonRepository: CommonRepository by inject()

    override suspend fun doWork(): Result =
        withContext(Dispatchers.IO) {
            // Record nothing while notifications are off, so posts still inside the window
            // are shown once the user allows them instead of being marked as pushed unseen.
            if (!NotificationManagerCompat.from(applicationContext).areNotificationsEnabled()) {
                Logger.w(TAG, "doWork: notifications are disabled, skipping")
                return@withContext Result.success()
            }
            try {
                Logger.w(TAG, "doWork: fetching $FEED_URL")
                val items = parseRss(fetchFeed(FEED_URL))
                val nowMillis = System.currentTimeMillis()
                val seenSlugs = HashSet<String>()

                // Oldest first so notifications arrive in chronological order.
                items.sortedBy { it.pubMillis }.forEach { item ->
                    val withinWindow = item.pubMillis > 0L && (nowMillis - item.pubMillis) <= WINDOW_MS
                    val slug = item.link.slug()
                    if (withinWindow && seenSlugs.add(slug) && !isPushed(item.link, slug)) {
                        // Insert before notifying: a failed insert then retries without a second alert.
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
                        NotificationHandler.createBlogNotificationChannel(applicationContext)
                        NotificationHandler.createBlogNotification(
                            context = applicationContext,
                            title = item.title,
                            text = item.description,
                            url = item.link,
                        )
                        Logger.w(TAG, "Pushed blog notification: ${item.title}")
                    }
                }
                Result.success()
            } catch (e: Exception) {
                Logger.e(TAG, "doWork failed: ${e.message}")
                Result.retry()
            }
        }

    // Through the app's engine, so the proxy, Secure DNS and "Downloaded music only" apply here too.
    // A non-2xx answer throws, as HttpURLConnection's input stream did, and doWork retries.
    private suspend fun fetchFeed(urlStr: String): String =
        HttpClient(getEngine()) {
            expectSuccess = true
            install(HttpTimeout) {
                connectTimeoutMillis = 15_000
                socketTimeoutMillis = 15_000
            }
        }.use { client ->
            client.get(urlStr) { header(HttpHeaders.UserAgent, "SimpMusic") }.bodyAsText()
        }

    private fun parseRss(xml: String): List<RssItem> {
        val parser = Xml.newPullParser()
        parser.setInput(xml.reader())
        val items = mutableListOf<RssItem>()
        var insideItem = false
        var title = ""
        var link = ""
        var description = ""
        var pubDate = ""
        var event = parser.eventType
        while (event != XmlPullParser.END_DOCUMENT) {
            when (event) {
                XmlPullParser.START_TAG ->
                    when (parser.name) {
                        "item" -> {
                            insideItem = true
                            title = ""
                            link = ""
                            description = ""
                            pubDate = ""
                        }
                        "title" -> if (insideItem) title = parser.nextText().trim()
                        "link" -> if (insideItem) link = parser.nextText().trim()
                        "description" -> if (insideItem) description = parser.nextText().trim()
                        "pubDate" -> if (insideItem) pubDate = parser.nextText().trim()
                    }

                XmlPullParser.END_TAG ->
                    if (parser.name == "item") {
                        insideItem = false
                        if (link.isNotEmpty()) {
                            items.add(RssItem(title, link, description, parsePubMillis(pubDate)))
                        }
                    }
            }
            event = parser.next()
        }
        return items
    }

    // Rows pushed before the feed moved to simpmusic.org hold the post's old maxrave.dev link.
    private suspend fun isPushed(
        link: String,
        slug: String,
    ): Boolean =
        commonRepository.isNotificationExists(link) ||
            commonRepository.isNotificationExists(LEGACY_POST_URL + slug)

    private fun String.slug(): String =
        substringBefore('#')
            .substringBefore('?')
            .trimEnd('/')
            .substringAfterLast('/')

    private fun parsePubMillis(pubDate: String): Long =
        try {
            // RFC-822, e.g. "Fri, 26 Jun 2026 19:05:06 GMT"
            SimpleDateFormat("EEE, dd MMM yyyy HH:mm:ss zzz", Locale.ENGLISH).parse(pubDate)?.time ?: 0L
        } catch (e: Exception) {
            0L
        }

    private data class RssItem(
        val title: String,
        val link: String,
        val description: String,
        val pubMillis: Long,
    )

    companion object {
        private const val TAG = "RssFeedNotifyWork"
        const val FEED_URL = "https://www.simpmusic.org/rss.xml"

        // The only link form the old maxrave.dev feed served: https://maxrave.dev/articles/<slug>.
        private const val LEGACY_POST_URL = "https://maxrave.dev/articles/"

        // 48h — wider than the 24h schedule so a delayed run still catches recent posts;
        // the DB dedup prevents any double push.
        private const val WINDOW_MS = 48L * 60L * 60L * 1000L
    }
}
