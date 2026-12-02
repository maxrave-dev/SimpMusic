package com.maxrave.simpmusic.ui.component

import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.LayoutDirection

// java.text.Bidi on Android and Desktop (LyricText.android.kt / LyricText.jvm.kt); iOS has its own.
@Composable
internal expect fun rememberLyricLayoutDirection(text: String): LayoutDirection

/** A sung word's own reading direction, and whether every character of it runs left to right. */
@Composable
internal expect fun rememberWordBidi(
    word: String,
    lineDirection: LayoutDirection,
): Pair<TextDirection, Boolean>

/**
 * A lyric and its subtitles share an edge, while each text keeps its own reading direction.
 * [alignmentText] is the original lyric when rendering a translation or romanization.
 */
@Composable
internal fun LyricText(
    text: String,
    style: TextStyle,
    modifier: Modifier = Modifier,
    alignmentText: String = text,
    color: Color = Color.Unspecified,
    maxLines: Int = Int.MAX_VALUE,
    softWrap: Boolean = true,
) {
    val alignmentDirection = rememberLyricLayoutDirection(alignmentText)
    val readingDirection = rememberLyricLayoutDirection(text)
    // Scope the marquee's direction to the text, without mirroring the surrounding player.
    CompositionLocalProvider(LocalLayoutDirection provides readingDirection) {
        Text(
            text = text,
            style = style.copy(textDirection = TextDirection.ContentOrLtr),
            modifier = modifier,
            textAlign = if (alignmentDirection == LayoutDirection.Rtl) TextAlign.Right else TextAlign.Left,
            color = color,
            maxLines = maxLines,
            softWrap = softWrap,
        )
    }
}
