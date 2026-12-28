// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//
// The one object behind every window, menu and sheet. It holds the engine, the current
// view and its listing, the selection, toasts and sheets, and it is where every user
// action lands. Nothing here decides what a task list contains — the engine does, and
// this only asks it again after each change.
#if os(macOS)
import AppKit
import Foundation
import MomentumCore
import Observation

public struct Toast: Identifiable, Equatable, Sendable {
    public let id = UUID()
    public let text: String
    public let undo: UInt64?
    public var celebratesCompletion = false
}

public enum Sheet: Identifiable, Equatable, Sendable {
    case newTask
    case editTask(String)
    case repeatSchedule(String)
    case repeatConfiguration(String)
    case moveToProject([String])
    case addTag([String])
    case editContext(View)
    case newProject
    case devices
    case shortcuts

    public var id: String {
        switch self {
        case .newTask: return "new-task"
        case .editTask(let id): return "edit-\(id)"
        case .repeatSchedule(let id): return "repeat-\(id)"
        case .repeatConfiguration(let id): return "repeat-config-\(id)"
        case .moveToProject(let ids): return "move-\(ids.joined(separator: ","))"
        case .addTag(let ids): return "tag-\(ids.joined(separator: ","))"
        case .editContext(let v): return "edit-context-\(v)"
        case .newProject: return "new-project"
        case .devices: return "devices"
        case .shortcuts: return "shortcuts"
        }
    }
}

public enum Confirmation: Identifiable, Equatable, Sendable {
    case deleteProject(id: String, name: String, tasks: UInt32)
    case deleteTag(id: String, name: String)

    public var id: String {
        switch self {
        case .deleteProject(let id, _, _): return "project-\(id)"
        case .deleteTag(let id, _): return "tag-\(id)"
        }
    }
}

public enum LocalDataReset: CaseIterable, Sendable {
    case deleteTasks, restoreSettings, eraseAll

    public var eraseTasks: Bool { self != .restoreSettings }
    public var resetSettings: Bool { self != .deleteTasks }
}

@MainActor
@Observable
public final class AppState {
    public let voiceQuickAdd = VoiceQuickAdd()
    public let engine: Engine
    public let defaults: UserDefaults
    public let keychain: Keychain
    public let dataDir: URL
    public let isDemo: Bool
    public let reminders: RemindersImport

    public private(set) var view: View = .today
    public private(set) var isShowingAccomplishments = false
    public private(set) var accomplishmentsRevision = 0
    public private(set) var dayStatus: DayStatus
    public private(set) var listing: Listing
    public private(set) var sidebar: Sidebar
    public var selection: Set<String> = []
    public var searchText = ""
    public var isSearchPresented = false
    public private(set) var archiveLimit: UInt32 = 100
    public private(set) var toasts: [Toast] = []
    public private(set) var banner: String?
    public private(set) var syncStatus: SyncStatus
    public private(set) var taskFocusRequest = 0
    public private(set) var taskFocusID: String?
    public private(set) var isSyncing = false
    public private(set) var nearbySyncing = false
    public private(set) var nearbyWaiting = false
    public private(set) var syncError: String?
    /// The typed reason behind `syncError`, when the core classified it.
    public private(set) var syncFailureKind: SyncFailureKind?
    public private(set) var selectedSyncMethod: SyncMethod = .off
    public var syncInProgress: Bool { isSyncing || nearbySyncing }
    /// The main window is on screen. Automatic sync may pause while it is not.
    public private(set) var mainWindowVisible = true
    private var syncIsSlow = false
    /// Brief Nextcloud polls keep the previous status visible.
    public var showsSyncProgress: Bool { syncIsSlow || nearbySyncing }
    public var sheet: Sheet?
    private var pendingSearchTaskId: String?
    public var confirmation: Confirmation?
    /// Bumped to move keyboard focus into the quick-add field.
    public private(set) var quickAddFocusRequest = 0
    public private(set) var todayOpenCount: UInt32 = 0
    public private(set) var pairingCode: String?
    public private(set) var pairingFailed = false
    public private(set) var p2pInfo: P2pInfo?
    public private(set) var nearbyLinked: [NearbyDevice] = []
    public private(set) var nearbyDiscovered: [NearbyDevice] = []
    public private(set) var modifier: ModifierKey
    public private(set) var colorful: Bool
    public private(set) var projectsExpanded: Bool
    public private(set) var tagsExpanded: Bool

    /// Names for the Edit menu's "Undo …" item, by undo batch id.
    private var undoNames: [UInt64: String] = [:]
    private var syncDebounce: Task<Void, Never>?
    private var nextcloudTask: Task<Void, Never>?
    private var nextcloudCancellation: SyncCancellation?
    private var syncWaitingForExchange = false
    private var syncHintPending = false
    private var tickTimer: Timer?
    private var periodicSync: Timer?
    private var syncActivityAt = ProcessInfo.processInfo.systemUptime
    private var automaticSyncAttemptAt = ProcessInfo.processInfo.systemUptime
    private var fileWatcher: FileWatcher?
    private var defaultsObserver: NSObjectProtocol?
    private var portableRevision: UInt64?
    private var lastNativeSettings: String?
    private var nativeSettingsStageError: String?
    private var pendingNativeSettingsIntent: String?
    public var appSettingsSync: SettingsSyncStatus
    public var appSettingsError: String?
    public private(set) var folderCopyInProgress = false
    public private(set) var folderCopyMessage: String?
    private var folderCopyOperation: (any NextcloudFolderCopying)?
    private var folderCopyCancellationRequested = false
    private let folderCopyFactory: @Sendable (Engine, NextcloudSettings) -> any NextcloudFolderCopying

    public weak var notifier: Notifier?
    public weak var indexer: SearchIndexer?
    /// Plays the completion chime; nil in tests and before the app attaches one.
    public weak var sounds: SoundPlayer?

    public var prefs: Preferences { Preferences(defaults) }
    public var isSearching: Bool { view == .search }
    public var canUndo: Bool { engine.canUndo() }

    // MARK: Lifecycle

    /// `services` starts the timers, the file watcher and the `mo` socket. Tests leave it
    /// off, which is what makes them fast and side-effect free.
    public init(engine: Engine,
                defaults: UserDefaults = .standard,
                keychain: Keychain = Keychain(),
                services: Bool = true,
                isDemo: Bool = false,
                remindersSource: (any RemindersSource)? = nil,
                folderCopyFactory: @escaping @Sendable (Engine, NextcloudSettings) -> any NextcloudFolderCopying = {
                    NextcloudFolderCopy(engine: $0, settings: $1)
                }) {
        Preferences.register(defaults)
        self.engine = engine
        self.defaults = defaults
        self.keychain = keychain
        self.isDemo = isDemo
        self.folderCopyFactory = folderCopyFactory
        self.reminders = RemindersImport(source: isDemo ? nil : remindersSource, defaults: defaults)
        self.dataDir = URL(fileURLWithPath: engine.dataDir())
        let p = Preferences(defaults)
        if !isDemo { p.readCliConfig(from: self.dataDir) }
        do {
            try PortableAppSettings.initialize(engine: engine, defaults: defaults)
            self.portableRevision = engine.settingsSyncStatus().revision
            self.lastNativeSettings = try PortableAppSettings.encode(defaults)
        } catch {
            let failure = Strings.error(error)
            nativeSettingsStageError = failure
            pendingNativeSettingsIntent = try? PortableAppSettings.encode(defaults)
            appSettingsError = failure
        }
        let initialSettingsStatus = engine.settingsSyncStatus()
        self.appSettingsSync = initialSettingsStatus
        engine.setDayPeriodTasksInToday(visible: p.showDayPeriodTasksInToday)
        do { try Self.applySummaryOptions(p, to: engine) }
        catch { appSettingsError = Strings.error(error) }
        self.selectedSyncMethod = p.syncMethod
        self.modifier = p.modifier
        self.colorful = p.colorful
        self.projectsExpanded = !defaults.bool(forKey: PrefKey.projectsCollapsed)
        self.tagsExpanded = !defaults.bool(forKey: PrefKey.tagsCollapsed)
        self.sidebar = engine.sidebar()
        let initialDay = engine.listingWithDayStatus(view: .today, archiveLimit: 100)
        self.listing = initialDay.listing
        self.dayStatus = initialDay.status
        self.syncStatus = engine.syncStatus()
        self.todayOpenCount = engine.todayOpenCount()
        _ = engine.spawnRepeats()
        refresh()
        reminders.connectImporter { item in
            try await Task.detached(priority: .utility) {
                let result = engine.importTaskOnce(sourceId: item.sourceID, draft: TaskDraft(
                    title: item.title, projectId: "", dueDay: item.dueDay, time: nil,
                    reminderMinutesBefore: nil, estimateMs: 0, notes: item.notes,
                    tagIds: [], newTags: []), sourceAliases: item.sourceAliases)
                if case .saveFailed = result.outcome.message { throw RemindersImportIssue.save }
                return result.id != nil
            }.value
        } reconcile: { item in
            try await Task.detached(priority: .utility) {
                let result = engine.reconcileImportSource(sourceId: item.sourceID, sourceAliases: item.sourceAliases)
                if case .saveFailed = result.message { throw RemindersImportIssue.save }
                return result.changed
            }.value
        }
        reminders.didImport = { [weak self] in self?.changed() }
        if services {
            startServices()
        }
    }

    /// Timers, the store-file watch, the `mo` socket, nearby sync and the first sync.
    public func startServices(serveCLI: Bool = true) {
        setApplicationActive(NSApplication.shared.isActive)
        updateDockBadge()
        // TestFlight intentionally has no command socket, but a CLI pointed at
        // the same profile can still leave a durable edit to load.
        if !isDemo {
            fileWatcher = FileWatcher(directory: dataDir) { [weak self] in
                Task { @MainActor in self?.reloadExternalTasks() }
            }
        }
        if serveCLI {
            prefs.writeCliConfig(to: dataDir)
            try? engine.serveCli(delegate: CliBridge(state: self))
        }
        indexer?.reindex(engine.allTasks())
        tickTimer = Timer.scheduledTimer(withTimeInterval: 30, repeats: true) { [weak self] _ in
            Task { @MainActor in self?.tick() }
        }
        engine.setNextcloudPushDelegate(delegate: PushBridge(state: self))
        periodicSync = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            Task { @MainActor in
                guard let self else { return }
                guard self.pollNextcloudPush(), !self.isSyncing else { return }
                let now = ProcessInfo.processInfo.systemUptime
                let idleMs = UInt64(max(0, now - self.syncActivityAt) * 1_000)
                guard (now - self.automaticSyncAttemptAt) * 1_000 >= Double(syncPollDelayMs(idleMs: idleMs)) else { return }
                self.sync()
            }
        }
        defaultsObserver = NotificationCenter.default.addObserver(
            forName: UserDefaults.didChangeNotification, object: defaults, queue: .main
        ) { [weak self] _ in
            Task { @MainActor in self?.preferencesChanged() }
        }
        applyP2pSetting()
        checkReminders()
        if automaticSyncAllowed, prefs.syncConfigured {
            sync()
        }
    }

    // MARK: Window visibility

    /// Automatic sync runs while the window is showing, and in the background only when
    /// the preference allows it. Manual Sync Now is never affected.
    public var automaticSyncAllowed: Bool {
        prefs.autoSync && (mainWindowVisible || prefs.backgroundSync)
    }

    /// The app reports its main window appearing and closing. Coming back shows what the
    /// background exchanges produced and catches up when none could run, or when the
    /// idle cycle was missed while hidden (the shared core decides).
    public func setMainWindowVisible(_ visible: Bool) {
        guard visible != mainWindowVisible else { return }
        mainWindowVisible = visible
        guard !isResettingLocalData else { return }
        if !visible { engine.stopNextcloudPush() }
        applyP2pSetting()
        updateBackgroundActivity()
        guard visible else { return }
        if prefs.p2pEnabled { engine.p2pForeground() }
        refresh()
        let due = windowReturnSyncDue(backgroundSync: prefs.backgroundSync,
                                      lastSyncMs: syncStatus.lastNextcloudMs, nowMs: nowMs())
        if due, automaticSyncAllowed, prefs.syncConfigured, !isSyncing {
            sync()
        }
    }

    /// Whether the process currently declines App Nap so the windowless sync timers keep
    /// their cadence. Held only while hidden with automatic background sync configured.
    public private(set) var keepsRunningInBackground = false
    private var backgroundActivity: NSObjectProtocol?

    private func updateBackgroundActivity() {
        let wanted = !mainWindowVisible && !isDemo && automaticSyncAllowed && prefs.syncConfigured
        guard wanted != keepsRunningInBackground else { return }
        if wanted {
            backgroundActivity = ProcessInfo.processInfo.beginActivity(
                options: .userInitiatedAllowingIdleSystemSleep,
                reason: "Momentum syncs tasks while its window is closed")
        } else if let token = backgroundActivity {
            ProcessInfo.processInfo.endActivity(token)
            backgroundActivity = nil
        }
        keepsRunningInBackground = wanted
    }

    /// Apple Reminders automatic import follows application activation, including Settings.
    /// Closing a window or keeping the app alive in the menu bar is not active access.
    @discardableResult
    public func setApplicationActive(_ active: Bool) -> Task<Void, Never>? {
        reminders.setForeground(active && !isDemo)
        if active { syncActivityAt = ProcessInfo.processInfo.systemUptime }
        guard active && !isDemo else { return nil }
        if prefs.p2pEnabled { engine.p2pForeground() }
        return Task { await reminders.reactivate() }
    }

    public func stopServices() {
        reminders.setForeground(false)
        tickTimer?.invalidate()
        periodicSync?.invalidate()
        engine.stopNextcloudPush()
        syncDebounce?.cancel(); syncDebounce = nil
        syncWaitingForExchange = false
        fileWatcher = nil
        if let o = defaultsObserver { NotificationCenter.default.removeObserver(o) }
        defaultsObserver = nil
        engine.stopCliServer()
        engine.p2pStop()
        if let token = backgroundActivity {
            ProcessInfo.processInfo.endActivity(token)
            backgroundActivity = nil
            keepsRunningInBackground = false
        }
    }

    /// A preference changed somewhere (Settings, `defaults write`): re-read the ones the
    /// core and the views depend on.
    public func preferencesChanged() {
        guard !isResettingLocalData else { return }
        do { try stageNativeAppSettings() }
        catch { appSettingsError = Strings.error(error) }
        appSettingsSync = engine.settingsSyncStatus()
        refreshAppSettings(force: true)
        let p = prefs
        if !p.accomplishmentsEnabled { isShowingAccomplishments = false }
        if selectedSyncMethod != p.syncMethod {
            selectedSyncMethod = p.syncMethod
            engine.stopNextcloudPush()
            syncDebounce?.cancel(); syncDebounce = nil
            syncWaitingForExchange = false
            nearbySyncing = false
            nearbyWaiting = false
            syncError = nil
            syncFailureKind = nil
            banner = nil
        }
        engine.setDayPeriodTasksInToday(visible: p.showDayPeriodTasksInToday)
        do { try Self.applySummaryOptions(p, to: engine) }
        catch { appSettingsError = Strings.error(error) }
        refresh()
        if p.modifier != modifier { modifier = p.modifier }
        if p.colorful != colorful { colorful = p.colorful }
        updateDockBadge()
        p.writeCliConfig(to: dataDir)
        applyP2pSetting()
        updateBackgroundActivity()
        syncStatus = engine.syncStatus()
    }

    public func setProjectsExpanded(_ on: Bool) {
        projectsExpanded = on
        defaults.set(!on, forKey: PrefKey.projectsCollapsed)
    }
    public func setTagsExpanded(_ on: Bool) {
        tagsExpanded = on
        defaults.set(!on, forKey: PrefKey.tagsCollapsed)
    }

    // MARK: Views

    public func showAccomplishments() {
        guard prefs.accomplishmentsEnabled else { return }
        if view == .search { go(to: .today) }
        selection.removeAll()
        isShowingAccomplishments = true
    }

    public func go(to view: View) {
        isShowingAccomplishments = false
        selection.removeAll()
        archiveLimit = 100
        self.view = view
        if view == .search {
            isSearchPresented = true
        } else if isSearchPresented {
            isSearchPresented = false
        }
        refresh()
    }

    /// The sidebar entries in order: what ⌘1…⌘9 and next/previous view step through.
    public var orderedViews: [View] {
        sidebar.fixed.map(\.view)
            + (projectsExpanded ? sidebar.projects.map(\.view) : [])
            + (tagsExpanded ? sidebar.tags.map(\.view) : [])
    }
    public func stepView(_ delta: Int) {
        let views = orderedViews
        guard !views.isEmpty else { return }
        let pos = views.firstIndex(of: view) ?? 0
        let next = ((pos + delta) % views.count + views.count) % views.count
        go(to: views[next])
    }
    public func jump(to index: Int) {
        let views = orderedViews
        guard index >= 0, index < views.count else { return }
        go(to: views[index])
    }

    public func searchPresentationChanged(_ presented: Bool) {
        if presented, view != .search {
            go(to: .search)
        } else if !presented, view == .search {
            searchText = ""
            go(to: .today)
        }
    }
    public func searchTextChanged() {
        if view == .search { refresh() }
    }
    public func showMoreArchive() {
        archiveLimit += 200
        refresh()
    }

    /// Recompute what the window shows from the engine.
    public func refresh() {
        refreshAppSettings()
        refreshListing()
    }

    private func refreshListing() {
        if isShowingAccomplishments { accomplishmentsRevision &+= 1 }
        sidebar = engine.sidebar()
        let requestedView = view
        let requestedDay = engine.listingWithDayStatus(view: view, archiveLimit: archiveLimit)
        let completedPeriod = (view == .morning || view == .tonight)
            && (requestedDay.status.completion == .periodComplete || requestedDay.status.completion == .dayComplete)
        if !engine.viewExists(view: view) && !completedPeriod {
            // An empty unplanned slot, or a deleted project/tag, safely returns to Today.
            view = .today
        }
        let day = view == requestedView ? requestedDay : engine.listingWithDayStatus(view: view, archiveLimit: archiveLimit)
        listing = view == .search ? engine.search(query: searchText) : day.listing
        dayStatus = day.status
        selection = selection.intersection(Set(allRowIds))
        todayOpenCount = engine.todayOpenCount()
        syncStatus = engine.syncStatus()
        updateDockBadge()
    }

    public func refreshAppSettings(force: Bool = false) {
        appSettingsSync = engine.settingsSyncStatus()
        // A failed initial full seed has no applied native baseline. Applying an
        // empty core or pretending the current defaults were staged loses retry intent.
        guard lastNativeSettings != nil else { return }
        guard force || portableRevision != appSettingsSync.revision else { return }
        do {
            try PortableAppSettings.apply(engine.portableSettingsJson(), to: defaults)
            engine.setDayPeriodTasksInToday(visible: prefs.showDayPeriodTasksInToday)
            try Self.applySummaryOptions(prefs, to: engine)
            portableRevision = appSettingsSync.revision
            lastNativeSettings = try PortableAppSettings.encode(defaults)
            colorful = prefs.colorful
            appSettingsError = nativeSettingsStageError
            refreshListing()
        } catch { appSettingsError = Strings.error(error) }
    }

    private func stageNativeAppSettings(explicit: Bool = false) throws {
        let current = try PortableAppSettings.encode(defaults)
        // Rollback emits a defaults notification too. It is not a successful retry.
        guard explicit || lastNativeSettings != current else { return }
        let changes = try PortableAppSettings.changes(from: lastNativeSettings, to: current)
        var intent = try JSONSerialization.jsonObject(with: Data(changes.utf8)) as! [String: Any]
        if let pendingNativeSettingsIntent {
            let pending = try JSONSerialization.jsonObject(with: Data(pendingNativeSettingsIntent.utf8)) as! [String: Any]
            var values = pending["values"] as! [String: Any]
            values.merge(intent["values"] as! [String: Any]) { _, latest in latest }
            intent["values"] = values
        }
        let document = String(decoding: try JSONSerialization.data(withJSONObject: intent, options: [.sortedKeys]), as: UTF8.self)
        let previous = try engine.portableSettingsJson()
        do {
            _ = try engine.stagePortableSettings(json: document)
            lastNativeSettings = current
            pendingNativeSettingsIntent = nil
            nativeSettingsStageError = nil
            appSettingsError = nil
        } catch {
            pendingNativeSettingsIntent = document
            nativeSettingsStageError = Strings.error(error)
            appSettingsError = nativeSettingsStageError
            try PortableAppSettings.apply(previous, to: defaults)
            throw error
        }
    }

    public func setAppSettingsSync(_ enabled: Bool) {
        guard !isDemo else { return }
        do {
            try stageNativeAppSettings(explicit: true)
            refreshAppSettings(force: true)
            appSettingsSync = try engine.setSettingsSyncEnabled(enabled: enabled)
            appSettingsError = nil
            if enabled { sync() }
        } catch { appSettingsError = Strings.error(error) }
    }
    public var canRetryAppSettings: Bool { pendingNativeSettingsIntent != nil }
    public func retryAppSettings() {
        guard canRetryAppSettings else { return }
        do {
            try stageNativeAppSettings(explicit: true)
            refreshAppSettings(force: true)
            if appSettingsSync.enabled { sync() }
        } catch { appSettingsError = Strings.error(error) }
    }

    public func chooseAppSettingsBootstrap(_ choice: SettingsBootstrapChoice, reviewID: String) {
        guard lastNativeSettings != nil, !canRetryAppSettings else { return }
        do {
            _ = try engine.setSettingsBootstrapChoice(choice: choice, expectedReviewId: reviewID)
            appSettingsSync = engine.settingsSyncStatus()
            appSettingsError = nil
            sync()
        } catch { appSettingsError = Strings.error(error) }
    }

    public func exportAppSettings(_ url: URL) {
        do {
            try stageNativeAppSettings(explicit: true)
            refreshAppSettings(force: true)
            apply(try engine.exportSettings(path: url.path))
        } catch { appSettingsError = Strings.error(error) }
    }

    private func adoptImportedAppSettings() throws {
        // The core has validated and committed the complete import. The old local
        // retry must never replay over it, including after a failed initial seed.
        pendingNativeSettingsIntent = nil
        nativeSettingsStageError = nil
        appSettingsError = nil
        let committed = try engine.portableSettingsJson()
        lastNativeSettings = committed
        try PortableAppSettings.apply(committed, to: defaults)
        // The committed values are now the baseline. Only native choices missing
        // from a partial import need seeding; imported choices are already durable.
        try stageNativeAppSettings(explicit: true)
        refreshAppSettings(force: true)
    }

    public func importAppSettings(_ url: URL) {
        do {
            let outcome = try engine.importSettings(path: url.path)
            try adoptImportedAppSettings()
            apply(outcome)
        } catch {
            if canRetryAppSettings, let nativeSettingsStageError {
                appSettingsError = nativeSettingsStageError
                toast(Strings.error(error))
            } else { appSettingsError = Strings.error(error) }
        }
    }

    public func cancelFolderCopy() {
        guard folderCopyInProgress else { return }
        folderCopyCancellationRequested = true
        _ = folderCopyOperation?.cancel()
    }
    public var canCopyFolder: Bool {
        !isDemo && !isResettingLocalData && !syncInProgress && prefs.nextcloud(keychain: keychain) != nil
            && defaults.string(forKey: PrefKey.nextcloudFolder) != "momentum"
    }

    @discardableResult public func copyToMomentumFolder() async -> Bool {
        guard canCopyFolder, let source = prefs.nextcloud(keychain: keychain) else { return false }
        isSyncing = true
        folderCopyCancellationRequested = false
        folderCopyInProgress = true
        folderCopyMessage = nil
        syncDebounce?.cancel(); syncDebounce = nil
        engine.p2pStop()
        let operation = folderCopyFactory(engine, source)
        folderCopyOperation = operation
        defer {
            folderCopyOperation = nil
            folderCopyInProgress = false
            isSyncing = false
            applyP2pSetting()
            refresh()
            resumeSyncAfterExchange()
        }
        do {
            let report = try await withTaskCancellationHandler {
                try await operation.run()
            } onCancel: { _ = operation.cancel() }
            try Task.checkCancellation()
            if folderCopyCancellationRequested { throw CancellationError() }
            guard report.verified, report.sourceFolder == source.folder, report.targetFolder == "momentum",
                  prefs.nextcloud(keychain: keychain) == source else { throw CocoaError(.fileReadCorruptFile) }
            defaults.set(report.targetFolder, forKey: PrefKey.nextcloudFolder)
            if source.optimized { prefs.rememberOptimizedConnection(prefs.nextcloudConnectionIdentity) }
            prefs.writeCliConfig(to: dataDir)
            folderCopyMessage = String(localized: "Sync folder copied and verified. This device now uses momentum.", bundle: .module)
            return true
        } catch is CancellationError {
            folderCopyMessage = String(localized: "Folder copy was cancelled. The original folder stays intact.", bundle: .module)
        } catch { folderCopyMessage = Strings.error(error) }
        return false
    }

    private static func applySummaryOptions(_ prefs: Preferences, to engine: Engine) throws {
        try engine.setDeviceSummaryOptions(enabled: prefs.morningSummaryEnabled,
            time: prefs.morningSummaryTime, weekdays: prefs.morningSummaryWeekdays, sections: prefs.morningSummarySections)
    }

    private func updateDockBadge() {
        notifier?.updateBadge(engine.taskCount(mode: prefs.dockBadgeMode.taskCountMode))
    }

    /// After a local change: refresh, keep the system search index fresh, upload later.
    private func changed() {
        refresh()
        indexer?.reindex(engine.allTasks())
        scheduleSync()
    }

    private func reloadExternalTasks() {
        guard !isResettingLocalData, !isSyncing, engine.reloadFromDisk() else { return }
        changed()
    }

    /// The engine already applied the socket command. Refresh system integrations too.
    public func cliStoreChanged() {
        guard !isResettingLocalData else { return }
        prefs.readCliConfig(from: dataDir)
        changed()
    }

    public var allRowIds: [String] {
        listing.sections.flatMap { s in
            s.rows.compactMap { r -> String? in
                if case .task(let row) = r, row.occurrence == nil { return row.id }
                return nil
            }
        }
    }
    public func row(_ id: String) -> TaskRow? {
        for s in listing.sections {
            for r in s.rows {
                if case .task(let row) = r, row.id == id { return row }
            }
        }
        return nil
    }

    /// The selected tasks in list order: the targets of every task command.
    public var targets: [String] {
        allRowIds.filter { selection.contains($0) }
    }
    /// The one selected task, for the commands that act on a single row.
    public var target: String? {
        targets.count == 1 ? targets.first : nil
    }
    public var selectedTopLevel: [String] {
        targets.filter { row($0)?.isSubtask == false }
    }

    public func dragTransfer(for id: String) -> TaskTransfer? {
        guard let item = row(id), !item.archived, item.occurrence == nil else { return nil }
        let ids = selection.contains(id) ? targets : [id]
        return TaskTransfer(ids: ids.filter { row($0)?.archived == false })
    }
    /// What the list's drag container hands over for the rows the system lifted: one
    /// item per live task, in list order, whichever order the rows were selected in.
    public func dragPayload(for ids: [String]) -> [TaskTransfer] {
        let wanted = Set(ids)
        return allRowIds
            .filter { wanted.contains($0) && row($0)?.archived == false }
            .map { TaskTransfer(ids: [$0]) }
    }

    // MARK: Applying outcomes

    public func apply(_ o: Outcome, undoName: String? = nil) {
        if o.changed {
            changed()
        }
        if let id = o.undo {
            undoNames[id] = undoName ?? o.message.map(Strings.undoName) ?? String(localized: "Change", bundle: .module)
            // The core keeps 50 batches; names for older ones can never be asked for again.
            if undoNames.count > 60 {
                for old in undoNames.keys.sorted().prefix(undoNames.count - 50) {
                    undoNames[old] = nil
                }
            }
        }
        if let m = o.message {
            let completed: Bool
            switch m {
            case .taskCompleted, .taskCompletedArchived, .tasksCompleted, .tasksCompletedArchived:
                completed = true
            default:
                completed = false
            }
            toast(Strings.message(m), undo: o.undo, celebratesCompletion: completed)
            if completed, prefs.completionSound {
                sounds?.playCompletion(prefs.completionSoundChoice)
            }
        }
        if o.syncNow, prefs.syncConfigured {
            sync()
        }
    }

    public func toast(_ text: String, undo: UInt64? = nil, celebratesCompletion: Bool = false) {
        let t = Toast(text: text, undo: undo, celebratesCompletion: celebratesCompletion)
        toasts.append(t)
        if toasts.count > 3 { toasts.removeFirst() }
        Task { [weak self] in
            try? await Task.sleep(for: .seconds(6))
            self?.dismissToast(t.id)
        }
    }
    public func dismissToast(_ id: UUID) {
        toasts.removeAll { $0.id == id }
    }
    public func undoToast(_ t: Toast) {
        dismissToast(t.id)
        if let id = t.undo {
            undoNames[id] = nil
            apply(engine.undoBatch(id: id))
        }
    }
    public func undo() {
        if let id = engine.undoTop() { undoNames[id] = nil }
        apply(engine.undo())
    }
    /// The Edit menu's item: "Undo Delete" rather than a bare "Undo".
    public var undoMenuTitle: String {
        if let id = engine.undoTop(), let name = undoNames[id] {
            return String(localized: "Undo \(name)", bundle: .module)
        }
        return String(localized: "Undo", bundle: .module)
    }

    // MARK: Creating

    public func addTask(_ text: String) {
        apply(engine.addTask(text: text, view: view))
    }
    public func addFromText(_ text: String) {
        apply(engine.addFromText(text: text, view: view))
    }
    @discardableResult
    public func addTaskForToday(_ text: String) -> Bool {
        let outcome = engine.addTaskForToday(text: text)
        apply(outcome)
        return outcome.changed
    }
    public func addTask(withNotes text: String, notes: String?, due: String?) {
        apply(engine.addTaskWithNotes(text: text, notes: notes, due: due))
    }
    public func toggleVoiceQuickAdd() {
        if voiceQuickAdd.isCapturing { voiceQuickAdd.stop() }
        else { startVoiceQuickAdd() }
    }

    public func startVoiceQuickAdd() {
        guard sheet == nil, !isShowingAccomplishments else { return }
        let view = view
        voiceQuickAdd.start {
            VoiceQuickAdd.Destination(view: view, projects: self.engine.projects(), tags: self.engine.tags())
        } commit: { drafts, view in
            let outcome = try self.engine.createTaskBatch(drafts: drafts, view: view)
            self.apply(outcome, undoName: String(localized: "Add Tasks", bundle: .module))
        }
    }

    @discardableResult public func createTask(_ draft: TaskDraft) -> Outcome {
        let outcome = engine.createTask(draft: draft, view: view)
        apply(outcome)
        return outcome
    }
    @discardableResult public func saveTask(_ id: String, _ draft: TaskDraft) -> Outcome {
        let outcome = engine.saveTask(id: id, draft: draft)
        apply(outcome)
        return outcome
    }
    public func addSubtask(_ parent: String, _ title: String) {
        apply(engine.addSubtask(parentId: parent, title: title))
    }
    public func duplicate(_ id: String) {
        apply(engine.duplicateTask(id: id))
        if let new = engine.lastAddedId() { selection = [new] }
    }
    public func copyTitle(_ id: String) {
        guard let title = engine.taskTitle(id: id) else { return }
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString(title, forType: .string)
        toast(String(localized: "Title copied", bundle: .module))
    }
    public func requestQuickAddFocus() {
        quickAddFocusRequest += 1
    }
    public func newTask() {
        sheet = .newTask
    }
    public func open(_ id: String) {
        if let configuration = row(id)?.occurrence?.repeatCfgId {
            sheet = .repeatConfiguration(configuration)
        } else { sheet = .editTask(id) }
    }

    // MARK: Completing, deleting

    private func applyTaskMutation(_ outcome: Outcome, affected: [String]) {
        let before = allRowIds
        apply(outcome)
        if outcome.changed, before.contains(where: affected.contains) {
            taskFocusID = TaskMutationFocus.replacement(before: before, after: allRowIds, affected: affected)
            taskFocusRequest += 1
        }
    }

    public func setDone(_ id: String, _ done: Bool) {
        applyTaskMutation(engine.setDone(id: id, done: done), affected: [id])
    }
    public func toggleDone(_ ids: [String]) {
        guard !ids.isEmpty else { return }
        applyTaskMutation(ids.count == 1 ? engine.toggleDone(id: ids[0]) : engine.bulkDone(ids: ids), affected: ids)
    }
    public func delete(_ ids: [String]) {
        guard !ids.isEmpty else { return }
        applyTaskMutation(ids.count == 1 ? engine.deleteTask(id: ids[0]) : engine.bulkDelete(ids: ids), affected: ids)
    }

    // MARK: Day moves

    public func toggleToday(_ ids: [String]) {
        guard !ids.isEmpty else { return }
        applyTaskMutation(ids.count == 1 ? engine.toggleToday(id: ids[0]) : engine.planForToday(ids: ids), affected: ids)
    }
    public func toggleSlot(_ ids: [String], _ slot: Slot) {
        applyTaskMutation(engine.toggleSlot(ids: ids, slot: slot), affected: ids)
    }
    public func moveToTomorrow(_ ids: [String]) {
        applyTaskMutation(engine.moveToTomorrow(ids: ids), affected: ids)
    }
    public func moveToNextWeek(_ ids: [String]) {
        applyTaskMutation(engine.moveToNextWeek(ids: ids), affected: ids)
    }
    /// The context menu's weekday items: `days` after today.
    public func moveInDays(_ ids: [String], _ days: Int64) {
        applyTaskMutation(engine.moveToDay(ids: ids, day: dayOffset(day: today(), days: days)), affected: ids)
    }
    public func moveToProject(_ ids: [String], _ projectId: String) {
        applyTaskMutation(engine.moveToProject(ids: ids, projectId: projectId), affected: ids)
    }
    public func addTag(_ ids: [String], tagId: String) {
        apply(engine.addTagTo(ids: ids, tagId: tagId))
    }
    public func addTag(_ ids: [String], name: String) {
        apply(engine.addTagByName(ids: ids, name: name))
    }
    @discardableResult
    public func drop(_ ids: [String], on dest: View) -> Bool {
        let out = engine.dropTasks(ids: ids, dest: dest)
        applyTaskMutation(out, affected: ids)
        return out.changed
    }
    @discardableResult
    public func reorder(_ moved: [String], before: String) -> Bool {
        let out = engine.reorderTasks(moved: moved, before: before, view: view)
        apply(out, undoName: String(localized: "Reorder", bundle: .module))
        return out.changed
    }
    public func nudge(_ delta: Int32) {
        guard let id = target else { return }
        apply(engine.nudge(id: id, delta: delta, view: view), undoName: String(localized: "Move", bundle: .module))
        selection = [id]
    }
    public func archiveDone() {
        let done = allRowIds.filter { row($0)?.isDone == true }
        applyTaskMutation(engine.archiveDone(), affected: done)
    }

    // MARK: Projects and tags

    public func addProject(_ title: String) {
        if let id = engine.addProject(title: title) {
            changed()
            go(to: .project(id: id))
        }
    }
    public func updateContext(_ v: View, title: String, color: String?) {
        switch v {
        case .project(let id): apply(engine.updateProject(id: id, title: title, color: color))
        case .tag(let id): apply(engine.updateTag(id: id, title: title, color: color))
        default: break
        }
    }
    public func confirmDeleteContext(_ v: View) {
        switch v {
        case .project(let id):
            guard id != inboxProjectId, let p = engine.project(id: id) else { return }
            confirmation = .deleteProject(id: id, name: p.title, tasks: engine.projectTaskCount(id: id))
        case .tag(let id):
            guard let t = engine.tag(id: id) else { return }
            confirmation = .deleteTag(id: id, name: t.title)
        default: break
        }
    }
    public func deleteContext(_ c: Confirmation) {
        switch c {
        case .deleteProject(let id, _, _):
            if view == .project(id: id) { view = .today }
            apply(engine.deleteProject(id: id))
        case .deleteTag(let id, _):
            if view == .tag(id: id) { view = .today }
            apply(engine.deleteTag(id: id))
        }
        confirmation = nil
    }
    public var contextIsEditable: Bool {
        if case .project = view { return true }
        if case .tag = view { return true }
        return false
    }
    public var contextIsDeletable: Bool {
        if case .project(let id) = view { return id != inboxProjectId }
        if case .tag = view { return true }
        return false
    }
    /// Upstream's fixed id for the project that cannot be deleted.
    public let inboxProjectId = "INBOX_PROJECT"

    // MARK: Repeats, reminders, the day turning over

    @discardableResult
    public func saveRepeat(_ id: String, _ draft: RepeatDraft) -> Bool {
        let out = engine.saveRepeat(taskId: id, draft: draft)
        apply(out)
        return out.changed
    }
    public func stopRepeat(_ id: String) {
        apply(engine.stopRepeat(taskId: id))
    }

    public func tick() {
        guard !isResettingLocalData else { return }
        if engine.dayChanged() {
            _ = engine.spawnRepeats()
            changed()
        }
        checkReminders()
        syncStatus = engine.syncStatus()
    }
    public func checkReminders() {
        guard !isResettingLocalData, let notifier else { return }
        let reminders = engine.dueReminders()
        for reminder in reminders {
            notifier.reminder(reminder)
        }
        let summary = engine.morningSummary()
        if let summary {
            notifier.morningSummary(summary)
        }
        // These alerts are sent by the running app. Refresh the Dock from the
        // current task store so a delivered alert cannot restore an older count.
        if (!reminders.isEmpty && prefs.remindersUpdateBadge) || (summary != nil && prefs.summaryUpdatesBadge) {
            updateDockBadge()
        }
    }
    public func completeFromNotification(_ id: String) {
        apply(engine.setDone(id: id, done: true))
    }
    public func snooze(_ id: String, minutes: UInt32) {
        apply(engine.snooze(id: id, minutes: minutes))
    }
    public func completeByTitle(_ title: String) {
        apply(engine.completeByTitle(title: title))
    }
    public func showSearch(for title: String) {
        go(to: .search)
        searchText = title
        refresh()
    }

    @discardableResult
    public func showSearchForTask(_ id: String) -> Bool {
        guard let title = engine.taskTitle(id: id) else { return false }
        if let sheet {
            pendingSearchTaskId = id
            // Editors save on disappearance; resolve the title after that save.
            // Creation and other drafts stay open until their owner finishes them.
            if case .editTask = sheet { self.sheet = nil }
            return true
        }
        showSearch(for: title)
        return true
    }

    public func sheetDismissed() {
        guard let id = pendingSearchTaskId else { return }
        pendingSearchTaskId = nil
        if let title = engine.taskTitle(id: id) { showSearch(for: title) }
    }

    // MARK: Sync

    @discardableResult
    func pollNextcloudPush() -> Bool {
        guard automaticSyncAllowed, let settings = prefs.nextcloud(keychain: keychain) else {
            engine.stopNextcloudPush()
            return false
        }
        if !mainWindowVisible {
            engine.stopNextcloudPush()
        } else if engine.nextcloudPushHint(settings: settings) {
            syncHintPending = true
            scheduleSync()
        }
        return true
    }

    /// Keep the first edit deadline so sustained editing cannot postpone an upload.
    private func scheduleSync() {
        syncActivityAt = ProcessInfo.processInfo.systemUptime
        scheduleSyncAfter(syncEditWindowRemaining)
    }

    private var syncEditWindowRemaining: UInt64 {
        let elapsedMs = UInt64(max(0, ProcessInfo.processInfo.systemUptime - automaticSyncAttemptAt) * 1_000)
        return syncFirstEditDelayMs(sinceExchangeMs: elapsedMs)
    }

    private func resumeSyncAfterExchange() {
        guard syncWaitingForExchange else { return }
        syncWaitingForExchange = false
        scheduleSyncAfter(syncEditWindowRemaining)
    }

    private func scheduleSyncAfter(_ interval: UInt64) {
        guard !isDemo, prefs.autoSync, prefs.syncConfigured,
              syncDebounce == nil, !syncWaitingForExchange else { return }
        syncDebounce = Task { [weak self] in
            do { try await Task.sleep(for: .milliseconds(Int64(interval))) } catch { return }
            guard !Task.isCancelled, let self else { return }
            self.syncDebounce = nil
            guard self.automaticSyncAllowed else { return }
            if self.isSyncing {
                self.syncWaitingForExchange = true
                return
            }
            guard self.syncHintPending || self.engine.pendingCount() > 0 else { return }
            let remaining = self.syncEditWindowRemaining
            if remaining > 0 {
                self.scheduleSyncAfter(remaining)
                return
            }
            self.syncHintPending = false
            self.sync()
        }
    }

    /// Called only after confirming the connection's one-way protocol upgrade.
    public func upgradeOptimizedSync(expectedIdentity: String) {
        guard !isDemo, !isSyncing, prefs.syncConfigured, !prefs.nextcloudOptimized,
              prefs.nextcloudConnectionIdentity == expectedIdentity else { return }
        prefs.rememberOptimizedConnection(prefs.nextcloudConnectionIdentity)
        prefs.writeCliConfig(to: dataDir)
        preferencesChanged()
        sync()
    }

    public func sync() {
        guard !isResettingLocalData else { return }
        guard !isDemo else {
            toast(String(localized: "Sync is unavailable in preview mode. Open Momentum normally to sync your tasks.", bundle: .module))
            return
        }
        if prefs.p2pEnabled {
            guard !syncInProgress else { return }
            applyP2pSetting(manual: true)
            guard engine.p2pRunning() else { return }
            nearbySyncing = true
            nearbyWaiting = false
            syncError = nil
            do {
                _ = try engine.p2pSyncNow()
            } catch {
                nearbySyncing = false
                syncError = Strings.error(error)
            }
            return
        }
        guard prefs.syncEnabled else {
            if !prefs.p2pEnabled {
                toast(String(localized: "Sync is turned off. Turn it on in Settings.", bundle: .module))
            }
            return
        }
        guard var settings = prefs.nextcloud(keychain: keychain) else {
            banner = String(localized: "Sync needs attention: Nextcloud sync is not configured", bundle: .module)
            syncError = banner
            return
        }
        guard !isSyncing else { return }
        if engine.nextcloudOptimizedRequired(settings: settings) {
            settings.optimized = true
            prefs.rememberOptimizedConnection(prefs.nextcloudConnectionIdentity)
        }
        let connection = settings
        let cancellation = SyncCancellation()
        runNextcloud(cancellation: cancellation) { engine in
            try engine.syncNextcloudCancellable(settings: connection, cancellation: cancellation)
        }
    }

    /// Publish this Mac's tasks as the server copy, keeping the damaged copy on the
    /// server as sync-data.json.damaged. Offered only for a damaged server copy, after
    /// the person confirmed that this Mac's tasks should win.
    public func replaceServerCopy() {
        guard !isDemo, !isResettingLocalData, !isSyncing,
              let settings = prefs.nextcloud(keychain: keychain) else { return }
        let cancellation = SyncCancellation()
        runNextcloud(cancellation: cancellation) { engine in
            try engine.replaceRemoteSyncFile(settings: settings, cancellation: cancellation)
        }
    }

    @discardableResult
    func runNextcloud(cancellation: SyncCancellation? = nil,
                      _ work: @escaping @Sendable (Engine) throws -> SyncReport) -> Task<Void, Never> {
        automaticSyncAttemptAt = ProcessInfo.processInfo.systemUptime
        isSyncing = true
        nextcloudCancellation = cancellation
        // Keep progress tied to this exchange, even when polls finish in quick succession.
        let progress = Task { [weak self] in
            do { try await Task.sleep(for: .seconds(1)) } catch { return }
            self?.syncIsSlow = true
        }
        let engine = self.engine
        let task = Task { [weak self] in
            let result = await Task.detached(priority: .utility) { () -> Result<SyncReport, Error> in
                do { return .success(try work(engine)) } catch { return .failure(error) }
            }.value
            progress.cancel()
            guard let self else { return }
            self.isSyncing = false
            self.syncIsSlow = false
            self.nextcloudTask = nil
            self.nextcloudCancellation = nil
            guard !self.isResettingLocalData else { return }
            self.refreshAppSettings()
            switch result {
            case .success(let r):
                self.banner = nil
                self.syncError = nil
                self.syncFailureKind = nil
                self.refresh()
                self.indexer?.reindex(engine.allTasks())
                if r.downloaded || r.uploaded {
                    self.toast(Strings.message(.synced(opsUploaded: r.opsUploaded)))
                }
            case .failure(let e):
                // A file event skipped during the exchange might not fire
                // again. Refresh any durable edit without hiding the failure.
                self.reloadExternalTasks()
                self.syncError = Strings.error(e)
                self.syncFailureKind = Strings.syncFailureKind(e)
                let headline = self.syncFailureKind.map(Strings.syncFailureHeadline) ?? Strings.error(e)
                switch e {
                case CoreError.Actionable, CoreError.NotConfigured:
                    // A problem the user can fix: a banner that stays, not a toast.
                    self.banner = String(localized: "Sync needs attention: \(headline)", bundle: .module)
                case CoreError.Busy:
                    break // another cycle is running; it will report
                default:
                    self.toast(String(localized: "Sync failed: \(headline)", bundle: .module))
                }
            }
            self.applyP2pSetting()
            self.resumeSyncAfterExchange()
        }
        nextcloudTask = task
        return task
    }
    public func dismissBanner() {
        banner = nil
    }

    public var syncCaption: String? {
        // Reading an observable value keeps views current after defaults changes.
        _ = selectedSyncMethod
        if isDemo { return String(localized: "Preview mode · Sync is off", bundle: .module) }
        if showsSyncProgress { return String(localized: "Syncing…", bundle: .module) }
        if syncError != nil { return String(localized: "Sync needs attention", bundle: .module) }
        switch prefs.syncMethod {
        case .off: return nil
        case .nextcloud:
            return syncStatus.lastNextcloudMs > 0
                ? String(localized: "Last synced \(Strings.ago(syncStatus.lastNextcloudMs))", bundle: .module)
                : Strings.notSyncedYet
        case .libresync:
            if nearbyWaiting && syncStatus.linkedDevices > 0 { return String(localized: "Waiting for a linked device", bundle: .module) }
            if syncStatus.linkedDevices == 0 { return String(localized: "No linked devices", bundle: .module) }
            return syncStatus.lastNearbyMs > 0
                ? String(localized: "Last synced \(Strings.ago(syncStatus.lastNearbyMs))", bundle: .module)
                : Strings.notSyncedYet
        }
    }
    public var syncAvailable: Bool {
        _ = selectedSyncMethod
        return !isDemo && prefs.syncMethod != .off
    }

    // MARK: Backup

    public var canRestoreBackup: Bool { sheet == nil && !folderCopyInProgress && !isResettingLocalData }
    public private(set) var hasBackupRecovery = false
    public private(set) var isResettingLocalData = false
    public var canResetLocalData: Bool { canRestoreBackup && !isDemo }

    public func resetLocalData(_ action: LocalDataReset) async throws {
        guard canResetLocalData else { throw CoreError.Busy }
        isResettingLocalData = true

        defaults.set(SyncMethod.off.rawValue, forKey: PrefKey.syncMethod)
        selectedSyncMethod = .off
        let offConfig = Result { try prefs.writeCliConfigChecked(to: dataDir) }
        syncDebounce?.cancel()
        syncDebounce = nil
        syncHintPending = false
        _ = nextcloudCancellation?.cancel()
        let exchange = nextcloudTask
        let engine = self.engine
        let stopTransport = Task.detached(priority: .utility) {
            _ = engine.cancelNextcloud()
            engine.p2pStop()
        }

        await reminders.suspendForLocalReset()
        await stopTransport.value
        await exchange?.value
        nearbySyncing = false
        nearbyWaiting = false
        p2pInfo = nil
        pairingCode = nil
        refreshDevices()
        syncError = nil
        syncFailureKind = nil
        banner = nil
        var tasksErased = false
        var settingsRestored = false
        defer {
            reminders.finishLocalReset(eraseTasks: tasksErased, resetSettings: settingsRestored)
            isResettingLocalData = false
            preferencesChanged()
            refreshBackupRecovery()
        }

        try offConfig.get()
        if action.resetSettings {
            try keychain.deleteChecked(Keychain.nextcloud)
            try keychain.deleteChecked(Keychain.encryption)
            try keychain.deleteNearbySyncCredentials()
        }
        try await Task.detached(priority: .userInitiated) {
            try engine.resetLocalData(eraseTasks: action.eraseTasks, resetSettings: action.resetSettings)
        }.value
        if action.eraseTasks {
            tasksErased = true
            undoNames.removeAll()
            toasts.removeAll()
            confirmation = nil
            pendingSearchTaskId = nil
            searchText = ""
            go(to: .today)
            indexer?.clearTaskIndex()
            let remainingTasks = engine.allTasks()
            if !remainingTasks.isEmpty { indexer?.reindex(remainingTasks) }
            notifier?.clearTaskNotifications()
        }
        if action.resetSettings {
            settingsRestored = true
            Preferences.restoreDefaults(defaults)
            projectsExpanded = true
            tagsExpanded = true
            pendingNativeSettingsIntent = nil
            nativeSettingsStageError = nil
            appSettingsError = nil
            // The reset payload has no prior portable values. Seed from the native
            // defaults, never from values retained in the old preferences.
            lastNativeSettings = nil
            try stageNativeAppSettings(explicit: true)
            try prefs.writeCliConfigChecked(to: dataDir)
        }
    }

    public func refreshBackupRecovery() { hasBackupRecovery = engine.hasBackupRecovery() }

    public func restoreBackupRecovery() {
        guard canRestoreBackup else { return }
        defer { if selectedSyncMethod == .libresync { applyP2pSetting() } }
        do {
            apply(try engine.restoreBackupRecovery())
            refreshBackupRecovery()
        } catch { toast(Strings.error(error)) }
    }

    public func importBackup(_ url: URL, restoreSettings: Bool = false) {
        guard canRestoreBackup else { return }
        let scoped = url.startAccessingSecurityScopedResource()
        defer {
            if scoped { url.stopAccessingSecurityScopedResource() }
            if selectedSyncMethod == .libresync { applyP2pSetting() }
        }
        do {
            let outcome = try engine.importBackupWithSettings(path: url.path, restoreSettings: restoreSettings)
            apply(outcome)
            refreshBackupRecovery()
            if restoreSettings { try adoptImportedAppSettings() }
            else { refreshAppSettings() }
        } catch { toast(Strings.error(error)) }
    }
    public func exportBackup(_ url: URL, includeSettings: Bool = false) {
        let scoped = url.startAccessingSecurityScopedResource()
        defer { if scoped { url.stopAccessingSecurityScopedResource() } }
        do {
            if includeSettings {
                try stageNativeAppSettings(explicit: true)
                refreshAppSettings(force: true)
            }
            apply(try engine.exportBackupWithSettings(path: url.path, includeSettings: includeSettings))
        } catch { toast(Strings.error(error)) }
    }

    // MARK: Nearby devices

    /// The LibreSync transport runs while the provider is selected and, when background
    /// sync is off, only while the window is showing. `manual` is Sync Now: it may start
    /// the transport for one exchange even while automatic sync is paused.
    public func applyP2pSetting(manual: Bool = false) {
        let want = !isDemo && !isResettingLocalData && prefs.p2pEnabled && !isSyncing && (manual || mainWindowVisible || prefs.backgroundSync)
        if want, !engine.p2pRunning() {
            do {
                p2pInfo = try engine.p2pStart(
                    delegate: P2pBridge(state: self),
                    secrets: KeychainSecretStore(keychain: keychain),
                    deviceName: Host.current().localizedName ?? "Mac",
                    demoKeyDir: nil)
                if let code = ProcessInfo.processInfo.environment["MOMENTUM_P2P_CODE"] {
                    engine.p2pBeginPairingWith(code: code)
                }
            } catch {
                syncError = Strings.message(.nearbyStartFailed(error: Strings.error(error)))
                toast(syncError!)
            }
        } else if !want, engine.p2pRunning() {
            engine.p2pStop()
            p2pInfo = nil
        }
        syncStatus = engine.syncStatus()
    }
    public func handle(_ event: P2pEvent) {
        guard !isResettingLocalData else { return }
        switch event {
        case .syncStarted:
            guard prefs.p2pEnabled, !isDemo else { return }
            nearbySyncing = true
            nearbyWaiting = false
            syncError = nil
        case .syncWaiting:
            guard prefs.p2pEnabled, !isDemo else { return }
            nearbySyncing = false
            nearbyWaiting = true
            syncError = nil
            syncStatus = engine.syncStatus()
        case .syncCompleted(_, let error):
            guard prefs.p2pEnabled, !isDemo else { return }
            nearbySyncing = false
            nearbyWaiting = false
            syncError = error
            syncStatus = engine.syncStatus()
        case .started(let port):
            if var info = p2pInfo {
                info.port = port
                p2pInfo = info
            }
        case .storeChanged:
            let previous = syncStatus.lastNearbyMs
            refresh()
            if syncStatus.lastNearbyMs > previous { syncError = nil; nearbyWaiting = false }
            indexer?.reindex(engine.allTasks())
        case .statusChanged:
            let previous = syncStatus.lastNearbyMs
            syncStatus = engine.syncStatus()
            if syncStatus.lastNearbyMs > previous { syncError = nil; nearbyWaiting = false }
        case .devicesChanged, .discoveryUpdated:
            refreshDevices()
            syncStatus = engine.syncStatus()
        case .notice(let message):
            switch message {
            case .linkedWith:
                pairingFailed = false
                devicesClosed()
            case .linkFailed, .linkDeclined: pairingFailed = true
            default: break
            }
            toast(Strings.message(message))
        }
    }
    public private(set) var preferTailscale = false
    public func setPreferTailscale(_ enabled: Bool) throws {
        try engine.p2pSetPreferTailscale(enabled: enabled)
        refreshDevices()
    }
    public func editDevice(id: String, name: String, address: String) throws {
        try engine.p2pEditDevice(deviceId: id, name: name, address: address)
        refreshDevices()
    }
    public func refreshDevices() {
        preferTailscale = engine.p2pPreferTailscale()
        nearbyLinked = engine.p2pDevices()
        nearbyDiscovered = engine.p2pDiscovered()
    }
    public func showDevices() {
        guard !isDemo else { sync(); return }
        guard prefs.p2pEnabled else {
            toast(String(localized: "Turn on nearby sync in Settings first.", bundle: .module))
            return
        }
        if !engine.p2pRunning() { applyP2pSetting(manual: true) }
        pairingFailed = false
        pairingCode = engine.p2pBeginPairing()
        p2pInfo = engine.p2pInfo()
        refreshDevices()
        sheet = .devices
    }
    /// The Nearby Devices sheet closed: the pairing window and discovery stop with it.
    public func devicesClosed() {
        engine.p2pEndPairing()
        pairingCode = nil
        syncStatus = engine.syncStatus()
    }
    public func link(_ device: NearbyDevice, code: String) {
        guard let address = device.address else { return }
        link(address: address, code: code)
    }
    public func link(address: String, code: String) {
        pairingFailed = false
        do {
            try engine.p2pLink(address: address, code: code)
            toast(Strings.message(.linking))
        } catch {
            pairingFailed = true
            toast(Strings.error(error))
        }
    }
    public func unlink(_ device: NearbyDevice) {
        engine.p2pUnlink(deviceId: device.deviceId)
        refreshDevices()
    }

    // MARK: URLs and the command line

    /// `momentum://add?title=&notes=&due=&tags=`, `momentum://create-task`,
    /// `momentum://complete-task?title=`.
    public func handle(url: URL) {
        guard let action = TaskURLAction(url: url) else { return }
        switch action {
        case .create(let text, let notes, let due):
            addTask(withNotes: text, notes: notes, due: due)
        case .complete(let title): completeByTitle(title)
        }
    }

    /// `Momentum --add "title"`, `--today`, `--search q`, `--quick-add`, `--background`.
    /// Returns whether the main window should be shown.
    @discardableResult
    public func handle(arguments: [String]) -> Bool {
        var show = true
        var it = arguments.dropFirst().makeIterator()
        while let a = it.next() {
            switch a {
            case "--add":
                if let t = it.next() { addTaskForToday(t) }
                show = false
            case "--today":
                go(to: .today)
            case "--search":
                if let q = it.next() { showSearch(for: q) }
            case "--background", "--quick-add":
                show = false
            default:
                break
            }
        }
        return show
    }
}
#endif
