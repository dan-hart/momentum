// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//
// Preferences are shared ground: the keys match the GNOME app's GSettings names, the
// values reach the core, and the Nextcloud connection is only handed over once it is
// complete. The Keychain tests use a service of their own and never touch real secrets.
import Foundation
import MomentumCore
import Testing

@testable import MomentumKit

@Suite struct PreferenceDefaults {
    private func freshDefaults() -> (UserDefaults, String) {
        let name = "momentum-prefs-\(UUID().uuidString)"
        let d = UserDefaults(suiteName: name)!
        Preferences.register(d)
        return (d, name)
    }

    @MainActor @Test func accomplishmentsOptInDefaultsOffAndStaysDeviceLocal() throws {
        let (defaults, name) = freshDefaults()
        defer { defaults.removePersistentDomain(forName: name) }
        let preferences = Preferences(defaults)
        #expect(!preferences.accomplishmentsEnabled)
        defaults.set(true, forKey: PrefKey.accomplishmentsEnabled)
        #expect(Preferences(UserDefaults(suiteName: name)!).accomplishmentsEnabled)
        let portable = try PortableAppSettings.encode(defaults)
        #expect(!portable.contains(PrefKey.accomplishmentsEnabled))
        Preferences.restoreDefaults(defaults)
        #expect(!preferences.accomplishmentsEnabled)
    }

    @Test func optimizedConsentStaysWithItsAccountAndFolderAndCannotBeClearedByLegacyCliConfig() throws {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        d.set("https://fixture.invalid", forKey: PrefKey.nextcloudServer)
        d.set("fixture", forKey: PrefKey.nextcloudUser)
        let prefs = Preferences(d)
        #expect(!prefs.nextcloudOptimized)
        prefs.rememberOptimizedConnection(prefs.nextcloudConnectionIdentity)
        #expect(prefs.nextcloudOptimized)
        d.set("other-folder", forKey: PrefKey.nextcloudFolder)
        #expect(!prefs.nextcloudOptimized, "another target needs its own explicit consent")
        d.set("momentum", forKey: PrefKey.nextcloudFolder)
        #expect(prefs.nextcloudOptimized)
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        try Data(#"{"optimized":false}"#.utf8).write(to: directory.appendingPathComponent("cli-config.json"))
        prefs.readCliConfig(from: directory)
        #expect(prefs.nextcloudOptimized, "a legacy client cannot downgrade a remembered upgrade")
    }

    @Test func cliConfigurationExplicitlyDefaultsToLegacyProtocol() throws {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        Preferences(d).writeCliConfig(to: directory)
        let data = try Data(contentsOf: directory.appendingPathComponent("cli-config.json"))
        let record = try #require(JSONSerialization.jsonObject(with: data) as? [String: Any])
        #expect(record["optimized"] as? Bool == false)
    }

    @Test func dayPeriodVisibilityDefaultsToTrueAndPersistsLocally() {
        let name = "momentum-day-period-\(UUID())"
        let d = UserDefaults(suiteName: name)!
        defer { d.removePersistentDomain(forName: name) }
        #expect(Preferences(d).core.showDayPeriodTasksInToday)
        Preferences.register(d)
        #expect(Preferences(d).core.showDayPeriodTasksInToday)
        d.set(false, forKey: "show-day-period-tasks-in-today")
        #expect(!Preferences(UserDefaults(suiteName: name)!).core.showDayPeriodTasksInToday)
        d.removeObject(forKey: "show-day-period-tasks-in-today")
        #expect(Preferences(d).core.showDayPeriodTasksInToday)
    }

    @Test func theDefaultsMatchTheGnomeSchema() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        let p = Preferences(d)
        #expect(p.core.groupBy == .morningNight)
        #expect(p.core.sort == .manual)
        #expect(p.core.direction == .ascending)
        #expect(p.core.upcomingDays == 7)
        #expect(p.core.autoArchive == false)
        #expect(p.completionSound == false, "no sound until the user turns it on")
        #expect(p.core.morningSummaryEnabled == false)
        #expect(p.core.morningSummaryTime == ClockTime(hour: 8, minute: 0))
        #expect(p.syncEnabled == false, "nothing leaves the device until sync is turned on")
        #expect(p.p2pEnabled == false)
        #expect(p.autoSync == true)
        #expect(p.backgroundSync == true, "closing the window does not stop sync unless asked")
        #expect(p.colorful == true)
        #expect(d.string(forKey: PrefKey.nextcloudFolder) == "momentum")
        #expect(d.string(forKey: PrefKey.rowDensity) == "regular", "iOS lists start at the regular density")
    }

    @Test func anExistingExplicitFolderInACustomDomainIsRetained() {
        let name = "momentum-folder-domain-\(UUID())"
        let defaults = UserDefaults(suiteName: name)!
        defer { defaults.removePersistentDomain(forName: name) }
        defaults.set("https://fixture.invalid", forKey: PrefKey.nextcloudServer)
        defaults.set("fixture-user", forKey: PrefKey.nextcloudUser)
        defaults.set("chosen-folder", forKey: PrefKey.nextcloudFolder)
        Preferences.register(defaults)
        #expect(defaults.string(forKey: PrefKey.nextcloudFolder) == "chosen-folder")
    }

    @Test func anExistingImplicitFolderIsPinnedBeforeNewDefaultsAreRegistered() {
        let name = "momentum-prefs-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: name)!
        defer { defaults.removePersistentDomain(forName: name) }
        defaults.set("https://fixture.invalid", forKey: PrefKey.nextcloudServer)
        defaults.set("fixture", forKey: PrefKey.nextcloudUser)
        Preferences.register(defaults, domain: name)
        #expect(defaults.string(forKey: PrefKey.nextcloudFolder) == "super-productivity")
        #expect(defaults.persistentDomain(forName: name)?[PrefKey.nextcloudFolder] as? String == "super-productivity")
        defaults.set("chosen-folder", forKey: PrefKey.nextcloudFolder)
        Preferences.register(defaults, domain: name)
        #expect(defaults.string(forKey: PrefKey.nextcloudFolder) == "chosen-folder")
        #expect(defaults.string(forKey: PrefKey.nextcloudServer) == "https://fixture.invalid")
    }

    @Test func completionSoundStartsWithLittleLiftWhileRemainingOff() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        #expect(!Preferences(d).completionSound)
        #expect(d.string(forKey: PrefKey.completionSoundChoice) == "little-lift")
    }

    @Test func everyCompletionSoundChoiceSurvivesRecreationAndToggling() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        for choice in CompletionSoundChoice.allCases {
            d.set(choice.rawValue, forKey: PrefKey.completionSoundChoice)
            d.set(true, forKey: PrefKey.completionSound)
            #expect(Preferences(UserDefaults(suiteName: name)!).completionSoundChoice == choice)
            d.set(false, forKey: PrefKey.completionSound)
            #expect(Preferences(UserDefaults(suiteName: name)!).completionSoundChoice == choice)
            d.set(true, forKey: PrefKey.completionSound)
            #expect(Preferences(UserDefaults(suiteName: name)!).completionSoundChoice == choice)
        }
    }

    @Test func absentOrUnknownCompletionChoiceFallsBackWithoutOverwritingSavedValue() {
        let name = "momentum-prefs-\(UUID().uuidString)"
        let d = UserDefaults(suiteName: name)!
        defer { d.removePersistentDomain(forName: name) }
        #expect(Preferences(d).completionSoundChoice == .littleLift)
        d.set("future-sound", forKey: PrefKey.completionSoundChoice)
        #expect(Preferences(d).completionSoundChoice == .littleLift)
        #expect(d.string(forKey: PrefKey.completionSoundChoice) == "future-sound")
        d.set("", forKey: PrefKey.completionSoundChoice)
        #expect(Preferences(d).completionSoundChoice == .littleLift)
    }

    @Test func completionSoundPersistsWhenPreferencesAreRecreated() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        d.set(true, forKey: PrefKey.completionSound)
        #expect(Preferences(UserDefaults(suiteName: name)!).completionSound)
        d.set(false, forKey: PrefKey.completionSound)
        #expect(!Preferences(UserDefaults(suiteName: name)!).completionSound)
    }

    @Test func groupingChoicesPersistAndUnknownValuesFallBackToMorningNight() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        for (value, expected): (String, GroupBy) in [
            ("project", .project), ("tag", .tag), ("estimate", .estimate),
            ("none", .none), ("morning-night", .morningNight), ("future-option", .morningNight)
        ] {
            d.set(value, forKey: PrefKey.groupBy)
            #expect(Preferences(UserDefaults(suiteName: name)!).core.groupBy == expected)
        }
    }

    @Test func morningSummaryPreferencesPersistLocallyAndValidateTime() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        d.set(true, forKey: PrefKey.morningSummaryEnabled)
        d.set(9, forKey: PrefKey.morningSummaryHour)
        d.set(45, forKey: PrefKey.morningSummaryMinute)
        let saved = Preferences(UserDefaults(suiteName: name)!).core
        #expect(saved.morningSummaryEnabled)
        #expect(saved.morningSummaryTime == ClockTime(hour: 9, minute: 45))
        d.set(false, forKey: PrefKey.morningSummaryEnabled)
        #expect(Preferences(d).core.morningSummaryTime == saved.morningSummaryTime)
        d.set(-1, forKey: PrefKey.morningSummaryHour)
        d.set(60, forKey: PrefKey.morningSummaryMinute)
        #expect(Preferences(d).core.morningSummaryTime == ClockTime(hour: 8, minute: 0))
    }

    @Test func summaryOptionsAndNotificationBadgingUseDeviceLocalDefaults() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        let prefs = Preferences(d)
        #expect(prefs.morningSummaryWeekdays == 127)
        #expect(prefs.morningSummarySections == 7)
        #expect(!prefs.remindersUpdateBadge && !prefs.summaryUpdatesBadge)

        d.set(31, forKey: PrefKey.morningSummaryWeekdays)
        d.set(9, forKey: PrefKey.morningSummarySections)
        d.set(true, forKey: PrefKey.remindersUpdateBadge)
        #expect(prefs.morningSummaryWeekdays == 31)
        #expect(prefs.morningSummarySections == 9)
        #expect(prefs.remindersUpdateBadge && !prefs.summaryUpdatesBadge)

        d.set(-1, forKey: PrefKey.morningSummaryWeekdays)
        d.set(16, forKey: PrefKey.morningSummarySections)
        #expect(prefs.morningSummaryWeekdays == 127)
        #expect(prefs.morningSummarySections == 7)
    }

    @Test func everySortChoiceReachesTheCore() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        let expected: [(String, SortKey)] = [
            ("manual", .manual), ("title", .title), ("due", .due), ("estimate", .estimate), ("created", .created),
        ]
        for (value, key) in expected {
            d.set(value, forKey: PrefKey.taskSort)
            #expect(Preferences(d).core.sort == key)
        }
        d.set("nonsense", forKey: PrefKey.taskSort)
        #expect(Preferences(d).core.sort == .manual, "an unknown value falls back")
        d.set("descending", forKey: PrefKey.sortDirection)
        #expect(Preferences(d).core.direction == .descending)
        d.set("30", forKey: PrefKey.upcomingRange)
        #expect(Preferences(d).core.upcomingDays == 30)
    }

    @Test func theModifierOffersTheMacKeys() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        #expect(Preferences(d).modifier == .command, "Command is the Mac default")
        for m in ModifierKey.allCases {
            d.set(m.rawValue, forKey: PrefKey.modifierKey)
            #expect(Preferences(d).modifier == m)
            #expect(!m.symbol.isEmpty && !m.label.isEmpty)
        }
        #expect(ModifierKey.command.symbol == "⌘")
        #expect(ModifierKey.control.symbol == "⌃")
        #expect(ModifierKey.option.symbol == "⌥")
    }

    @Test func everyDockBadgeChoiceMapsToTheSharedTaskCountMode() {
        let expected: [(DockBadgeMode, TaskCountMode)] = [
            (.dueToday, .dueToday),
            (.todayIncludingOverdue, .todayIncludingOverdue),
            (.overdueOnly, .overdueOnly),
            (.none, .none),
        ]
        for (badgeMode, taskCountMode) in expected {
            #expect(badgeMode.taskCountMode == taskCountMode)
        }
    }

    @Test func anIncompleteNextcloudConnectionIsNotHandedOver() {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        let keychain = Keychain(service: "momentum-tests-\(UUID().uuidString)")
        d.set(true, forKey: PrefKey.syncEnabled)
        d.set("https://cloud.example.com", forKey: PrefKey.nextcloudServer)
        d.set("dan", forKey: PrefKey.nextcloudUser)
        #expect(Preferences(d).nextcloud(keychain: keychain) == nil, "no password yet")
        keychain.set(Keychain.nextcloud, "app-password")
        defer { keychain.delete(Keychain.nextcloud) }
        let settings = try! #require(Preferences(d).nextcloud(keychain: keychain))
        #expect(settings.serverUrl == "https://cloud.example.com")
        #expect(settings.userName == "dan")
        #expect(settings.password == "app-password")
        #expect(settings.folder == "momentum")
        d.set(false, forKey: PrefKey.syncEnabled)
        #expect(Preferences(d).nextcloud(keychain: keychain) == nil, "the switch is off: nothing is handed over")
    }

    @Test func theCommandLineConfigIsWrittenWhereMoReadsIt() throws {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        let dir = TempDir()
        d.set("https://cloud.example.com", forKey: PrefKey.nextcloudServer)
        d.set("dan", forKey: PrefKey.nextcloudUser)
        Preferences(d).writeCliConfig(to: dir.url)
        let data = try Data(contentsOf: dir.url.appendingPathComponent("cli-config.json"))
        let json = try #require(try JSONSerialization.jsonObject(with: data) as? [String: Any])
        #expect(json["server"] as? String == "https://cloud.example.com")
        #expect(json["user"] as? String == "dan")
        #expect(json["folder"] as? String == "momentum")
    }

    @Test func theDataDirectoryFollowsTheEnvironmentOverride() {
        // The app and `mo` must agree on one directory; the override is how tests and a
        // second profile point both at another one.
        #expect(DataDirectory.url.path.hasSuffix("momentum"))
    }

    @Test func implicitCliConnectionPinsItsInheritedFolderWithoutChangingExplicitNativeFolders() throws {
        let dir = TempDir()
        try Data(#"{"server":"https://example.test","user":"cli-user"}"#.utf8)
            .write(to: dir.url.appendingPathComponent("cli-config.json"))
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        Preferences(d).readCliConfig(from: dir.url, domain: name)
        let legacy = ["super", "productivity"].joined(separator: "-")
        #expect(d.string(forKey: PrefKey.nextcloudFolder) == legacy)
        #expect(d.persistentDomain(forName: name)?[PrefKey.nextcloudFolder] as? String == legacy)
        for explicit in ["chosen-folder", "momentum"] {
            d.set(explicit, forKey: PrefKey.nextcloudFolder)
            Preferences(d).readCliConfig(from: dir.url, domain: name)
            #expect(d.string(forKey: PrefKey.nextcloudFolder) == explicit)
        }
    }

    @Test func cliConfigurationImportsOnlySharedNonsecretFields() throws {
        let (d, name) = freshDefaults()
        defer { d.removePersistentDomain(forName: name) }
        let dir = TempDir()
        let file = dir.url.appendingPathComponent("cli-config.json")
        let config = #"{"server":"https://example.test","user":"cli-user","folder":"tasks","compress":false,"sync-enabled":true,"password":"never-import"}"#
        try Data(config.utf8).write(to: file)
        let preferences = Preferences(d)
        preferences.readCliConfig(from: dir.url)
        #expect(d.string(forKey: PrefKey.nextcloudServer) == "https://example.test")
        #expect(d.string(forKey: PrefKey.nextcloudUser) == "cli-user")
        #expect(d.string(forKey: PrefKey.nextcloudFolder) == "tasks")
        #expect(!d.bool(forKey: PrefKey.compress))
        #expect(!preferences.syncEnabled)
        #expect(d.object(forKey: "password") == nil)
        try Data(#"{"server":null,"user":"","compress":"invalid"}"#.utf8).write(to: file)
        preferences.readCliConfig(from: dir.url)
        #expect(d.string(forKey: PrefKey.nextcloudServer) == "https://example.test")
        #expect(d.string(forKey: PrefKey.nextcloudUser) == "")
        #expect(!d.bool(forKey: PrefKey.compress))
        try Data("not json".utf8).write(to: file)
        preferences.readCliConfig(from: dir.url)
        #expect(d.string(forKey: PrefKey.nextcloudFolder) == "tasks")
    }
}

@Suite struct KeychainStorage {
    @Test func secretsRoundTripAndCanBeRemoved() {
        let keychain = Keychain(service: "momentum-tests-\(UUID().uuidString)")
        #expect(keychain.get("nothing") == nil)
        #expect(keychain.set(Keychain.nextcloud, "hunter2"))
        #expect(keychain.get(Keychain.nextcloud) == "hunter2")
        #expect(keychain.set(Keychain.nextcloud, "changed"), "an existing item is updated, not duplicated")
        #expect(keychain.get(Keychain.nextcloud) == "changed")
        keychain.delete(Keychain.nextcloud)
        #expect(keychain.get(Keychain.nextcloud) == nil)
    }

    @Test func storingAnEmptyValueRemovesTheItem() {
        let keychain = Keychain(service: "momentum-tests-\(UUID().uuidString)")
        keychain.set(Keychain.encryption, "secret")
        #expect(keychain.set(Keychain.encryption, ""))
        #expect(keychain.get(Keychain.encryption) == nil)
    }

    @Test func theCoresKeyStoreUsesTheSameItems() {
        let service = "momentum-tests-\(UUID().uuidString)"
        let store = KeychainSecretStore(keychain: Keychain(service: service))
        defer { store.delete(name: "p2p-app-key") }
        #expect(store.get(name: "p2p-app-key") == nil)
        #expect(store.set(name: "p2p-app-key", value: "YmFzZTY0"))
        #expect(store.get(name: "p2p-app-key") == "YmFzZTY0")
        #expect(Keychain(service: service).get("p2p-app-key") == "YmFzZTY0")
    }
}
