// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
import AppKit
import MomentumCore
import MomentumKit
import SwiftUI

@main
struct MomentumApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate
    @State private var state: AppState

    init() {
        // Distribution acceptance: dyld has loaded Sparkle, but no preferences,
        // task stores, background services or permission requests have started.
        if CommandLine.arguments.contains("--verify-release-launch") {
            print("Momentum release launch verified")
            exit(EXIT_SUCCESS)
        }
        #if !MOMENTUM_TESTFLIGHT
        Preferences.migrateLegacyDomain()
        #endif
        Preferences.register()
        Preferences.migrateSyncMethod()
        let engine: Engine
        let isDemo = ProcessInfo.processInfo.environment["MOMENTUM_DEMO"] != nil
        if isDemo {
            #if DEBUG
            // Deterministic design previews without changing the Mac's appearance.
            switch ProcessInfo.processInfo.environment["MOMENTUM_PREVIEW_APPEARANCE"] {
            case "light": NSApplication.shared.appearance = NSAppearance(named: .aqua)
            case "dark": NSApplication.shared.appearance = NSAppearance(named: .darkAqua)
            default: break
            }
            #endif
            // Screenshots and a first look: sample data in a temporary directory.
            let dir = FileManager.default.temporaryDirectory.appendingPathComponent("momentum-demo")
            engine = Engine.demo(dir: dir.path)
        } else {
            engine = Self.openStore()
        }
        // The services wait for the delegate to attach notifications and Spotlight.
        #if MOMENTUM_TESTFLIGHT
        let keychain = Keychain(service: "momentum-testflight")
        #else
        let keychain = Keychain()
        #endif
        let s = AppState(engine: engine, keychain: keychain, services: false, isDemo: isDemo,
                         remindersSource: isDemo ? nil : EventKitRemindersSource())
        _state = State(initialValue: s)
        AppDelegate.shared = s
    }

    private static var storeDirectory: URL {
        #if MOMENTUM_TESTFLIGHT
        URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
            .appendingPathComponent("Library/Application Support/momentum-testflight", isDirectory: true)
        #else
        DataDirectory.url
        #endif
    }

    /// Never construct a writable empty app state after a recovery failure.
    private static func openStore() -> Engine {
        while true {
            do { return try Engine.openChecked(dir: storeDirectory.path) }
            catch {
                let alert = NSAlert()
                alert.alertStyle = .critical
                alert.messageText = String(localized: "Data Unavailable")
                alert.informativeText = String(localized: "Momentum couldn’t safely open its data. Existing files have been preserved.")
                    + "\n\n" + String(describing: error)
                alert.addButton(withTitle: String(localized: "Try Again"))
                alert.addButton(withTitle: String(localized: "Quit"))
                if alert.runModal() != .alertFirstButtonReturn { exit(EXIT_FAILURE) }
            }
        }
    }

    var body: some Scene {
        // A `Window`, not a `WindowGroup`: there is exactly one main window. Reopening from
        // the Dock, `openWindow`, and state restoration all resolve to this one instance,
        // so nothing can present a second copy of it.
        Window(Text(verbatim: "Momentum"), id: "main") {
            ContentView()
                .disabled(state.isResettingLocalData)
                .environment(state)
                .momentumTypography()
                .frame(minWidth: 680, minHeight: 440)
        }
        .defaultSize(width: 1000, height: 700)
        .commands {
            MomentumCommands(state: state)
            // View › Customize Toolbar…, for the identified items in ContentView's toolbar.
            ToolbarCommands()
        }

        Window(String(localized: "Add Task"), id: "quick-add") {
            QuickAddWindow()
                .disabled(state.isResettingLocalData)
                .environment(state)
                .momentumTypography()
        }
        .windowResizability(.contentSize)
        .defaultPosition(.center)

        Settings {
            SettingsView()
                .environment(state)
                .momentumTypography()
        }

        MenuBarExtra(isInserted: Binding(
            get: { state.prefs.showInMenuBar },
            set: { UserDefaults.standard.set($0, forKey: PrefKey.showInMenuBar) }
        )) {
            MenuBarView()
                .environment(state)
                .momentumTypography()
        } label: {
            // The count is the point of the item; the icon alone when there is nothing left.
            Label(state.todayOpenCount == 0 ? "" : "\(state.todayOpenCount)",
                  systemImage: "checkmark.circle")
        }
    }
}
