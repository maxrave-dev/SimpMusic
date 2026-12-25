package com.maxrave.simpmusic

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class VoiceSearchIntentTest {
    @Test
    fun `matches fresh MEDIA_PLAY_FROM_SEARCH intents and ignores history or other actions`() {
        val historyFlag = 0x00100000
        assertTrue(isVoiceSearchIntent(ACTION_MEDIA_PLAY_FROM_SEARCH, flags = 0, launchedFromHistoryFlag = historyFlag))
        assertFalse(
            isVoiceSearchIntent(
                ACTION_MEDIA_PLAY_FROM_SEARCH,
                flags = historyFlag,
                launchedFromHistoryFlag = historyFlag,
            ),
        )
        assertFalse(isVoiceSearchIntent("android.intent.action.VIEW", flags = 0, launchedFromHistoryFlag = historyFlag))
        assertFalse(isVoiceSearchIntent(null, flags = 0, launchedFromHistoryFlag = historyFlag))
    }

    @Test
    fun `extracts trimmed query and known media extras while dropping blank and unknown keys`() {
        val raw =
            mapOf(
                EXTRA_SEARCH_QUERY to "  In The End Linkin Park  ",
                EXTRA_MEDIA_FOCUS to "vnd.android.cursor.item/audio",
                EXTRA_MEDIA_TITLE to " In The End ",
                EXTRA_MEDIA_ARTIST to "Linkin Park",
                EXTRA_MEDIA_ALBUM to "   ",
                "com.example.untrusted" to "ignored",
            )

        val payload = extractVoiceSearchPayload { key -> raw[key] }

        assertEquals("In The End Linkin Park", payload.query)
        assertEquals(
            mapOf(
                EXTRA_SEARCH_QUERY to "In The End Linkin Park",
                EXTRA_MEDIA_FOCUS to "vnd.android.cursor.item/audio",
                EXTRA_MEDIA_TITLE to "In The End",
                EXTRA_MEDIA_ARTIST to "Linkin Park",
            ),
            payload.extras,
        )
    }

    @Test
    fun `handles empty voice play intent with no query or extras`() {
        val payload = extractVoiceSearchPayload { null }

        assertEquals("", payload.query)
        assertEquals(emptyMap<String, String>(), payload.extras)
    }
}
