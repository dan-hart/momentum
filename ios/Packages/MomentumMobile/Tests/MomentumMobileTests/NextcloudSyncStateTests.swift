// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import MomentumCore
import MomentumKit
import Testing
@testable import MomentumMobile

@Suite @MainActor struct NextcloudSyncStateTests {
    @Test func localResetPersistsOffBeforeDrainingAnActiveExchange() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()

        var drained = false
        let reset = Task {
            try await fixture.state.beginLocalReset()
            drained = true
        }
        await fixture.operation.waitUntilCancelled()
        #expect(fixture.defaults.string(forKey: PrefKey.syncMethod) == SyncMethod.off.rawValue)
        #expect(fixture.state.provider == .off)
        #expect(!drained)
        await fixture.state.select(.nextcloud)
        #expect(fixture.state.provider == .off)

        fixture.operation.finish(.failure(CancellationError()))
        try await reset.value
        await syncing.value
        #expect(drained)
        fixture.state.resumeAfterRestore()
        #expect(fixture.makeState().provider == .off)
        #expect(try await fixture.store.load() == fixture.connection)
    }

    @Test func resettingSettingsForgetsTheSavedAndDraftConnections() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        fixture.state.draft.password = "unsaved"
        try await fixture.state.beginLocalReset()
        try await fixture.state.forgetSavedConnection()
        fixture.state.resumeAfterRestore()
        #expect(fixture.state.draft == NextcloudConnection())
        #expect(fixture.state.provider == .off)
        #expect(try await fixture.store.load() == nil)
    }

    @Test func cancellingWhileFolderCopyFactoryIsWaitingKeepsTheSavedConnection() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        fixture.state.draft.folder = "previous-tasks"
        #expect(await fixture.state.save())
        let gate = ControlledSyncOperation()
        let copy = fixture.folderCopy
        fixture.state.connect(makeOperation: { _ in gate }, makeFolderCopy: { settings in
            copy.source = settings.folder
            _ = try? await gate.run()
            return copy
        }, status: { SyncStatus(syncing: false, pendingOps: 0, lastNextcloudMs: 0,
                               lastNearbyMs: 0, nearbyRunning: false, linkedDevices: 0) })
        let copying = Task { await fixture.state.copyToMomentumFolder() }
        await gate.waitUntilRunning()
        fixture.state.cancelFolderCopy()
        gate.finish(.success(SyncReport(downloaded: false, uploaded: false, opsUploaded: 0)))
        #expect(!(await copying.value))
        #expect(try await fixture.store.load()?.folder == "previous-tasks")
        #expect(fixture.state.draft.folder == "previous-tasks")
        #expect(!fixture.state.isSuspended)
    }

    @Test func folderCopyCredentialSaveFailureKeepsTheOriginalConnection() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        fixture.state.draft.folder = "previous-tasks"
        #expect(await fixture.state.save())
        await fixture.store.failSave(true)
        #expect(!(await fixture.state.copyToMomentumFolder()))
        #expect(try await fixture.store.load()?.folder == "previous-tasks")
        #expect(fixture.state.draft.folder == "previous-tasks")
        #expect(!fixture.state.isSuspended)
    }

    @Test func savingAConnectionDuringFolderCopyIsRejected() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        fixture.state.draft.folder = "previous-tasks"
        #expect(await fixture.state.save())
        let gate = ControlledSyncOperation()
        let copy = fixture.folderCopy
        fixture.state.connect(makeOperation: { _ in gate }, makeFolderCopy: { settings in
            copy.source = settings.folder
            _ = try? await gate.run()
            return copy
        }, status: { SyncStatus(syncing: false, pendingOps: 0, lastNextcloudMs: 0,
                               lastNearbyMs: 0, nearbyRunning: false, linkedDevices: 0) })
        let copying = Task { await fixture.state.copyToMomentumFolder() }
        await gate.waitUntilRunning()
        fixture.state.draft.folder = "different-source"
        #expect(!(await fixture.state.save()))
        gate.finish(.success(SyncReport(downloaded: false, uploaded: false, opsUploaded: 0)))
        #expect(!(await copying.value))
        #expect(try await fixture.store.load()?.folder == "previous-tasks")
    }

    @Test func verifiedFolderCopySwitchesOnlyTheSavedFolderAndPreservesProvider() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        fixture.state.draft.folder = "previous-tasks"
        #expect(await fixture.state.save())
        #expect(fixture.state.canCopyFolder)
        #expect(await fixture.state.copyToMomentumFolder())
        let connection = try await fixture.store.load()
        #expect(connection?.folder == "momentum")
        #expect(connection?.password == fixture.connection.password)
        #expect(connection?.serverURL == fixture.connection.serverURL)
        #expect(fixture.state.draft == connection)
        #expect(fixture.state.provider == .nextcloud)
        #expect(!fixture.state.isSuspended)
        #expect(fixture.state.folderCopy == .copied)
    }

    @Test func failedOrUnverifiedFolderCopyKeepsTheOriginalConnection() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        fixture.state.draft.folder = "previous-tasks"
        #expect(await fixture.state.save())
        fixture.folderCopy.reportVerified = false
        #expect(!(await fixture.state.copyToMomentumFolder()))
        #expect(try await fixture.store.load()?.folder == "previous-tasks")
        #expect(fixture.state.draft.folder == "previous-tasks")
        #expect(!fixture.state.isSuspended)
        fixture.folderCopy.error = CocoaError(.fileWriteNoPermission)
        #expect(!(await fixture.state.copyToMomentumFolder()))
        #expect(try await fixture.store.load()?.folder == "previous-tasks")
    }
    @Test func failedTaskExchangeStillPublishesCompletionForIndependentSettings() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        var finished = 0
        var committed = 0
        fixture.state.didFinish = { finished += 1 }
        fixture.state.didCommit = { committed += 1 }
        await fixture.ready()
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()
        fixture.operation.finish(.failure(CoreError.Transient(kind: .other, message: "task exchange fixture failure")))
        await syncing.value
        #expect(finished == 1)
        #expect(committed == 0)
        #expect(fixture.state.failure != nil)
    }
    @Test func connectionTestUsesSavedConfigurationAndPublishesSuccess() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        #expect(fixture.state.canTestConnection)

        let testing = Task { await fixture.state.testConnection() }
        await fixture.connectionTest.waitUntilRunning()
        #expect(fixture.state.connectionTest == .testing)
        fixture.connectionTest.finish(.success(()))
        await testing.value

        #expect(fixture.state.connectionTest == .success)
        #expect(await fixture.connectionTestFactory.count == 1)
        fixture.state.draft.password = "unsaved"
        #expect(!fixture.state.canTestConnection)
        await fixture.state.select(.off)
        #expect(fixture.state.connectionTest == .idle)
    }

    @Test func connectionTestFailureAndBackgroundCancellationAreNotSyncFailures() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        let failing = Task { await fixture.state.testConnection() }
        await fixture.connectionTest.waitUntilRunning()
        fixture.connectionTest.finish(.failure(CoreError.Transient(kind: .other, message: "offline fixture")))
        await failing.value
        guard case .failure(let message) = fixture.state.connectionTest else {
            Issue.record("Expected connection-test failure")
            return
        }
        #expect(message.contains("offline fixture"))
        #expect(fixture.state.failure == nil)

        let cancelled = Task { await fixture.state.testConnection() }
        await fixture.connectionTest.waitForRunCount(2)
        fixture.state.setForeground(false)
        await fixture.connectionTest.waitUntilCancelled()
        fixture.connectionTest.finish(.failure(CancellationError()))
        await cancelled.value
        #expect(fixture.state.connectionTest == .idle)
        #expect(fixture.state.failure == nil)
    }

    @Test func foregroundReturnRetriesImmediatelyAfterCancelledExchangeDrains() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.ready()
        await fixture.clock.waitForCount(1)
        await fixture.clock.advanceLatest()
        await fixture.operation.waitUntilRunning()
        fixture.state.setForeground(false)
        fixture.state.setForeground(true)
        fixture.operation.finish(.failure(CancellationError()))
        await fixture.state.drain()
        await fixture.clock.waitForCount(2)
        #expect(await fixture.clock.lastDelay == .zero)
    }

    @Test func pushHintTriggersAuthoritativeReadWithoutPendingEditsAndBackgroundStopsIt() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        let probe = PushProbe()
        fixture.state.connect(makeOperation: { [factory = fixture.factory] _ in await factory.make() },
                              pushHint: { _ in await probe.hint() }, stopPush: { await probe.stop() }, status: {
            SyncStatus(syncing: false, pendingOps: 0, lastNextcloudMs: 0, lastNearbyMs: 0, nearbyRunning: false, linkedDevices: 0)
        })
        await fixture.ready()
        await fixture.pushClock.waitForCount(1)
        await fixture.pushClock.advanceLatest()
        await fixture.operation.waitUntilRunning()
        #expect(await fixture.factory.count == 1)
        fixture.operation.finish(.success(SyncReport(downloaded: true, uploaded: false, opsUploaded: 0)))
        await fixture.state.drain()
        let before = await probe.stops
        fixture.state.setForeground(false)
        await probe.waitForStops(before + 1)
        #expect(!fixture.state.isSyncing)
    }

    @Test func nativePushWakeChecksTheHintBeforeThePollingTimer() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        let probe = PushProbe()
        fixture.state.connect(makeOperation: { [factory = fixture.factory] _ in await factory.make() },
                              pushHint: { _ in await probe.hint() }, status: {
            SyncStatus(syncing: false, pendingOps: 0, lastNextcloudMs: 0, lastNearbyMs: 0, nearbyRunning: false, linkedDevices: 0)
        })
        await fixture.ready()
        await fixture.pushClock.waitForCount(1)
        fixture.state.pushHintAvailable()
        await fixture.operation.waitUntilRunning()
        #expect(await fixture.factory.count == 1)
        fixture.operation.finish(.success(SyncReport(downloaded: true, uploaded: false, opsUploaded: 0)))
        await fixture.state.drain()
        fixture.state.setForeground(false)
        fixture.state.pushHintAvailable()
        #expect(await probe.hints == 1)
    }

    @Test func unavailablePushKeepsFallbackPollingAndDoesNotInventASyncFailure() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        let probe = PushProbe(hinted: false)
        fixture.state.connect(makeOperation: { [factory = fixture.factory] _ in await factory.make() },
                              pushHint: { _ in await probe.hint() }, stopPush: { await probe.stop() }, status: {
            SyncStatus(syncing: false, pendingOps: 0, lastNextcloudMs: 0, lastNearbyMs: 0, nearbyRunning: false, linkedDevices: 0)
        })
        await fixture.ready()
        await fixture.pushClock.waitForCount(1)
        await fixture.pushClock.advanceLatest()
        await probe.waitForHints(1)
        #expect(await fixture.factory.count == 0)
        #expect(fixture.state.failure == nil)
        #expect(await fixture.clock.lastDelay == .zero, "the authoritative foreground read remains scheduled")
    }

    @Test func foregroundPollingBacksOffAndLocalActivityResetsItsCadence() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.ready()
        await fixture.clock.waitForCount(1)
        await fixture.clock.advanceLatest()
        await fixture.operation.waitUntilRunning()
        fixture.uptime = 60
        fixture.operation.finish(.success(SyncReport(downloaded: false, uploaded: false, opsUploaded: 0)))
        await fixture.state.drain()
        await fixture.clock.waitForCount(2)
        #expect(await fixture.clock.lastDelay == .seconds(15))
        await fixture.clock.advanceLatest()
        await fixture.operation.waitForRunCount(2)
        fixture.uptime = 300
        fixture.operation.finish(.success(SyncReport(downloaded: false, uploaded: false, opsUploaded: 0)))
        await fixture.state.drain()
        await fixture.clock.waitForCount(3)
        #expect(await fixture.clock.lastDelay == .seconds(150))
        fixture.state.localChanges()
        await fixture.clock.waitForCount(4)
        #expect(await fixture.clock.lastDelay == .zero)
        await fixture.clock.advanceLatest()
        await fixture.operation.waitForRunCount(3)
        fixture.operation.finish(.success(SyncReport(downloaded: false, uploaded: true, opsUploaded: 1)))
        await fixture.state.drain()
        await fixture.clock.waitForCount(5)
        #expect(await fixture.clock.lastDelay == .seconds(5))
    }

    @Test func upgradedConnectionConsentDoesNotFollowAnEditedFolderAndReturnsWithTheOriginal() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        #expect(!fixture.state.draft.optimized)
        fixture.state.draft.optimized = true
        #expect(await fixture.state.save())
        #expect(try await fixture.store.load()?.optimized == true)
        fixture.state.draft.folder = "different-folder"
        #expect(!fixture.state.draft.optimized)
        #expect(await fixture.state.save())
        #expect(try await fixture.store.load()?.optimized == false, "saving target B cannot inherit A's consent")
        fixture.state.draft.folder = fixture.connection.folder
        #expect(fixture.state.draft.optimized)
        #expect(await fixture.state.save())
        #expect(fixture.state.optimizedSyncEnabled)
    }

    @Test func automaticEditsCoalesceAndBackgroundCancelsScheduledWork() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.ready()
        await fixture.clock.waitForCount(1)
        #expect(await fixture.clock.lastDelay == .zero)
        fixture.state.localChanges()
        await fixture.clock.waitForCount(2)
        fixture.state.localChanges()
        await Task.yield()
        #expect(await fixture.clock.delays.count == 2, "the first edit deadline survives continued edits")
        #expect(await fixture.clock.lastDelay == .milliseconds(750))
        await fixture.clock.advanceLatest()
        await fixture.operation.waitUntilRunning()
        fixture.state.localChanges()
        fixture.uptime = 2
        fixture.operation.finish(.success(SyncReport(downloaded: false, uploaded: true, opsUploaded: 1)))
        await fixture.state.drain()
        await fixture.clock.waitForCount(3)
        #expect(await fixture.clock.lastDelay == .zero)
        fixture.state.localChanges()
        await Task.yield()
        #expect(await fixture.clock.delays.count == 3, "an edit after a long exchange retains its follow-up deadline")
        fixture.state.setForeground(false)
        await fixture.clock.advanceLatest()
        await fixture.state.drain()
        #expect(await fixture.factory.count == 1)
    }

    @Test func aShortExchangeLeavesOnlyTheUnusedPartOfTheEditWindow() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.ready()
        await fixture.clock.waitForCount(1)
        await fixture.clock.advanceLatest()
        await fixture.operation.waitUntilRunning()
        fixture.state.localChanges()
        fixture.uptime = 0.5
        fixture.operation.finish(.success(SyncReport(downloaded: false, uploaded: true, opsUploaded: 1)))
        await fixture.state.drain()
        await fixture.clock.waitForCount(2)
        #expect(await fixture.clock.lastDelay == .milliseconds(250))
    }

    @Test func lowPowerModePausesAndThenResumesAutomaticSync() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.ready()
        await fixture.clock.waitForCount(1)

        fixture.state.setLowPowerMode(true)
        await fixture.clock.advanceLatest()
        await fixture.state.drain()
        #expect(fixture.state.lowPowerMode)
        #expect(await fixture.factory.count == 0)

        fixture.state.setLowPowerMode(false)
        await fixture.clock.waitForCount(2)
        #expect(await fixture.clock.lastDelay == .zero)
    }

    @Test func lowPowerModeKeepsUserInitiatedSyncAvailable() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        fixture.state.setLowPowerMode(true)
        await fixture.ready()
        #expect(fixture.state.canSync)

        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()
        fixture.operation.finish(.success(SyncReport(downloaded: false, uploaded: false, opsUploaded: 0)))
        await syncing.value

        #expect(await fixture.factory.count == 1)
        #expect(fixture.state.failure == nil)
    }

    @Test func savingWaitsForTheOldConnectionToDrain() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()
        fixture.state.draft.password = "replacement"
        let saving = Task { await fixture.state.save() }
        await fixture.operation.waitUntilCancelled()
        #expect(await fixture.store.saves == 0)
        #expect(fixture.state.saving)
        fixture.operation.finish(.failure(CancellationError()))
        #expect(await saving.value)
        await syncing.value
        #expect(await fixture.store.value?.password == "replacement")
        #expect(!fixture.state.saving)
    }

    @Test func backgroundExchangeRunsWithoutTheWindowAndHonoursLowPowerAndOff() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.state.load()
        await fixture.state.select(.nextcloud)
        #expect(!fixture.state.canSync, "not on screen: the foreground path is closed")
        #expect(fixture.state.backgroundSyncPossible)

        let running = Task { await fixture.state.syncInBackground() }
        await fixture.backgroundOperation.waitUntilRunning()
        #expect(fixture.state.isSyncing)
        fixture.backgroundOperation.finish(.success(SyncReport(downloaded: true, uploaded: false, opsUploaded: 0)))
        #expect(await running.value, "a completed exchange reports a commit")
        #expect(!fixture.state.isSyncing)
        #expect(fixture.state.failure == nil)
        #expect(await fixture.backgroundFactory.count == 1, "a wake uses the background operation with its shorter budget")

        fixture.state.setLowPowerMode(true)
        #expect(!fixture.state.backgroundSyncPossible)
        #expect(await !fixture.state.syncInBackground())
        fixture.state.setLowPowerMode(false)
        await fixture.state.select(.off)
        #expect(await !fixture.state.syncInBackground())
        #expect(await fixture.backgroundFactory.count == 1, "Low Power Mode and Off never start an exchange")
    }

    @Test func foregroundReturnDuringABackgroundWakeRetriesAtOnceAndReArmsTheCycle() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        var commits = 0
        fixture.state.didCommit = { commits += 1 }
        await fixture.state.load()
        await fixture.state.select(.nextcloud)
        let running = Task { await fixture.state.syncInBackground() }
        await fixture.backgroundOperation.waitUntilRunning()
        // The person opens the app while the wake's exchange is still running.
        fixture.state.setForeground(true)
        #expect(fixture.state.isSyncing)
        fixture.backgroundOperation.finish(.success(SyncReport(downloaded: true, uploaded: false, opsUploaded: 0)))
        #expect(await running.value)
        #expect(commits == 1, "the wake's commit refreshes the app")
        let rearmed = await settles { await fixture.clock.waitForCount(1) }
        #expect(rearmed, "the wake's end must schedule something")
        guard rearmed else { return }
        #expect(await fixture.clock.lastDelay == .zero, "the foreground return missed during the wake retries at once")
        await fixture.clock.advanceLatest()
        await fixture.operation.waitUntilRunning()
        fixture.operation.finish(.success(SyncReport(downloaded: false, uploaded: false, opsUploaded: 0)))
        await fixture.state.drain()
        await fixture.clock.waitForCount(2)
        #expect(await fixture.clock.lastDelay == .seconds(5), "foreground activity starts with a short reconciliation cycle")
        #expect(await fixture.factory.count == 1)
        #expect(await fixture.backgroundFactory.count == 1)
    }

    @Test func aWakeThatRunsOutOfBudgetIsNotAFailureAndTheForegroundRetries() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.state.load()
        await fixture.state.select(.nextcloud)
        let running = Task { await fixture.state.syncInBackground() }
        await fixture.backgroundOperation.waitUntilRunning()
        fixture.state.setForeground(true)
        fixture.backgroundOperation.finish(.failure(CoreError.Transient(kind: .timedOut, message: "budget")))
        #expect(await !running.value)
        #expect(fixture.state.failure == nil, "a discretionary wake running out of its budget is not a sync failure")
        #expect(fixture.state.lastAttemptAt != nil)
        let rearmed = await settles { await fixture.clock.waitForCount(1) }
        #expect(rearmed, "the wake's end must schedule the foreground retry")
        guard rearmed else { return }
        #expect(await fixture.clock.lastDelay == .zero)
        await fixture.clock.advanceLatest()
        await fixture.operation.waitUntilRunning()
        fixture.operation.finish(.failure(CoreError.Transient(kind: .timedOut, message: "still slow")))
        await fixture.state.drain()
        #expect(fixture.state.failure == .network, "the foreground exchange, with the full budget, reports its own result")
    }

    @Test func backgroundExchangeWithoutAutomaticSyncIsNotPossible() async {
        let fixture = SyncFixture(automatic: false)
        defer { fixture.clean() }
        await fixture.state.load()
        await fixture.state.select(.nextcloud)
        #expect(!fixture.state.backgroundSyncPossible, "the saved connection's automatic switch gates the wake")
        #expect(await !fixture.state.syncInBackground())
        #expect(await fixture.backgroundFactory.count == 0)
    }

    @Test func expiringWakeCancelsTheBackgroundExchangeWithoutRecordingAFailure() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.state.load()
        await fixture.state.select(.nextcloud)
        let running = Task { await fixture.state.syncInBackground() }
        await fixture.backgroundOperation.waitUntilRunning()
        running.cancel()
        await fixture.backgroundOperation.waitUntilCancelled()
        fixture.backgroundOperation.finish(.failure(CancellationError()))
        #expect(await !running.value)
        await fixture.state.drain()
        #expect(!fixture.state.isSyncing)
        #expect(fixture.state.failure == nil, "an expired wake is not a sync failure")
        // The next foreground return may sync as usual.
        fixture.state.setForeground(true)
        #expect(fixture.state.canSync)
    }

    @Test func freshInstallAndIsolatedModeNeverStartTransport() async throws {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.state.load()
        fixture.state.setForeground(true)
        await fixture.state.syncNow()
        #expect(fixture.state.provider == .off)
        #expect(await fixture.factory.count == 0)
        let isolated = fixture.makeState(allowed: false)
        await isolated.load()
        await isolated.select(.nextcloud)
        isolated.setForeground(true)
        await isolated.syncNow()
        #expect(isolated.provider == .off)
        #expect(await fixture.factory.count == 0)
    }

    @Test func unreadableCredentialsCannotBeReplacedWithAnEmptyDraft() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.store.failLoad(true)
        await fixture.state.load()
        #expect(fixture.state.failure == .credentialsRead)
        #expect(!fixture.state.loaded)
        #expect(await fixture.state.save() == false)
        #expect(await fixture.store.saves == 0)
        await fixture.store.failLoad(false)
        await fixture.state.load()
        #expect(fixture.state.loaded)
        #expect(fixture.state.draft == fixture.connection)
    }

    @Test func failedSaveRetainsDraftAndSavedConnectionWithoutEnablingSync() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.state.load()
        fixture.state.draft.password = "changed secret"
        await fixture.store.failSave(true)
        #expect(await fixture.state.save() == false)
        #expect(fixture.state.draft.password == "changed secret")
        #expect(fixture.state.hasUnsavedChanges)
        #expect(fixture.state.failure == .credentialsWrite)
        #expect(fixture.state.provider == .off)
        #expect(await fixture.store.value == fixture.connection)
        await fixture.store.failSave(false)
        #expect(await fixture.state.save())
        #expect(!fixture.state.hasUnsavedChanges)
        #expect(fixture.state.provider == .off)
    }

    @Test func invalidDraftDoesNotReplaceSavedConnection() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.state.load()
        fixture.state.draft.serverURL = "http://cloud.example.test"

        #expect(await fixture.state.save() == false)
        #expect(fixture.state.configurationIssue == .secureServerRequired)
        #expect(fixture.state.failure == .configuration)
        #expect(await fixture.store.saves == 0)
        #expect(await fixture.store.value == fixture.connection)
        #expect(fixture.state.hasUnsavedChanges)
    }

    @Test func invalidSavedConnectionNeverStartsTransport() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        var invalid = fixture.connection
        invalid.serverURL = "http://cloud.example.test"
        await fixture.store.replace(invalid)

        await fixture.state.load()
        fixture.state.setForeground(true)
        await fixture.state.select(.nextcloud)

        #expect(fixture.state.failure == .configuration)
        #expect(fixture.state.configurationIssue == .secureServerRequired)
        #expect(fixture.state.canSync == false)
        #expect(await fixture.factory.count == 0)
    }

    @Test func validDraftIsNormalizedBeforePersistenceAndSync() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.state.load()
        fixture.state.draft.serverURL = " https://cloud.example.test/nextcloud/ "
        fixture.state.draft.userName = " fixture-user "
        fixture.state.draft.folder = " /Momentum/ "

        #expect(await fixture.state.save())
        #expect(fixture.state.draft.serverURL == "https://cloud.example.test/nextcloud")
        #expect(fixture.state.draft.userName == "fixture-user")
        #expect(fixture.state.draft.folder == "Momentum")
        #expect(await fixture.store.value == fixture.state.draft)
        #expect(fixture.state.configurationIssue == nil)
        #expect(fixture.state.failure == nil)
        #expect(!fixture.state.hasUnsavedChanges)
    }

    @Test func offWaitsForDrainAndPreservesSavedConnection() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()
        let off = Task { await fixture.state.select(.off) }
        await fixture.operation.waitUntilCancelled()
        #expect(fixture.state.provider == .off)
        #expect(fixture.state.isSyncing)
        await fixture.state.syncNow()
        #expect(await fixture.factory.count == 1)
        fixture.operation.finish(.failure(CancellationError()))
        await off.value
        await syncing.value
        #expect(!fixture.state.isSyncing)
        #expect(fixture.state.failure == nil)
        #expect(await fixture.store.value == fixture.connection)
    }

    @Test func commitThatWinsCancellationStillRefreshesTheApp() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        var leases = 0
        fixture.state.beginExecution = { leases += 1; return { leases -= 1 } }
        var commits = 0
        fixture.state.didCommit = { commits += 1 }
        await fixture.ready()
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()
        fixture.state.setForeground(false)
        fixture.operation.finish(.success(SyncReport(downloaded: true, uploaded: true, opsUploaded: 1)))
        await syncing.value
        #expect(commits == 1)
        #expect(leases == 0)
        #expect(fixture.state.failure == nil)
        #expect(!fixture.state.isSyncing)
    }

    @Test func cancellationDuringFactoryAdmissionPreventsRun() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.factory.pause()
        await fixture.ready()
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.factory.waitUntilEntered()
        fixture.state.setForeground(false)
        await fixture.factory.release()
        await syncing.value
        #expect(fixture.operation.runs == 0)
        #expect(fixture.operation.cancellations == 1)
        #expect(fixture.state.failure == nil)
    }

    @Test func restoreHoldsAdmissionUntilExplicitlyResumed() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()
        let suspension = Task { await fixture.state.suspendForRestore() }
        await fixture.operation.waitUntilCancelled()
        fixture.operation.finish(.failure(CancellationError()))
        await suspension.value
        await syncing.value
        await fixture.state.syncNow()
        #expect(await fixture.factory.count == 1)
        fixture.state.resumeAfterRestore()
        #expect(!fixture.state.isSuspended)
    }

    @Test func failedExchangePersistsRecoveryAndNeverReportsSuccess() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        var commits = 0
        fixture.state.didCommit = { commits += 1 }
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()
        fixture.operation.finish(.failure(CoreError.Transient(kind: .other, message: "offline fixture")))
        await syncing.value
        #expect(fixture.state.failure == .network)
        #expect(fixture.state.failureKind == .other)
        #expect(fixture.state.failureMessage == "offline fixture")
        #expect(fixture.state.lastAttemptAt != nil, "a retry is acknowledged even when it fails again")
        #expect(commits == 0)
        let reopened = fixture.makeState()
        #expect(reopened.failure == .network)
        #expect(reopened.failureKind == .other)
        #expect(reopened.failureMessage == "offline fixture")
    }

    @Test func aDamagedServerCopyIsNamedAndCanBeReplacedFromThisDevice() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        await fixture.ready()
        var commits = 0
        fixture.state.didCommit = { commits += 1 }
        #expect(!fixture.state.canReplaceServerCopy, "offered only for a damaged server copy")
        let syncing = Task { await fixture.state.syncNow() }
        await fixture.operation.waitUntilRunning()
        fixture.operation.finish(.failure(CoreError.Actionable(
            kind: .remoteFileDamaged, message: "the sync file on the server could not be read: Invalid input length: 7")))
        await syncing.value
        #expect(fixture.state.failure == .connection)
        #expect(fixture.state.failureKind == .remoteFileDamaged)
        #expect(fixture.state.canReplaceServerCopy)
        #expect(commits == 0)

        let replacing = Task { await fixture.state.replaceServerCopy() }
        await fixture.replaceOperation.waitUntilRunning()
        #expect(fixture.state.isSyncing)
        fixture.replaceOperation.finish(.success(SyncReport(downloaded: false, uploaded: true, opsUploaded: 0)))
        await replacing.value
        #expect(fixture.state.failure == nil)
        #expect(fixture.state.failureKind == nil)
        #expect(!fixture.state.canReplaceServerCopy)
        #expect(commits == 1, "a replacement commits like an exchange")
        #expect(await fixture.factory.count == 1, "the ordinary exchange factory was not used for the replacement")
    }

    @Test func aBackgroundWakeUsesTheBackgroundOperation() async {
        let fixture = SyncFixture(automatic: true)
        defer { fixture.clean() }
        await fixture.ready()
        let wake = Task { await fixture.state.syncInBackground() }
        await fixture.backgroundOperation.waitUntilRunning()
        fixture.backgroundOperation.finish(.success(SyncReport(downloaded: true, uploaded: false, opsUploaded: 0)))
        #expect(await wake.value)
        #expect(await fixture.factory.count == 0, "the foreground factory stays idle during a wake")
    }

    @Test func providerSelectionSerializesNextcloudAndLibreSyncOwnership() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        let runtime = SyncNearbyProbe()
        let nearby = NearbyLifecycle(runtime: runtime, allowed: true)
        fixture.state.connectNearby(nearby)
        await fixture.state.load()
        fixture.state.setForeground(true)

        await fixture.state.select(.libresync)
        #expect(fixture.state.provider == .libresync)
        #expect(nearby.phase == .running)
        #expect(await runtime.starts == 1)
        #expect(fixture.defaults.string(forKey: PrefKey.syncMethod) == SyncMethod.libresync.rawValue)

        await fixture.state.select(.nextcloud)
        #expect(nearby.phase == .stopped)
        #expect(await runtime.stops == 1)
        #expect(fixture.state.provider == .nextcloud)
    }

    @Test func nearbyEditsUseTheCoreSchedulerAndExplicitSyncWakesIt() async {
        let fixture = SyncFixture()
        defer { fixture.clean() }
        let runtime = SyncNearbyProbe()
        let nearby = NearbyLifecycle(runtime: runtime, allowed: true)
        fixture.state.connectNearby(nearby)
        await fixture.state.load()
        fixture.state.setForeground(true)
        await fixture.state.select(.libresync)

        fixture.state.localChanges()
        fixture.state.localChanges()
        #expect(await fixture.clock.delays.isEmpty)

        fixture.state.localChanges(immediate: true)
        await fixture.clock.waitForCount(1)
        #expect(await fixture.clock.lastDelay == .zero)
        await fixture.clock.advanceLatest()
        await runtime.waitForSyncCount(1)
        #expect(await runtime.syncs == 1)
    }
}

/// True when `work` finishes within a short bound; a test that would otherwise wait on
/// a controlled clock forever fails instead. The waiting task is left suspended on a
/// timeout rather than awaited, which is why this is not a task group.
private func settles(within seconds: Double = 2, _ work: @escaping @Sendable () async -> Void) async -> Bool {
    let once = ResumeOnce()
    Task { await work(); once.resume(true) }
    Task { try? await Task.sleep(for: .seconds(seconds)); once.resume(false) }
    return await withCheckedContinuation { once.arm($0) }
}

private final class ResumeOnce: @unchecked Sendable {
    private let lock = NSLock()
    private var continuation: CheckedContinuation<Bool, Never>?
    private var pending: Bool?
    func arm(_ c: CheckedContinuation<Bool, Never>) {
        lock.withLock {
            if let pending { c.resume(returning: pending) } else { continuation = c }
        }
    }
    func resume(_ value: Bool) {
        lock.withLock {
            if let c = continuation { continuation = nil; c.resume(returning: value) }
            else if pending == nil { pending = value }
        }
    }
}

@MainActor private final class SyncFixture {
    let name = "momentum-sync-state-\(UUID())"
    let defaults: UserDefaults
    let store: ConnectionMemory
    let operation = ControlledSyncOperation()
    let backgroundOperation = ControlledSyncOperation()
    let replaceOperation = ControlledSyncOperation()
    let connectionTest = ControlledConnectionTestOperation()
    let folderCopy = FixtureFolderCopy()
    let clock = ControlledDelay()
    let pushClock = ControlledDelay()
    let factory: SyncFactory
    let backgroundFactory: SyncFactory
    let replaceFactory: SyncFactory
    let connectionTestFactory: ConnectionTestFactory
    let connection: NextcloudConnection
    var uptime: TimeInterval = 0
    lazy var state = makeState()
    init(automatic: Bool = false) {
        defaults = UserDefaults(suiteName: name)!
        var connection = NextcloudConnection()
        connection.serverURL = "https://fixture.invalid"
        connection.userName = "fixture"
        connection.password = "fixture-only"
        connection.automatic = automatic
        self.connection = connection
        store = ConnectionMemory(connection)
        factory = SyncFactory(operation: operation)
        backgroundFactory = SyncFactory(operation: backgroundOperation)
        replaceFactory = SyncFactory(operation: replaceOperation)
        connectionTestFactory = ConnectionTestFactory(operation: connectionTest)
    }
    func makeState(allowed: Bool = true) -> NextcloudSyncState {
        let state = NextcloudSyncState(defaults: defaults, persistence: store, allowed: allowed, sleep: { [clock] in try await clock.sleep($0) }, now: { [weak self] in self?.uptime ?? 0 }, pushSleep: { [pushClock] in try await pushClock.sleep(.seconds(1)) })
        state.connect(makeOperation: { [factory] _ in await factory.make() },
                      makeBackgroundOperation: { [backgroundFactory] _ in await backgroundFactory.make() },
                      makeReplaceOperation: { [replaceFactory] _ in await replaceFactory.make() },
                      makeConnectionTest: { [connectionTestFactory] _ in await connectionTestFactory.make() },
                      makeFolderCopy: { [folderCopy] settings in folderCopy.source = settings.folder; return folderCopy },
                      status: {
            SyncStatus(syncing: false, pendingOps: 1, lastNextcloudMs: 0,
                       lastNearbyMs: 0, nearbyRunning: false, linkedDevices: 0)
        })
        return state
    }
    func ready() async {
        await state.load()
        state.setForeground(true)
        await state.select(.nextcloud)
    }
    func clean() { state.setForeground(false); defaults.removePersistentDomain(forName: name) }
}

private final class FixtureFolderCopy: NextcloudFolderCopying, @unchecked Sendable {
    private let lock = NSLock()
    private var storedSource = ""
    private var storedVerified = true
    private var storedError: Error?
    var source: String { get { lock.withLock { storedSource } } set { lock.withLock { storedSource = newValue } } }
    var reportVerified: Bool { get { lock.withLock { storedVerified } } set { lock.withLock { storedVerified = newValue } } }
    var error: Error? { get { lock.withLock { storedError } } set { lock.withLock { storedError = newValue } } }
    func cancel() -> Bool { true }
    func run() async throws -> NextcloudFolderMigrationReport {
        if let error { throw error }
        return NextcloudFolderMigrationReport(sourceFolder: source, targetFolder: "momentum", copiedFiles: 1,
                                             targetFiles: ["sync-data.json"], verified: reportVerified)
    }
}

private final class ControlledConnectionTestOperation: NextcloudConnectionTestOperation, @unchecked Sendable {
    private let lock = NSLock()
    private var result: CheckedContinuation<Void, Error>?
    private var runWaiters: [(Int, CheckedContinuation<Void, Never>)] = []
    private var cancelled: CheckedContinuation<Void, Never>?
    private var runCount = 0
    private var cancelCount = 0
    func run() async throws {
        try await withCheckedThrowingContinuation { continuation in
            lock.withLock {
                result = continuation
                runCount += 1
                let ready = runWaiters.filter { runCount >= $0.0 }
                runWaiters.removeAll { runCount >= $0.0 }
                ready.forEach { $0.1.resume() }
            }
        }
    }
    func cancel() -> Bool {
        lock.withLock {
            cancelCount += 1
            cancelled?.resume()
            cancelled = nil
            return true
        }
    }
    func waitUntilRunning() async { await waitForRunCount(1) }
    func waitForRunCount(_ count: Int) async {
        await withCheckedContinuation { continuation in
            lock.withLock {
                if runCount >= count { continuation.resume() }
                else { runWaiters.append((count, continuation)) }
            }
        }
    }
    func waitUntilCancelled() async {
        await withCheckedContinuation { continuation in
            lock.withLock {
                if cancelCount > 0 { continuation.resume() }
                else { cancelled = continuation }
            }
        }
    }
    func finish(_ outcome: Result<Void, Error>) {
        lock.withLock { result?.resume(with: outcome); result = nil }
    }
}

private actor ConnectionTestFactory {
    let operation: ControlledConnectionTestOperation
    var count = 0
    init(operation: ControlledConnectionTestOperation) { self.operation = operation }
    func make() -> ControlledConnectionTestOperation { count += 1; return operation }
}

private actor ConnectionMemory: NextcloudConnectionPersistence {
    var value: NextcloudConnection?
    var saves = 0
    var loadFailure = false
    var saveFailure = false
    init(_ value: NextcloudConnection?) { self.value = value }
    func replace(_ value: NextcloudConnection?) { self.value = value }
    func failLoad(_ value: Bool) { loadFailure = value }
    func failSave(_ value: Bool) { saveFailure = value }
    func load() throws -> NextcloudConnection? {
        if loadFailure { throw CocoaError(.fileReadNoPermission) }
        return value
    }
    func remove() { value = nil }
    func save(_ value: NextcloudConnection) throws {
        saves += 1
        if saveFailure { throw CocoaError(.fileWriteNoPermission) }
        self.value = value
    }
}

/// The transport boundary is controlled explicitly; there are no wall-clock sleeps.
private final class ControlledSyncOperation: NextcloudRunningOperation, @unchecked Sendable {
    private let lock = NSLock()
    private var result: CheckedContinuation<SyncReport, Error>?
    private var started: CheckedContinuation<Void, Never>?
    private var requestedRunCount = 1
    private var cancelled: CheckedContinuation<Void, Never>?
    private var runCount = 0
    private var cancelCount = 0
    var runs: Int { lock.withLock { runCount } }
    var cancellations: Int { lock.withLock { cancelCount } }
    func run() async throws -> SyncReport {
        try await withCheckedThrowingContinuation { continuation in
            lock.withLock {
                result = continuation; runCount += 1
                if runCount >= requestedRunCount { started?.resume(); started = nil }
            }
        }
    }
    func cancel() -> Bool {
        lock.withLock { cancelCount += 1; cancelled?.resume(); cancelled = nil; return true }
    }
    func waitUntilRunning() async { await waitForRunCount(1) }
    func waitForRunCount(_ count: Int) async {
        await withCheckedContinuation { continuation in
            lock.withLock {
                if runCount >= count { continuation.resume() }
                else { requestedRunCount = count; started = continuation }
            }
        }
    }
    func waitUntilCancelled() async {
        await withCheckedContinuation { continuation in
            lock.withLock { if cancelCount > 0 { continuation.resume() } else { cancelled = continuation } }
        }
    }
    func finish(_ outcome: Result<SyncReport, Error>) {
        lock.withLock { result?.resume(with: outcome); result = nil }
    }
}

private actor SyncFactory {
    let operation: ControlledSyncOperation
    var count = 0
    private var paused = false
    private var gate: CheckedContinuation<Void, Never>?
    private var entered: CheckedContinuation<Void, Never>?
    init(operation: ControlledSyncOperation) { self.operation = operation }
    func pause() { paused = true }
    func make() async -> ControlledSyncOperation {
        count += 1
        entered?.resume(); entered = nil
        if paused { await withCheckedContinuation { gate = $0 } }
        return operation
    }
    func waitUntilEntered() async {
        if count == 0 { await withCheckedContinuation { entered = $0 } }
    }
    func release() { paused = false; gate?.resume(); gate = nil }
}

private actor ControlledDelay {
    var delays: [Duration] = []
    var lastDelay: Duration? { delays.last }
    private var pending: [UUID: CheckedContinuation<Void, Error>] = [:]
    private var latest: UUID?
    private var countWaiter: (Int, CheckedContinuation<Void, Never>)?
    func sleep(_ duration: Duration) async throws {
        let id = UUID()
        try await withTaskCancellationHandler {
            try Task.checkCancellation()
            try await withCheckedThrowingContinuation { continuation in
                pending[id] = continuation
                latest = id
                delays.append(duration)
                if let (target, waiter) = countWaiter, delays.count >= target {
                    countWaiter = nil; waiter.resume()
                }
            }
        } onCancel: { Task { await self.cancel(id) } }
    }
    func waitForCount(_ count: Int) async {
        if delays.count < count { await withCheckedContinuation { countWaiter = (count, $0) } }
    }
    func advanceLatest() { if let latest { pending.removeValue(forKey: latest)?.resume() } }
    private func cancel(_ id: UUID) { pending.removeValue(forKey: id)?.resume(throwing: CancellationError()) }
}

private actor SyncNearbyProbe: NearbyRuntime {
    var starts = 0
    var stops = 0
    var syncs = 0
    private var syncWaiter: (Int, CheckedContinuation<Void, Never>)?
    func start(events: @escaping @Sendable (P2pEvent) async -> Void) -> P2pInfo {
        starts += 1
        return P2pInfo(deviceName: "Fixture", deviceId: "fixture", port: 12345)
    }
    func stop() { stops += 1 }
    func snapshot() -> NearbySnapshot {
        NearbySnapshot(linked: [], discovered: [],
                       status: SyncStatus(syncing: false, pendingOps: 0, lastNextcloudMs: 0,
                                          lastNearbyMs: 0, nearbyRunning: starts > stops, linkedDevices: 0))
    }
    func beginPairing() -> String? { "123456" }
    func endPairing() {}
    func link(address: String, code: String) throws {}
    func edit(id: String, name: String, address: String) {}
    func setPreferTailscale(_ enabled: Bool) {}
    func unlink(id: String) {}
    func syncNow() -> UInt64 {
        syncs += 1
        if let (target, waiter) = syncWaiter, syncs >= target {
            syncWaiter = nil
            waiter.resume()
        }
        return UInt64(syncs)
    }
    func waitForSyncCount(_ count: Int) async {
        if syncs < count { await withCheckedContinuation { syncWaiter = (count, $0) } }
    }
}

private actor PushProbe {
    var stops = 0
    var hints = 0
    let hinted: Bool
    private var stopWaiter: (Int, CheckedContinuation<Void, Never>)?
    private var hintWaiter: (Int, CheckedContinuation<Void, Never>)?
    init(hinted: Bool = true) { self.hinted = hinted }
    func hint() -> Bool {
        hints += 1
        if let (count, waiter) = hintWaiter, hints >= count { hintWaiter = nil; waiter.resume() }
        return hinted
    }
    func stop() {
        stops += 1
        if let (count, waiter) = stopWaiter, stops >= count { stopWaiter = nil; waiter.resume() }
    }
    func waitForStops(_ count: Int) async {
        if stops < count { await withCheckedContinuation { stopWaiter = (count, $0) } }
    }
    func waitForHints(_ count: Int) async {
        if hints < count { await withCheckedContinuation { hintWaiter = (count, $0) } }
    }
}
