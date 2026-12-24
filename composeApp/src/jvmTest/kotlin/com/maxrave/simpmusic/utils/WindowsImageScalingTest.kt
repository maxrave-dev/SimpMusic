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

package com.maxrave.simpmusic.utils

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.ImageComposeScene
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.asSkiaBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import coil3.BitmapImage
import coil3.Image
import coil3.ImageLoader
import coil3.PlatformContext
import coil3.compose.AsyncImage
import coil3.compose.ConstraintsSizeResolver
import coil3.decode.DataSource
import coil3.request.ImageRequest
import coil3.request.SuccessResult
import coil3.size.Precision
import coil3.target.Target
import com.maxrave.simpmusic.expect.ui.toImageBitmap
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeout
import org.jetbrains.skia.Bitmap
import java.awt.image.BufferedImage
import java.nio.file.Files
import javax.imageio.ImageIO
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertIs
import kotlin.test.assertSame
import kotlin.test.assertTrue

class WindowsImageScalingTest {
    private val context = PlatformContext.INSTANCE

    @Test
    fun sidebarFindsItsPlaceholderAndReusesOneSourceAcrossSizes() = withCover { loader, model ->
        var cachedPlaceholder: Image? = null
        val target = object : Target {
            override fun onStart(placeholder: Image?) {
                cachedPlaceholder = placeholder
            }
        }
        suspend fun load(size: Int): SuccessResult {
            val resolver = ConstraintsSizeResolver().apply { setConstraints(Constraints.fixed(size, size)) }
            val request = model.newBuilder().size(resolver).precision(Precision.INEXACT)
                .target(target).placeholderMemoryCacheKey("cover").build()
            return assertIs<SuccessResult>(loader.execute(request))
        }

        val first = load(48)
        val source = first.image.toImageBitmap().asSkiaBitmap()
        assertEquals(544, source.width)
        for (size in listOf(481, 120, 322, 48)) {
            val result = load(size)
            assertEquals(DataSource.MEMORY_CACHE, result.dataSource)
            assertEquals(first.memoryCacheKey, result.memoryCacheKey)
            assertSame(source, assertIs<BitmapImage>(cachedPlaceholder).bitmap)
            assertSame(source, result.image.toImageBitmap().asSkiaBitmap())
        }
        assertEquals(1, loader.memoryCache!!.keys.size)
    }

    @OptIn(ExperimentalComposeUiApi::class)
    @Test
    fun growingTheNewPanelMatchesOpeningItAtFullWidth() = withCover { loader, model ->
        withContext(Dispatchers.Main) {
            var width by mutableIntStateOf(322)
            var panel by mutableIntStateOf(0)
            var loaded = -1
            val scene = ImageComposeScene(512, 512) {
                Box {
                    key(panel) {
                        AsyncImage(
                            model = model,
                            imageLoader = loader,
                            contentDescription = null,
                            contentScale = ContentScale.Crop,
                            modifier = Modifier.size(width.dp),
                            onSuccess = { loaded = panel },
                            onError = { throw it.result.throwable },
                        )
                    }
                }
            }
            try {
                suspend fun row(size: Int, newPanel: Boolean = false): List<Int> {
                    if (newPanel) panel++
                    width = size
                    withTimeout(5000) {
                        while (loaded != panel) {
                            scene.render().close()
                            delay(10)
                        }
                    }
                    return scene.render().use { frame ->
                        Bitmap.makeFromImage(frame).use { bitmap ->
                            (1 until size - 1).map { bitmap.getColor(it, size / 2) }
                        }
                    }
                }
                val before = row(322)
                row(481, newPanel = true)
                row(120, newPanel = true)
                assertEquals(before, row(322))
                // A one-pixel stripe pattern should average to gray at thumbnail size.
                assertTrue(row(48).all { (it and 0xff) in 125..130 })
            } finally {
                scene.close()
            }
        }
    }

    private fun withCover(block: suspend (ImageLoader, ImageRequest) -> Unit) = runBlocking {
        val file = Files.createTempFile("striped-cover", ".png").toFile()
        val loader = ImageLoader.Builder(context).components { add(WindowsImageScaling) }.build()
        try {
            val stripes = BufferedImage(544, 544, BufferedImage.TYPE_INT_RGB)
            for (x in 0 until stripes.width step 2) {
                for (y in 0 until stripes.height) stripes.setRGB(x, y, 0xffffff)
            }
            ImageIO.write(stripes, "png", file)
            block(loader, ImageRequest.Builder(context).data(file).memoryCacheKey("cover").build())
        } finally {
            loader.shutdown()
            file.delete()
        }
    }
}
