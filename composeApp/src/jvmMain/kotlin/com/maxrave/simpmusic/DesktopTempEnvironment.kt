package com.maxrave.simpmusic

import dev.nucleusframework.core.runtime.NativeLibraryLoader
import java.io.InputStream
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.Paths
import java.nio.file.StandardCopyOption
import java.security.MessageDigest
import java.util.Locale

/**
 * Configures component-specific native library and socket temp directories on Windows
 * before any third-party `<clinit>` or `SingleInstanceManager` runs:
 *
 * - Relocates Nucleus's native cache (`NativeLibraryLoader.cacheDirectory`) to
 *   `~/.simpmusic/native` so tray, theme, and Windows notification DLLs never unpack
 *   into `%LOCALAPPDATA%` / `D:\WpSystem`.
 * - When the effective temp directory resolves onto a restricted AppX volume (`WpSystem` /
 *   `WindowsApps` — including via MSIX VFS virtualization when the package's `LocalCache`
 *   junction targets `D:\WpSystem`), is unwritable, or exceeds the Windows `AF_UNIX` socket
 *   path budget, redirects only the affected component properties:
 *   `jna.tmpdir`, `jdk.net.unixdomain.tmpdir`, `androidx.sqlite.driver.bundled.path`, and
 *   `com.dokar.quickjs.library.path`.
 *
 * App-wide `java.io.tmpdir` is intentionally left unchanged so healthy Windows installs
 * keep their existing temp and Coil `image_cache` paths.
 */
object DesktopTempEnvironment {
    // Windows sockaddr_un.sun_path is 108 bytes; OpenJDK 21 MAX_UNIX_DOMAIN_PATH_LEN is
    // sizeof(sun_path) - 2 = 106 bytes. UnixDomainSockets.generateTempName() appends
    // "\socket_<10-digit int>" (18 bytes), leaving 88 UTF-8 bytes for the parent directory.
    internal const val MAX_UNIX_SOCKET_TMP_BYTES = 88

    private const val SQLITE_PATH_PROP = "androidx.sqlite.driver.bundled.path"
    private const val SQLITE_NAME_PROP = "androidx.sqlite.driver.bundled.name"
    private const val QUICKJS_PATH_PROP = "com.dokar.quickjs.library.path"
    private const val QUICKJS_NAME_PROP = "com.dokar.quickjs.library.name"

    @Volatile
    private var configured = false

    @Volatile
    private var redirectedCoilImageCachePath: Path? = null

    fun configure() {
        if (configured) return
        synchronized(this) {
            if (configured) return
            configureFromSystem()
            configured = true
        }
    }

    /**
     * Returns a private per-user Coil `image_cache` directory when the default temp directory
     * resolves onto a restricted AppX/WpSystem volume (where reading back `image_cache/journal`
     * fails with `0x80070199`), or `null` on healthy installs so Coil keeps its default
     * `FileSystem.SYSTEM_TEMPORARY_DIRECTORY / "image_cache"` path untouched.
     */
    fun coilImageCachePath(): Path? = redirectedCoilImageCachePath

    internal data class TempRedirectionPlan(
        val nucleusNativeCacheDir: String?,
        val jnaTmpDir: String?,
        val unixDomainTmpDir: String?,
        val bundledNativesDir: String?,
        val coilImageCacheDir: String?,
    )

    internal fun computeRedirectionPlan(
        osName: String,
        userHome: String?,
        currentJavaTmp: String?,
        currentJnaTmp: String?,
        currentUnixSocketTmp: String?,
        envTemp: String?,
        envLocalAppData: String? = null,
        appUserModelId: String? = null,
        javaHome: String? = null,
        resolveRealPath: (String) -> String? = ::defaultResolveRealPath,
        probeWritableDir: (Path) -> Boolean = ::probeTempDirectory,
    ): TempRedirectionPlan {
        if (!osName.contains("windows", ignoreCase = true)) {
            return TempRedirectionPlan(null, null, null, null, null)
        }

        val nucleusNativeDir =
            resolveUnprobedPrivateDir(
                baseDir = userHome,
                ".simpmusic",
                "native",
                resolveRealPath = resolveRealPath,
            )

        val msixLocalCacheRestricted =
            isMsixLocalCacheRestricted(
                userHome = userHome,
                envLocalAppData = envLocalAppData,
                appUserModelId = appUserModelId,
                javaHome = javaHome,
                resolveRealPath = resolveRealPath,
            )

        fun isRestrictedForProcess(path: String?): Boolean {
            if (isRestrictedTempPath(path, resolveRealPath)) return true
            return msixLocalCacheRestricted &&
                isUnderLocalAppData(path, userHome, envLocalAppData, resolveRealPath)
        }

        val javaTmpBad =
            currentJavaTmp.isNullOrBlank() ||
                isRestrictedForProcess(currentJavaTmp) ||
                !isPathWritable(currentJavaTmp, probeWritableDir) ||
                isRestrictedForProcess(currentJavaTmp)

        val effectiveJnaDir = currentJnaTmp?.takeIf { it.isNotBlank() } ?: currentJavaTmp
        val jnaTmpBad =
            effectiveJnaDir.isNullOrBlank() ||
                isRestrictedForProcess(effectiveJnaDir) ||
                !isPathWritable(effectiveJnaDir, probeWritableDir) ||
                isRestrictedForProcess(effectiveJnaDir)

        // OpenJDK 21 UnixDomainSocketsUtil checks jdk.net.unixdomain.tmpdir, then System.getenv("TEMP")
        // (never "TMP"), and otherwise falls back to StaticProperty.javaIoTmpDir() cached before main().
        val effectiveSocketDir =
            currentUnixSocketTmp?.takeIf { it.isNotBlank() }
                ?: envTemp?.takeIf { it.isNotBlank() }
                ?: currentJavaTmp
        val unixTmpBad =
            effectiveSocketDir.isNullOrBlank() ||
                isRestrictedForProcess(effectiveSocketDir) ||
                exceedsUnixSocketBudget(effectiveSocketDir) ||
                !isPathWritable(effectiveSocketDir, probeWritableDir) ||
                isRestrictedForProcess(effectiveSocketDir)

        val privateUserTmp =
            if (javaTmpBad || jnaTmpBad || unixTmpBad) {
                resolveCandidateDir(
                    baseDir = userHome,
                    ".simpmusic",
                    "tmp",
                    requireUnixSocketBudget = !javaTmpBad && !jnaTmpBad,
                    resolveRealPath = resolveRealPath,
                    probeWritableDir = probeWritableDir,
                )?.let(::resolveAbsoluteString)
            } else {
                null
            }

        val bundledNativesDir =
            if (javaTmpBad) {
                resolveCandidateDir(
                    baseDir = userHome,
                    ".simpmusic",
                    "native",
                    resolveRealPath = resolveRealPath,
                    probeWritableDir = probeWritableDir,
                )?.let(::resolveAbsoluteString)
            } else {
                null
            }

        val unixDir = privateUserTmp?.takeIf { !exceedsUnixSocketBudget(it) }
        val coilImageCacheDir =
            if (javaTmpBad && privateUserTmp != null) {
                runCatching { Paths.get(privateUserTmp, "image_cache").toString() }.getOrNull()
            } else {
                null
            }

        return TempRedirectionPlan(
            nucleusNativeCacheDir = nucleusNativeDir,
            jnaTmpDir = if (jnaTmpBad) privateUserTmp else null,
            unixDomainTmpDir = if (unixTmpBad) unixDir else null,
            bundledNativesDir = bundledNativesDir,
            coilImageCacheDir = coilImageCacheDir,
        )
    }

    internal fun isMsixLocalCacheRestricted(
        userHome: String?,
        envLocalAppData: String?,
        appUserModelId: String?,
        javaHome: String?,
        resolveRealPath: (String) -> String? = ::defaultResolveRealPath,
    ): Boolean {
        val pfn = resolvePackageFamilyName(appUserModelId, javaHome)
        val localAppDataBases =
            buildList {
                userHome?.takeIf { it.isNotBlank() }?.let {
                    runCatching { Paths.get(it, "AppData", "Local").toString() }.getOrNull()?.let(::add)
                }
                envLocalAppData?.takeIf { it.isNotBlank() }?.let(::add)
            }.distinct()
        if (pfn != null) {
            for (base in localAppDataBases) {
                val localCachePath =
                    runCatching {
                        Paths.get(base, "Packages", pfn, "LocalCache").toString()
                    }.getOrNull()
                if (localCachePath != null && isRestrictedTempPath(localCachePath, resolveRealPath)) {
                    return true
                }
            }
        }
        return isNonSystemWindowsAppsInstall(javaHome, resolveRealPath)
    }

    internal fun resolvePackageFamilyName(
        appUserModelId: String?,
        javaHome: String?,
    ): String? {
        val fromAumid =
            appUserModelId
                ?.substringBefore('!')
                ?.trim()
                ?.takeIf { it.isNotEmpty() && '_' in it }
        if (fromAumid != null) return fromAumid

        val normalizedJavaHome = javaHome?.replace('\\', '/') ?: return null
        val match = Regex("""(?i)/windowsapps/([^/]+)_[^/_]+_[^/_]+__([^/]+)(?:/|$)""").find(normalizedJavaHome)
        return match?.let { "${it.groupValues[1]}_${it.groupValues[2]}" }
    }

    internal fun isUnderLocalAppData(
        path: String?,
        userHome: String?,
        envLocalAppData: String?,
        resolveRealPath: (String) -> String? = ::defaultResolveRealPath,
    ): Boolean {
        val rawPath = path?.takeIf { it.isNotBlank() } ?: return false
        val pathVariants =
            buildList {
                add(rawPath.normalizeSlashLower().trimEnd('/'))
                resolveRealPath(rawPath)?.takeIf { it.isNotBlank() }?.let {
                    add(it.normalizeSlashLower().trimEnd('/'))
                }
            }.distinct()
        val bases =
            buildList {
                envLocalAppData?.takeIf { it.isNotBlank() }?.let { raw ->
                    add(raw.normalizeSlashLower().trimEnd('/'))
                    resolveRealPath(raw)?.takeIf { it.isNotBlank() }?.let {
                        add(it.normalizeSlashLower().trimEnd('/'))
                    }
                }
                userHome?.takeIf { it.isNotBlank() }?.let { home ->
                    val appDataLocal = "${home.normalizeSlashLower().trimEnd('/')}/appdata/local"
                    add(appDataLocal)
                    resolveRealPath(home)?.takeIf { it.isNotBlank() }?.let { resolvedHome ->
                        add("${resolvedHome.normalizeSlashLower().trimEnd('/')}/appdata/local")
                    }
                }
            }.distinct()
        return pathVariants.any { candidate ->
            bases.any { base -> candidate == base || candidate.startsWith("$base/") }
        }
    }

    internal fun isRestrictedTempPath(
        path: String?,
        resolveRealPath: (String) -> String? = ::defaultResolveRealPath,
    ): Boolean {
        if (path.isNullOrBlank()) return false
        if (isRestrictedNormalizedPath(path)) return true
        val resolved = resolveRealPath(path) ?: return false
        return resolved != path && isRestrictedNormalizedPath(resolved)
    }

    internal fun exceedsUnixSocketBudget(path: String): Boolean =
        path.toByteArray(Charsets.UTF_8).size > MAX_UNIX_SOCKET_TMP_BYTES

    internal fun probeTempDirectory(dir: Path): Boolean =
        runCatching {
            Files.createDirectories(dir)
            val probeFile = Files.createTempFile(dir, "simpmusic-", ".tmp")
            try {
                val payload = byteArrayOf(0x53, 0x4d)
                Files.write(probeFile, payload)
                Files.readAllBytes(probeFile).contentEquals(payload)
            } finally {
                Files.deleteIfExists(probeFile)
            }
        }.getOrDefault(false)

    internal fun defaultResolveRealPath(path: String): String? =
        runCatching {
            val target = Paths.get(path).toAbsolutePath().normalize()
            var cursor: Path? = target
            val missingTail = ArrayDeque<Path>()
            while (cursor != null && !Files.exists(cursor)) {
                cursor.fileName?.let { missingTail.addFirst(it) }
                cursor = cursor.parent
            }
            val existing = cursor ?: return@runCatching null
            var resolved = existing.toRealPath()
            for (segment in missingTail) {
                resolved = resolved.resolve(segment)
            }
            resolved.toString()
        }.getOrNull()

    /**
     * Extracts a JAR-bundled native DLL into a content-addressed directory under [nativeRoot]
     * (`<nativeRoot>/<prefix>-<sha256_16>/<fileName>`) and returns the parent directory path.
     * Reuses the existing file when size matches so subsequent launches do zero disk writes
     * and never collide with a locked DLL from another process or version.
     */
    internal fun extractBundledNative(
        nativeRoot: Path,
        prefix: String,
        fileName: String,
        openResource: () -> InputStream?,
    ): Path? =
        runCatching {
            val bytes = openResource()?.use { it.readBytes() } ?: return@runCatching null
            if (bytes.isEmpty()) return@runCatching null
            val digest = MessageDigest.getInstance("SHA-256").digest(bytes)
            val hash = digest.take(8).joinToString("") { "%02x".format(it) }
            val targetDir = nativeRoot.resolve("$prefix-$hash")
            val targetFile = targetDir.resolve(fileName)
            if (Files.isRegularFile(targetFile) && Files.size(targetFile) == bytes.size.toLong()) {
                return@runCatching targetDir
            }
            Files.createDirectories(targetDir)
            val tempFile = Files.createTempFile(targetDir, "$prefix-", ".tmp")
            try {
                Files.write(tempFile, bytes)
                try {
                    Files.move(tempFile, targetFile, StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.REPLACE_EXISTING)
                } catch (_: Exception) {
                    try {
                        Files.move(tempFile, targetFile, StandardCopyOption.REPLACE_EXISTING)
                    } catch (moveError: Exception) {
                        if (!Files.isRegularFile(targetFile) || Files.size(targetFile) != bytes.size.toLong()) {
                            throw moveError
                        }
                    }
                }
            } finally {
                Files.deleteIfExists(tempFile)
            }
            targetDir
        }.getOrNull()

    private fun configureFromSystem() {
        val osName = System.getProperty("os.name").orEmpty()
        val osArch = System.getProperty("os.arch").orEmpty().lowercase(Locale.ROOT)
        val plan =
            computeRedirectionPlan(
                osName = osName,
                userHome = System.getProperty("user.home"),
                currentJavaTmp = System.getProperty("java.io.tmpdir"),
                currentJnaTmp = System.getProperty("jna.tmpdir"),
                currentUnixSocketTmp = System.getProperty("jdk.net.unixdomain.tmpdir"),
                envTemp = System.getenv("TEMP"),
                envLocalAppData = System.getenv("LOCALAPPDATA"),
                appUserModelId = System.getProperty("app.windows.userModelID"),
                javaHome = System.getProperty("java.home"),
            )

        plan.nucleusNativeCacheDir?.let { cachePath ->
            runCatching { NativeLibraryLoader.cacheDirectory = Paths.get(cachePath) }
                .onFailure { System.err.println("Failed to configure Nucleus native cacheDir ($cachePath): ${it.message}") }
        }
        plan.jnaTmpDir?.let { System.setProperty("jna.tmpdir", it) }
        plan.unixDomainTmpDir?.let { System.setProperty("jdk.net.unixdomain.tmpdir", it) }
        redirectedCoilImageCachePath = plan.coilImageCacheDir?.let { Paths.get(it) }
        plan.bundledNativesDir?.let { nativeDir ->
            configureBundledNatives(Paths.get(nativeDir), osArch)
        }
    }

    private fun configureBundledNatives(
        nativeRoot: Path,
        osArch: String,
    ) {
        val classLoader = DesktopTempEnvironment::class.java.classLoader ?: return

        if (System.getProperty(SQLITE_PATH_PROP).isNullOrBlank() && System.getProperty(SQLITE_NAME_PROP).isNullOrBlank()) {
            val sqliteArch =
                when {
                    "aarch64" in osArch || "arm64" in osArch -> "arm64"
                    "amd64" in osArch || "x86_64" in osArch -> "x64"
                    else -> null
                }
            if (sqliteArch != null) {
                val resource = "natives/windows_$sqliteArch/sqliteJni.dll"
                extractBundledNative(nativeRoot, "sqlite", "sqliteJni.dll") {
                    classLoader.getResourceAsStream(resource)
                }?.let { dir ->
                    System.setProperty(SQLITE_PATH_PROP, dir.toAbsolutePath().toString())
                    System.setProperty(SQLITE_NAME_PROP, "sqliteJni.dll")
                }
            }
        }

        if (System.getProperty(QUICKJS_PATH_PROP).isNullOrBlank() && System.getProperty(QUICKJS_NAME_PROP).isNullOrBlank()) {
            val quickjsArch =
                when {
                    "aarch64" in osArch || "arm64" in osArch -> "aarch64"
                    "amd64" in osArch || "x86_64" in osArch -> "x64"
                    else -> null
                }
            if (quickjsArch != null) {
                val resource = "jni/windows_$quickjsArch/libquickjs.dll"
                extractBundledNative(nativeRoot, "quickjs", "libquickjs.dll") {
                    classLoader.getResourceAsStream(resource)
                }?.let { dir ->
                    System.setProperty(QUICKJS_PATH_PROP, dir.toAbsolutePath().toString())
                    System.setProperty(QUICKJS_NAME_PROP, "libquickjs.dll")
                }
            }
        }
    }

    private fun isNonSystemWindowsAppsInstall(
        javaHome: String?,
        resolveRealPath: (String) -> String?,
    ): Boolean {
        val rawHome = javaHome?.takeIf { it.isNotBlank() } ?: return false
        val effectiveHome = resolveRealPath(rawHome) ?: rawHome
        val normalizedHome = effectiveHome.normalizeSlashLower()
        // System-volume MSIX installs live under "<SystemDrive>:\Program Files\WindowsApps\...";
        // secondary-volume AppX stores live directly under "<Drive>:\WindowsApps\..." and pair
        // with "<Drive>:\WpSystem\...".
        return "/windowsapps/" in normalizedHome && "/program files/windowsapps/" !in normalizedHome
    }

    private fun isRestrictedNormalizedPath(path: String): Boolean {
        val normalized = path.normalizeSlashLower()
        return "/wpsystem/" in normalized ||
            normalized.endsWith("/wpsystem") ||
            "/windowsapps/" in normalized ||
            normalized.endsWith("/windowsapps")
    }

    private fun isPathWritable(
        path: String,
        probeWritableDir: (Path) -> Boolean,
    ): Boolean =
        runCatching {
            probeWritableDir(Paths.get(path))
        }.getOrDefault(false)

    private fun resolveUnprobedPrivateDir(
        baseDir: String?,
        vararg segments: String,
        resolveRealPath: (String) -> String?,
    ): String? {
        val trimmed = baseDir?.takeIf { it.isNotBlank() } ?: return null
        if (isRestrictedTempPath(trimmed, resolveRealPath)) return null
        val candidate = runCatching { Paths.get(trimmed, *segments) }.getOrNull() ?: return null
        val candidateStr = resolveAbsoluteString(candidate)
        if (isRestrictedTempPath(candidateStr, resolveRealPath)) return null
        return candidateStr
    }

    private fun resolveCandidateDir(
        baseDir: String?,
        vararg segments: String,
        requireUnixSocketBudget: Boolean = false,
        resolveRealPath: (String) -> String?,
        probeWritableDir: (Path) -> Boolean,
    ): Path? {
        val trimmed = baseDir?.takeIf { it.isNotBlank() } ?: return null
        if (isRestrictedTempPath(trimmed, resolveRealPath)) return null
        val candidate = runCatching { Paths.get(trimmed, *segments) }.getOrNull() ?: return null
        val candidateStr = resolveAbsoluteString(candidate)
        if (isRestrictedNormalizedPath(candidateStr)) return null
        if (requireUnixSocketBudget && exceedsUnixSocketBudget(candidateStr)) return null
        if (!runCatching { probeWritableDir(candidate) }.getOrDefault(false)) return null
        if (isRestrictedTempPath(candidateStr, resolveRealPath)) return null
        return candidate
    }

    private fun resolveAbsoluteString(path: Path): String {
        val raw = path.toString()
        return if (path.isAbsolute || isWindowsAbsolutePath(raw)) {
            raw
        } else {
            path.toAbsolutePath().toString()
        }
    }

    private fun isWindowsAbsolutePath(path: String): Boolean =
        (path.length >= 3 && path[0].isLetter() && path[1] == ':' && (path[2] == '\\' || path[2] == '/')) ||
            path.startsWith("\\\\")

    private fun String.normalizeSlashLower(): String = replace('\\', '/').lowercase(Locale.ROOT)
}
