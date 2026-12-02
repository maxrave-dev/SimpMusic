package com.maxrave.simpmusic

import android.app.SearchManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import androidx.core.content.ContextCompat
import androidx.media3.common.MediaItem
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.maxrave.logger.Logger

private const val TAG = "VoiceSearchIntent"
private const val MEDIA_SERVICE_CLASS = "com.maxrave.media3.service.SimpleMediaService"
private const val CONTROLLER_RELEASE_DELAY_MS = 15_000L

internal const val ACTION_MEDIA_PLAY_FROM_SEARCH = "android.media.action.MEDIA_PLAY_FROM_SEARCH"
internal const val EXTRA_SEARCH_QUERY = "query"
internal const val EXTRA_MEDIA_FOCUS = "android.intent.extra.focus"
internal const val EXTRA_MEDIA_TITLE = "android.intent.extra.title"
internal const val EXTRA_MEDIA_ARTIST = "android.intent.extra.artist"
internal const val EXTRA_MEDIA_ALBUM = "android.intent.extra.album"
internal const val EXTRA_MEDIA_PLAYLIST = "android.intent.extra.playlist"

internal val VOICE_SEARCH_EXTRA_KEYS =
    listOf(
        EXTRA_SEARCH_QUERY,
        EXTRA_MEDIA_FOCUS,
        EXTRA_MEDIA_TITLE,
        EXTRA_MEDIA_ARTIST,
        EXTRA_MEDIA_ALBUM,
        EXTRA_MEDIA_PLAYLIST,
    )

internal data class VoiceSearchPayload(
    val query: String,
    val extras: Map<String, String>,
)

internal fun isVoiceSearchIntent(
    action: String?,
    flags: Int,
    launchedFromHistoryFlag: Int = Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY,
): Boolean = action == ACTION_MEDIA_PLAY_FROM_SEARCH && (flags and launchedFromHistoryFlag) == 0

internal fun extractVoiceSearchPayload(getString: (String) -> String?): VoiceSearchPayload {
    val query = getString(EXTRA_SEARCH_QUERY)?.trim().orEmpty()
    val filtered = buildMap {
        for (key in VOICE_SEARCH_EXTRA_KEYS) {
            val value = getString(key)?.trim()?.takeIf { it.isNotEmpty() }
            if (value != null) {
                put(key, value)
            }
        }
    }
    return VoiceSearchPayload(query = query, extras = filtered)
}

/**
 * Forwards an `android.media.action.MEDIA_PLAY_FROM_SEARCH` activity intent (from Google Assistant
 * or Gemini on the phone) into `SimpleMediaService`'s Media3 session so it shares the same voice
 * search pipeline as Android Auto.
 */
internal fun dispatchVoiceSearch(
    context: Context,
    intent: Intent?,
): Boolean {
    if (intent == null || !isVoiceSearchIntent(intent.action, intent.flags)) {
        return false
    }

    val payload =
        runCatching {
            val rawExtras = intent.extras
            extractVoiceSearchPayload { key ->
                when (key) {
                    EXTRA_SEARCH_QUERY -> rawExtras?.getString(SearchManager.QUERY)
                    EXTRA_MEDIA_FOCUS -> rawExtras?.getString(MediaStore.EXTRA_MEDIA_FOCUS)
                    EXTRA_MEDIA_TITLE -> rawExtras?.getString(MediaStore.EXTRA_MEDIA_TITLE)
                    EXTRA_MEDIA_ARTIST -> rawExtras?.getString(MediaStore.EXTRA_MEDIA_ARTIST)
                    EXTRA_MEDIA_ALBUM -> rawExtras?.getString(MediaStore.EXTRA_MEDIA_ALBUM)
                    EXTRA_MEDIA_PLAYLIST -> rawExtras?.getString(MediaStore.EXTRA_MEDIA_PLAYLIST)
                    else -> rawExtras?.getString(key)
                }
            }
        }.getOrElse { error ->
            Logger.w(TAG, "Failed to read voice search extras: ${error.message}")
            VoiceSearchPayload(query = "", extras = emptyMap())
        }

    val safeBundle =
        Bundle().apply {
            payload.extras.forEach { (key, value) -> putString(key, value) }
        }
    val mediaItem =
        MediaItem
            .Builder()
            .setRequestMetadata(
                MediaItem.RequestMetadata
                    .Builder()
                    .setSearchQuery(payload.query)
                    .setExtras(safeBundle)
                    .build(),
            ).build()

    val appContext = context.applicationContext
    val token = SessionToken(appContext, ComponentName(appContext, MEDIA_SERVICE_CLASS))
    val controllerFuture = MediaController.Builder(appContext, token).buildAsync()
    val mainHandler = Handler(Looper.getMainLooper())
    controllerFuture.addListener(
        {
            try {
                val controller = controllerFuture.get()
                controller.setMediaItem(mediaItem)
                controller.prepare()
                controller.play()
                mainHandler.postDelayed(
                    { MediaController.releaseFuture(controllerFuture) },
                    CONTROLLER_RELEASE_DELAY_MS,
                )
            } catch (e: Exception) {
                Logger.w(TAG, "Failed to dispatch voice search to MediaSession: ${e.message}")
                MediaController.releaseFuture(controllerFuture)
            }
        },
        ContextCompat.getMainExecutor(appContext),
    )
    return true
}
