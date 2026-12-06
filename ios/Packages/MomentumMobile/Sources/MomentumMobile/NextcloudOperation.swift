// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import MomentumCore
import MomentumKit

private final class PushBridge: NextcloudPushDelegate, Sendable {
    let handle: @MainActor @Sendable () -> Void
    init(_ handle: @escaping @MainActor @Sendable () -> Void) { self.handle = handle }
    func hintAvailable() { Task { @MainActor in handle() } }
}

public protocol NextcloudRunningOperation: Sendable {
    func run() async throws -> SyncReport
    @discardableResult func cancel() -> Bool
}

public protocol NextcloudConnectionTestOperation: Sendable {
    func run() async throws
    @discardableResult func cancel() -> Bool
}

/// A read-only WebDAV probe with an independent cancellation token. Testing a
/// saved connection never starts the task exchange or mutates sync state.
public struct NextcloudConnectionOperation: NextcloudConnectionTestOperation {
    let engine: Engine
    let settings: NextcloudSettings
    let timeoutMs: UInt64
    private let cancellation = SyncCancellation()

    @discardableResult public func cancel() -> Bool { cancellation.cancel() }

    public func run() async throws {
        do {
            try await withTaskCancellationHandler {
                try await Task.detached(priority: .utility) {
                    try engine.testNextcloudConnectionCancellable(
                        settings: settings,
                        cancellation: cancellation,
                        timeoutMs: timeoutMs
                    )
                }.value
            } onCancel: { _ = cancellation.cancel() }
        } catch {
            if cancellation.isCancelled() { throw CancellationError() }
            throw error
        }
    }
}

/// One operation shares the existing engine but never occupies its local actor queue
/// during network I/O. Its core handle also covers cancellation before FFI admission.
public struct NextcloudOperation: NextcloudRunningOperation {
    let engine: Engine
    let settings: NextcloudSettings
    /// The whole-exchange budget. Foreground exchanges take the core's generous
    /// default; a system background wake passes what iOS allows it.
    let budgetMs: UInt64?
    private let cancellation = SyncCancellation()

    @discardableResult public func cancel() -> Bool { cancellation.cancel() }

    public func run() async throws -> SyncReport {
        do {
            return try await withTaskCancellationHandler {
                try await Task.detached(priority: .utility) {
                    if let budgetMs {
                        try engine.syncNextcloudWithBudget(settings: settings, cancellation: cancellation, timeoutMs: budgetMs)
                    } else {
                        try engine.syncNextcloudCancellable(settings: settings, cancellation: cancellation)
                    }
                }.value
            } onCancel: { _ = cancellation.cancel() }
        } catch {
            if cancellation.isCancelled() { throw CancellationError() }
            throw error
        }
        // A successful commit wins over a cancellation arriving after its boundary.
        // Never check Task.isCancelled after success or conceal committed task changes.
    }
}

/// Publishes this device's tasks as the server copy; the core parks the damaged copy
/// first. The same cancellation and commit rules as a sync exchange apply.
public struct NextcloudReplaceOperation: NextcloudRunningOperation {
    let engine: Engine
    let settings: NextcloudSettings
    private let cancellation = SyncCancellation()

    @discardableResult public func cancel() -> Bool { cancellation.cancel() }

    public func run() async throws -> SyncReport {
        do {
            return try await withTaskCancellationHandler {
                try await Task.detached(priority: .utility) {
                    try engine.replaceRemoteSyncFile(settings: settings, cancellation: cancellation)
                }.value
            } onCancel: { _ = cancellation.cancel() }
        } catch {
            if cancellation.isCancelled() { throw CancellationError() }
            throw error
        }
    }
}

extension EngineWorker {
    public func nextcloudFolderCopy(settings: NextcloudSettings) -> NextcloudFolderCopy {
        NextcloudFolderCopy(engine: engine, settings: settings)
    }
    public func syncStatus() -> SyncStatus { engine.syncStatus() }
    public func setNextcloudPushWake(_ handle: @escaping @MainActor @Sendable () -> Void) {
        engine.setNextcloudPushDelegate(delegate: PushBridge(handle))
    }
    public func nextcloudPushHint(settings: NextcloudSettings) -> Bool {
        // A queued actor call must not resurrect a listener after the owner cancelled it.
        guard !Task.isCancelled else { return false }
        return engine.nextcloudPushHint(settings: settings)
    }
    public func stopNextcloudPush() { engine.stopNextcloudPush() }
    public func nextcloudOptimizedRequired(settings: NextcloudSettings) -> Bool { engine.nextcloudOptimizedRequired(settings: settings) }

    /// What a background wake may spend on one exchange before iOS ends it.
    public static let backgroundExchangeBudgetMs: UInt64 = 25_000

    public func nextcloudOperation(settings: NextcloudSettings) -> NextcloudOperation {
        NextcloudOperation(engine: engine, settings: settings, budgetMs: nil)
    }

    public func nextcloudBackgroundOperation(settings: NextcloudSettings) -> NextcloudOperation {
        NextcloudOperation(engine: engine, settings: settings, budgetMs: Self.backgroundExchangeBudgetMs)
    }

    public func nextcloudReplaceOperation(settings: NextcloudSettings) -> NextcloudReplaceOperation {
        NextcloudReplaceOperation(engine: engine, settings: settings)
    }

    public func nextcloudConnectionTestOperation(
        settings: NextcloudSettings,
        timeoutMs: UInt64 = 30_000
    ) -> NextcloudConnectionOperation {
        NextcloudConnectionOperation(engine: engine, settings: settings, timeoutMs: timeoutMs)
    }
}
