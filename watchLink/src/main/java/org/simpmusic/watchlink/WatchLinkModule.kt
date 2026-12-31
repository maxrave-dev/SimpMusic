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

package org.simpmusic.watchlink

import com.maxrave.domain.manager.WatchInstaller
import com.maxrave.domain.manager.WatchTransport
import org.koin.android.ext.koin.androidContext
import org.koin.dsl.bind
import org.koin.dsl.module

/** Both ends. */
val watchTransportModule =
    module {
        single { DataLayerTransport(androidContext()) } bind WatchTransport::class
    }

/** The phone, which also installs. */
val watchLinkModule =
    module {
        includes(watchTransportModule)
        single<WatchInstaller> { AdbWatchInstaller(androidContext(), get(), get()) }
    }
