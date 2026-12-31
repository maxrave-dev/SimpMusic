import org.jetbrains.kotlin.gradle.dsl.JvmTarget

// FOSS and vivo stand-in for :watchLink: the same Koin module name, empty. With no WatchTransport bound,
// the app shows nothing about a watch.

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
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}

dependencies {
    implementation(platform(libs.koin.bom))
    implementation(libs.koin.core)
}
