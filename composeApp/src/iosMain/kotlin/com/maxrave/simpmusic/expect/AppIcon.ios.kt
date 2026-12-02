package com.maxrave.simpmusic.expect

import com.maxrave.logger.Logger
import platform.Foundation.NSBundle
import platform.UIKit.UIApplication
import platform.UIKit.alternateIconName
import platform.UIKit.setAlternateIconName
import platform.UIKit.supportsAlternateIcons

// The alternate icon sets in iosApp/SimpMusic/Assets.xcassets, by the AppIconStyle they stand for.
// LIQUID_GLASS is the primary AppIcon, which iOS names null.
private val IconNames =
    mapOf(
        AppIconStyle.OLD_SCHOOL to "AppIconOldSchool",
        AppIconStyle.MINIMALISM_LIGHT to "AppIconMinimalismLight",
        AppIconStyle.MINIMALISM_DARK to "AppIconMinimalismDark",
        AppIconStyle.PIXEL to "AppIconPixel",
    )

/** Null, which hides the setting, until the build actually carries the alternate icon sets. */
actual fun currentAppIcon(): AppIconStyle? {
    val application = UIApplication.sharedApplication
    if (!application.supportsAlternateIcons || bundledAlternateIcons().isEmpty()) return null
    val name = application.alternateIconName ?: return AppIconStyle.LIQUID_GLASS
    return IconNames.entries.firstOrNull { it.value == name }?.key ?: AppIconStyle.LIQUID_GLASS
}

/** iOS changes the icon in place and shows its own notice; the app keeps running. */
actual fun setAppIcon(style: AppIconStyle) {
    val name = IconNames[style]
    if (name != null && name !in bundledAlternateIcons()) return
    UIApplication.sharedApplication.setAlternateIconName(name) { error ->
        if (error != null) Logger.w("AppIcon", "setAlternateIconName($name) failed: ${error.localizedDescription}")
    }
}

/** The alternate icon names the asset catalog compiler wrote into Info.plist (CFBundleAlternateIcons). */
private fun bundledAlternateIcons(): Set<String> {
    val icons = NSBundle.mainBundle.infoDictionary?.get("CFBundleIcons") as? Map<*, *> ?: return emptySet()
    val alternates = icons["CFBundleAlternateIcons"] as? Map<*, *> ?: return emptySet()
    return alternates.keys.filterIsInstance<String>().toSet()
}
