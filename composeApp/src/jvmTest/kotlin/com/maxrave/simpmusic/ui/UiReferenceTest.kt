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

package com.maxrave.simpmusic.ui

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ElevatedCard
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Slider
import androidx.compose.material3.Surface
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.Typography
import androidx.compose.runtime.Composable
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.ImageComposeScene
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.PointerType
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.use
import androidx.compose.ui.window.DialogProperties
import androidx.navigation.compose.rememberNavController
import com.maxrave.domain.data.entities.LocalPlaylistEntity
import com.maxrave.domain.data.model.home.Content
import com.maxrave.domain.data.model.home.HomeItem
import com.maxrave.domain.data.model.searchResult.artists.ArtistsResult
import com.maxrave.domain.data.model.searchResult.songs.Album
import com.maxrave.domain.data.model.searchResult.songs.Artist
import com.maxrave.domain.data.model.searchResult.songs.Thumbnail
import com.maxrave.domain.manager.DataStoreManager
import com.maxrave.simpmusic.ui.component.AIBadge
import com.maxrave.simpmusic.ui.component.ArtistFullWidthItems
import com.maxrave.simpmusic.ui.component.Chip
import com.maxrave.simpmusic.ui.component.ExpandableChip
import com.maxrave.simpmusic.ui.component.ExplicitBadge
import com.maxrave.simpmusic.ui.component.HomeItemArtist
import com.maxrave.simpmusic.ui.component.HomeItemContentPlaylist
import com.maxrave.simpmusic.ui.component.HomeItemSong
import com.maxrave.simpmusic.ui.component.HomeItemVideo
import com.maxrave.simpmusic.ui.component.HomeSectionHeader
import com.maxrave.simpmusic.ui.component.LiveBadge
import com.maxrave.simpmusic.ui.component.MoodMomentAndGenreHomeItem
import com.maxrave.simpmusic.ui.component.PlaylistFullWidthItems
import com.maxrave.simpmusic.ui.component.SearchTextField
import com.maxrave.simpmusic.ui.component.SettingGroup
import com.maxrave.simpmusic.ui.component.SettingItem
import com.maxrave.simpmusic.ui.icon.ArrowBackIosNew
import com.maxrave.simpmusic.ui.icon.Search
import com.maxrave.simpmusic.ui.icon.SimpIcons
import com.maxrave.simpmusic.ui.theme.AppTheme
import com.maxrave.simpmusic.ui.theme.typo
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.StandardCopyOption.ATOMIC_MOVE
import java.nio.file.StandardOpenOption.CREATE_NEW
import java.nio.file.StandardOpenOption.WRITE
import java.util.Locale
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.add
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import org.jetbrains.skia.Bitmap
import org.jetbrains.skia.EncodedImageFormat
import org.jetbrains.skia.Image
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertNotNull
import kotlin.test.assertTrue

private const val DENSITY = 2
private const val SETTLE_MS = 2_000L
private const val FRAME_MS = 16L
private const val NANOS_PER_MS = 1_000_000L
private const val SHORT_TITLE = "Road trip"
private const val LONG_TITLE = "A title long enough to need a second line of its own"
private const val ARTIST_NAME = "Nguyen Van A"

class UiReferenceTest {
    @Test
    fun writeUiReference() {
        val configuredOutput = System.getenv("UI_REFERENCE_DIR")
        require(configuredOutput == null || configuredOutput.isNotBlank()) { "UI_REFERENCE_DIR must not be blank" }
        val output = Path.of(
            configuredOutput
                ?: if (Files.isRegularFile(Path.of("composeApp/build.gradle.kts"))) {
                    "composeApp/build/ui-reference"
                } else {
                    "build/ui-reference"
                },
        )
        Files.createDirectories(output)
        val reference = output.resolve("reference.json")
        // Invalidate the completion marker before removing any old PNG.
        if (Files.isRegularFile(reference) || Files.isSymbolicLink(reference)) Files.delete(reference)
        Files.newDirectoryStream(output).use { files ->
            for (file in files) {
                val name = file.fileName.toString()
                if ((name.endsWith(".png") || name.endsWith(".json")) &&
                    (Files.isRegularFile(file) || Files.isSymbolicLink(file))
                ) {
                    Files.delete(file)
                }
            }
        }

        val locale = Locale.getDefault()
        val displayLocale = Locale.getDefault(Locale.Category.DISPLAY)
        val formatLocale = Locale.getDefault(Locale.Category.FORMAT)
        Locale.setDefault(Locale.ENGLISH)
        val manifest = try {
            val cases = referenceCases()
            buildJsonObject {
                put("version", 1)
                put("density", DENSITY)
                put("cases", buildJsonObject {
                    for ((theme, mode) in listOf(
                        "dark" to DataStoreManager.THEME_MODE_DARK,
                        "light" to DataStoreManager.THEME_MODE_LIGHT,
                    )) {
                        for (case in cases) {
                            val key = "${case.name}-$theme"
                            put(key, renderCase(case, mode, output.resolve("$key.png")))
                        }
                    }
                })
            }
        } finally {
            Locale.setDefault(locale)
            Locale.setDefault(Locale.Category.DISPLAY, displayLocale)
            Locale.setDefault(Locale.Category.FORMAT, formatLocale)
        }
        val staged = Files.createTempFile(output, "reference-", ".json")
        try {
            Files.writeString(staged, manifest.toString())
            Files.move(staged, reference, ATOMIC_MOVE)
        } finally {
            Files.deleteIfExists(staged)
        }
    }
}

@OptIn(ExperimentalComposeUiApi::class)
private fun renderCase(case: ReferenceCase, themeMode: String, png: Path): JsonObject {
    val widthPx = case.width * DENSITY
    val heightPx = case.height * DENSITY
    val frames = mutableMapOf<String, Frame>()
    val windowCoordinates = case.name == "menu" || case.name == "dialog"
    return ImageComposeScene(
        width = widthPx,
        height = heightPx,
        density = Density(DENSITY.toFloat()),
        layoutDirection = LayoutDirection.Ltr,
    ) {
        AppTheme(themeMode = themeMode, liquidGlassEnabled = false) {
            Box(
                Modifier.fillMaxSize()
                    .background(MaterialTheme.colorScheme.background)
                    .padding(start = 16.dp, top = 16.dp),
            ) {
                val drawItems: @Composable() () -> Unit = {
                    for (item in case.items) {
                        item.content(Modifier.onGloballyPositioned { coordinates ->
                            val point = if (windowCoordinates) coordinates.positionInWindow() else coordinates.positionInRoot()
                            frames[item.name] = Frame(
                                point.x / DENSITY,
                                point.y / DENSITY,
                                coordinates.size.width.toFloat() / DENSITY,
                                coordinates.size.height.toFloat() / DENSITY,
                            )
                        })
                    }
                }
                when (case.name) {
                    "type" -> Column { drawItems() }
                    else -> Row(horizontalArrangement = Arrangement.spacedBy(24.dp)) { drawItems() }
                }
            }
        }
    }.use { scene ->
        scene.render(0L).close()
        val image = if (case.name == "button-hover") {
            scene.settledImage().close()
            val center = assertNotNull(frames["filled"], "Missing button-hover/filled frame").center()
            scene.sendPointerEvent(
                eventType = PointerEventType.Move,
                position = Offset(center.x * DENSITY, center.y * DENSITY),
                timeMillis = SETTLE_MS,
                type = PointerType.Mouse,
            )
            scene.settledImage(startMs = SETTLE_MS)
        } else {
            scene.settledImage()
        }
        image.use {
            assertEquals(widthPx, image.width, "Incorrect width for ${case.name}")
            assertEquals(heightPx, image.height, "Incorrect height for ${case.name}")
            val frameJson = buildJsonObject {
                for (item in case.items) {
                    val frame = assertNotNull(frames[item.name], "Missing ${case.name}/${item.name} frame")
                    assertTrue(frame.width > 0f && frame.height > 0f, "Empty ${case.name}/${item.name} frame")
                    put(item.name, numbers(frame.x, frame.y, frame.width, frame.height))
                }
            }
            val samplesJson = buildJsonObject {
                if (case.items.any { it.samples.isNotEmpty() }) {
                    Bitmap.makeFromImage(image).use { bitmap ->
                        for (item in case.items) {
                            for (sample in item.samples) {
                                val at = sample.position(frames.getValue(item.name))
                                val x = (at.x * DENSITY).toInt()
                                val y = (at.y * DENSITY).toInt()
                                assertTrue(x in 0 until widthPx && y in 0 until heightPx, "Missing ${case.name}/${sample.name} pixel")
                                val rgb = (bitmap.getColor(x, y) and 0xFFFFFF).toString(16).padStart(6, '0').uppercase()
                                put(sample.name, buildJsonObject {
                                    put("at", numbers(at.x, at.y))
                                    put("rgb", rgb)
                                })
                            }
                        }
                    }
                }
            }
            checkNotNull(image.encodeToData(EncodedImageFormat.PNG)).use { data ->
                Files.write(png, data.bytes, CREATE_NEW, WRITE)
            }
            buildJsonObject {
                put("size", numbers(case.width, case.height))
                put("frames", frameJson)
                put("samples", samplesJson)
            }
        }
    }
}

private fun ImageComposeScene.settledImage(startMs: Long = 0L): Image {
    for (ms in FRAME_MS until SETTLE_MS step FRAME_MS) render((startMs + ms) * NANOS_PER_MS).close()
    return render((startMs + SETTLE_MS) * NANOS_PER_MS)
}

private fun numbers(vararg values: Number) = buildJsonArray { values.forEach { add(it) } }

private data class Frame(val x: Float, val y: Float, val width: Float, val height: Float) {
    fun fromLeft(distance: Float) = Offset(x + distance, y + height / 2f)

    fun center() = fromLeft(width / 2f)
}

private data class Sample(val name: String, val position: (Frame) -> Offset)

private fun leftMiddle(name: String, distance: Float) = Sample(name) { it.fromLeft(distance) }

private fun center(name: String) = Sample(name, Frame::center)

private class Item(
    val name: String,
    val samples: List<Sample> = emptyList(),
    val content: @Composable() (Modifier) -> Unit,
)

private class ReferenceCase(val name: String, val width: Int, val height: Int, val items: List<Item>)

private fun referenceCases() = listOf(
    ReferenceCase("type", 520, 640, typographyItems()),
    ReferenceCase("button", 720, 80, buttonItems(enabled = true, sampleTonal = true)),
    ReferenceCase("button-off", 720, 80, buttonItems(enabled = false, sampleTonal = true)),
    ReferenceCase("button-hover", 720, 80, buttonItems(enabled = true, sampleTonal = false)),
    ReferenceCase("icon-button", 480, 80, listOf(
        Item("standard") { IconButton(onClick = {}, modifier = it) { SearchIcon() } },
        Item("tonal", listOf(leftMiddle("tonal", 8f))) {
            FilledTonalIconButton(onClick = {}, modifier = it) { SearchIcon() }
        },
        Item("small") { IconButton(onClick = {}, modifier = it.size(36.dp)) { SearchIcon() } },
        Item("off") { IconButton(onClick = {}, modifier = it, enabled = false) { SearchIcon() } },
    )),
    ReferenceCase("chip", 640, 80, listOf(
        Item("plain") { Box(it) { Chip(text = "Songs", onClick = {}) } },
        Item("selected", listOf(leftMiddle("selected", 8f))) {
            Box(it) { Chip(text = "Playlists", isSelected = true, onClick = {}) }
        },
        Item("compact") { Box(it) { Chip(text = "Artists", compact = true, onClick = {}) } },
        Item("compactSelected") { Box(it) { Chip(text = "Albums", compact = true, isSelected = true, onClick = {}) } },
    )),
    ReferenceCase("chip-expandable", 900, 140, listOf(
        moodItem("closed", expanded = false, selectedIndex = null),
        moodItem("open", expanded = true, selectedIndex = null, samples = listOf(leftMiddle("open", 8f))),
        moodItem("folded", expanded = false, selectedIndex = 1, samples = listOf(leftMiddle("folded", 8f))),
    )),
    ReferenceCase("switch", 480, 80, listOf(
        switchItem("off", checked = false),
        switchItem("on", checked = true),
        switchItem("offDisabled", checked = false, enabled = false),
        switchItem("onDisabled", checked = true, enabled = false),
    )),
    ReferenceCase("checkbox", 480, 80, listOf(
        checkboxItem("off", checked = false),
        checkboxItem("on", checked = true),
        checkboxItem("onDisabled", checked = true, enabled = false),
    )),
    ReferenceCase("radio", 480, 80, listOf(
        radioItem("off", selected = false),
        radioItem("on", selected = true),
        radioItem("onDisabled", selected = true, enabled = false),
    )),
    ReferenceCase("slider", 360, 80, listOf(
        Item("default", listOf(leftMiddle("track", 16f), center("thumb"))) {
            Slider(value = 0.5f, onValueChange = {}, modifier = it.width(240.dp))
        },
    )),
    ReferenceCase("progress", 480, 120, listOf(
        Item("linear", listOf(leftMiddle("linearActive", 10f), leftMiddle("linearTrack", 150f))) {
            LinearProgressIndicator(progress = { 0.4f }, modifier = it.width(200.dp), drawStopIndicator = {})
        },
        Item("circular") { CircularProgressIndicator(progress = { 0.4f }, modifier = it, strokeWidth = 3.dp) },
        Item("linearIdle") { LinearProgressIndicator(progress = { 0f }, modifier = it.width(120.dp), drawStopIndicator = {}) },
    )),
    ReferenceCase("card", 640, 140, listOf(
        Item("filled", listOf(center("filled"))) { Card(modifier = it.size(160.dp, 80.dp)) {} },
        Item("elevated", listOf(center("elevated"))) { ElevatedCard(modifier = it.size(160.dp, 80.dp)) {} },
        Item("outlined-surface", listOf(center("outlined-surface"))) {
            Surface(
                modifier = it.size(160.dp, 80.dp),
                shape = RoundedCornerShape(12.dp),
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
            ) {}
        },
    )),
    ReferenceCase("badge", 240, 60, listOf(
        Item("explicit", listOf(leftMiddle("explicit", 4f))) { ExplicitBadge(it) },
        Item("live", listOf(leftMiddle("live", 4f))) { LiveBadge(it) },
        Item("ai", listOf(leftMiddle("ai", 4f))) { Box(it) { AIBadge() } },
    )),
    ReferenceCase("divider", 460, 40, listOf(
        Item("full", listOf(center("full"))) { HorizontalDivider(modifier = it.width(200.dp)) },
        Item("half") { HorizontalDivider(modifier = it.width(200.dp), thickness = 0.5.dp) },
    )),
    ReferenceCase("search-field", 640, 100, listOf(
        searchFieldItem("empty", query = ""),
        searchFieldItem("typed", query = "Nang am xa dan"),
    )),
    ReferenceCase("outlined-field", 640, 120, listOf(
        outlinedFieldItem("empty", value = ""),
        outlinedFieldItem("filled", value = "Road trip"),
    )),
    ReferenceCase("menu", 400, 240, listOf(
        Item("surface", listOf(Sample("surface") { frame -> Offset(frame.x + 100f, frame.y + 4f) })) {
            Box(Modifier.size(200.dp, 40.dp)) {
                DropdownMenu(expanded = true, onDismissRequest = {}, modifier = it.width(200.dp)) {
                    DropdownMenuItem(text = { Text("Recents", style = typo().bodyMedium) }, onClick = {})
                    DropdownMenuItem(text = { Text("Alphabetical", style = typo().bodyMedium) }, onClick = {})
                }
            }
        },
    )),
    ReferenceCase("dialog", 640, 320, listOf(
        Item("dialog", listOf(leftMiddle("dialog", 12f))) {
            AlertDialog(
                onDismissRequest = {},
                modifier = it,
                properties = DialogProperties(scrimColor = Color.Transparent),
                title = { Text("Delete lyrics?", style = typo().titleSmall) },
                text = { Text("This removes the saved copy.") },
                // As most of the app's dialogs: a bare label keeps the body colour, not the button's.
                confirmButton = { TextButton(onClick = {}) { Text("Delete") } },
                dismissButton = { TextButton(onClick = {}) { Text("Cancel") } },
            )
        },
    )),
    ReferenceCase("top-bar", 640, 100, listOf(
        Item("bar") {
            TopAppBar(
                title = { Text("Settings", style = typo().titleMedium) },
                modifier = it.width(600.dp),
                navigationIcon = {
                    IconButton(onClick = {}) { Icon(SimpIcons.ArrowBackIosNew, contentDescription = null) }
                },
                actions = { IconButton(onClick = {}) { SearchIcon() } },
                colors = TopAppBarDefaults.topAppBarColors(containerColor = Color.Transparent),
                windowInsets = WindowInsets(0, 0, 0, 0),
            )
        },
    )),
    ReferenceCase("card-song", 640, 300, listOf(
        songCardItem("short", SHORT_TITLE, album = Album(id = "album", name = "Summer"), explicit = true),
        songCardItem("long", LONG_TITLE),
    )),
    ReferenceCase("card-playlist", 640, 300, listOf(
        playlistCardItem("short", SHORT_TITLE),
        playlistCardItem("long", LONG_TITLE),
    )),
    ReferenceCase("card-video", 760, 300, listOf(
        videoCardItem("video", live = false),
        videoCardItem("live", live = true),
    )),
    ReferenceCase("card-artist", 640, 300, listOf(
        Item("artist", listOf(Sample("artist") { Offset(it.x + it.width / 2f, it.y + 90f) })) {
            Box(it.size(180.dp, 246.dp)) {
                HomeItemArtist(onClick = {}, data = referenceContent(ARTIST_NAME, browseId = "artist"))
            }
        },
    )),
    ReferenceCase("mood", 640, 100, listOf(
        Item("tile", listOf(leftMiddle("tile", 12f))) {
            Box(it) { MoodMomentAndGenreHomeItem(title = "Feel good", stripeColor = 0xFF8ECAE6L, onClick = {}) }
        },
    )),
    ReferenceCase("section-header", 860, 80, listOf(
        sectionHeaderItem("plain", moreEndpoint = null),
        sectionHeaderItem("more", moreEndpoint = HomeItem.MoreEndpoint(browseId = "FEmusic_moods_and_genres")),
    )),
    ReferenceCase("row-playlist", 640, 100, listOf(
        Item("playlist", listOf(leftMiddle("playlist", 39f))) {
            PlaylistFullWidthItems(data = LocalPlaylistEntity(title = SHORT_TITLE), modifier = it.width(560.dp))
        },
    )),
    ReferenceCase("row-artist", 640, 100, listOf(
        Item("artist", listOf(leftMiddle("artist", 39f))) {
            ArtistFullWidthItems(
                data = ArtistsResult(
                    artist = ARTIST_NAME,
                    browseId = "artist",
                    category = "",
                    radioId = "",
                    resultType = "Artist",
                    shuffleId = "",
                    thumbnails = emptyList(),
                ),
                onClickListener = {},
                modifier = it.width(560.dp),
            )
        },
    )),
    ReferenceCase("settings", 640, 360, listOf(
        Item("group", listOf(Sample("group") { Offset(it.x + it.width - 40f, it.y + 100f) })) {
            SettingGroup(title = "Playback", modifier = it.width(560.dp)) {
                SettingItem()
                SettingItem(switch = true to { _ -> })
                SettingItem(isEnable = false, switch = false to { _ -> })
            }
        },
    )),
)

private fun searchFieldItem(name: String, query: String) =
    Item(name, listOf(Sample(name) { frame -> Offset(frame.x + 100f, frame.y + 6f) })) {
        SearchTextField(query = query, onQueryChange = {}, placeholder = "Search", modifier = it.width(280.dp))
    }

private fun outlinedFieldItem(name: String, value: String) =
    Item(name) {
        OutlinedTextField(
            value = value,
            onValueChange = {},
            label = { Text("Playlist name") },
            singleLine = true,
            modifier = it.width(280.dp),
        )
    }

private fun artworkSample(name: String) = Sample(name) { Offset(it.x + 20f, it.y + 20f) }

private fun songCardItem(name: String, title: String, album: Album? = null, explicit: Boolean = false) =
    Item(name, listOf(artworkSample(name))) {
        // The card root fills its slot; match the Desktop artwork, text floor and padding.
        Box(it.size(180.dp, 246.dp)) {
            HomeItemSong(
                onClick = {},
                onLongClick = {},
                data = referenceContent(title, album = album, artists = listOf(Artist(null, ARTIST_NAME)), explicit = explicit, videoId = "song"),
            )
        }
    }

private fun playlistCardItem(name: String, title: String) =
    Item(name, listOf(artworkSample(name))) {
        Box(it) {
            HomeItemContentPlaylist(
                onClick = {},
                data = referenceContent(title, description = ARTIST_NAME, playlistId = "playlist"),
            )
        }
    }

private fun videoCardItem(name: String, live: Boolean) =
    Item(name, listOf(artworkSample(name))) {
        Box(it.size(304.5.dp, 246.dp)) {
            HomeItemVideo(
                onClick = {},
                onLongClick = {},
                data = referenceContent(
                    SHORT_TITLE,
                    thumbnails = listOf(Thumbnail(height = 720, url = "", width = 1280)),
                    videoId = name,
                    live = live,
                ),
            )
        }
    }

private fun sectionHeaderItem(name: String, moreEndpoint: HomeItem.MoreEndpoint?) =
    Item(name) {
        Box(it.width(380.dp)) {
            HomeSectionHeader(
                data = HomeItem(contents = emptyList(), title = "Quick picks", moreEndpoint = moreEndpoint),
                navController = rememberNavController(),
                onPlayAll = {},
            )
        }
    }

private fun referenceContent(
    title: String,
    album: Album? = null,
    artists: List<Artist>? = null,
    description: String? = null,
    explicit: Boolean = false,
    playlistId: String? = null,
    browseId: String? = null,
    thumbnails: List<Thumbnail> = emptyList(),
    videoId: String? = null,
    live: Boolean = false,
) = Content(
    album = album,
    artists = artists,
    description = description,
    isExplicit = explicit,
    playlistId = playlistId,
    browseId = browseId,
    thumbnails = thumbnails,
    title = title,
    videoId = videoId,
    views = null,
    isLive = live,
)

private fun typographyItems() = listOf(
    Typography::titleSmall, Typography::titleMedium, Typography::titleLarge,
    Typography::bodySmall, Typography::bodyMedium, Typography::bodyLarge,
    Typography::displayLarge, Typography::headlineMedium, Typography::headlineLarge,
    Typography::labelMedium, Typography::labelSmall, Typography::labelLarge,
    Typography::headlineSmall, Typography::displayMedium, Typography::displaySmall,
).map { role ->
    Item(role.name) {
        Text("SimpMusic Tieng Viet 2026", modifier = it, maxLines = 1, style = role.get(MaterialTheme.typography))
    }
}

private fun buttonItems(enabled: Boolean, sampleTonal: Boolean) = listOf(
    Item("filled", listOf(leftMiddle("filled", 6f))) {
        Button(onClick = {}, modifier = it, enabled = enabled) { SaveLabel() }
    },
    Item("tonal", if (sampleTonal) listOf(leftMiddle("tonal", 6f)) else emptyList()) {
        FilledTonalButton(onClick = {}, modifier = it, enabled = enabled) { SaveLabel() }
    },
    Item("outlined") { OutlinedButton(onClick = {}, modifier = it, enabled = enabled) { SaveLabel() } },
    Item("text") { TextButton(onClick = {}, modifier = it, enabled = enabled) { SaveLabel() } },
)

@Composable
private fun SaveLabel() = Text("Save", color = LocalContentColor.current)

@Composable
private fun SearchIcon() = Icon(SimpIcons.Search, contentDescription = null)

private fun moodItem(name: String, expanded: Boolean, selectedIndex: Int?, samples: List<Sample> = emptyList()) =
    Item(name, samples) {
        Box(it) {
            ExpandableChip(
                text = "Mood",
                options = listOf("Relax", "Sleep", "Energize"),
                selectedIndex = selectedIndex,
                expanded = expanded,
                onExpandedChange = {},
                onSelect = {},
            )
        }
    }

private fun switchItem(name: String, checked: Boolean, enabled: Boolean = true) =
    Item(name, listOf(
        leftMiddle("${name}Track", 6f),
        // The settled thumb centre is half the track height from its nearest end.
        Sample("${name}Thumb") { it.fromLeft(if (checked) it.width - 16f else 16f) },
    )) { Switch(checked = checked, onCheckedChange = {}, modifier = it, enabled = enabled) }

private fun checkboxItem(name: String, checked: Boolean, enabled: Boolean = true) =
    Item(name, listOf(center(name))) { Checkbox(checked = checked, onCheckedChange = {}, modifier = it, enabled = enabled) }

private fun radioItem(name: String, selected: Boolean, enabled: Boolean = true) =
    Item(name, listOf(center(name))) { RadioButton(selected = selected, onClick = {}, modifier = it, enabled = enabled) }
