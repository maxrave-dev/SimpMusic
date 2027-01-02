import org.objectweb.asm.ClassReader
import org.objectweb.asm.ClassWriter
import java.net.URLClassLoader
import java.nio.file.FileSystems
import java.nio.file.Files
import java.time.LocalDateTime
import java.util.Properties
import java.util.jar.JarFile
import java.util.zip.CRC32
import java.util.zip.ZipEntry
import java.util.zip.ZipFile
import java.util.zip.ZipOutputStream

// ASM rebuilds the stack maps ProGuard writes wrong (see proguardServer). Build time only.
buildscript {
    repositories { mavenCentral() }
    dependencies { classpath("org.ow2.asm:asm:9.10.1") }
}

plugins {
    application
    alias(libs.plugins.jetbrains.kotlin.jvm)
    alias(libs.plugins.kotlin.serialization)
}

kotlin {
    jvmToolchain(21)
}

application {
    mainClass = "com.maxrave.simpmusic.server.MainKt"
}

tasks.jar {
    manifest.attributes["Implementation-Version"] = libs.versions.version.name.get()
}

val fullBuild = providers.gradleProperty("isFullBuild").map { it == "true" }.orElse(false)
val localSettings = rootProject.layout.projectDirectory.file("local.properties")
val serviceSettings = layout.buildDirectory.file("generated/services/server-services.properties")
val prepareServiceSettings = tasks.register("prepareServiceSettings") {
    val source = localSettings.asFile.takeIf { fullBuild.get() && it.isFile }
    // The action may hold only locals: the configuration cache cannot store a reference to the script itself.
    val output = serviceSettings.get().asFile
    inputs.property("fullBuild", fullBuild)
    if (source != null) inputs.file(source)
    outputs.file(output)
    doLast {
        val services = Properties()
        if (source != null) {
            val settings = Properties().apply { source.inputStream().use { load(it) } }
            for (key in listOf("LASTFM_API_KEY", "LASTFM_SECRET", "DISCORD_CLIENT_ID", "SENTRY_DSN")) {
                settings.getProperty(key)?.let { services.setProperty(key, it) }
            }
        }
        output.parentFile.mkdirs()
        output.outputStream().use { services.store(it, null) }
    }
}
tasks.processResources {
    from(prepareServiceSettings)
    // sqlite-bundled has no library for Intel Macs any more: composeApp takes it out of the last release that had
    // one, and tells why there. proguardServer fails if it did not arrive.
    dependsOn(":composeApp:sqliteIntelMacNative")
    from(rootProject.layout.projectDirectory.dir("composeApp/build/generated/sqliteIntelMac"))
}

tasks.installDist {
    // run.sh --hot has the next server built while the one before it runs out of the usual folder.
    providers.gradleProperty("serverFolder").orNull?.let { into(it) }
    // JitPack publishes PipePipe's root and one of its modules as two empty jars of this name; its code is in
    // other jars. Any other clash still fails the build, so no real jar can go missing.
    filesMatching("**/PipePipeExtractor-*.jar") { duplicatesStrategy = DuplicatesStrategy.EXCLUDE }
    // One jar, as the package has. Java keeps the directory of each jar in memory for as long as it runs and a
    // decompressor along with it, 9 MB for the 149 of them; from one that is not compressed it needs none.
    doLast {
        val folder = (this as Sync).destinationDir.resolve("lib")
        // The server's own first: the joined jar takes its manifest, where Main.kt reads the version.
        val jars = folder.listFiles { file -> file.extension == "jar" }.orEmpty().sortedBy { if (it.name == "desktopServer.jar") "" else it.name }
        val joined = folder.resolve("joined")
        val dropped = Regex("""(?i)(.*/)?module-info\.class|META-INF/(versions/.+|INDEX\.LIST|[^/]+\.(SF|RSA|DSA|EC)|SIG-[^/]+)""")
        val services = sortedMapOf<String, String>()
        val names = mutableSetOf<String>()
        ZipOutputStream(joined.outputStream().buffered(1 shl 20)).use { out ->
            fun write(
                name: String,
                bytes: ByteArray,
            ) {
                val entry = ZipEntry(name)
                entry.method = ZipEntry.STORED
                entry.size = bytes.size.toLong()
                entry.crc = CRC32().apply { update(bytes) }.value
                // A date up to the first day of 1980 would take 9 bytes more in the directory of each of 35 000 files.
                entry.timeLocal = LocalDateTime.of(1980, 2, 1, 0, 0)
                out.putNextEntry(entry)
                out.write(bytes)
                out.closeEntry()
            }
            jars.forEach { jar ->
                ZipFile(jar).use { zip ->
                    zip.stream().filter { !it.isDirectory && !dropped.matches(it.name) }.forEach { entry ->
                        val bytes = zip.getInputStream(entry).use { it.readBytes() }
                        if (entry.name.startsWith("META-INF/services/")) {
                            services[entry.name] = services[entry.name].orEmpty() + bytes.decodeToString() + "\n"
                        } else if (names.add(entry.name)) {
                            write(entry.name, bytes)
                        }
                    }
                }
            }
            services.forEach { (name, text) -> write(name, text.encodeToByteArray()) }
        }
        jars.forEach { it.delete() }
        check(joined.renameTo(folder.resolve("desktopServer.jar"))) { "The joined jar did not get its name" }
    }
}

val proguard = configurations.create("proguard") { isCanBeConsumed = false }

// The server of the packaged app: every jar through ProGuard into build/package/lib/desktopServer.jar, with the
// rules and the version desktopApp uses. A development run keeps to installDist.
tasks.register<JavaExec>("proguardServer") {
    group = "distribution"
    description = "Shrinks the server and its libraries into one jar for desktopRust/packaging."
    // The actions may hold only locals, as in prepareServiceSettings.
    val version = libs.versions.version.name.get()
    val serverJar = tasks.jar.flatMap { it.archiveFile }
    val libraries = files(configurations.runtimeClasspath)
    val rules = files("proguard-rules.pro", rootProject.file("composeApp/proguard-desktop-rules.pro"))
    val folder = layout.buildDirectory.dir("package").get().asFile
    val output = folder.resolve("lib/desktopServer.jar")
    val config = folder.resolve("proguard.pro")
    inputs.file(serverJar)
    inputs.files(libraries, rules)
    outputs.dir(output.parentFile)
    javaLauncher = javaToolchains.launcherFor(java.toolchain)
    classpath = proguard
    mainClass = "proguard.ProGuard"
    maxHeapSize = "3g"
    args("-include", config.path)
    doFirst {
        output.parentFile.deleteRecursively()
        output.parentFile.mkdirs()
        val jmods =
            (this as JavaExec).javaLauncher.get().metadata.installationPath.asFile
                .resolve("jmods")
                .listFiles { file -> file.extension == "jmod" }
                .orEmpty()
        check(jmods.isNotEmpty()) { "The JDK 21 toolchain has no jmods folder: ProGuard needs a full JDK" }
        config.writeText(
            buildString {
                // The server's own jar first: the joined jar takes its manifest, where Main.kt reads the version.
                (listOf(serverJar.get().asFile) + libraries.files.filter { it.extension == "jar" }).forEach {
                    appendLine("-injars '${it.invariantSeparatorsPath}'")
                }
                appendLine("-outjars '${output.invariantSeparatorsPath}'")
                jmods.sorted().forEach { appendLine("-libraryjars '${it.invariantSeparatorsPath}'(!**.jar;!module-info.class)") }
                appendLine("-keep public class com.maxrave.simpmusic.server.MainKt { public static void main(java.lang.String[]); }")
                appendLine("-keep public class com.maxrave.simpmusic.server.MainKt { public static void main(); }")
                rules.forEach { appendLine("-include '${it.invariantSeparatorsPath}'") }
            },
        )
    }
    doLast {
        // What follows is desktopApp's AbstractProguardTask block, where each step is explained.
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

        check(output.isFile) { "ProGuard wrote no ${output.name}" }
        val signatureFile = Regex("""(?i).+\.(SF|RSA|DSA|EC)|SIG-.*""")
        FileSystems.newFileSystem(output.toPath()).use { zip ->
            // A library's signature does not match the joined jar, and the JVM then loads nothing out of it.
            val signatures =
                Files.list(zip.getPath("META-INF")).use { entries ->
                    entries.filter { signatureFile.matches(it.fileName.toString()) }.toList()
                }
            signatures.forEach { Files.delete(it) }
            check(Files.exists(zip.getPath("natives/osx_x64/libsqliteJni.dylib"))) {
                "The SQLite library for Intel Macs is missing: see sqliteIntelMacNative in composeApp/build.gradle.kts"
            }
        }
        val refused = refusedClasses(output)
        if (refused.isNotEmpty()) {
            val rebuilt = rebuiltFrames(output, refused)
            FileSystems.newFileSystem(output.toPath()).use { zip ->
                rebuilt.forEach { (name, bytes) -> Files.write(zip.getPath("$name.class"), bytes) }
            }
            val stillRefused = refusedClasses(output)
            check(stillRefused.isEmpty()) {
                "The JVM still refuses these classes in ${output.name} after their stack maps were rebuilt: $stillRefused"
            }
        }
        logger.lifecycle("Stack maps rebuilt in ${output.name}: ${refused.joinToString().ifEmpty { "none" }}")
        val written = JarFile(output).use { it.manifest?.mainAttributes?.getValue("Implementation-Version") }
        check(written == version) { "${output.name} says it is version $written instead of $version" }
    }
}

dependencies {
    // The version desktopApp's build uses: 7.8 is the first that reads the class files PipePipe ships.
    proguard("com.guardsquare:proguard-base:7.8.1")
    implementation(projects.common)
    implementation(projects.domain)
    implementation(projects.data)
    implementation(projects.ktorExt)
    implementation(projects.mediaJvm)
    implementation(projects.discord)
    implementation(projects.listenbrainz)
    implementation(projects.librefm)
    implementation(projects.teal)
    // Only for the addresses other devices can reach this computer at.
    implementation(projects.loginSync)
    if (fullBuild.get()) {
        implementation(projects.lastfm)
    } else {
        implementation(projects.lastfmEmpty)
    }
    implementation(libs.ktor.server.core)
    implementation(libs.ktor.server.cio)
    implementation(libs.kotlinx.serialization.json)
    implementation(libs.kotlinx.coroutinesSwing)
    implementation(libs.zxing.core)
    // Reports nothing until it is given a DSN, which only a Full build has.
    implementation(libs.sentry.jvm)
    implementation(platform(libs.koin.bom))
    implementation(libs.koin.jvm)
    implementation(libs.nucleus.core.runtime)
    runtimeOnly(libs.org.json)

    testImplementation(libs.junit)
}
