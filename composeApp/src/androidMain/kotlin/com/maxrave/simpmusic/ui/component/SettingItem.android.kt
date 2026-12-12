package com.maxrave.simpmusic.ui.component

import java.text.Normalizer

internal actual fun normalizeNfd(text: String): String = Normalizer.normalize(text, Normalizer.Form.NFD)
