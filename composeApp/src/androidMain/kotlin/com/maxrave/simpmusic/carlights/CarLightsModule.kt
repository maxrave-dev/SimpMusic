package com.maxrave.simpmusic.carlights

import com.maxrave.domain.repository.CarLightsRepository
import org.koin.android.ext.koin.androidContext
import org.koin.dsl.module

/** Android only: created at start so a saved light reconnects without opening Settings. */
val carLightsModule =
    module {
        single<CarLightsRepository>(createdAtStart = true) { CarLightsRepositoryImpl(androidContext(), get()) }
    }
