package com.maxrave.simpmusic.ui.component

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.ResolvedTextDirection
import androidx.compose.ui.text.style.TextDirection
import androidx.compose.ui.unit.LayoutDirection

// No java.text.Bidi on iOS: the paragraph direction Compose resolves for the text stands in for it.
@Composable
internal actual fun rememberLyricLayoutDirection(text: String): LayoutDirection {
    val measurer = rememberTextMeasurer()
    return remember(text, measurer) {
        if (text.isEmpty()) {
            LayoutDirection.Ltr
        } else {
            val layout = measurer.measure(text, style = TextStyle(textDirection = TextDirection.ContentOrLtr))
            if (layout.getParagraphDirection(0) == ResolvedTextDirection.Rtl) LayoutDirection.Rtl else LayoutDirection.Ltr
        }
    }
}

@Composable
internal actual fun rememberWordBidi(
    word: String,
    lineDirection: LayoutDirection,
): Pair<TextDirection, Boolean> {
    val bidiMeasurer = rememberTextMeasurer()
    val wordBidi =
        remember(word, lineDirection, bidiMeasurer) {
            bidiMeasurer.measure(
                word,
                style =
                    TextStyle(
                        textDirection = if (lineDirection == LayoutDirection.Rtl) TextDirection.ContentOrRtl else TextDirection.ContentOrLtr,
                    ),
            )
        }
    val wordDirection =
        if (word.isEmpty()) {
            if (lineDirection == LayoutDirection.Rtl) TextDirection.Rtl else TextDirection.Ltr
        } else if (wordBidi.getParagraphDirection(0) == ResolvedTextDirection.Rtl) {
            TextDirection.Rtl
        } else {
            TextDirection.Ltr
        }
    val isEntirelyLeftToRight =
        wordDirection == TextDirection.Ltr &&
            word.indices.all { wordBidi.getBidiRunDirection(it) == ResolvedTextDirection.Ltr }
    return wordDirection to isEntirelyLeftToRight
}
