// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//
// Non-secret preferences in UserDefaults, under the same key names the GNOME app uses
// in GSettings, so the two configurations read alike. Secrets go to the Keychain.
import Foundation
import MomentumCore
import SwiftUI

public enum PrefKey {
    public static let syncMethod = "sync-method"
    public static let nextcloudServer = "nextcloud-server"
    public static let nextcloudUser = "nextcloud-user"
    public static let nextcloudFolder = "nextcloud-folder"
    public static let autoSync = "auto-sync"
    /// Automatic sync may run while the app has no window on screen.
    public static let backgroundSync = "background-sync"
    public static let compress = "compress"
    public static let nextcloudOptimizedConnections = "nextcloud-optimized-connections"
    public static let syncEnabled = "sync-enabled"
    public static let projectsCollapsed = "projects-collapsed"
    public static let tagsCollapsed = "tags-collapsed"
    public static let groupBy = "group-by"
    public static let showDayPeriodTasksInToday = "show-day-period-tasks-in-today"
    public static let taskSort = "task-sort"
    public static let sortDirection = "sort-direction"
    public static let upcomingRange = "upcoming-range"
    public static let colorfulLabels = "colorful-labels"
    public static let runInBackground = "run-in-background"
    public static let showInMenuBar = "show-in-menu-bar"
    public static let modifierKey = "modifier-key"
    public static let autoArchive = "auto-archive"
    /// Play the bundled chime when a change completes tasks. Off by default on every platform.
    public static let completionSound = "completion-sound"
    public static let accomplishmentsEnabled = "accomplishments-enabled"
    public static let dynamicEmptyMessages = "dynamic-empty-messages"
    public static let completionSoundVolume = "completion-sound-volume"
    public static let completionSoundChoice = "completion-sound-choice"
    public static let morningSummaryEnabled = "morning-summary-enabled"
    public static let morningSummaryHour = "morning-summary-hour"
    public static let morningSummaryMinute = "morning-summary-minute"
    public static let morningSummaryWeekdays = "morning-summary-weekdays"
    public static let morningSummarySections = "morning-summary-sections"
    public static let remindersUpdateBadge = "reminders-update-badge"
    public static let summaryUpdatesBadge = "summary-updates-badge"
    public static let p2pEnabled = "p2p-enabled"
    public static let sidebarVisible = "sidebar-visible"
    /// Portable list density: "regular" or "compact".
    public static let rowDensity = "row-density"
    // Mac-only presentation preferences; never written to the shared task store.
    public static let dockBadgeMode = "dock-badge-mode"
    public static let appFontName = "app-font-name"
    public static let contentFontSize = "content-font-size"
    public static let interfaceFontSize = "interface-font-size"
}

/// Only one transport owns sync. Add future services here rather than separate switches.
public enum SyncMethod: String, CaseIterable, Identifiable {
    case off, nextcloud, libresync
    public var id: String { rawValue }
    public var label: String {
        switch self {
        case .off: String(localized: "Off", bundle: .module)
        case .nextcloud: "Nextcloud"
        case .libresync: "LibreSync"
        }
    }
}

public enum DockBadgeMode: String, CaseIterable, Identifiable, Sendable {
    case dueToday, todayIncludingOverdue, none
    case overdueOnly = "overdue-only"
    public var id: String { rawValue }

    public var label: String {
        switch self {
        case .dueToday: String(localized: "Due or scheduled today", bundle: .module)
        case .todayIncludingOverdue: String(localized: "Today, including overdue", bundle: .module)
        case .none: String(localized: "Off", bundle: .module)
        case .overdueOnly: String(localized: "Overdue only", bundle: .module)
        }
    }

    public var taskCountMode: TaskCountMode {
        switch self {
        case .dueToday: .dueToday
        case .todayIncludingOverdue: .todayIncludingOverdue
        case .none: .none
        case .overdueOnly: .overdueOnly
        }
    }
}

public enum ModifierKey: String, CaseIterable, Identifiable {
    case command, control, option
    public var id: String { rawValue }

    public var label: String {
        switch self {
        case .command: return String(localized: "Command", bundle: .module)
        case .control: return String(localized: "Control", bundle: .module)
        case .option: return String(localized: "Option", bundle: .module)
        }
    }
    /// The symbol shown in hints: "⌘", "⌃", "⌥".
    public var symbol: String {
        switch self {
        case .command: return "⌘"
        case .control: return "⌃"
        case .option: return "⌥"
        }
    }
    public var modifiers: EventModifiers {
        switch self {
        case .command: return .command
        case .control: return .control
        case .option: return .option
        }
    }
}

/// Typed access to the defaults, with the same defaults as the GSettings schema.
public struct Preferences {
    // Compatibility only: older connections inherited this unstored folder.
    private static let inheritedNextcloudFolder = "super-productivity"

    /// Bundle-ID changes move UserDefaults to a new domain. Copy once, preserving
    /// any choices already made in the new app and leaving the old domain untouched.
    public static func migrateLegacyDomain(
        _ defaults: UserDefaults = .standard,
        from legacyDomain: String = "io.github.dan_hart.Momentum",
        to targetDomain: String = "com.codedbydan.Momentum"
    ) {
        let marker = "legacy-bundle-preferences-migrated"
        var current = defaults.persistentDomain(forName: targetDomain) ?? [:]
        guard current[marker] as? Bool != true else { return }
        for (key, value) in defaults.persistentDomain(forName: legacyDomain) ?? [:] where current[key] == nil {
            current[key] = value
        }
        current[marker] = true
        defaults.setPersistentDomain(current, forName: targetDomain)
    }

    public static func register(_ defaults: UserDefaults = .standard,
                                domain: String? = nil) {
        // Older configured desktop connections could rely on an unstored folder
        // default. Pin it once before introducing the new-connection default.
        let marker = "nextcloud-folder-default-pinned"
        let knownDomain = domain ?? (defaults === UserDefaults.standard
            ? Bundle.main.bundleIdentifier ?? "com.codedbydan.Momentum" : nil)
        let stored = knownDomain.flatMap { defaults.persistentDomain(forName: $0) } ?? [:]
        if !defaults.bool(forKey: marker) {
            let configured = !(defaults.string(forKey: PrefKey.nextcloudServer) ?? "").isEmpty
                && !(defaults.string(forKey: PrefKey.nextcloudUser) ?? "").isEmpty
            if configured, stored[PrefKey.nextcloudFolder] == nil {
                // A caller can provide a custom UserDefaults suite without its
                // domain name. Preserve its explicit/effective folder too.
                let effective = knownDomain == nil ? defaults.string(forKey: PrefKey.nextcloudFolder) : nil
                defaults.set(effective ?? inheritedNextcloudFolder, forKey: PrefKey.nextcloudFolder)
            }
            defaults.set(true, forKey: marker)
        }
        defaults.register(defaults: registeredValues)
    }

    private static var registeredValues: [String: Any] {
        [
            PrefKey.nextcloudFolder: "momentum",
            PrefKey.autoSync: true,
            PrefKey.backgroundSync: true,
            PrefKey.compress: false,
            PrefKey.syncEnabled: false,
            PrefKey.groupBy: "morning-night",
            PrefKey.showDayPeriodTasksInToday: true,
            PrefKey.taskSort: "manual",
            PrefKey.sortDirection: "ascending",
            PrefKey.upcomingRange: "7",
            PrefKey.colorfulLabels: true,
            PrefKey.runInBackground: false,
            PrefKey.showInMenuBar: false,
            PrefKey.dockBadgeMode: DockBadgeMode.dueToday.rawValue,
            PrefKey.modifierKey: "command",
            PrefKey.autoArchive: false,
            PrefKey.dynamicEmptyMessages: true,
            PrefKey.accomplishmentsEnabled: false,
            PrefKey.completionSoundVolume: 0.35,
            PrefKey.completionSound: false,
            PrefKey.completionSoundChoice: CompletionSoundChoice.defaultChoice.rawValue,
            PrefKey.morningSummaryEnabled: false,
            PrefKey.morningSummaryHour: 8,
            PrefKey.morningSummaryMinute: 0,
            PrefKey.morningSummaryWeekdays: 127,
            PrefKey.morningSummarySections: 7,
            PrefKey.remindersUpdateBadge: false,
            PrefKey.summaryUpdatesBadge: false,
            PrefKey.p2pEnabled: false,
            PrefKey.sidebarVisible: true,
            PrefKey.rowDensity: "regular",
            PrefKey.appFontName: "",
            PrefKey.contentFontSize: 13.0,
            PrefKey.interfaceFontSize: 13.0,
        ]
    }

    /// Clear Momentum's app settings while retaining the explicit Off selection
    /// and the migration markers that prevent old settings from returning.
    public static func restoreDefaults(_ defaults: UserDefaults) {
        for key in Array(registeredValues.keys) + [
            PrefKey.nextcloudServer, PrefKey.nextcloudUser, PrefKey.nextcloudOptimizedConnections,
            PrefKey.projectsCollapsed, PrefKey.tagsCollapsed,
        ] {
            defaults.removeObject(forKey: key)
        }
        defaults.set(SyncMethod.off.rawValue, forKey: PrefKey.syncMethod)
    }

    public let defaults: UserDefaults
    public init(_ defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    public var modifier: ModifierKey {
        ModifierKey(rawValue: defaults.string(forKey: PrefKey.modifierKey) ?? "command") ?? .command
    }
    public var syncMethod: SyncMethod {
        if let selected = defaults.string(forKey: PrefKey.syncMethod) {
            return SyncMethod(rawValue: selected) ?? .off
        }
        // Existing linked-device users keep their selected transport when both old switches were on.
        if defaults.bool(forKey: PrefKey.p2pEnabled) { return .libresync }
        return defaults.bool(forKey: PrefKey.syncEnabled) ? .nextcloud : .off
    }
    public static func migrateSyncMethod(_ defaults: UserDefaults = .standard) {
        guard defaults.string(forKey: PrefKey.syncMethod) == nil else { return }
        defaults.set(Preferences(defaults).syncMethod.rawValue, forKey: PrefKey.syncMethod)
    }
    public var syncEnabled: Bool { syncMethod == .nextcloud }
    public var autoSync: Bool { defaults.bool(forKey: PrefKey.autoSync) }
    /// Whether automatic sync keeps running while no window is showing.
    public var backgroundSync: Bool { defaults.bool(forKey: PrefKey.backgroundSync) }
    public var p2pEnabled: Bool { syncMethod == .libresync }
    public var colorful: Bool { defaults.bool(forKey: PrefKey.colorfulLabels) }
    public var accomplishmentsEnabled: Bool { defaults.bool(forKey: PrefKey.accomplishmentsEnabled) }
    public var completionSound: Bool { defaults.bool(forKey: PrefKey.completionSound) }
    public var completionSoundChoice: CompletionSoundChoice {
        CompletionSoundChoice.resolve(defaults.string(forKey: PrefKey.completionSoundChoice))
    }
    public var runInBackground: Bool { defaults.bool(forKey: PrefKey.runInBackground) }
    public var showInMenuBar: Bool { defaults.bool(forKey: PrefKey.showInMenuBar) }
    public var dockBadgeMode: DockBadgeMode {
        DockBadgeMode(rawValue: defaults.string(forKey: PrefKey.dockBadgeMode) ?? "") ?? .dueToday
    }

    public var morningSummaryEnabled: Bool { defaults.bool(forKey: PrefKey.morningSummaryEnabled) }
    public var remindersUpdateBadge: Bool { defaults.bool(forKey: PrefKey.remindersUpdateBadge) }
    public var summaryUpdatesBadge: Bool { defaults.bool(forKey: PrefKey.summaryUpdatesBadge) }
    public var morningSummaryWeekdays: UInt8 {
        Self.summaryMask(defaults.object(forKey: PrefKey.morningSummaryWeekdays) as? Int, validBits: 127, defaultValue: 127)
    }
    public var morningSummarySections: UInt8 {
        Self.summaryMask(defaults.object(forKey: PrefKey.morningSummarySections) as? Int, validBits: 15, defaultValue: 7)
    }
    private static func summaryMask(_ saved: Int?, validBits: UInt8, defaultValue: UInt8) -> UInt8 {
        guard let saved, let mask = UInt8(exactly: saved), mask & ~validBits == 0 else { return defaultValue }
        return mask
    }

    public var morningSummaryTime: ClockTime {
        let hour = defaults.object(forKey: PrefKey.morningSummaryHour) as? Int ?? 8
        let minute = defaults.object(forKey: PrefKey.morningSummaryMinute) as? Int ?? 0
        return ClockTime(hour: UInt32((0...23).contains(hour) ? hour : 8),
                         minute: UInt32((0...59).contains(minute) ? minute : 0))
    }

    public var showDayPeriodTasksInToday: Bool {
        defaults.object(forKey: PrefKey.showDayPeriodTasksInToday) as? Bool ?? true
    }

    /// The preferences the core computes with.
    public var core: MomentumCore.Preferences {
        let group: GroupBy
        switch defaults.string(forKey: PrefKey.groupBy) {
        case "none": group = .none
        case "project": group = .project
        case "tag": group = .tag
        case "estimate": group = .estimate
        default: group = .morningNight
        }
        let sort: SortKey
        switch defaults.string(forKey: PrefKey.taskSort) ?? "manual" {
        case "title": sort = .title
        case "due": sort = .due
        case "estimate": sort = .estimate
        case "created": sort = .created
        default: sort = .manual
        }
        let direction: SortDirection = defaults.string(forKey: PrefKey.sortDirection) == "descending" ? .descending : .ascending
        let days = UInt32(defaults.string(forKey: PrefKey.upcomingRange) ?? "7") ?? 7
        return MomentumCore.Preferences(groupBy: group, showDayPeriodTasksInToday: showDayPeriodTasksInToday, sort: sort, direction: direction, upcomingDays: days,
                                        autoArchive: defaults.bool(forKey: PrefKey.autoArchive),
                                        morningSummaryEnabled: morningSummaryEnabled,
                                        morningSummaryTime: morningSummaryTime,
                                        morningSummaryWeekdays: morningSummaryWeekdays,
                                        morningSummarySections: morningSummarySections)
    }

    public var nextcloudConnectionIdentity: String {
        MomentumCore.nextcloudConnectionIdentity(
            serverUrl: defaults.string(forKey: PrefKey.nextcloudServer) ?? "",
            userName: defaults.string(forKey: PrefKey.nextcloudUser) ?? "",
            folder: defaults.string(forKey: PrefKey.nextcloudFolder) ?? "momentum")
    }
    public var nextcloudOptimized: Bool {
        optimizedConnectionIdentities.contains(nextcloudConnectionIdentity)
    }
    public var optimizedConnectionIdentities: [String] {
        guard let data = defaults.string(forKey: PrefKey.nextcloudOptimizedConnections)?.data(using: .utf8),
              let values = try? JSONDecoder().decode([String].self, from: data) else { return [] }
        return values
    }
    /// Consent is device-local and remembered separately for each account/folder.
    public func rememberOptimizedConnection(_ identity: String) {
        var identities = optimizedConnectionIdentities
        guard !identities.contains(identity) else { return }
        identities.append(identity)
        if let data = try? JSONEncoder().encode(identities), let value = String(data: data, encoding: .utf8) {
            defaults.set(value, forKey: PrefKey.nextcloudOptimizedConnections)
        }
    }

    /// Nextcloud settings with secrets from the Keychain; nil while the switch is off or
    /// the connection is incomplete.
    public func nextcloud(keychain: Keychain = Keychain()) -> NextcloudSettings? {
        guard syncEnabled else { return nil }
        let s = NextcloudSettings(
            serverUrl: defaults.string(forKey: PrefKey.nextcloudServer) ?? "",
            userName: defaults.string(forKey: PrefKey.nextcloudUser) ?? "",
            password: keychain.get(Keychain.nextcloud) ?? "",
            folder: defaults.string(forKey: PrefKey.nextcloudFolder) ?? "momentum",
            compress: defaults.bool(forKey: PrefKey.compress),
            encryptionPassword: keychain.get(Keychain.encryption), optimized: nextcloudOptimized)
        let complete = !s.serverUrl.trimmingCharacters(in: .whitespaces).isEmpty
            && !s.userName.trimmingCharacters(in: .whitespaces).isEmpty
            && !s.password.isEmpty
            && !s.folder.trimmingCharacters(in: .whitespaces).isEmpty
        return complete ? s : nil
    }
    public var syncConfigured: Bool { nextcloud() != nil }

    /// Import only shared, non-secret settings. Local switches and credentials stay local.
    public func readCliConfig(from dir: URL, domain: String? = nil) {
        guard let data = try? Data(contentsOf: dir.appendingPathComponent("cli-config.json")),
              let cfg = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else { return }
        let knownDomain = domain ?? (defaults === UserDefaults.standard
            ? Bundle.main.bundleIdentifier ?? "com.codedbydan.Momentum" : nil)
        if cfg["folder"] as? String == nil,
           let server = cfg["server"] as? String, !server.isEmpty,
           let user = cfg["user"] as? String, !user.isEmpty,
           let knownDomain,
           defaults.persistentDomain(forName: knownDomain)?[PrefKey.nextcloudFolder] == nil {
            // Importing a connection must not replace its previous inherited folder
            // with the registered default for newly created connections.
            defaults.set(Self.inheritedNextcloudFolder, forKey: PrefKey.nextcloudFolder)
        }
        for (field, key) in [("server", PrefKey.nextcloudServer), ("user", PrefKey.nextcloudUser),
                             ("folder", PrefKey.nextcloudFolder)] {
            if let value = cfg[field] as? String, defaults.string(forKey: key) != value {
                defaults.set(value, forKey: key)
            }
        }
        if cfg["optimized"] as? Bool == true { rememberOptimizedConnection(nextcloudConnectionIdentity) }
        if let value = cfg["compress"] as? Bool, defaults.bool(forKey: PrefKey.compress) != value {
            defaults.set(value, forKey: PrefKey.compress)
        }
    }

    /// Writes the non-secret Nextcloud settings where the `mo` command line reads them.
    public func writeCliConfig(to dir: URL) {
        try? writeCliConfigChecked(to: dir)
    }

    func writeCliConfigChecked(to dir: URL) throws {
        let cfg: [String: Any] = [
            "method": syncMethod.rawValue,
            "server": defaults.string(forKey: PrefKey.nextcloudServer) ?? "",
            "user": defaults.string(forKey: PrefKey.nextcloudUser) ?? "",
            "folder": defaults.string(forKey: PrefKey.nextcloudFolder) ?? "momentum",
            "compress": defaults.bool(forKey: PrefKey.compress),
            "optimized": nextcloudOptimized,
        ]
        let data = try JSONSerialization.data(withJSONObject: cfg, options: [.prettyPrinted, .sortedKeys])
        let file = dir.appendingPathComponent("cli-config.json")
        if (try? Data(contentsOf: file)) != data { try data.write(to: file, options: .atomic) }
    }
}

/// The app support store directory, shared with `mo` on macOS and sandboxed on iOS.
/// `MOMENTUM_DATA_DIR` overrides it (tests, a second profile).
public enum DataDirectory {
    public static var url: URL {
        if let override = ProcessInfo.processInfo.environment["MOMENTUM_DATA_DIR"], !override.isEmpty {
            return URL(fileURLWithPath: override)
        }
        #if os(macOS)
        let home = FileManager.default.homeDirectoryForCurrentUser
        #else
        let home = URL(fileURLWithPath: NSHomeDirectory(), isDirectory: true)
        #endif
        let base = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask).first
            ?? home.appendingPathComponent("Library/Application Support")
        return base.appendingPathComponent("momentum")
    }
}
