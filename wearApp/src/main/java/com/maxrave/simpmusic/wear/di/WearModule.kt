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

package com.maxrave.simpmusic.wear.di

import com.maxrave.domain.manager.WatchHost
import com.maxrave.simpmusic.wear.DeviceVolume
import com.maxrave.simpmusic.wear.WearHost
import com.maxrave.simpmusic.wear.update.UpdateInstaller
import com.maxrave.simpmusic.wear.viewModel.LibraryViewModel
import com.maxrave.simpmusic.wear.viewModel.PlayerViewModel
import org.koin.android.ext.koin.androidContext
import org.koin.core.module.dsl.viewModel
import org.koin.dsl.module
import org.simpmusic.watchlink.WatchUpdateSink

val wearModule =
    module {
        single<WatchHost> { WearHost(androidContext()) }
        single<WatchUpdateSink> { UpdateInstaller(androidContext(), get()) }
        single { DeviceVolume(androidContext()) }
        viewModel { PlayerViewModel(get(), get()) }
        viewModel { LibraryViewModel(get(), get(), get(), get(), get(), get(), androidContext()) }
    }
