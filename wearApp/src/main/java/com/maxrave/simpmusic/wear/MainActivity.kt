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

package com.maxrave.simpmusic.wear

import android.content.ComponentName
import android.content.Intent
import android.content.ServiceConnection
import android.os.Bundle
import android.os.IBinder
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.lifecycleScope
import com.maxrave.domain.repository.WatchLibraryRepository
import com.maxrave.logger.Logger
import com.maxrave.media3.di.setServiceActivitySession
import com.maxrave.simpmusic.wear.ui.WearApp
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import org.koin.android.ext.android.inject
import com.maxrave.media3.di.startService as startMusicService

class MainActivity : ComponentActivity() {
    private val library: WatchLibraryRepository by inject()

    /** The tile's button was pressed; [WearApp] starts the music and clears this. */
    private val shuffleAsked = MutableStateFlow(false)

    /** The key of the item whose cover was pressed on the tile; [WearApp] opens it and clears this. */
    private val itemAsked = MutableStateFlow<String?>(null)

    private var bound = false
    private val connection =
        object : ServiceConnection {
            override fun onServiceConnected(
                name: ComponentName?,
                service: IBinder?,
            ) = setServiceActivitySession(this@MainActivity, MainActivity::class.java, service)

            override fun onServiceDisconnected(name: ComponentName?) = Unit
        }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) readIntent(intent)
        setContent { WearApp(shuffleAsked, itemAsked) }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        readIntent(intent)
    }

    private fun readIntent(intent: Intent) {
        if (intent.getStringExtra(SHUFFLE_EXTRA) != null) shuffleAsked.value = true
        intent.getStringExtra(ITEM_EXTRA)?.let { itemAsked.value = it }
    }

    override fun onStart() {
        super.onStart()
        lifecycleScope.launch {
            // While the app waits for its update nothing plays, so there is no player to bring up either.
            if (!library.locked.first() && lifecycle.currentState.isAtLeast(Lifecycle.State.STARTED)) {
                startMusicService(this@MainActivity, connection)
                bound = true
            }
            try {
                library.refresh()
            } catch (e: Exception) {
                Logger.e("Watch", "Hearing from the phone failed", e)
            }
        }
    }

    override fun onStop() {
        super.onStop()
        // What plays keeps the service in the foreground by itself.
        if (bound) unbindService(connection)
        bound = false
    }

    companion object {
        const val SHUFFLE_EXTRA = "shuffle_downloads"
        const val ITEM_EXTRA = "item"
    }
}
