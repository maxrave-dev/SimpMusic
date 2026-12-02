import SwiftUI
import ComposeApp

final class AppDelegate: NSObject, UIApplicationDelegate {
    func application(_ application: UIApplication,
                     didFinishLaunchingWithOptions launchOptions: [UIApplication.LaunchOptionsKey: Any]? = nil) -> Bool {
        GoogleCastBridge.setUp()
        return true
    }

    func application(_ application: UIApplication,
                     handleEventsForBackgroundURLSession identifier: String,
                     completionHandler: @escaping () -> Void) {
        IosAppHooksKt.iosHandleBackgroundSessionEvents(identifier: identifier, completion: completionHandler)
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
            ComposeRoot().ignoresSafeArea()
                .onOpenURL { IosDeepLinksKt.handleIosUrl(url: $0.absoluteString) }
        }
        .onChange(of: scenePhase) { phase in
            if phase == .active { IosAppHooksKt.iosAppDidBecomeActive() }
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
