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

package com.maxrave.simpmusic.ui.component.lyrics

import com.maxrave.simpmusic.ui.screen.player.content.stripRichSyncTimestamps
import com.maxrave.simpmusic.viewModel.NowPlayingScreenData

/**
 * Flattens lyrics into the plain strings [ShareLyricsSheet] takes.
 *
 * Rich-synced lines carry a `<mm:ss.xx>` marker before every word, so they are stripped here —
 * once, in the one place all four entry points go through, rather than at each of them. The list
 * is NOT compacted: an index into it has to keep meaning the same line the player is counting,
 * because that index is what opens the sheet at the line being sung.
 */
internal fun NowPlayingScreenData.LyricsData.toShareLyricsLines(): List<String> =
    lyrics.lines
        ?.map { it.words.stripRichSyncTimestamps() }
        .orEmpty()
