/*
 * SimpMusic - https://github.com/maxrave-dev/SimpMusic
 * Portions adapted from Metrolist (https://github.com/MetrolistGroup/Metrolist), GPL-3.0.
 *   Their copyright stays with the original authors.
 * Modifications Copyright (C) 2023-present maxrave-dev and contributors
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

@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)

package com.maxrave.simpmusic.recognition

import com.maxrave.ktorext.getEngine
import com.maxrave.logger.Logger
import io.ktor.client.HttpClient
import io.ktor.client.plugins.HttpTimeout
import io.ktor.client.request.header
import io.ktor.client.request.parameter
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.bodyAsText
import io.ktor.http.ContentType
import io.ktor.http.HttpStatusCode
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonObject
import kotlin.random.Random
import kotlinx.cinterop.addressOf
import kotlinx.cinterop.usePinned
import kotlinx.coroutines.currentCoroutineContext
import platform.AVFAudio.AVAudioRecorder
import platform.AVFAudio.AVAudioSession
import platform.AVFAudio.AVAudioSessionCategoryOptionAllowBluetoothA2DP
import platform.AVFAudio.AVAudioSessionCategoryOptionDefaultToSpeaker
import platform.AVFAudio.AVAudioSessionCategoryPlayAndRecord
import platform.AVFAudio.AVAudioSessionCategoryPlayback
import platform.AVFAudio.AVFormatIDKey
import platform.AVFAudio.AVLinearPCMBitDepthKey
import platform.AVFAudio.AVLinearPCMIsBigEndianKey
import platform.AVFAudio.AVLinearPCMIsFloatKey
import platform.AVFAudio.AVNumberOfChannelsKey
import platform.AVFAudio.AVSampleRateKey
import platform.AVFAudio.setActive
import platform.CoreAudioTypes.kAudioFormatLinearPCM
import platform.Foundation.NSData
import platform.Foundation.NSDate
import platform.Foundation.NSFileManager
import platform.Foundation.NSNumber
import platform.Foundation.NSTemporaryDirectory
import platform.Foundation.NSURL
import platform.Foundation.NSUUID
import platform.Foundation.dataWithContentsOfFile
import platform.Foundation.timeIntervalSince1970
import platform.posix.memcpy

/** What the recognition sheet shows; [SongRecognizer.recognize] returns one of the last three. */
internal sealed interface Recognition {
    data object Listening : Recognition

    data object Identifying : Recognition

    data class Found(
        val title: String,
        val artist: String,
        val coverArt: String?,
    ) : Recognition

    data object NoMatch : Recognition

    data object Failed : Recognition
}

/**
 * Listens to the microphone, then asks Shazam's unofficial API what is playing. Ported from
 * Metrolist (GPL-3.0), whose recognition is based on Aleksey Saenko's MusicRecognizer
 * (https://github.com/aleksey-saenko/MusicRecognizer).
 */
internal object SongRecognizer {
    private const val TAG = "SongRecognition"

    // 44.1 kHz is the one rate every device must record at; the fingerprint resamples to 16 kHz.
    private const val RECORD_SAMPLE_RATE = 44_100
    private const val RECORD_SECONDS = 12
    private const val MAX_ATTEMPTS = 3

    private val userAgents =
        listOf(
            "Dalvik/2.1.0 (Linux; U; Android 5.0.2; VS980 4G Build/LRX22G)",
            "Dalvik/1.6.0 (Linux; U; Android 4.4.2; SM-T210 Build/KOT49H)",
            "Dalvik/2.1.0 (Linux; U; Android 5.1.1; SM-P905V Build/LMY47X)",
            "Dalvik/2.1.0 (Linux; U; Android 6.0.1; SM-G920F Build/MMB29K)",
            "Dalvik/2.1.0 (Linux; U; Android 5.0; SM-G900F Build/LRX21T)",
        )

    private val timezones =
        listOf("Europe/Paris", "Europe/London", "America/New_York", "America/Los_Angeles", "Asia/Tokyo", "Asia/Dubai")

    /** Records [RECORD_SECONDS] of audio, calls [onIdentifying], then waits for Shazam's answer. */
    suspend fun recognize(onIdentifying: () -> Unit): Recognition =
        try {
            val pcm = record()
            onIdentifying()
            val signature = withContext(Dispatchers.Default) { ShazamSignature.fromPcm(pcm, RECORD_SAMPLE_RATE) }
            ask(signature, sampleMs = pcm.size * 1000L / RECORD_SAMPLE_RATE)
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            Logger.e(TAG, "Recognition failed", e)
            Recognition.Failed
        }

    /**
     * Mono 16-bit PCM at [RECORD_SAMPLE_RATE] through AVAudioRecorder into a temporary WAV file. The session
     * switches to play-and-record while listening and back to playback afterwards. The sheet starts a
     * pass only once the microphone is allowed.
     */
    private suspend fun record(): ShortArray {
        val path = NSTemporaryDirectory() + "simpmusic-recognition.wav"
        val session = AVAudioSession.sharedInstance()
        session.setCategory(AVAudioSessionCategoryPlayAndRecord, AVAudioSessionCategoryOptionDefaultToSpeaker or AVAudioSessionCategoryOptionAllowBluetoothA2DP, null)
        session.setActive(true, null)
        val settings =
            mapOf<Any?, Any?>(
                AVFormatIDKey!! to NSNumber(unsignedInt = kAudioFormatLinearPCM),
                AVSampleRateKey!! to NSNumber(double = RECORD_SAMPLE_RATE.toDouble()),
                AVNumberOfChannelsKey!! to NSNumber(int = 1),
                AVLinearPCMBitDepthKey!! to NSNumber(int = 16),
                AVLinearPCMIsFloatKey!! to NSNumber(bool = false),
                AVLinearPCMIsBigEndianKey!! to NSNumber(bool = false),
            )
        val recorder = AVAudioRecorder(NSURL.fileURLWithPath(path), settings, null)
        try {
            if (!recorder.record()) error("Microphone unavailable")
            // Polled, so closing the sheet stops the recording within a fraction of a second.
            var waited = 0L
            while (waited < RECORD_SECONDS * 1000L && currentCoroutineContext().isActive) {
                delay(100)
                waited += 100
            }
        } finally {
            recorder.stop()
            session.setCategory(AVAudioSessionCategoryPlayback, null)
        }
        val data = NSData.dataWithContentsOfFile(path) ?: error("Recording was not saved")
        NSFileManager.defaultManager.removeItemAtPath(path, null)
        val bytes = ByteArray(data.length.toInt()).also { out -> out.usePinned { memcpy(it.addressOf(0), data.bytes, data.length) } }
        return wavSamples(bytes)
    }

    /** The samples of a 16-bit PCM WAV: walks the RIFF chunks to "data" (AVAudioRecorder adds others). */
    private fun wavSamples(bytes: ByteArray): ShortArray {
        fun int32(at: Int) = (bytes[at].toInt() and 0xff) or ((bytes[at + 1].toInt() and 0xff) shl 8) or
            ((bytes[at + 2].toInt() and 0xff) shl 16) or ((bytes[at + 3].toInt() and 0xff) shl 24)
        var offset = 12
        while (offset + 8 <= bytes.size) {
            val id = bytes.decodeToString(offset, offset + 4)
            val length = int32(offset + 4)
            val start = offset + 8
            if (id == "data") {
                val end = minOf(bytes.size, start + length)
                return ShortArray((end - start) / 2) { i ->
                    ((bytes[start + i * 2].toInt() and 0xff) or (bytes[start + i * 2 + 1].toInt() shl 8)).toShort()
                }
            }
            offset = start + length + (length and 1)
        }
        error("No audio in the recording")
    }

    private suspend fun ask(
        signature: String,
        sampleMs: Long,
    ): Recognition {
        val client = HttpClient(getEngine()) { install(HttpTimeout) { requestTimeoutMillis = 30_000 } }
        try {
            repeat(MAX_ATTEMPTS) { attempt ->
                val response =
                    client.post(
                        "https://amp.shazam.com/discovery/v5/en/US/android/-/tag/" +
                            "${NSUUID().UUIDString.uppercase()}/${NSUUID().UUIDString.lowercase()}",
                    ) {
                        parameter("sync", "true")
                        parameter("webv3", "true")
                        parameter("sampling", "true")
                        parameter("connected", "")
                        parameter("shazamapiversion", "v3")
                        parameter("sharehub", "true")
                        parameter("video", "v3")
                        header("User-Agent", userAgents.random())
                        header("Content-Language", "en_US")
                        contentType(ContentType.Application.Json)
                        setBody(requestBody(signature, sampleMs))
                    }
                when {
                    response.status.isSuccess() -> return parse(response.bodyAsText())
                    response.status == HttpStatusCode.NotFound -> {
                        Logger.i(TAG, "No match")
                        return Recognition.NoMatch
                    }
                    response.status == HttpStatusCode.TooManyRequests && attempt < MAX_ATTEMPTS - 1 -> {
                        Logger.w(TAG, "Rate limited, retrying")
                        delay(2_000L shl attempt)
                    }
                    else -> {
                        Logger.w(TAG, "Shazam answered HTTP ${response.status.value}")
                        return Recognition.Failed
                    }
                }
            }
            return Recognition.Failed
        } finally {
            client.close()
        }
    }

    private fun requestBody(
        signature: String,
        sampleMs: Long,
    ): String {
        val now = (NSDate().timeIntervalSince1970).toLong()
        return buildJsonObject {
            // Shazam asks where and when the tag was taken; it gets a random answer, not the user's.
            putJsonObject("geolocation") {
                put("altitude", Random.nextDouble() * 400 + 100)
                put("latitude", Random.nextDouble() * 180 - 90)
                put("longitude", Random.nextDouble() * 360 - 180)
            }
            putJsonObject("signature") {
                put("samplems", sampleMs)
                put("timestamp", now)
                put("uri", signature)
            }
            put("timestamp", now)
            put("timezone", timezones.random())
        }.toString()
    }

    private fun parse(body: String): Recognition {
        val track = (Json.parseToJsonElement(body) as? JsonObject)?.get("track") as? JsonObject
        val title = track?.get("title")?.jsonPrimitive?.contentOrNull
        if (track == null || title.isNullOrBlank()) {
            Logger.i(TAG, "No match")
            return Recognition.NoMatch
        }
        Logger.i(TAG, "Recognized ${track["key"]?.jsonPrimitive?.contentOrNull}")
        val images = track["images"] as? JsonObject
        return Recognition.Found(
            title = title,
            artist = track["subtitle"]?.jsonPrimitive?.contentOrNull.orEmpty(),
            coverArt = (images?.get("coverarthq") ?: images?.get("coverart"))?.jsonPrimitive?.contentOrNull,
        )
    }
}
