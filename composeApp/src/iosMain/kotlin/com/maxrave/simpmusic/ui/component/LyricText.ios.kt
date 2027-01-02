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
