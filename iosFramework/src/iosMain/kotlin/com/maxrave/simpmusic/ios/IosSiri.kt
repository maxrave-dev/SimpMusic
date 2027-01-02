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

package com.maxrave.simpmusic.ios

// What Siri's intents call (SiriIntents.swift). See composeApp's IosSiri.kt.

suspend fun iosSiriFind(words: String) = com.maxrave.simpmusic.iosSiriFind(words)

suspend fun iosSiriSearch(
    words: String,
    kind: String,
) = com.maxrave.simpmusic.iosSiriSearch(words, kind)

suspend fun iosSiriItem(id: String) = com.maxrave.simpmusic.iosSiriItem(id)

suspend fun iosSiriPlaylists() = com.maxrave.simpmusic.iosSiriPlaylists()

suspend fun iosSiriPlay(
    id: String,
    shuffle: Boolean,
    repeat: Boolean,
) = com.maxrave.simpmusic.iosSiriPlay(id, shuffle, repeat)

suspend fun iosSiriResume(
    shuffle: Boolean,
    repeat: Boolean,
) = com.maxrave.simpmusic.iosSiriResume(shuffle, repeat)

suspend fun iosSiriRadio() = com.maxrave.simpmusic.iosSiriRadio()

suspend fun iosSiriPause() = com.maxrave.simpmusic.iosSiriPause()

suspend fun iosSiriNext() = com.maxrave.simpmusic.iosSiriNext()

suspend fun iosSiriPrevious() = com.maxrave.simpmusic.iosSiriPrevious()

suspend fun iosSiriSleep(minutes: Int) = com.maxrave.simpmusic.iosSiriSleep(minutes)

suspend fun iosSiriNowPlaying() = com.maxrave.simpmusic.iosSiriNowPlaying()

suspend fun iosSiriQueue(
    id: String,
    next: Boolean,
) = com.maxrave.simpmusic.iosSiriQueue(id, next)

suspend fun iosSiriSave(
    id: String,
    saved: Boolean,
) = com.maxrave.simpmusic.iosSiriSave(id, saved)

suspend fun iosSiriDislike(id: String) = com.maxrave.simpmusic.iosSiriDislike(id)

suspend fun iosSiriUnrate(id: String) = com.maxrave.simpmusic.iosSiriUnrate(id)

suspend fun iosSiriAddToPlaylist(
    playlist: String,
    id: String,
) = com.maxrave.simpmusic.iosSiriAddToPlaylist(playlist, id)
