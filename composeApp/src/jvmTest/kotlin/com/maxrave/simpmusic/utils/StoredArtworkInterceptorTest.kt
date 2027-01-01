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

import coil3.Canvas
import coil3.Image
import coil3.ImageLoader
import coil3.PlatformContext
import coil3.decode.DecodeResult
import coil3.decode.Decoder
import coil3.intercept.Interceptor
import coil3.request.ErrorResult
import coil3.request.ImageRequest
import coil3.request.SuccessResult
import com.maxrave.domain.repository.ArtworkRepository
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.emptyFlow
import kotlinx.coroutines.runBlocking
import java.io.IOException
import java.nio.file.Files
import kotlin.test.AfterTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertIs

class StoredArtworkInterceptorTest {
    private val folder = Files.createTempDirectory("stored-artwork").toFile()
    private val stored = mutableMapOf<String, String>()
    private val waitedFor = mutableListOf<String>()

    /** What went on to the cache and the network, with the address as it was asked for. */
    private val wentOn = mutableListOf<Any>()

    private val artwork =
        object : ArtworkRepository {
            override suspend fun awaitReady() = Unit

            override fun storedPath(address: String) = stored[address]

            override suspend fun awaitPicked(address: String): String? {
                waitedFor += address
                return null
            }

            override suspend fun savePicked(jpeg: ByteArray): String? = error("not asked for here")

            override fun arrivals(): Flow<Unit> = emptyFlow()
        }

    private val loader =
        ImageLoader
            .Builder(PlatformContext.INSTANCE)
            .mainCoroutineContext(Dispatchers.Unconfined)
            .components {
                add(StoredArtworkInterceptor { artwork })
                add(
                    Interceptor { chain ->
                        if (chain.request.data.toString().startsWith("https://")) {
                            wentOn += chain.request.data
                            ErrorResult(null, chain.request, IOException("no network"))
                        } else {
                            chain.proceed()
                        }
                    },
                )
                add(
                    Decoder.Factory { result, _, _ ->
                        Decoder {
                            val body = result.source.source().readUtf8()
                            if (!body.startsWith("cover:")) throw IOException("Image could not be decoded")
                            DecodeResult(StoredImage(body.removePrefix("cover:")), isSampled = false)
                        }
                    },
                )
            }.build()

    private fun store(
        address: String,
        content: String,
    ) {
        stored[address] = folder.resolve("picture-${stored.size}").apply { writeText(content) }.path
    }

    private fun request(address: String) = ImageRequest.Builder(PlatformContext.INSTANCE).data(address).size(1, 1)

    @AfterTest
    fun cleanUp() {
        loader.shutdown()
        folder.deleteRecursively()
    }

    @Test
    fun aStoredPictureNeedsNeitherCacheNorNetwork() =
        runBlocking<Unit> {
            store(ADDRESS, "cover:stored")
            val request = request(ADDRESS).build()
            val result = assertIs<SuccessResult>(loader.execute(request))
            assertEquals("stored", assertIs<StoredImage>(result.image).label)
            // Whoever asked sees the request it made, not the file it was answered from.
            assertEquals(ADDRESS, result.request.data)
            assertEquals(emptyList(), wentOn)
        }

    @Test
    fun anythingElseGoesOnAsItCame() =
        runBlocking<Unit> {
            loader.execute(request(ADDRESS).build())
            assertEquals(listOf<Any>(ADDRESS), wentOn)
        }

    @Test
    fun aStoredFileThatCannotBeReadGoesOnToo() =
        runBlocking<Unit> {
            store(ADDRESS, "broken")
            loader.execute(request(ADDRESS).build())
            assertEquals(listOf<Any>(ADDRESS), wentOn)
        }

    @Test
    fun onlyWhatIsShownWaitsForACoverOnItsWay() =
        runBlocking<Unit> {
            loader.execute(request(ADDRESS).build())
            assertEquals(emptyList(), waitedFor)
            loader.execute(request(ADDRESS).target(onStart = {}).build())
            assertEquals(listOf(ADDRESS), waitedFor)
        }

    private class StoredImage(
        val label: String,
    ) : Image {
        override val size = 4L
        override val width = 1
        override val height = 1
        override val shareable = true

        override fun draw(canvas: Canvas) = error("Nothing is drawn here")
    }

    private companion object {
        const val ADDRESS = "https://example.test/cover.jpg"
    }
}
