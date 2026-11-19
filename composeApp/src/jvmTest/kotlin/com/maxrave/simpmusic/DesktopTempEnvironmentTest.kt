package com.maxrave.simpmusic

import java.io.ByteArrayInputStream
import java.nio.file.Files
import java.nio.file.Path
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

class DesktopTempEnvironmentTest {
    private fun assertNormalizedPathEquals(
        expected: String,
        actual: String?,
    ) {
        assertNotNull(actual)
        assertEquals(expected.replace('\\', '/'), actual.replace('\\', '/'))
    }

    @Test
    fun `healthy MSIX install on C drive keeps temp, JNA, SQLite, and QuickJS unchanged even with trailing slash or relocated userHome`() {
        val tempDir = """C:\Users\alice\AppData\Local\Temp\"""
        val localAppData = """C:\Users\alice\AppData\Local"""
        val localCache = """C:\Users\alice\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache"""

        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = """C:\Users\alice""",
                currentJavaTmp = tempDir,
                currentJnaTmp = null,
                currentUnixSocketTmp = null,
                envTemp = tempDir,
                envLocalAppData = localAppData,
                appUserModelId = "Simpmusic_ejp2bhxmz1qq6",
                javaHome = """C:\Program Files\WindowsApps\Simpmusic_2.7.0.0_x64__ejp2bhxmz1qq6""",
                resolveRealPath = { path -> if (path == localCache) localCache else path },
                probeWritableDir = { true },
            )

        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\native""", plan.nucleusNativeCacheDir)
        assertNull(plan.jnaTmpDir)
        assertNull(plan.unixDomainTmpDir)
        assertNull(plan.bundledNativesDir)
        assertNull(plan.coilImageCacheDir)

        val relocatedHomePlan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = """D:\Users\alice""",
                currentJavaTmp = """D:\Users\alice\AppData\Local\Temp\""",
                currentJnaTmp = null,
                currentUnixSocketTmp = null,
                envTemp = """D:\Users\alice\AppData\Local\Temp""",
                envLocalAppData = """D:\Users\alice\AppData\Local""",
                appUserModelId = "Simpmusic_ejp2bhxmz1qq6",
                javaHome = """C:\Program Files\WindowsApps\Simpmusic_2.7.0.0_x64__ejp2bhxmz1qq6""",
                resolveRealPath = { it },
                probeWritableDir = { true },
            )

        assertNull(relocatedHomePlan.jnaTmpDir)
        assertNull(relocatedHomePlan.unixDomainTmpDir)
        assertNull(relocatedHomePlan.bundledNativesDir)
    }

    @Test
    fun `MSIX VFS temp under C AppData Local redirects when package LocalCache junction targets WpSystem`() {
        val virtualizedTemp = """C:\Users\alice\AppData\Local\Temp"""
        val localAppData = """C:\Users\alice\AppData\Local"""
        val localCache = """C:\Users\alice\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache"""
        val wpLocalCache =
            """D:\WpSystem\S-1-5-21-999\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache"""

        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = """C:\Users\alice""",
                currentJavaTmp = virtualizedTemp,
                currentJnaTmp = null,
                currentUnixSocketTmp = null,
                envTemp = virtualizedTemp,
                envLocalAppData = localAppData,
                appUserModelId = "Simpmusic_ejp2bhxmz1qq6",
                javaHome = """D:\WindowsApps\Simpmusic_2.7.0.0_x64__ejp2bhxmz1qq6""",
                // MSIX VFS leaves virtualizedTemp's toRealPath() on C:, while LocalCache resolves to D:\WpSystem.
                resolveRealPath = { path ->
                    if (path.replace('\\', '/').equals(localCache.replace('\\', '/'), ignoreCase = true)) {
                        wpLocalCache
                    } else {
                        path
                    }
                },
                probeWritableDir = { true },
            )

        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\native""", plan.nucleusNativeCacheDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\tmp""", plan.jnaTmpDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\tmp""", plan.unixDomainTmpDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\native""", plan.bundledNativesDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\tmp\image_cache""", plan.coilImageCacheDir)
    }

    @Test
    fun `healthy LocalCache on C drive leaves JNA, unixDomain, and bundled natives unchanged`() {
        val packagesTemp = """C:\Users\alice\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""
        assertFalse(DesktopTempEnvironment.exceedsUnixSocketBudget(packagesTemp))

        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = """C:\Users\alice""",
                currentJavaTmp = packagesTemp,
                currentJnaTmp = null,
                currentUnixSocketTmp = packagesTemp,
                envTemp = packagesTemp,
                resolveRealPath = { it },
                probeWritableDir = { true },
            )

        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\native""", plan.nucleusNativeCacheDir)
        assertNull(plan.jnaTmpDir)
        assertNull(plan.unixDomainTmpDir)
        assertNull(plan.bundledNativesDir)
        assertNull(plan.coilImageCacheDir)
    }

    @Test
    fun `LocalCache junction resolving to WpSystem redirects jna, unixDomain, and bundled natives`() {
        val logicalLocalCache =
            """C:\Users\alice\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""
        val wpTarget =
            """D:\WpSystem\S-1-5-21-999\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""

        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = """C:\Users\alice""",
                currentJavaTmp = logicalLocalCache,
                currentJnaTmp = null,
                currentUnixSocketTmp = logicalLocalCache,
                envTemp = logicalLocalCache,
                resolveRealPath = { path -> if (path == logicalLocalCache) wpTarget else path },
                probeWritableDir = { true },
            )

        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\native""", plan.nucleusNativeCacheDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\tmp""", plan.jnaTmpDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\tmp""", plan.unixDomainTmpDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\native""", plan.bundledNativesDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\tmp\image_cache""", plan.coilImageCacheDir)
    }

    @Test
    fun `over-long LocalCache on C drive redirects only unixDomainTmpDir`() {
        val longLocalCache =
            """C:\Users\very_long_username_here\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""
        assertTrue(DesktopTempEnvironment.exceedsUnixSocketBudget(longLocalCache))

        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = """C:\Users\very_long_username_here""",
                currentJavaTmp = longLocalCache,
                currentJnaTmp = null,
                currentUnixSocketTmp = longLocalCache,
                envTemp = longLocalCache,
                resolveRealPath = { it },
                probeWritableDir = { true },
            )

        assertNull(plan.jnaTmpDir)
        assertNull(plan.bundledNativesDir)
        assertNormalizedPathEquals("""C:\Users\very_long_username_here\.simpmusic\tmp""", plan.unixDomainTmpDir)
    }

    @Test
    fun `over-long userHome never falls back to PUBLIC and skips unixDomain override`() {
        val longUserHome =
            """C:\Users\a_very_long_windows_username_that_exceeds_eighty_eight_utf8_bytes_easily_win11"""
        assertTrue(DesktopTempEnvironment.exceedsUnixSocketBudget("""$longUserHome\.simpmusic\tmp"""))

        val poisonedTemp = """D:\WpSystem\S-1-5-21-1\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""
        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = longUserHome,
                currentJavaTmp = poisonedTemp,
                currentJnaTmp = null,
                currentUnixSocketTmp = null,
                envTemp = poisonedTemp,
                resolveRealPath = { it },
                probeWritableDir = { true },
            )

        assertNormalizedPathEquals("""$longUserHome\.simpmusic\tmp""", plan.jnaTmpDir)
        assertNormalizedPathEquals("""$longUserHome\.simpmusic\native""", plan.bundledNativesDir)
        assertNull(plan.unixDomainTmpDir)
    }

    @Test
    fun `unix-only redirection skips probing userHome tmp when candidate exceeds 88-byte socket budget`() {
        val longUserHome =
            """C:\Users\a_very_long_windows_username_that_exceeds_eighty_eight_utf8_bytes_easily_win11"""
        val longLocalCache =
            """$longUserHome\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""
        val probedPaths = mutableListOf<String>()

        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = longUserHome,
                currentJavaTmp = longLocalCache,
                currentJnaTmp = null,
                currentUnixSocketTmp = longLocalCache,
                envTemp = longLocalCache,
                resolveRealPath = { it },
                probeWritableDir = { dir ->
                    probedPaths += dir.toString().replace('\\', '/')
                    true
                },
            )

        assertNull(plan.jnaTmpDir)
        assertNull(plan.unixDomainTmpDir)
        assertNull(plan.bundledNativesDir)
        assertFalse(probedPaths.any { it.endsWith("/.simpmusic/tmp") })
    }

    @Test
    fun `first-run missing temp dir created through WpSystem junction is still detected and redirected`() {
        val logicalLocalCache =
            """C:\Users\alice\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""
        val wpTarget =
            """D:\WpSystem\S-1-5-21-999\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""
        var created = false

        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = """C:\Users\alice""",
                currentJavaTmp = logicalLocalCache,
                currentJnaTmp = null,
                currentUnixSocketTmp = logicalLocalCache,
                envTemp = logicalLocalCache,
                resolveRealPath = { path ->
                    if (path == logicalLocalCache) {
                        if (created) wpTarget else null
                    } else {
                        path
                    }
                },
                probeWritableDir = { dir ->
                    if (dir.toString().replace('\\', '/') == logicalLocalCache.replace('\\', '/')) {
                        created = true
                    }
                    true
                },
            )

        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\tmp""", plan.jnaTmpDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\tmp""", plan.unixDomainTmpDir)
        assertNormalizedPathEquals("""C:\Users\alice\.simpmusic\native""", plan.bundledNativesDir)
    }

    @Test
    fun `MSIX VFS 8_3 short temp path still redirects when package LocalCache targets WpSystem`() {
        val shortTemp = """C:\Users\GODPUN~1\AppData\Local\Temp"""
        val expandedTemp = """C:\Users\GodPunish\AppData\Local\Temp"""
        val localCache = """C:\Users\GodPunish\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache"""
        val wpLocalCache =
            """D:\WpSystem\S-1-5-21-999\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache"""

        val plan =
            DesktopTempEnvironment.computeRedirectionPlan(
                osName = "Windows 11",
                userHome = """C:\Users\GodPunish""",
                currentJavaTmp = shortTemp,
                currentJnaTmp = null,
                currentUnixSocketTmp = null,
                envTemp = shortTemp,
                envLocalAppData = """C:\Users\GodPunish\AppData\Local""",
                appUserModelId = "Simpmusic_ejp2bhxmz1qq6",
                javaHome = """D:\WindowsApps\Simpmusic_2.7.0.0_x64__ejp2bhxmz1qq6""",
                resolveRealPath = { path ->
                    when {
                        path.replace('\\', '/').equals(shortTemp.replace('\\', '/'), ignoreCase = true) -> expandedTemp
                        path.replace('\\', '/').equals(localCache.replace('\\', '/'), ignoreCase = true) -> wpLocalCache
                        else -> path
                    }
                },
                probeWritableDir = { true },
            )

        assertNormalizedPathEquals("""C:\Users\GodPunish\.simpmusic\tmp""", plan.jnaTmpDir)
        assertNormalizedPathEquals("""C:\Users\GodPunish\.simpmusic\tmp""", plan.unixDomainTmpDir)
        assertNormalizedPathEquals("""C:\Users\GodPunish\.simpmusic\native""", plan.bundledNativesDir)
    }

    @Test
    fun `resolvePackageFamilyName parses appUserModelId and WindowsApps javaHome`() {
        assertEquals(
            "Simpmusic_ejp2bhxmz1qq6",
            DesktopTempEnvironment.resolvePackageFamilyName("Simpmusic_ejp2bhxmz1qq6", null),
        )
        assertEquals(
            "Simpmusic_ejp2bhxmz1qq6",
            DesktopTempEnvironment.resolvePackageFamilyName("Simpmusic_ejp2bhxmz1qq6!Simpmusic", null),
        )
        assertEquals(
            "Simpmusic_ejp2bhxmz1qq6",
            DesktopTempEnvironment.resolvePackageFamilyName(
                null,
                """D:\WindowsApps\Simpmusic_2.7.0.0_x64__ejp2bhxmz1qq6""",
            ),
        )
        assertNull(DesktopTempEnvironment.resolvePackageFamilyName(null, """C:\Program Files\Java\jdk-21"""))
    }

    @Test
    fun `non-Windows OS returns all nulls`() {
        val wpTemp = """D:\WpSystem\S-1-5-21-123\AppData\Local\Packages\Simpmusic_ejp2bhxmz1qq6\LocalCache\Local\Temp"""
        listOf("Linux", "Mac OS X").forEach { os ->
            val plan =
                DesktopTempEnvironment.computeRedirectionPlan(
                    osName = os,
                    userHome = "/home/alice",
                    currentJavaTmp = wpTemp,
                    currentJnaTmp = wpTemp,
                    currentUnixSocketTmp = wpTemp,
                    envTemp = wpTemp,
                    resolveRealPath = { it },
                    probeWritableDir = { false },
                )

            assertNull(plan.nucleusNativeCacheDir, "Expected null nucleusNativeCacheDir for $os")
            assertNull(plan.jnaTmpDir, "Expected null jnaTmpDir for $os")
            assertNull(plan.unixDomainTmpDir, "Expected null unixDomainTmpDir for $os")
            assertNull(plan.bundledNativesDir, "Expected null bundledNativesDir for $os")
        }
    }

    @Test
    fun `extractBundledNative writes content-addressed DLL once and reuses it on repeat calls`() {
        val root = Files.createTempDirectory("simpmusic-native-extract-test")
        try {
            val payload = "fake-dll-bytes-v1".toByteArray()
            val dir1 =
                DesktopTempEnvironment.extractBundledNative(root, "sqlite", "sqliteJni.dll") {
                    ByteArrayInputStream(payload)
                }
            assertNotNull(dir1)
            val dllFile = dir1.resolve("sqliteJni.dll")
            assertTrue(Files.isRegularFile(dllFile))
            assertEquals(payload.toList(), Files.readAllBytes(dllFile).toList())
            val firstModified = Files.getLastModifiedTime(dllFile)

            val dir2 =
                DesktopTempEnvironment.extractBundledNative(root, "sqlite", "sqliteJni.dll") {
                    ByteArrayInputStream(payload)
                }
            assertEquals(dir1, dir2)
            assertEquals(firstModified, Files.getLastModifiedTime(dllFile))

            assertNull(DesktopTempEnvironment.extractBundledNative(root, "sqlite", "sqliteJni.dll") { null })
        } finally {
            root.toFile().deleteRecursively()
        }
    }

    @Test
    fun `probeTempDirectory creates missing directory, tests write, and deletes probe file`() {
        val root = Files.createTempDirectory("simpmusic-temp-probe-test")
        try {
            val targetDir = root.resolve("nested").resolve("tmp")
            assertFalse(Files.exists(targetDir))

            assertTrue(DesktopTempEnvironment.probeTempDirectory(targetDir))
            assertTrue(Files.isDirectory(targetDir))

            Files.list(targetDir).use { children ->
                assertEquals(0L, children.count(), "Probe temp file must be cleaned up")
            }
        } finally {
            root.toFile().deleteRecursively()
        }
    }
}
