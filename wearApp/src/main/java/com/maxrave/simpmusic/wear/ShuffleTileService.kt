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

import android.content.ComponentName
import android.graphics.Bitmap
import androidx.wear.protolayout.ActionBuilders.launchAction
import androidx.wear.protolayout.ActionBuilders.stringExtra
import androidx.wear.protolayout.DimensionBuilders.dp
import androidx.wear.protolayout.DimensionBuilders.expand
import androidx.wear.protolayout.LayoutElementBuilders.HORIZONTAL_ALIGN_CENTER
import androidx.wear.protolayout.LayoutElementBuilders.LayoutElement
import androidx.wear.protolayout.layout.androidImageResource
import androidx.wear.protolayout.layout.column
import androidx.wear.protolayout.layout.imageResource
import androidx.wear.protolayout.layout.inlineImageResource
import androidx.wear.protolayout.layout.spacer
import androidx.wear.protolayout.material3.MaterialScope
import androidx.wear.protolayout.material3.backgroundImage
import androidx.wear.protolayout.material3.buttonGroup
import androidx.wear.protolayout.material3.compactButton
import androidx.wear.protolayout.material3.icon
import androidx.wear.protolayout.material3.imageButton
import androidx.wear.protolayout.material3.primaryLayout
import androidx.wear.protolayout.material3.text
import androidx.wear.protolayout.modifiers.LayoutModifier
import androidx.wear.protolayout.modifiers.clickable
import androidx.wear.protolayout.modifiers.contentDescription
import androidx.wear.protolayout.types.layoutString
import androidx.wear.tiles.Material3TileService
import androidx.wear.tiles.RequestBuilders.TileRequest
import androidx.wear.tiles.TileBuilders.Tile
import androidx.wear.tiles.tile
import androidx.wear.tiles.timeline
import androidx.wear.tiles.timelineEntry
import coil3.SingletonImageLoader
import coil3.request.ImageRequest
import coil3.request.SuccessResult
import coil3.request.allowHardware
import coil3.toBitmap
import com.maxrave.domain.data.entities.WatchItemEntity
import com.maxrave.domain.repository.WatchLibraryRepository
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.withTimeoutOrNull
import org.koin.android.ext.android.inject
import java.io.ByteArrayOutputStream
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.seconds

private const val COVERS = 3
private const val COVER_PX = 96
private const val COVER_DP = 52f
private val COVERS_WAIT = 4.seconds

private val tileScope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

/**
 * A swipe from the watch face: covers of what is on this watch, each opening its songs, and one button that
 * shuffles it all. The system draws it, so it cannot follow the player and has no play controls.
 */
class ShuffleTileService : Material3TileService(serviceScope = tileScope) {
    private val library: WatchLibraryRepository by inject()

    override suspend fun MaterialScope.tileResponse(requestParams: TileRequest): Tile {
        // Behind the phone's version nothing plays, so there is nothing to offer: the same words as in the app.
        if (library.locked.first()) {
            val update =
                primaryLayout(
                    titleSlot = { text(getString(R.string.update_needed).layoutString) },
                    mainSlot = { text(getString(R.string.update_needed_hint).layoutString, maxLines = 3) },
                )
            return tile(timeline(timelineEntry(update)), freshness = 1.hours)
        }
        // The same songs the button plays. The covers are decoration, and may be missing without internet.
        val songs = library.downloadedSongs().first().size
        val pictured =
            library.items
                .first()
                .filter { it.download && it.readyCount > 0 && it.thumbnail != null }
                .distinctBy { it.thumbnail }
                .take(COVERS)
        val covers = mutableListOf<Pair<WatchItemEntity, ByteArray>>()
        // The system gives a tile ten seconds in all, and the button needs no cover.
        withTimeoutOrNull(COVERS_WAIT) {
            pictured.forEach { item -> cover(item.thumbnail.orEmpty())?.let { covers += item to it } }
        }
        val activity = ComponentName(this@ShuffleTileService, MainActivity::class.java)
        val open = clickable(launchAction(activity))
        val shuffle = clickable(launchAction(activity, mapOf(MainActivity.SHUFFLE_EXTRA to stringExtra("1"))))
        val layout: LayoutElement =
            primaryLayout(
                titleSlot = { text(getString(R.string.app_name).layoutString) },
                mainSlot = {
                    column(
                        if (covers.isEmpty()) {
                            val words = if (songs == 0) getString(R.string.no_music_yet) else resources.getQuantityString(R.plurals.songs_on_this_watch, songs, songs)
                            text(words.layoutString, maxLines = 2)
                        } else {
                            coverRow(covers, activity)
                        },
                        spacer(height = dp(8f)),
                        if (songs == 0) {
                            compactButton(onClick = open, labelContent = { text(getString(R.string.library).layoutString) })
                        } else {
                            compactButton(
                                onClick = shuffle,
                                labelContent = { text(getString(R.string.shuffle_downloads).layoutString) },
                                iconContent = { icon(imageResource(androidImageResource(R.drawable.rounded_shuffle_24))) },
                            )
                        },
                        width = expand(),
                        horizontalAlignment = HORIZONTAL_ALIGN_CENTER,
                    )
                },
            )
        return tile(timeline(timelineEntry(layout)), freshness = 1.hours)
    }

    /** Up to [COVERS] covers side by side; each opens its own songs. */
    private fun MaterialScope.coverRow(
        covers: List<Pair<WatchItemEntity, ByteArray>>,
        activity: ComponentName,
    ): LayoutElement =
        buttonGroup(height = dp(COVER_DP)) {
            covers.forEach { (item, png) ->
                buttonGroupItem {
                    imageButton(
                        onClick = clickable(launchAction(activity, mapOf(MainActivity.ITEM_EXTRA to stringExtra(item.itemKey)))),
                        modifier = LayoutModifier.contentDescription(item.title),
                        backgroundContent = {
                            backgroundImage(imageResource(inlineImage = inlineImageResource(png, COVER_PX, COVER_PX)))
                        },
                        width = expand(),
                        height = expand(),
                    )
                }
            }
        }

    /** The cover as the tile takes it: a small square PNG. Null when it is not on this watch and there is no internet. */
    private suspend fun cover(url: String): ByteArray? {
        val request =
            ImageRequest
                .Builder(this)
                .data(url)
                .size(COVER_PX, COVER_PX)
                .allowHardware(false)
                .build()
        val image = (SingletonImageLoader.get(this).execute(request) as? SuccessResult)?.image ?: return null
        val out = ByteArrayOutputStream()
        image.toBitmap(COVER_PX, COVER_PX).compress(Bitmap.CompressFormat.PNG, 100, out)
        return out.toByteArray()
    }
}
