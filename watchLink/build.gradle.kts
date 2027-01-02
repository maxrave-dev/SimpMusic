import org.jetbrains.kotlin.gradle.dsl.JvmTarget

// The road between the phone app and the Wear OS app: Google's Data Layer, plus the phone's installer
// over Wireless debugging. Full builds only, since the Data Layer is part of Google Play services;
// the others take :watchLink-empty.

plugins {
    alias(libs.plugins.android.library)
}

kotlin {
    compilerOptions {
        jvmTarget.set(JvmTarget.JVM_17)
    }
}

android {
    namespace = "org.simpmusic.watchlink"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }

    defaultConfig {
        minSdk = 26
        consumerProguardFiles("consumer-rules.pro")
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(projects.common)
    implementation(projects.domain)
    implementation(libs.core.ktx)
    implementation(libs.coroutines.android)
    implementation(platform(libs.koin.bom))
    implementation(libs.koin.android)
    implementation(libs.play.services.wearable)
    implementation(libs.kadb)
    implementation(libs.kadb.mdns)
    implementation(libs.okio)
}
