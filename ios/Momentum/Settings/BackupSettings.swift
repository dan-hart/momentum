// SPDX-License-Identifier: GPL-3.0-or-later
import MomentumKit
import MomentumMobile
import SwiftUI
import UniformTypeIdentifiers

struct BackupDocument: FileDocument {
    static var readableContentTypes: [UTType] { [.json] }
    var data: Data
    init(data: Data) { self.data = data }
    init(configuration: ReadConfiguration) throws {
        guard let contents = configuration.file.regularFileContents else { throw CocoaError(.fileReadCorruptFile) }
        data = contents
    }
    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: data)
    }
}

struct BackupSettings: View {
    @Environment(MobileAppModel.self) private var model
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var state = BackupState()
    @State private var settingsState = BackupState()
    @State private var importing = false
    @State private var exporting = false
    @State private var confirmingRestore = false
    @State private var confirmingRecovery = false
    @State private var hasRecovery = false
    @State private var includeSettings = false
    @State private var restoreSettings = false
    @State private var settingsOnly = false
    @State private var exportingSettings = false
    @State private var resetAction: LocalDataReset?
    @State private var confirmingReset = false
    @State private var resetError: String?
    @State private var resetCompleted: LocalDataReset?
    @AccessibilityFocusState private var statusFocused: Bool

    private var currentState: BackupState { settingsOnly ? settingsState : state }
    private var document: BackupDocument? { currentState.preparedExport.map(BackupDocument.init(data:)) }
    private var available: Bool {
        state.canStart && settingsState.canStart && model.worker != nil
            && !importing && !exporting && !exportingSettings && !model.isRestoringBackup
            && !model.sync.folderCopyInProgress
    }

    var body: some View {
        Form {
            Section {
                Toggle("Include app settings", isOn: $includeSettings)
                    .disabled(!available)
                Button {
                    settingsOnly = false
                    Task {
                        if await state.prepareExport(operation: { try await model.exportBackup(includeSettings: includeSettings) }) { exporting = true }
                    }
                } label: {
                    SettingsLabel("Export Backup", symbol: "square.and.arrow.up",
                                  subtitle: "Save a copy in Files or another location")
                        .frame(minHeight: 44)
                }
                .accessibilityIdentifier("backup-export").settingsTarget("data.tasks-export")
                .disabled(!available)
            } footer: {
                Text("Backups include your tasks, projects, tags, and repeat schedules. Keep a copy somewhere safe.").mobileFont(.footnote)
                    .foregroundStyle(AccentTheme.secondaryText)
            }

            Section {
                Toggle("Restore included app settings", isOn: $restoreSettings)
                    .disabled(!available)
                Button { settingsOnly = false; importing = true } label: {
                    SettingsLabel("Import Backup", symbol: "square.and.arrow.down",
                                  subtitle: "Choose a Momentum backup")
                        .frame(minHeight: 44)
                }
                .accessibilityIdentifier("backup-import").settingsTarget("data.tasks-import")
                .disabled(!available)
                if hasRecovery {
                    Button(role: .destructive) { confirmingRecovery = true } label: {
                        Label("Restore Recovery Copy", systemImage: "clock.arrow.circlepath")
                            .frame(minHeight: 44)
                    }
                    .accessibilityIdentifier("backup-recover")
                    .disabled(!available || !model.canRestoreBackup)
                }
                if let selected = state.selection {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("Selected Backup").mobileFont(.caption).foregroundStyle(AccentTheme.secondaryText)
                        Text(verbatim: selected.name).fixedSize(horizontal: false, vertical: true)
                    }
                    .accessibilityElement(children: .combine)
                    Button(role: .destructive) { settingsOnly = false; confirmingRestore = true } label: {
                        Label("Restore Backup", systemImage: "arrow.counterclockwise")
                            .frame(minHeight: 44)
                    }
                    .accessibilityIdentifier("backup-restore")
                    .disabled(!available)
                    Button("Choose Another File", systemImage: "folder") { settingsOnly = false; importing = true }
                        .foregroundStyle(Color.primary).disabled(!available)
                }
            } footer: {
                Text("Restoring replaces your tasks. A recovery copy keeps the previous tasks and unsynced changes on this device.").mobileFont(.footnote)
                    .foregroundStyle(AccentTheme.secondaryText)
            }

            Section {
                Button("Import app settings", systemImage: "square.and.arrow.down") {
                    settingsOnly = true; importing = true
                }.settingsTarget("data.settings-import").disabled(!available)
                Button("Export app settings", systemImage: "square.and.arrow.up") {
                    settingsOnly = true
                    Task {
                        if await settingsState.prepareExport(operation: { try await model.exportAppSettings() }) { exportingSettings = true }
                    }
                }.settingsTarget("data.settings-export").disabled(!available)
                if let selected = settingsState.selection {
                    Text(verbatim: selected.name).fixedSize(horizontal: false, vertical: true)
                    Button("Retry importing app settings") {
                        settingsOnly = true
                        Task { await settingsState.restore { try await model.importAppSettings($0) } }
                    }.disabled(!available)
                    Button("Choose Another File", systemImage: "folder") { settingsOnly = true; importing = true }
                        .disabled(!available)
                }
            } header: { Text("App settings only").mobileFont(.footnote) } footer: {
                Text("Task display, grouping, sorting, archive and sound preferences. Credentials, connections, permissions and device controls stay local.").mobileFont(.footnote)
                    .foregroundStyle(AccentTheme.secondaryText)
            }

            localResetSection

            if let activity = currentState.activity {
                Section {
                    switch activity {
                    case .reading: ProgressView("Reading Backup…")
                    case .preparingExport: ProgressView("Preparing Backup…")
                    case .verifyingExport: ProgressView("Verifying Backup…")
                    case .restoring: ProgressView("Restoring Backup…")
                    }
                }
            }
            if let error = state.error {
                Section {
                    Label("Backup Couldn’t Be Completed", systemImage: "exclamationmark.circle")
                        .mobileFont(.headline)
                    Text(error).textSelection(.enabled)
                        .accessibilityIdentifier("backup-error")
                        .accessibilityFocused($statusFocused)
                }
            }
            if let completion = state.completion {
                Section {
                    Group {
                        switch completion {
                        case .restored: Label("Backup Restored", systemImage: "checkmark.circle.fill")
                        case .recovered: Label("Recovery Copy Restored", systemImage: "checkmark.circle.fill")
                        case .exported: Label("Backup Saved and Verified", systemImage: "checkmark.circle.fill")
                        case .exportedWithoutVerification:
                            Label("Backup saved. This location could not be verified.", systemImage: "info.circle")
                        }
                    }
                        .foregroundStyle(.primary)
                        .accessibilityIdentifier("backup-status")
                        .accessibilityFocused($statusFocused)
                }
            }
            if let error = settingsState.error {
                Section {
                    Label("App settings couldn’t be transferred", systemImage: "exclamationmark.circle")
                    Text(error).textSelection(.enabled).accessibilityFocused($statusFocused)
                }
            }
            if let completion = settingsState.completion {
                Section {
                    Label(completion == .restored ? "App settings imported" : "App settings saved", systemImage: "checkmark.circle.fill")
                        .accessibilityFocused($statusFocused)
                }
            }
        }
        .navigationTitle("Backups")
        .momentumNavigationCanvas()
        .navigationBarTitleDisplayMode(.inline)
        .animation(reduceMotion ? nil : .easeInOut(duration: 0.18), value: state.completion)
        .onChange(of: state.error) { _, error in if error != nil { statusFocused = true } }
        .task {
            hasRecovery = await model.hasBackupRecovery()
        }
        .onChange(of: state.completion) { _, completion in
            if completion != nil { statusFocused = true }
            if completion == .restored || completion == .recovered {
                Task { hasRecovery = await model.hasBackupRecovery() }
            }
        }
        .onChange(of: settingsState.error) { _, error in if error != nil { statusFocused = true } }
        .onChange(of: settingsState.completion) { _, completion in if completion != nil { statusFocused = true } }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.json], allowsMultipleSelection: false) { result in
            switch result {
            case .success(let urls):
                if let url = urls.first {
                    Task {
                        if await currentState.load(url) {
                            if settingsOnly { await settingsState.restore { try await model.importAppSettings($0) } }
                            else { confirmingRestore = true }
                        }
                    }
                }
            case .failure(let error): currentState.report(error)
            }
        }
        .fileExporter(isPresented: $exporting, document: document, contentTypes: [.json],
                      defaultFilename: String(localized: "Momentum Backup"), onCompletion: { result in Task { await state.finishExport(result) } },
                      onCancellation: { Task { await state.finishExport(nil) } })
        .fileExporter(isPresented: $exportingSettings, document: document, contentTypes: [.json],
                      defaultFilename: "momentum-settings", onCompletion: { result in Task { await settingsState.finishExport(result, verify: false) } },
                      onCancellation: { Task { await settingsState.finishExport(nil) } })
        .alert("Replace All Tasks?", isPresented: $confirmingRestore) {
            Button("Restore Backup", role: .destructive) {
                Task { await state.restore { try await model.restoreBackup($0, restoreSettings: restoreSettings) } }
            }
            .disabled(!model.canRestoreBackup)
            Button("Cancel", role: .cancel) { state.discardSelection() }
        } message: {
            Text("“\(state.selection?.name ?? "")” will replace all tasks on this device. Your current tasks and unsynced changes will be kept in the recovery copy.")
        }
        .alert("Confirm Device Reset", isPresented: $confirmingReset, presenting: resetAction) { action in
            Button(action.title, role: .destructive) {
                Task { await applyReset(action) }
            }
            Button("Cancel", role: .cancel) { resetAction = nil }
        } message: { action in
            Text(action.warning)
        }
        .alert("Restore Recovery Copy?", isPresented: $confirmingRecovery) {
            Button("Restore Recovery Copy", role: .destructive) {
                Task { await state.recover { try await model.restoreBackupRecovery() } }
            }
            Button("Cancel", role: .cancel) {}
        } message: {
            Text("Replace your tasks with the previous tasks and unsynced changes. The recovery copy will then hold your current tasks. App settings stay as they are.")
        }
    }
}

private extension BackupSettings {
    var localResetSection: some View {
        Section {
            ForEach(LocalDataReset.allCases) { action in
                Button(role: .destructive) {
                    resetAction = action
                    confirmingReset = true
                } label: {
                    Text(action.title).frame(minHeight: 44)
                }
                .settingsTarget(action.destination)
                .accessibilityIdentifier(action.destination)
                .disabled(!available || !model.canRestoreBackup)
            }
            if model.isRestoringBackup && resetAction != nil {
                ProgressView("Resetting This Device…")
            }
            if let resetError {
                Label("Device Reset Couldn’t Be Completed", systemImage: "exclamationmark.circle")
                Text(resetError)
                    .textSelection(.enabled)
                    .accessibilityFocused($statusFocused)
            }
            if let resetCompleted {
                Label(resetCompleted.completion, systemImage: "checkmark.circle.fill")
                    .accessibilityFocused($statusFocused)
            }
        } header: {
            Text("Reset This Device")
        } footer: {
            Text("These actions affect only this device. Sync is turned off first and stays off.")
                .mobileFont(.footnote)
                .foregroundStyle(AccentTheme.secondaryText)
        }
    }

    func applyReset(_ action: LocalDataReset) async {
        resetError = nil
        resetCompleted = nil
        state = BackupState()
        settingsState = BackupState()
        do {
            try await model.resetLocalData(action)
            resetCompleted = action
            if action.resetsSettings {
                includeSettings = false
                restoreSettings = false
            }
        } catch {
            resetError = Strings.error(error)
        }
        hasRecovery = await model.hasBackupRecovery()
        resetAction = nil
        statusFocused = true
    }
}

private extension LocalDataReset {
    var title: LocalizedStringKey {
        switch self {
        case .tasks: "Delete All Task Data"
        case .settings: "Restore Default Settings"
        case .all: "Erase All Data & Settings"
        }
    }

    var destination: String {
        switch self {
        case .tasks: "data.delete-tasks"
        case .settings: "data.reset-settings"
        case .all: "data.erase-all"
        }
    }

    var warning: LocalizedStringKey {
        switch self {
        case .tasks:
            "Sync will be turned off first and stay off. All tasks, archives, unsynced changes, and the recovery copy on this device will be permanently deleted. Other devices, cloud data, and exported backups are unaffected."
        case .settings:
            "Sync will be turned off first and stay off. App settings and saved sync connections will be reset on this device. Your tasks, other devices, cloud data, and exported backups are unaffected."
        case .all:
            "Sync will be turned off first and stay off. All task data, the recovery copy, app settings, and saved sync connections on this device will be erased. Other devices, cloud data, and exported backups are unaffected."
        }
    }

    var completion: LocalizedStringKey {
        switch self {
        case .tasks: "Task Data Deleted"
        case .settings: "Default Settings Restored"
        case .all: "All Data & Settings Erased"
        }
    }
}
