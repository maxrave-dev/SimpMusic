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

@file:OptIn(kotlinx.cinterop.ExperimentalForeignApi::class)
package com.maxrave.simpmusic.expect

import platform.CoreGraphics.CGRectMake
import platform.UIKit.*

internal fun activeWindow(): UIWindow? = UIApplication.sharedApplication.connectedScenes
    .filterIsInstance<UIWindowScene>()
    .filter { it.activationState == UISceneActivationStateForegroundActive }
    .flatMap { it.windows.filterIsInstance<UIWindow>() }
    .firstOrNull { it.isKeyWindow() }

internal fun topViewController(): UIViewController? {
    var controller = activeWindow()?.rootViewController ?: return null
    while (true) {
        controller = when {
            controller.presentedViewController != null -> controller.presentedViewController!!
            controller is UINavigationController -> controller.visibleViewController ?: return controller
            controller is UITabBarController -> controller.selectedViewController ?: return controller
            else -> return controller
        }
    }
}

internal fun presentShare(items: List<Any>, title: String): Boolean {
    val presenter = topViewController() ?: return false
    val sheet = UIActivityViewController(items, null)
    sheet.title = title
    sheet.popoverPresentationController?.let {
        it.sourceView = presenter.view
        it.sourceRect = CGRectMake(0.0, 0.0, 1.0, 1.0)
        it.permittedArrowDirections = 0uL
    }
    presenter.presentViewController(sheet, true, null)
    return true
}
