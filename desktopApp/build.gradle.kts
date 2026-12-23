@file:Suppress("UnstableApiUsage")

import org.apache.commons.io.FileUtils
import org.jetbrains.compose.desktop.application.dsl.TargetFormat
import org.jetbrains.compose.desktop.application.tasks.AbstractJPackageTask
import org.jetbrains.compose.desktop.application.tasks.AbstractProguardTask
import org.objectweb.asm.ClassReader
import org.objectweb.asm.ClassWriter
import java.net.URI
import java.net.URLClassLoader
import java.nio.file.FileSystems
import java.nio.file.Files
import java.util.jar.JarFile
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter

// desktopApp — JVM application module for SimpMusic Desktop.
//
// Per JetBrains 2026 KMP guidance (AGP 9 + new default structure), the
// platform-app entry points live in dedicated modules separate from the
// shared KMP library. This module owns:
//
//   * the JVM main() entry
//   * compose.desktop.application packaging (jpackage path, still used
//     until Conveyor cutover lands in Task 14)
//   * desktop packaging pipelines (Conveyor, AppImage wrapping)
//   * desktop-only UI (CustomTitleBar, MiniPlayerWindow, CrashDialog, etc.)
//
// composeApp remains a pure KMP library — its src/jvmMain only carries the
// expect/actual implementations the shared code needs on the JVM.
//
// Refs:
//   https://blog.jetbrains.com/kotlin/2026/05/new-kmp-default-structure/
//   https://github.com/HaroonBsf/kmp-conveyor-template

// ASM recomputes the stack maps ProGuard writes wrong (see the AbstractProguardTask block below).
// Build time only: nothing from it ships in the app.
buildscript {
    repositories { mavenCentral() }
    dependencies { classpath("org.ow2.asm:asm:9.10.1") }
}

plugins {
    // Order matters: per the Bifrost reference (a known-good Conveyor 2.0
    // + KMP setup), `conveyor` must apply BEFORE `kotlin.multiplatform`.
    // Conveyor's task creation runs at apply time and only succeeds when
    // a `jar` task already exists — the compose plugin (applied first)
    // provides that, while kotlin.multiplatform would override it later
    // with `jvmJar` if applied before conveyor.
    alias(libs.plugins.compose.multiplatform)
    alias(libs.plugins.conveyor)
    alias(libs.plugins.compose.compiler)
    alias(libs.plugins.kotlin.multiplatform)
    alias(libs.plugins.compose.hotReload)
}

version =
    libs.versions.version.name
        .get()
        .removeSuffix("-hf")

kotlin {
    // 21 matches :media-jvm-ui (requires 21+).
    jvmToolchain(21)

    // KMP jvm() target — Conveyor 2.0's writeConveyorConfig task looks up
    // `jvmRuntimeClasspath` (KMP convention), so we use the KMP plugin here
    // even though desktopApp only has a single JVM target. Pattern adapted
    // from https://github.com/zacharee/Bifrost desktop module.
    jvm {
        compilations.all {
            compileTaskProvider.configure {
                compilerOptions {
                    jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_21)
                }
            }
        }
    }

    sourceSets {
        val jvmMain by getting {
            dependencies {
                // Shared KMP library — pulls App.kt, expect/actual impls,
                // view-models, MiniPlayer state object, etc.
                implementation(project(":composeApp"))

                // Compose Desktop runtime for the current OS.
                implementation(compose.desktop.currentOs)

                // Swing dispatcher for kotlinx.coroutines on the JVM.
                implementation(libs.kotlinx.coroutinesSwing)

                // Sentry crash reporting (full builds only via BuildKonfig).
                implementation(libs.sentry.jvm)

                // System tray icon for desktop builds.
                implementation(libs.native.tray)

                // Media player JVM UI primitives consumed by jvmMain expect/actuals.
                implementation(projects.mediaJvmUi)

                // Commons-IO drives the custom AppImage packaging task below.
                implementation(libs.commons.io)
                // org.json is bundled in the Android SDK but missing on JVM desktop; PipePipeExtractor
                // references org.json.* so it must be provided explicitly here.
                implementation(libs.org.json)
            }
        }
    }
}

// Workaround the Gradle "Cannot mutate configuration after observation" error
// hit when Conveyor 2.0's per-arch deps mix with Conveyor / compose plugins
// that resolve runtimeClasspath at configuration time. Creating a sibling
// `desktopRuntimeClasspath` configuration shifts Conveyor's resolution off
// the primary jvmRuntimeClasspath, breaking the lock chain.
// Source: https://github.com/zacharee/Bifrost/blob/main/desktop/build.gradle.kts
project.configurations.create("desktopRuntimeClasspath") {
    extendsFrom(project.configurations.getByName("jvmRuntimeClasspath"))
}

// Conveyor per-arch artifacts. These configurations are created by the
// Conveyor plugin's `apply()`; we just feed them the right native compose
// binaries for cross-build from any host OS.
dependencies {
    linuxAarch64(libs.compose.linux.arm64)
    linuxAmd64(libs.compose.linux.x64)
    macAarch64(libs.compose.macos.arm64)
    macAmd64(libs.compose.macos.x64)
    windowsAarch64(libs.compose.windows.arm64)
    windowsAmd64(libs.compose.windows.x64)
}

// Append SimpMusic-specific keys to Conveyor's generated config file and
// — crucially — replace the auto-detected `app.inputs` classpath with
// ProGuard's shrunk jar directory so the packaged AppImage carries
// obfuscated + size-reduced bytecode instead of raw Gradle output.
// `dependsOn(proguardReleaseJars)` builds the shrunk jars first.
tasks.named<hydraulic.conveyor.gradle.WriteConveyorConfigTask>("writeConveyorConfig") {
    dependsOn(tasks.named("proguardReleaseJars"))
    val proguardJarsDir = layout.buildDirectory.dir("compose/tmp/main-release/proguard")
    doLast {
        destination.get().asFile.appendText(
            """
            |app.fsname = simpmusic
            |app.display-name = SimpMusic
            |app.rdns-name = com.maxrave.simpmusic
            |
            |// Override the Gradle-detected classpath with the ProGuard'd
            |// jar directory. Conveyor expands a directory entry to every
            |// file inside it — saves ~750 MB raw / ~100 MB compressed in
            |// the resulting AppImage by replacing the raw jars with the
            |// one jar compose.desktop's proguard task joins them into.
            |app.inputs = [
            |    "${proguardJarsDir.get().asFile.absolutePath}"
            |]
            """.trimMargin() + "\n",
        )
    }
}

// joinOutputJars copies BouncyCastle's signature files (META-INF/BCRSA204.SF/.RSA) into the
// joined jar. The JVM checks them against the joined manifest, which is not BouncyCastle's,
// and refuses to load any class from the jar ("Invalid signature file digest for Manifest
// main attributes"), so the app would not start. ProGuard drops signature files only when
// it signs the jar itself (proguard-core JarWriter), so they are removed here.
//
// The same pass then repairs stack maps ProGuard writes wrong. ProGuard keeps a long/double local
// alive in a frame after code reuses its slot (Guardsquare/proguard#443, still open in 7.10.0), and
// the JVM refuses the whole class: 2.9.0's SettingScreen failed with "Type top (current frame,
// locals[149]) is not assignable to long", so opening Settings crashed the release. The bytecode is
// right; only the frames are wrong. Every class is linked once to find the ones the verifier
// refuses, ASM rebuilds just their frames from the bytecode (what AGP's
// COMPUTE_FRAMES_FOR_INSTRUMENTED_CLASSES does), and the jar is checked again: a class still
// refused fails the build instead of shipping.
tasks.withType<AbstractProguardTask>().configureEach {
    val outputDir = destinationDir
    doLast {
        // Internal names of the classes HotSpot's verifier refuses. getDeclaredMethods links a class,
        // which verifies it; nothing is initialized. A class this JDK cannot load at all (a newer class
        // file version, an optional dependency that is not there) is not a stack map problem.
        fun refusedClasses(jar: File): List<String> =
            URLClassLoader(arrayOf(jar.toURI().toURL()), ClassLoader.getPlatformClassLoader()).use { loader ->
                JarFile(jar).use { zip ->
                    zip
                        .entries()
                        .asSequence()
                        .map { it.name }
                        .filter { it.endsWith(".class") && !it.startsWith("META-INF/") && !it.endsWith("module-info.class") }
                        .map { it.removeSuffix(".class") }
                        .filter { name ->
                            try {
                                Class.forName(name.replace('/', '.'), false, loader).declaredMethods
                                false
                            } catch (_: VerifyError) {
                                true
                            } catch (_: Throwable) {
                                false
                            }
                        }.toList()
                }
            }

        // New bytes for [classes], frames rebuilt from their bytecode. Computed with a loader of its
        // own, closed before the jar is written, so no open handle keeps the jar from being replaced.
        fun rebuiltFrames(
            jar: File,
            classes: List<String>,
        ): Map<String, ByteArray> =
            URLClassLoader(arrayOf(jar.toURI().toURL()), ClassLoader.getPlatformClassLoader()).use { loader ->
                classes.associateWith { name ->
                    val writer =
                        object : ClassWriter(ClassWriter.COMPUTE_FRAMES) {
                            // ASM's own default, run against the jar's classes rather than the build's.
                            override fun getCommonSuperClass(
                                type1: String,
                                type2: String,
                            ): String {
                                val first = Class.forName(type1.replace('/', '.'), false, loader)
                                val second = Class.forName(type2.replace('/', '.'), false, loader)
                                if (first.isAssignableFrom(second)) return type1
                                if (second.isAssignableFrom(first)) return type2
                                if (first.isInterface || second.isInterface) return "java/lang/Object"
                                var common = first
                                do {
                                    common = common.superclass
                                } while (!common.isAssignableFrom(second))
                                return common.name.replace('.', '/')
                            }
                        }
                    val original = checkNotNull(loader.getResourceAsStream("$name.class")).use { it.readBytes() }
                    ClassReader(original).accept(writer, ClassReader.SKIP_FRAMES)
                    writer.toByteArray()
                }
            }

        val signatureFile = Regex("""(?i).+\.(SF|RSA|DSA|EC)|SIG-.*""")
        outputDir.get().asFile.listFiles { file -> file.extension == "jar" }?.forEach { jar ->
            // `java.nio...` written out in full does not resolve here: in a Gradle Kotlin
            // script `java` is the project's JavaPluginExtension, hence the imports.
            FileSystems.newFileSystem(jar.toPath()).use { zip ->
                val metaInf = zip.getPath("META-INF")
                if (!Files.isDirectory(metaInf)) return@use
                val signatures =
                    Files
                        .list(metaInf)
                        .use { entries -> entries.filter { signatureFile.matches(it.fileName.toString()) }.toList() }
                signatures.forEach { Files.delete(it) }
                // A release build is expected to print BouncyCastle's two files here; none at
                // all, while bcprov is still a dependency, means its files were renamed.
                logger.lifecycle("Signature files removed from ${jar.name}: ${signatures.joinToString { it.fileName.toString() }.ifEmpty { "none" }}")
            }
            // After the signature files are gone: with them, the JVM would refuse every class.
            val refused = refusedClasses(jar)
            if (refused.isNotEmpty()) {
                val rebuilt = rebuiltFrames(jar, refused)
                FileSystems.newFileSystem(jar.toPath()).use { zip ->
                    rebuilt.forEach { (name, bytes) -> Files.write(zip.getPath("$name.class"), bytes) }
                }
                val stillRefused = refusedClasses(jar)
                check(stillRefused.isEmpty()) {
                    "The JVM still refuses these classes in ${jar.name} after their stack maps were rebuilt: $stillRefused"
                }
            }
            logger.lifecycle("Stack maps rebuilt in ${jar.name}: ${refused.joinToString().ifEmpty { "none" }}")
        }
    }
}

compose.desktop {
    application {
        mainClass = "com.maxrave.simpmusic.MainKt"
        jvmArgs += "--add-opens=java.base/java.nio=ALL-UNNAMED"

        nativeDistributions {
            appResourcesRootDir = rootDir.resolve("mpv-natives/")
            val listTarget = mutableListOf<TargetFormat>()
            if (org.gradle.internal.os.OperatingSystem
                    .current()
                    .isMacOsX
            ) {
                listTarget.addAll(
                    listOf(TargetFormat.Dmg, TargetFormat.Msi),
                )
            } else {
                listTarget.addAll(
                    listOf(TargetFormat.Dmg, TargetFormat.Msi, TargetFormat.AppImage),
                )
            }
            targetFormats(*listTarget.toTypedArray())
            modules("jdk.unsupported")
            packageName = "SimpMusic"
            macOS {
                val formatedDate =
                    Instant.now().let {
                        DateTimeFormatter
                            .ofPattern("yyyy.MM.dd")
                            .withZone(ZoneId.of("UTC"))
                            .format(it)
                    }
                includeAllModules = true
                packageVersion = formatedDate
                iconFile.set(rootDir.resolve("composeApp/icon/rounded_app_icon.icns"))
                val macExtraPlistKeys =
                    """
                    <key>LSApplicationCategoryType</key>
                    <string>public.app-category.music</string>
                    <key>UIBackgroundModes</key>
                    <array>
                        <string>audio</string>
                        <string>fetch</string>
                        <string>processing</string>
                    </array>
                    <key>CFBundleURLTypes</key>
                    <array>
                        <dict>
                            <key>CFBundleTypeRole</key>
                            <string>Viewer</string>
                            <key>CFBundleURLName</key>
                            <string>com.maxrave.simpmusic.deeplink</string>
                            <key>CFBundleURLSchemes</key>
                            <array>
                                <string>simpmusic</string>
                            </array>
                        </dict>
                    </array>
                    """.trimIndent()
                infoPlist {
                    extraKeysRawXml = macExtraPlistKeys
                }
            }
            windows {
                includeAllModules = true
                packageVersion =
                    libs.versions.version.name
                        .get()
                        .removeSuffix("-hf")
                iconFile.set(rootDir.resolve("composeApp/icon/circle_app_icon.ico"))
            }
            linux {
                includeAllModules = true
                packageVersion =
                    libs.versions.version.name
                        .get()
                        .removeSuffix("-hf")
                iconFile.set(rootDir.resolve("composeApp/icon/circle_app_icon.png"))
            }
        }

        buildTypes.release.proguard {
            // ProGuard 7.7.0 (Compose's default) can't read Java 25 bytecode (class v69) now shipped
            // by PipePipeExtractor, which broke :desktopApp:proguardReleaseJars. 7.8.x supports Java 25.
            version.set("7.8.1")
            optimize.set(true)
            obfuscate.set(true)
            configurationFiles.from(rootDir.resolve("composeApp/proguard-desktop-rules.pro"))
            // Conveyor's launcher holds the JVM options and the whole classpath in a fixed
            // 16384-byte buffer, and ~330 jars under ProGuard's hashed names overflowed it once
            // Compose 1.13 came in (linux-app failed, so the nightly stopped updating). One
            // output jar makes the classpath a single entry. Its signature files are stripped
            // by the AbstractProguardTask block above.
            joinOutputJars.set(true)
        }
    }
}

afterEvaluate {
    tasks.withType<JavaExec> {
        jvmArgs("--add-opens", "java.desktop/sun.awt=ALL-UNNAMED")
        jvmArgs("--add-opens", "java.desktop/java.awt.peer=ALL-UNNAMED")
        jvmArgs("--add-opens", "java.base/java.nio=ALL-UNNAMED")

        // A native crash (SIGSEGV) leaves no Kotlin stack trace; the hs_err file is the only thing
        // that names the library that died. Without an explicit path the JVM writes it to whatever
        // directory the daemon happened to start in, where it is effectively lost.
        jvmArgs("-XX:ErrorFile=${rootProject.layout.buildDirectory.get().asFile}/hs_err_pid%p.log")

        // Marks a dev run, so the app reads remote-config-dev.json instead of the one real users get.
        systemProperty("simpmusic.dev", "true")

        // Skiko's frame counter: prints "[timestamp] FPS avg (min-max)" to the console every 2 s.
        // Temporary, to measure what liquid glass costs per frame on Desktop.
        systemProperty("skiko.fps.enabled", "true")

        // Pass the bundled natives path to the runtime for `./gradlew desktopApp:run`.
        val osArch = System.getProperty("os.arch").lowercase()
        val osSubDir =
            when {
                System.getProperty("os.name").contains("Mac") -> {
                    if (osArch.contains("aarch64")) "macos-arm64" else "macos-x64"
                }
                System.getProperty("os.name").contains("Win") -> {
                    if (osArch.contains("aarch64")) "windows-arm64" else "windows-x64"
                }
                else -> {
                    "linux-x64"
                }
            }
        // libmpv is staged by `./gradlew :composeApp:mpvSetupAll`.
        // MpvLibrary reads this property and feeds it to jna.library.path.
        //
        // Without it, JNA cannot find a system libmpv on macOS either: its
        // default search list is /usr/lib + /lib, and dyld's leaf-name
        // fallback is /usr/local/lib + /usr/lib, so a Homebrew install under
        // /opt/homebrew/lib is invisible to both. The bundled path avoids the
        // question entirely; `brew install mpv` is only a fallback for a
        // checkout that hasn't run mpvSetup yet.
        val mpvNativesPath = rootDir.resolve("mpv-natives/$osSubDir")
        if (mpvNativesPath.isDirectory) {
            systemProperty("mpv.bundled.path", mpvNativesPath.absolutePath)
        } else {
            logger.info(
                "[mpv] ${mpvNativesPath.name} not staged yet — run " +
                    "`./gradlew :composeApp:mpvSetupAll`. Falling back to a system libmpv.",
            )
        }

        if (System.getProperty("os.name").contains("Mac")) {
            jvmArgs("--add-opens", "java.desktop/sun.awt=ALL-UNNAMED")
            jvmArgs("--add-opens", "java.desktop/sun.lwawt=ALL-UNNAMED")
            jvmArgs("--add-opens", "java.desktop/sun.lwawt.macosx=ALL-UNNAMED")
        }

        // forceLinuxWmClass() in Main.kt needs this to rename the window "SimpMusic"; without it
        // the dock falls back to the class name. Packaged builds get it from conveyor.conf.
        if (System.getProperty("os.name").contains("Linux")) {
            jvmArgs("--add-opens", "java.desktop/sun.awt.X11=ALL-UNNAMED")
        }
    }
}

// ---------------------------------------------------------------------------
// packageConveyorAppImage — wraps Conveyor's `linux-app` directory tree
// (project root /output) into a single-file .AppImage. Conveyor 2.0 dropped
// native AppImage support (only .deb + .tar.gz remain), so we keep the
// "one-for-all-distros" .AppImage by piping its output through appimagetool
// — identical to the previous jpackage-based pipeline, just sourced from
// Conveyor instead.
//
// Usage: run AFTER `conveyor -Kapp.machines=linux.amd64.glibc make linux-app`
//        then `./gradlew :desktopApp:packageConveyorAppImage`
// ---------------------------------------------------------------------------
// Step 1 of the AppImage chain — invoke the external `conveyor` CLI to
// produce ./output (the relocatable linux-app directory tree).
// Conveyor 2.0 prompts once for a root-key passphrase on first run; press
// Enter to use no passphrase. Subsequent runs are fully non-interactive.
val conveyorMakeLinuxApp =
    tasks.register<Exec>("conveyorMakeLinuxApp") {
        group = "distribution"
        description = "Run `conveyor make linux-app` for Linux x86_64 (glibc)."
        dependsOn(":composeApp:mpvSetupAll")
        workingDir = rootDir
        commandLine(
            "conveyor",
            "--agree-to-license=1",
            "-Kapp.machines=linux.amd64.glibc",
            "make",
            "linux-app",
        )
        standardInput = System.`in`
    }

tasks.register("packageConveyorAppImage") {
    group = "distribution"
    description = "Wrap Conveyor's linux-app output (./output) into a portable .AppImage."
    // Captures project references (rootDir, layout, libs catalog) inside
    // doLast — necessary for the per-build paths, incompatible with the
    // Gradle 9 configuration cache. This is a manual one-shot packaging
    // task invoked after `conveyor make linux-app`, not part of the
    // critical CI path, so opting out is acceptable.
    notCompatibleWithConfigurationCache(
        "Reads project/layout/libs from within doLast to compute appimage paths.",
    )

    doLast {
        val appName = "SimpMusic"
        val conveyorOutput = rootDir.resolve("output")
        if (!conveyorOutput.exists()) {
            throw GradleException(
                "Conveyor output (./output) not found. Run `conveyor " +
                    "-Kapp.machines=linux.amd64.glibc make linux-app` first.",
            )
        }

        val appimagetool =
            layout.buildDirectory
                .dir("tmp")
                .get()
                .asFile
                .resolve("appimagetool-x86_64.AppImage")
        if (!appimagetool.exists()) {
            downloadFile(
                "https://github.com/AppImage/AppImageKit/releases/download/continuous/appimagetool-x86_64.AppImage",
                appimagetool,
            )
        }
        if (!appimagetool.canExecute()) {
            appimagetool.setExecutable(true)
        }

        val appDir =
            layout.buildDirectory
                .dir("appimage/conveyor/$appName.AppDir")
                .get()
                .asFile
        if (appDir.exists()) {
            appDir.deleteRecursively()
        }

        // Stage scaffold (icon source) + Conveyor binary tree.
        val appDirSrc = rootDir.resolve("composeApp/appimage")
        if (appDirSrc.exists()) {
            FileUtils.copyDirectory(appDirSrc, appDir)
        } else {
            appDir.mkdirs()
        }
        FileUtils.copyDirectory(conveyorOutput, appDir)

        // Ensure top-level PNG icon expected by appimagetool exists.
        val iconSrc = rootDir.resolve("composeApp/icon/circle_app_icon.png")
        val iconDst = appDir.resolve("simpmusic.png")
        if (!iconDst.exists() && iconSrc.exists()) {
            FileUtils.copyFile(iconSrc, iconDst)
        }

        val versionName =
            libs.versions.version.name
                .get()
        val desktopFile = appDir.resolve("simpmusic.desktop")
        // This file, not Conveyor's, is what actually reaches the user: AppRun installs it into
        // ~/.local/share/applications and runs update-desktop-database. So every scheme listed in
        // `app.url-schemes` in conveyor.conf has to be repeated here as an x-scheme-handler MIME
        // type, or xdg-open finds no handler for it and the redirect dies in the browser.
        // "wordbyword" is the Last.fm auth callback and was missing, which is why Last.fm login
        // could never come back to the app on Linux.
        desktopFile.writeText(
            """[Desktop Entry]
            |Type=Application
            |Version=1.0
            |Name=SimpMusic
            |Comment=SimpMusic v$versionName - FOSS YouTube Music Client
            |Exec=bin/simpmusic %u
            |Icon=simpmusic
            |Terminal=false
            |Categories=Audio;AudioVideo;
            |StartupWMClass=SimpMusic
            |MimeType=x-scheme-handler/simpmusic;x-scheme-handler/wordbyword;
            |
            """.trimMargin(),
        )

        val appRun = appDir.resolve("AppRun")
        appRun.writeText(
            """#!/bin/sh
            |
            |SELF=${'$'}(readlink -f "${'$'}0")
            |HERE=${'$'}{SELF%/*}
            |
            |# Install icon into XDG dirs so GNOME/KDE pick it up the first time.
            |ICON_DIR="${'$'}HOME/.local/share/icons/hicolor/256x256/apps"
            |if [ ! -f "${'$'}ICON_DIR/simpmusic.png" ] || [ "${'$'}HERE/simpmusic.png" -nt "${'$'}ICON_DIR/simpmusic.png" ]; then
            |    mkdir -p "${'$'}ICON_DIR"
            |    cp "${'$'}HERE/simpmusic.png" "${'$'}ICON_DIR/simpmusic.png"
            |    gtk-update-icon-cache -f -t "${'$'}HOME/.local/share/icons/hicolor" 2>/dev/null || true
            |fi
            |
            |# Install .desktop file with absolute Exec path to the AppImage.
            |DESKTOP_DIR="${'$'}HOME/.local/share/applications"
            |mkdir -p "${'$'}DESKTOP_DIR"
            |APPIMAGE_PATH="${'$'}{APPIMAGE:-${'$'}SELF}"
            |sed "s|Exec=bin/simpmusic|Exec=${'$'}APPIMAGE_PATH|" "${'$'}HERE/simpmusic.desktop" > "${'$'}DESKTOP_DIR/com-maxrave-simpmusic-MainKt.desktop"
            |update-desktop-database "${'$'}DESKTOP_DIR" 2>/dev/null || true
            |# Make this entry, which now points at this AppImage, the one that opens our links. With
            |# several versions integrated (AppImageLauncher writes an entry per AppImage, each claiming
            |# the schemes), xdg-open took the first entry by name, an old version: it lost the Discord
            |# and Last.fm callbacks, since it hands links to the running app the old way (#2894).
            |xdg-mime default com-maxrave-simpmusic-MainKt.desktop x-scheme-handler/simpmusic x-scheme-handler/wordbyword 2>/dev/null || true
            |
            |# Cap glibc's per-thread malloc arenas.
            |#
            |# glibc spawns a fresh 64 MB-aligned arena whenever it sees mutex contention, up to
            |# 8 x nproc of them, and never gives an arena back to the OS. Measured on a 20-core
            |# box: 161 arenas holding 1.45 GB of a 1.9 GB RSS, while the JVM heap was using only
            |# 121 MB of its 512 MB cap. Pinning the count to 2 took that to ~5 arenas. The cost is
            |# more allocator lock contention, which this workload does not notice - the audio path
            |# is native and its buffers are long-lived.
            |#
            |# Linux-only by construction: this file only exists inside the AppImage. macOS and
            |# Windows tune their allocators elsewhere, and MemoryTrimmer covers all three at runtime.
            |export MALLOC_ARENA_MAX=2
            |
            |cd "${'$'}HERE"
            |exec bin/simpmusic "${'$'}@"
            |
            """.trimMargin(),
        )
        appRun.setExecutable(true, false)

        // Conveyor's launcher lives at output/bin/simpmusic (lowercase).
        val appExecutable = appDir.resolve("bin/simpmusic")
        if (appExecutable.exists() && !appExecutable.canExecute()) {
            appExecutable.setExecutable(true)
        }

        val outputAppImage = appDir.parentFile.resolve("$appName-x86_64.AppImage")
        val process =
            ProcessBuilder(
                appimagetool.canonicalPath,
                "$appName.AppDir",
                outputAppImage.name,
            ).directory(appDir.parentFile)
                .apply { environment()["ARCH"] = "x86_64" }
                .inheritIO()
                .start()

        val exitCode = process.waitFor()
        if (exitCode != 0) {
            throw GradleException("appimagetool failed with exit code $exitCode")
        }
        println("[AppImage] Built: ${outputAppImage.absolutePath}")
    }
}

// End-to-end: mpvSetupAll → conveyor make linux-app → wrap as .AppImage.
// Single command for users: `./gradlew :desktopApp:buildLinuxAppImage --no-configuration-cache`
tasks.register("buildLinuxAppImage") {
    group = "distribution"
    description = "Full SimpMusic Desktop Linux AppImage build pipeline (mpvSetupAll → conveyor → AppImage)."
    dependsOn(conveyorMakeLinuxApp)
    finalizedBy("packageConveyorAppImage")
}

// macOS — Conveyor 2.0 ships .zip wrapping the .app bundle (no native
// .dmg target). Run on a macOS host for proper code signing; cross-build
// from Linux works but the app won't be signed.
//
// Run via: `./gradlew :desktopApp:buildMacZipAmd64 --no-configuration-cache`
val conveyorMakeMacZipAmd64 =
    tasks.register<Exec>("conveyorMakeMacZipAmd64") {
        group = "distribution"
        description = "Run `conveyor make unnotarized-mac-zip` for macOS Intel."
        dependsOn(":composeApp:mpvSetupAll")
        workingDir = rootDir
        commandLine(
            "conveyor",
            "--agree-to-license=1",
            "-Kapp.machines=mac.amd64",
            "make",
            "unnotarized-mac-zip",
        )
        standardInput = System.`in`
    }

val conveyorMakeMacZipAarch64 =
    tasks.register<Exec>("conveyorMakeMacZipAarch64") {
        group = "distribution"
        description = "Run `conveyor make unnotarized-mac-zip` for macOS Apple Silicon."
        dependsOn(":composeApp:mpvSetupAll")
        workingDir = rootDir
        commandLine(
            "conveyor",
            "--agree-to-license=1",
            "-Kapp.machines=mac.aarch64",
            "make",
            "unnotarized-mac-zip",
        )
        standardInput = System.`in`
    }

tasks.register("buildMacZipAmd64") {
    group = "distribution"
    description = "Full SimpMusic Desktop macOS Intel .zip pipeline (mpvSetupAll → conveyor)."
    dependsOn(conveyorMakeMacZipAmd64)
}

tasks.register("buildMacZipAarch64") {
    group = "distribution"
    description = "Full SimpMusic Desktop macOS Apple Silicon .zip pipeline (mpvSetupAll → conveyor)."
    dependsOn(conveyorMakeMacZipAarch64)
}

// Windows — Conveyor 2.0 ships .msix (modern Windows 10+ app package).
// NOTE: Unsigned .msix has rough UX (users must enable sideloading +
// install certificate). Recommended path long-term: code-sign with an
// EV cert OR switch to Inno Setup `.exe` wrap if signing budget unavailable.
val conveyorMakeWindowsMsix =
    tasks.register<Exec>("conveyorMakeWindowsMsix") {
        group = "distribution"
        description = "Run `conveyor make windows-msix` for Windows x86_64."
        dependsOn(":composeApp:mpvSetupAll")
        workingDir = rootDir
        commandLine(
            "conveyor",
            "--agree-to-license=1",
            "-Kapp.machines=windows.amd64",
            "make",
            "windows-msix",
        )
        standardInput = System.`in`
    }

tasks.register("buildWindowsMsix") {
    group = "distribution"
    description = "Full SimpMusic Desktop Windows .msix pipeline (mpvSetupAll → conveyor)."
    dependsOn(conveyorMakeWindowsMsix)
}

tasks.withType<AbstractJPackageTask>().configureEach {
    notCompatibleWithConfigurationCache("Compose Desktop JPackage tasks are not yet compatible with configuration cache")
}

private fun downloadFile(
    url: String,
    destFile: java.io.File,
) {
    val destParent = destFile.parentFile
    destParent.mkdirs()

    if (destFile.exists()) {
        destFile.delete()
    }

    println("Download $url")
    URI(url).toURL().openStream().use { input ->
        destFile.outputStream().use { output ->
            input.copyTo(output)
        }
    }
    println("Download finish")
}