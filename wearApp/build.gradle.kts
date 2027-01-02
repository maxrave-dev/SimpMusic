// SimpMusic for Wear OS: an APK of its own, under the phone app's package and key, since Google's Data
// Layer only connects apps that share both. The phone app installs it on the watch and keeps the two on one
// version, so both take version-name from the catalog. Built with: ./build_and_sign_apk.sh --release --wear
// It shares core with the phone app and has its own screens; AppIdentity.isWatch is what makes core behave.

val abis = arrayOf("arm64-v8a", "armeabi-v7a")

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.compose.compiler)
}

android {
    namespace = "com.maxrave.simpmusic.wear"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }

    defaultConfig {
        applicationId = "com.maxrave.simpmusic"
        // Wear OS 3, the first with this Data Layer and Compose.
        minSdk = 30
        targetSdk = 36
        // Below every phone build: Android then refuses to put this APK over the phone app.
        versionCode =
            libs.versions.version.code
                .get()
                .toInt() - 60
        versionName =
            libs.versions.version.name
                .get()
    }

    sourceSets {
        getByName("main") {
            // The app's own icons (SimpIcons), shared as source: they are plain ImageVectors.
            kotlin.srcDirs(rootProject.file("composeApp/src/commonMain/kotlin/com/maxrave/simpmusic/ui/icon"))
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = true
            isShrinkResources = true
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                rootProject.file("androidApp/proguard-rules.pro"),
            )
            // Also what keeps other processors out: AGP refuses ndk.abiFilters beside splits without a universal APK.
            splits {
                abi {
                    isEnable = true
                    reset()
                    isUniversalApk = false
                    include(*abis)
                }
            }
        }
        debug {
            isMinifyEnabled = false
            applicationIdSuffix = ".dev"
            versionNameSuffix = "-dev"
        }
    }
    compileOptions {
        isCoreLibraryDesugaringEnabled = true
        sourceCompatibility = JavaVersion.VERSION_21
        targetCompatibility = JavaVersion.VERSION_21
    }
    buildFeatures {
        compose = true
        buildConfig = true
    }
    packaging {
        jniLibs.useLegacyPackaging = true
        // FFmpeg, 13 MB of it: it comes with the scraper, which needs it to save a song as a file, and only the phone
        // offers that. R8 does not take native libraries out.
        jniLibs.excludes += setOf("**/libav*.so", "**/libsw*.so", "**/libffmpegkit*.so")
        resources {
            // The same files androidApp leaves out, for the reasons given there.
            excludes += "META-INF/versions/9/OSGI-INF/MANIFEST.MF"
            excludes += "META-INF/*.md"
            excludes += "com/atilika/kuromoji/ipadic/*.bin"
        }
    }
}

// Nothing is cut out of a debug build, so its code is 104 MB, stored as it is. Packed it is a third of that, which counts
// over the watch's slow adb link.
androidComponents {
    onVariants(selector().withBuildType("debug")) {
        it.packaging.dex.useLegacyPackaging.set(true)
    }
}

dependencies {
    coreLibraryDesugaring(libs.desugaring)

    implementation(projects.common)
    implementation(projects.domain)
    implementation(projects.data)
    implementation(projects.media3)
    implementation(projects.ktorExt)
    implementation(projects.watchLink)

    implementation(libs.core.ktx)
    implementation(libs.activity.compose)
    implementation(libs.androidx.lifecycle.runtimeCompose)
    implementation(libs.androidx.lifecycle.viewmodelCompose)
    implementation(libs.coroutines.android)
    implementation(libs.work.runtime.ktx)

    implementation(platform(libs.compose.bom))
    implementation(libs.compose.ui)
    implementation(libs.foundation)
    implementation(libs.wear.compose.material3)
    implementation(libs.wear.compose.foundation)
    implementation(libs.wear.compose.navigation)
    implementation(libs.wear.tiles)
    implementation(libs.wear.protolayout)
    implementation(libs.wear.protolayout.expression)
    implementation(libs.wear.protolayout.material3)

    implementation(platform(libs.koin.bom))
    implementation(libs.koin.android)
    implementation(libs.koin.compose)
    implementation(libs.koin.compose.viewmodel)

    implementation(libs.coil.compose)
    implementation(libs.coil.network.okhttp)
    implementation(libs.okhttp3.okhttp)
    implementation(libs.okio)
}
