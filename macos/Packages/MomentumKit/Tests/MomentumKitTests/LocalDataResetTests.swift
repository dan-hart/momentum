// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import MomentumCore
import Security
import Testing
@testable import MomentumKit

@MainActor @Suite struct LocalDataResetTests {
    @Test(arguments: LocalDataReset.allCases)
    func onlySelectedDataIsResetAndSyncStaysOff(action: LocalDataReset) async throws {
        let directory = TempDir()
        let suite = "momentum-reset-test-\(UUID())"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        let secrets = ResetKeychainAccess()
        let keys = Keychain(service: suite, access: secrets)
        defaults.set("https://cloud.example.invalid", forKey: PrefKey.nextcloudServer)
        defaults.set(true, forKey: PrefKey.completionSound)
        defaults.set(18.0, forKey: PrefKey.contentFontSize)
        let engine = try Engine.openChecked(dir: directory.url.path)
        let state = AppState(engine: engine, defaults: defaults, keychain: keys, services: false)
        let indexer = RecordingIndexer()
        state.indexer = indexer
        state.addTaskForToday("Local task")
        let backup = directory.url.appendingPathComponent("export.json")
        _ = try engine.exportBackup(path: backup.path)
        _ = try engine.importBackup(path: backup.path)
        state.addTaskForToday("Pending task")
        #expect(engine.hasBackupRecovery())
        defaults.set(SyncMethod.nextcloud.rawValue, forKey: PrefKey.syncMethod)
        state.preferencesChanged()

        try await state.resetLocalData(action)

        #expect(state.selectedSyncMethod == .off)
        #expect(state.prefs.syncMethod == .off)
        let cli = try JSONSerialization.jsonObject(with: Data(contentsOf: directory.url.appendingPathComponent("cli-config.json"))) as? [String: Any]
        #expect(cli?["method"] as? String == "off")
        #expect(engine.hasBackupRecovery() == !action.eraseTasks)
        #expect(state.hasBackupRecovery == !action.eraseTasks)
        #expect(engine.allTasks().count == (action.eraseTasks ? 0 : 2))
        #expect(indexer.indexed.last?.count == (action.eraseTasks ? 0 : 2))
        #expect(defaults.bool(forKey: PrefKey.completionSound) == !action.resetSettings)
        #expect(defaults.double(forKey: PrefKey.contentFontSize) == (action.resetSettings ? 13.0 : 18.0))
        #expect(cli?["server"] as? String == (action.resetSettings ? "" : "https://cloud.example.invalid"))
        #expect(Set(secrets.deleted) == (action.resetSettings
            ? ["nextcloud", "encryption", "app-key", "device-cert-der", "device-key-der"] : []))
        #expect(FileManager.default.fileExists(atPath: backup.path))

        let reopened = try Engine.openChecked(dir: directory.url.path)
        let restarted = AppState(engine: reopened, defaults: defaults, keychain: keys, services: false)
        #expect(restarted.prefs.syncMethod == .off)
        #expect(reopened.allTasks().count == (action.eraseTasks ? 0 : 2))
        #expect(reopened.hasBackupRecovery() == !action.eraseTasks)
    }

    @Test func resetDisablesSyncBeforeWaitingForNextcloudToFinish() async throws {
        let h = Harness(demo: false)
        h.state.addTaskForToday("Wait for transport")
        h.defaults.set(SyncMethod.nextcloud.rawValue, forKey: PrefKey.syncMethod)
        h.state.preferencesChanged()

        let release = DispatchSemaphore(value: 0)
        let exchange = h.state.runNextcloud { _ in
            _ = release.wait(timeout: .now() + .seconds(3))
            return SyncReport(downloaded: false, uploaded: false, opsUploaded: 0)
        }
        let reset = Task { try await h.state.resetLocalData(.deleteTasks) }
        for _ in 0..<100 where !h.state.isResettingLocalData {
            try await Task.sleep(for: .milliseconds(5))
        }

        #expect(h.state.isResettingLocalData)
        #expect(h.state.prefs.syncMethod == .off)
        #expect(h.engine.allTasks().map(\.title) == ["Wait for transport"])
        release.signal()
        await exchange.value
        try await reset.value
        #expect(h.engine.allTasks().isEmpty)
    }

    @Test func credentialFailureKeepsTasksAndLeavesSyncOff() async throws {
        let directory = TempDir()
        let suite = "momentum-reset-test-\(UUID())"
        let defaults = try #require(UserDefaults(suiteName: suite))
        defer { defaults.removePersistentDomain(forName: suite) }
        let engine = try Engine.openChecked(dir: directory.url.path)
        let secrets = ResetKeychainAccess(deleteStatus: errSecAuthFailed)
        let state = AppState(engine: engine, defaults: defaults,
                             keychain: Keychain(service: suite, access: secrets), services: false)
        defaults.set(true, forKey: PrefKey.completionSound)
        state.addTaskForToday("Keep on failure")
        defaults.set(SyncMethod.nextcloud.rawValue, forKey: PrefKey.syncMethod)
        state.preferencesChanged()

        await #expect(throws: KeychainFailure.status(errSecAuthFailed)) {
            try await state.resetLocalData(.eraseAll)
        }

        #expect(state.prefs.syncMethod == .off)
        #expect(state.selectedSyncMethod == .off)
        #expect(engine.allTasks().map(\.title) == ["Keep on failure"])
        #expect(defaults.bool(forKey: PrefKey.completionSound))
        #expect(!state.isResettingLocalData)
    }
}

private final class ResetKeychainAccess: KeychainAccess, @unchecked Sendable {
    let deleteStatus: OSStatus
    private(set) var deleted: [String] = []

    init(deleteStatus: OSStatus = errSecSuccess) { self.deleteStatus = deleteStatus }

    func copy(_ query: [String: Any]) -> (OSStatus, Data?) { (errSecItemNotFound, nil) }
    func update(_ query: [String: Any], _ attributes: [String: Any]) -> OSStatus { errSecItemNotFound }
    func add(_ query: [String: Any]) -> OSStatus { errSecParam }
    func delete(_ query: [String: Any]) -> OSStatus {
        if let account = query[kSecAttrAccount as String] as? String { deleted.append(account) }
        return deleteStatus
    }
}
