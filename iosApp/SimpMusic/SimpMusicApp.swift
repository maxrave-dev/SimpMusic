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

import SwiftUI
import WebKit
import ComposeApp
// Sentry 9.35.0 is built in Swift 5 mode and declares `SentrySDK.metrics` as a plain `public static var`,
// which Swift 6 rejects as shared mutable state; its metrics API is documented as thread-safe.
@preconcurrency import Sentry

final class AppDelegate: NSObject, UIApplicationDelegate {
    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        GoogleCastBridge.setUp()
        IosAppHooksKt.iosSetMetricsBridge(bridge: SentryMetricsBridge())
        IosAppHooksKt.iosSetWebViewLinkBridge(bridge: InAppWebViewLinkBridge())
        if #available(iOS 26.0, *) {
            NativeChromeBridgeImpl.register()
        }
        return true
    }

    func application(_ application: UIApplication,
                     handleEventsForBackgroundURLSession identifier: String,
                     completionHandler: @escaping () -> Void) {
        // Kotlin keeps it and calls it once its background session has delivered every event, on the main
        // queue (IosDownloads.kt: BackgroundDownloadSession), where UIKit expects it.
        nonisolated(unsafe) let completion = completionHandler
        IosAppHooksKt.iosHandleBackgroundSessionEvents(identifier: identifier, completion: { completion() })
    }
}

/// Usage statistics through Sentry's metrics API, which is Swift-only. Telemetry.kt (common code) decides
/// what is sent and when; Sentry itself is started from Kotlin (MainViewController.kt) before any event goes out.
/// Nonisolated: Telemetry calls it from background threads (flush() blocks off the main thread).
nonisolated final class SentryMetricsBridge: NSObject, MetricsBridge {
    func count(name: String, attributes: [String: String]) {
        SentrySDK.metrics.count(name, value: 1, options: SentryMetricOptions(attributes: attributes))
    }

    func add(name: String, value: Double, attributes: [String: String]) {
        SentrySDK.metrics.distribution(name, value: value, options: SentryMetricOptions(attributes: attributes))
    }

    func flush() {
        SentrySDK.flush(timeout: 2)
    }

    /// Sampled on its own context: Sentry KMP cannot set the tracesSampler Android and Desktop use, and tracing
    /// stays off for everything else, as there.
    func appOpen() {
        let context = TransactionContext(name: "app.open", operation: "app.open", sampled: .yes,
                                         sampleRate: NSNumber(value: 1.0), sampleRand: nil)
        SentrySDK.startTransaction(transactionContext: context).finish()
    }
}

/// Wraps the navigation delegate of the in-app login WebViews (Cookies.ios.kt), see WebViewLinkBridge in
/// IosAppHooks.kt: Kotlin/Native cannot pass WebKit's "allow without trying app links" policy, Swift can.
final class InAppWebViewLinkBridge: NSObject, WebViewLinkBridge {
    func wrap(delegate: any WKNavigationDelegate) -> any WKNavigationDelegate {
        InAppWebViewDelegate(delegate)
    }
}

/// Loads every navigation inside the WebView instead of handing a universal link to an installed app (after
/// Google's sign-in, www.youtube.com/signin opened the YouTube app and left the WebView blank). The value is
/// WebKit's _WKNavigationActionPolicyAllowWithoutTryingAppLink, declared in WKNavigationDelegatePrivate.h as
/// WKNavigationActionPolicyAllow + 2. Every other callback goes to the Kotlin delegate unchanged.
/// Nonisolated: `responds(to:)` and `forwardingTarget(for:)` override NSObject's nonisolated methods.
nonisolated final class InAppWebViewDelegate: NSObject {
    private let inner: any WKNavigationDelegate

    init(_ inner: any WKNavigationDelegate) {
        self.inner = inner
    }

    override func responds(to aSelector: Selector!) -> Bool {
        super.responds(to: aSelector) || inner.responds(to: aSelector)
    }

    override func forwardingTarget(for aSelector: Selector!) -> Any? {
        inner.responds(to: aSelector) ? inner : super.forwardingTarget(for: aSelector)
    }
}

extension InAppWebViewDelegate: WKNavigationDelegate {
    // The SDK declares the handler as main-actor; a plain closure type only "nearly matches" the requirement,
    // and an unmatched method is never exposed to Objective-C, so WebKit would not call it. The explicit
    // selector keeps it exposed either way.
    @objc(webView:decidePolicyForNavigationAction:decisionHandler:)
    @MainActor
    func webView(_ webView: WKWebView, decidePolicyFor navigationAction: WKNavigationAction,
                 decisionHandler: @escaping @MainActor (WKNavigationActionPolicy) -> Void) {
        decisionHandler(WKNavigationActionPolicy(rawValue: WKNavigationActionPolicy.allow.rawValue + 2) ?? .allow)
    }
}

@main
struct SimpMusicApp: App {
    @UIApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate
    @Environment(\.scenePhase) private var scenePhase

    init() {
        IosAppHooksKt.iosAppDidLaunch()
    }

    var body: some Scene {
        WindowGroup {
            ZStack(alignment: .bottom) {
                ComposeRoot().ignoresSafeArea()
                StatusBarTapOverlay().ignoresSafeArea()
                if #available(iOS 26.0, *) {
                    NativeLiquidGlassOverlay(model: NativeChromeModel.shared, progressModel: MiniProgressModel.shared)
                        .ignoresSafeArea(.keyboard, edges: .bottom)
                }
            }
            .onOpenURL { IosDeepLinksKt.handleIosUrl(url: $0.absoluteString) }
        }
        .onChange(of: scenePhase) { phase in
            if phase == .active { IosAppHooksKt.iosAppDidBecomeActive() }
            if phase == .background { IosAppHooksKt.iosAppDidEnterBackground() }
        }
    }
}

struct ComposeRoot: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> UIViewController {
        let controller = MainViewControllerKt.MainViewController()
        #if DEBUG
        let arguments = ProcessInfo.processInfo.arguments
        if let index = arguments.firstIndex(of: "--playback-smoke-test"), index + 1 < arguments.count {
            IosPlaybackSmokeTestKt.startIosPlaybackSmokeTest(url: arguments[index + 1])
        }
        #endif
        // The first activation can come before Koin exists; ask again once it does.
        IosAppHooksKt.iosAppDidBecomeActive()
        return controller
    }
    func updateUIViewController(_ controller: UIViewController, context: Context) {}
}

/// Restores iOS's native "tap the status bar to scroll to top" gesture for Compose screens.
/// Uses UIKit `hitTest` so only taps strictly inside the top status-bar safe area are observed;
/// every touch below the status bar returns `nil` and reaches Compose with zero delay.
struct StatusBarTapOverlay: UIViewRepresentable {
    func makeUIView(context: Context) -> StatusBarTapView {
        StatusBarTapView()
    }

    func updateUIView(_ uiView: StatusBarTapView, context: Context) {}
}

final class StatusBarTapView: UIView {
    override init(frame: CGRect) {
        super.init(frame: frame)
        backgroundColor = .clear
        let tap = UITapGestureRecognizer(target: self, action: #selector(handleTap))
        tap.cancelsTouchesInView = false
        addGestureRecognizer(tap)
    }

    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    override func hitTest(_ point: CGPoint, with event: UIEvent?) -> UIView? {
        let topInset = max(safeAreaInsets.top, window?.safeAreaInsets.top ?? 0)
        guard topInset > 0, point.y >= 0, point.y < topInset, bounds.contains(point) else {
            return nil
        }
        return self
    }

    @objc private func handleTap() {
        IosAppHooksKt.iosNativeScrollToTop()
    }
}
