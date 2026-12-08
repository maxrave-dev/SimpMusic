package com.maxrave.simpmusic.ios

import platform.UIKit.UIViewController

// The framework's exported surface (see build.gradle.kts): each file keeps the name of its composeApp
// counterpart, so Swift still calls MainViewControllerKt, IosAppHooksKt, IosDeepLinksKt and the rest.

fun MainViewController(): UIViewController = com.maxrave.simpmusic.MainViewController()
