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

import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.Color
import com.maxrave.simpmusic.ui.theme.LocalForceDarkText

/**
 * Color set for overlay surfaces (bottom sheets & dialogs).
 *
 * Compose renders sheets/dialogs in a Popup that keeps the parent composition's CompositionLocals, so
 * [LocalForceDarkText] flows in from the caller. Dialogs still inherit it: opened from a force-dark
 * screen (Artist/Album/Playlist/LocalPlaylist/NowPlaying/FullscreenPlayer/Podcast) they stay dark.
 * Sheets, and dialogs opened from a sheet, do not: [com.maxrave.simpmusic.ui.theme.SheetTheme] gives
 * them the app theme back, so read these colours inside it.
 *
 * Keep `Color.Transparent` and `scrimColor = Color.Black.copy(...)` as-is — the scrim is a dim over the
 * content behind the sheet and is dark in both themes.
 */
@Immutable
data class SurfaceDarkColors(
    val container: Color, // sheet/dialog background + inner cards (old #242424 / black)
    val handle: Color, // drag handle (old #474545)
    val content: Color, // primary text + icons (old white)
    val subtitle: Color, // secondary text (old #B0B0A0 / #CCCCCC / #D0D0C0)
    val disabled: Color, // disabled text/icons + dividers (old gray / #555555 / #3D3D3D)
)

@Composable
fun rememberSurfaceDarkColors(): SurfaceDarkColors {
    val cs = MaterialTheme.colorScheme
    return if (LocalForceDarkText.current) {
        SurfaceDarkColors(
            container = Color(0xFF242424),
            handle = Color(0xFF474545),
            content = Color.White,
            subtitle = Color(0xFFB0B0A0),
            disabled = Color.Gray,
        )
    } else {
        SurfaceDarkColors(
            container = cs.surfaceContainerLow,
            handle = cs.outlineVariant,
            content = cs.onSurface,
            subtitle = cs.onSurfaceVariant,
            disabled = cs.onSurfaceVariant.copy(alpha = 0.38f),
        )
    }
}
