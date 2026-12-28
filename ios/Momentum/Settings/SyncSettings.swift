// SPDX-License-Identifier: GPL-3.0-or-later
import struct MomentumCore.NearbyDevice
import func MomentumCore.nearbyAddresses
import MomentumKit
import MomentumMobile
import SwiftUI

/// Decorative symbols give way to text at accessibility sizes so labels keep
/// the available line width in compact settings forms.
private struct SyncSettingsLabel: View {
    @Environment(\.dynamicTypeSize) private var dynamicTypeSize
    let title: LocalizedStringKey
    let symbol: String
    var subtitle: LocalizedStringKey?

    init(_ title: LocalizedStringKey, symbol: String, subtitle: LocalizedStringKey? = nil) {
        self.title = title
        self.symbol = symbol
        self.subtitle = subtitle
    }

    var body: some View {
        if dynamicTypeSize.isAccessibilitySize {
            VStack(alignment: .leading, spacing: 4) {
                Text(title).foregroundStyle(Color.primary)
                if let subtitle {
                    Text(subtitle).mobileFont(.footnote).foregroundStyle(AccentTheme.secondaryText)
                }
            }
            .fixedSize(horizontal: false, vertical: true)
        } else {
            SettingsLabel(title, symbol: symbol, subtitle: subtitle)
        }
    }
}

struct SyncSettings: View {
    @Environment(MobileAppModel.self) private var model
    @Environment(\.settingsDestination) private var settingsDestination
    @Bindable var state: NextcloudSyncState
    @AppStorage(PrefKey.backgroundSync) private var backgroundSync = true
    @AccessibilityFocusState private var failureFocused: Bool
    @AccessibilityFocusState private var savedFocused: Bool
    @State private var confirmingFolderCopy = false
    @State private var confirmingOptimizedUpgrade = false
    @State private var optimizedUpgradeIdentity = ""
    @State private var advancedExpanded = false
    @FocusState private var connectionField: ConnectionField?

    private enum ConnectionField {
        case server, username, password
    }

    var body: some View {
        Form {
            if let target = settingsDestination,
               (["sync.nextcloud", "sync.automatic", "sync.compression", "sync.folder-copy"].contains(target) && state.provider != .nextcloud) || (["sync.libresync", "sync.devices"].contains(target) && state.provider != .libresync) || (["sync.status", "sync.background"].contains(target) && state.provider == .off) {
                Text("This setting belongs to an inactive sync provider. Choose that provider to edit its connection; opening this result does not change your provider.").settingsTarget(target)
            }
            if !state.allowed {
                Section {
                    Label("Sync is disabled in preview and test mode.", systemImage: "network.slash")
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            Section {
                if state.allowed {
                    NavigationLink { SyncProviderSettings(state: state) } label: {
                        SyncSettingsLabel("Sync Provider", symbol: "network", subtitle: LocalizedStringKey(state.provider.label))
                    }
                    .accessibilityIdentifier("sync-provider").settingsTarget("sync.provider")
                } else {
                    LabeledContent("Sync Provider") { Text("Off").foregroundStyle(Color.primary) }
                        .accessibilityIdentifier("sync-provider-readonly")
                }
            } footer: {
                Text(state.provider.setupExplanation).mobileFont(.footnote)
                    .foregroundStyle(AccentTheme.secondaryText)
            }
            if state.provider != .nextcloud, let failure = state.failure {
                SyncFailureSection(state: state, failure: failure, focus: $failureFocused)
            }
            if state.provider == .nextcloud {
                if state.loading { ProgressView("Loading Connection…") }
                if state.loaded { connectionAccount }
                if let failure = state.failure {
                    SyncFailureSection(state: state, failure: failure, focus: $failureFocused)
                }
                status
                if state.loaded {
                    connectionTest
                    timing
                    advancedConnection
                }
            } else if state.provider == .libresync {
                libreSync.settingsTarget("sync.libresync")
                if state.loaded { connectionTest }
            }
            appSettings
        }
        .navigationTitle("Sync")
        .navigationBarTitleDisplayMode(.inline)
        .momentumNavigationCanvas()
        .toolbar {
            if state.provider == .nextcloud, state.loaded, state.hasUnsavedChanges {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Save Connection", systemImage: "checkmark") {
                        Task { if await state.save() { savedFocused = true } }
                    }
                    .disabled(!state.allowed || state.saving || state.folderCopyInProgress)
                    .accessibilityIdentifier("sync-save-toolbar")
                }
            }
        }
        .onChange(of: state.failure) { _, failure in
            if failure != nil { failureFocused = true }
            revealAdvancedIfNeeded()
        }
        .onChange(of: state.failureKind) { _, _ in revealAdvancedIfNeeded() }
        .onChange(of: state.folderCopy) { _, _ in revealAdvancedIfNeeded() }
        .onChange(of: settingsDestination) { _, _ in revealAdvancedIfNeeded() }
        .onAppear { revealAdvancedIfNeeded() }
        .task { await model.refreshAppSettings() }
        .onDisappear { state.cancelFolderCopy() }
        .alert("Upgrade to optimized sync?", isPresented: $confirmingOptimizedUpgrade) {
            Button("Cancel", role: .cancel) {}
            Button("Upgrade") { Task { await state.upgradeOptimizedSync(expectedIdentity: optimizedUpgradeIdentity) } }
        } message: {
            Text("Upgrade every participating device and enable optimized sync on each one. This connection cannot return to legacy sync. Existing legacy files stay intact. Turning sync off remains available.")
        }
        .alert("Copy to Momentum folder?", isPresented: $confirmingFolderCopy) {
            Button("Cancel", role: .cancel) {}
            Button("Copy and switch") { Task { await state.copyToMomentumFolder() } }
        } message: {
            Text("Copy and verify your sync files in the momentum folder, then switch this device to it. The original folder stays intact. Choose the new folder on your other devices after the copy succeeds.")
        }
    }

    private var folderCopyNeedsAttention: Bool {
        if case .failure = state.folderCopy { return true }
        return false
    }

    private func revealAdvancedIfNeeded() {
        if ["sync.compression", "sync.folder-copy"].contains(settingsDestination ?? "") ||
            state.configurationIssue == .folderRequired && state.failure == .configuration ||
            state.failureKind == .encryptionPasswordMissing || state.failureKind == .encryptionPasswordWrong ||
            state.folderCopy != .idle {
            advancedExpanded = true
        }
    }

    private var appSettings: some View {
        Section {
            Toggle("Sync app settings", isOn: Binding(
                get: { model.appSettingsSync?.enabled == true },
                set: { value in Task { await model.setAppSettingsSync(value) } })).settingsTarget("sync.settings")
                .disabled(!state.allowed || model.worker == nil)
            if let status = model.appSettingsSync, status.enabled, !status.bootstrapRequired {
                if status.pendingKeys > 0 {
                    Label("App settings waiting to sync", systemImage: "clock")
                } else if status.lastSuccessMs > 0, status.error == nil {
                    Label("App settings are up to date", systemImage: "checkmark.circle")
                }
                if status.lastSuccessMs > 0 {
                    LabeledContent("Last settings sync") {
                        Text(Date(timeIntervalSince1970: Double(status.lastSuccessMs) / 1_000), style: .relative)
                    }
                }
            }
            if model.appSettingsSync?.bootstrapRequired == true, let reviewID = model.appSettingsSync?.reviewId,
               let remote = model.appSettingsSync?.remoteSettingsJson {
                Text("This device and your other devices have saved settings. Choose which settings to start with.")
                DisclosureGroup("This device") {
                    ForEach(PortableAppSettings.summary((try? PortableAppSettings.encode(model.defaults)) ?? "")) { item in
                        LabeledContent(item.label, value: item.value)
                    }
                }
                DisclosureGroup("Synced settings") {
                    ForEach(PortableAppSettings.summary(remote)) { item in LabeledContent(item.label, value: item.value) }
                }
                Button("Use this device’s settings") { Task { await model.chooseAppSettingsBootstrap(.useLocal, reviewID: reviewID) } }
                    .disabled(model.canRetryAppSettings)
                Button("Use synced settings") { Task { await model.chooseAppSettingsBootstrap(.useRemote, reviewID: reviewID) } }
                    .disabled(model.canRetryAppSettings)
            }
            if let error = model.appSettingsError {
                Text(error).foregroundStyle(.red).textSelection(.enabled)
                if model.canRetryAppSettings {
                    Button("Retry") { Task { await model.retryAppSettings() } }
                }
            }
            if let error = model.appSettingsSync?.error {
                Text(error).foregroundStyle(.red).textSelection(.enabled)
                Button("Retry") { Task { await state.syncNow(); await model.refreshAppSettings() } }
            }
        } header: { Text("App settings").mobileFont(.footnote) } footer: {
            Text("Off by default. Uses your selected sync provider for task display, grouping, sorting, archive and sound preferences. Connections, credentials, permissions and device controls stay local.").mobileFont(.footnote)
                .foregroundStyle(AccentTheme.secondaryText)
        }
    }

    private var timing: some View {
        Section {
            Toggle("Sync Automatically", isOn: $state.draft.automatic).settingsTarget("sync.automatic")
            Toggle("Sync in the background", isOn: $backgroundSync).settingsTarget("sync.background")
                .accessibilityIdentifier("sync-background")
            if state.hasUnsavedChanges {
                Text("Save your changes before syncing.")
                    .foregroundStyle(AccentTheme.secondaryText)
            }
        } header: { Text("When to sync").mobileFont(.footnote).foregroundStyle(Color.primary) }
        footer: {
            Text("iOS may wake Momentum now and then for one exchange while it is closed. Requires Sync Automatically; Low Power Mode pauses it.").mobileFont(.footnote)
                .foregroundStyle(AccentTheme.secondaryText)
        }
        .disabled(state.folderCopyInProgress || state.saving)
    }

    private var connectionTest: some View {
        Section {
            Button {
                Task { await state.testConnection() }
            } label: {
                SyncSettingsLabel("Test Connection", symbol: "network.badge.shield.half.filled")
                    .frame(minHeight: 44)
            }
            .disabled(!state.canTestConnection || state.folderCopyInProgress)
            .accessibilityIdentifier("sync-test-connection")

            switch state.connectionTest {
            case .idle:
                EmptyView()
            case .testing:
                ProgressView("Testing Connection…")
                    .accessibilityIdentifier("sync-test-progress")
            case .success:
                Label("Connection Successful", systemImage: "checkmark.circle.fill")
                    .foregroundStyle(.green)
                    .accessibilityIdentifier("sync-test-success")
            case .waiting:
                Label("Waiting for a linked device", systemImage: "clock")
                    .foregroundStyle(AccentTheme.secondaryText)
                    .accessibilityIdentifier("sync-test-waiting")
            case .failure(let message):
                AccessibleErrorMessage(String(localized: "Connection test failed: \(message)"))
                    .accessibilityIdentifier("sync-test-failure")
            }
        } header: { Text("Check connection").mobileFont(.footnote).foregroundStyle(Color.primary) }
        footer: {
            Text(state.provider == .libresync
                 ? "Checks the link to a paired device without changing your tasks."
                 : "Checks the saved server and credentials without uploading or downloading tasks.").mobileFont(.footnote)
                .foregroundStyle(AccentTheme.secondaryText)
        }
    }

    @ViewBuilder private var libreSync: some View {
        if let nearby = state.nearby {
            Section {
                if nearby.phase == .starting || nearby.phase == .stopping {
                    ProgressView(nearby.phase == .starting ? "Starting LibreSync…" : "Stopping LibreSync…")
                }
                if let status = nearby.status {
                    if status.lastNearbyMs > 0 {
                        LabeledContent("Last Successful Sync") {
                            Text(Date(timeIntervalSince1970: Double(status.lastNearbyMs) / 1000),
                                 format: .dateTime.month().day().hour().minute())
                        }
                    } else { LabeledContent("Last Successful Sync") { Text("Never") } }
                    LabeledContent("Linked Devices", value: status.linkedDevices.formatted())
                    if nearby.waitingForPeer { Text("Waiting for a linked device").foregroundStyle(AccentTheme.secondaryText) }
                    Text("Changes sync when linked devices are reachable.")
                        .foregroundStyle(AccentTheme.secondaryText)
                }
                Button { Task { await state.syncNow() } } label: {
                    SyncSettingsLabel("Sync Now", symbol: "arrow.trianglehead.2.clockwise.rotate.90")
                        .frame(minHeight: 44)
                }
                .disabled(!state.canSync || state.folderCopyInProgress)
                .accessibilityIdentifier("sync-now").settingsTarget("sync.status")
                NavigationLink { LibreSyncSettings(state: nearby) } label: {
                    SyncSettingsLabel("Nearby Devices", symbol: "arrow.triangle.2.circlepath")
                        .frame(minHeight: 44)
                }
                .disabled(nearby.phase != .running)
                .accessibilityIdentifier("libresync-devices").settingsTarget("sync.devices")
            } footer: {
                Text("LibreSync exchanges encrypted task data directly with linked devices while Momentum is open. No Momentum account is required.").mobileFont(.footnote)
                    .foregroundStyle(AccentTheme.secondaryText)
            }
            if nearby.failure != nil || nearby.transportError != nil {
                Section {
                    AccessibleErrorMessage("LibreSync needs attention. Check the linked device and try again.")
                    Button("Try Again", systemImage: "arrow.clockwise") { nearby.retry() }
                        .frame(minHeight: 44)
                }
            }
        } else {
            Section { ProgressView("Starting LibreSync…") }
        }
    }

    private var status: some View {
        Section {
            TimelineView(.periodic(from: .now, by: 60)) { context in
                Label(SyncStatusPresentation(state: state).text(now: context.date),
                      systemImage: SyncStatusPresentation(state: state).symbol)
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("sync-overview-status")
            }
            if state.hasUnsavedChanges {
                Label("Save your changes before syncing.", systemImage: "pencil.circle")
                    .fixedSize(horizontal: false, vertical: true)
            }
            if state.lowPowerMode {
                Label("Automatic sync is paused in Low Power Mode.", systemImage: "battery.25percent")
                    .fixedSize(horizontal: false, vertical: true)
                    .accessibilityIdentifier("sync-low-power")
            }
            if state.isSyncing {
                ProgressView(state.isStopping ? "Stopping Sync…" : "Syncing…")
                    .accessibilityIdentifier("sync-progress")
            }
            if let status = state.status {
                if status.lastNextcloudMs > 0 {
                    LabeledContent("Last Successful Sync") {
                        Text(Date(timeIntervalSince1970: Double(status.lastNextcloudMs) / 1000), format: .dateTime.month().day().hour().minute())
                    }
                } else { LabeledContent("Last Successful Sync") { Text("Never") } }
                LabeledContent("Waiting to sync", value: status.pendingOps.formatted())
                    .accessibilityIdentifier("pending-sync-changes")
                if status.pendingOps > 0 {
                    Text("Waiting changes are saved on this device.")
                        .foregroundStyle(AccentTheme.secondaryText)
                }
            }
            Button { Task { await state.syncNow() } } label: {
                SyncSettingsLabel("Sync Now", symbol: "arrow.trianglehead.2.clockwise.rotate.90")
                    .frame(minHeight: 44)
            }
            .disabled(!state.canSync || state.folderCopyInProgress)
            .accessibilityIdentifier("sync-now").settingsTarget("sync.status")
        } header: { Text("Sync status").mobileFont(.footnote).foregroundStyle(Color.primary) }
        footer: {
            Text(state.lowPowerMode
                 ? "Sync Now remains available. Automatic sync resumes when Low Power Mode turns off."
                 : backgroundSync
                 ? "Exchanges stop when you leave the app; iOS may wake Momentum now and then to sync in the background. Unsynced changes stay on this device."
                 : "Open Momentum to sync. Exchanges stop when you leave the app; unsynced changes stay on this device.").mobileFont(.footnote)
                .foregroundStyle(AccentTheme.secondaryText)
        }
    }

    private func field<Content: View>(_ title: LocalizedStringKey, @ViewBuilder content: () -> Content) -> some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title).mobileFont(.caption).foregroundStyle(AccentTheme.secondaryText)
                .fixedSize(horizontal: false, vertical: true)
            content()
        }.padding(.vertical, 4)
    }

    private var connectionAccount: some View {
        Section {
            field("Server URL") {
                TextField("Server URL", text: $state.draft.serverURL, prompt: Text(verbatim: "https://cloud.example.com"))
                    .mobileFont()
                    .keyboardType(.URL).textContentType(.URL)
                    .focused($connectionField, equals: .server)
                    .submitLabel(.next)
                    .onSubmit { connectionField = .username }
                    .accessibilityLabel("Server URL")
                    .accessibilityIdentifier("sync-server").settingsTarget("sync.nextcloud")
            }
            field("Username") {
                TextField("Username", text: $state.draft.userName)
                    .mobileFont()
                    .textContentType(.username).accessibilityLabel("Username")
                    .focused($connectionField, equals: .username)
                    .submitLabel(.next)
                    .onSubmit { connectionField = .password }
                    .accessibilityIdentifier("sync-username")
            }
            field("App Password") {
                SecureField("App Password", text: $state.draft.password)
                    .mobileFont()
                    .textContentType(.password).accessibilityLabel("App Password")
                    .focused($connectionField, equals: .password)
                    .submitLabel(.done)
                    .onSubmit { connectionField = nil }
                    .accessibilityIdentifier("sync-password")
            }
            if state.hasUnsavedChanges || state.saving {
                if state.failure == .configuration, let issue = state.configurationIssue {
                    NextcloudConfigurationError(issue: issue)
                }
                Button {
                    connectionField = nil
                    Task { if await state.save() { savedFocused = true } }
                } label: {
                    SyncSettingsLabel("Save Connection", symbol: "checkmark.circle.fill")
                        .frame(minHeight: 44)
                }
                .accessibilityIdentifier("sync-save")
                .disabled(!state.allowed || state.saving || state.folderCopyInProgress)
                if state.saving { ProgressView("Saving Connection…") }
            } else {
                Label("Connection Saved", systemImage: "checkmark.circle")
                    .accessibilityIdentifier("sync-saved")
                    .accessibilityFocused($savedFocused)
            }
            DisclosureGroup("Where do I get an app password?") {
                Text("Open Nextcloud in your browser. Go to Personal settings → Security, create an app password for Momentum, then paste it here.")
                    .fixedSize(horizontal: false, vertical: true)
            }
        } header: { Text("Nextcloud account").mobileFont(.footnote).foregroundStyle(Color.primary) }
        footer: {
            Text("Use your Nextcloud website address, including its installation folder if it has one.").mobileFont(.footnote)
                .foregroundStyle(AccentTheme.secondaryText)
        }
        .textInputAutocapitalization(.never)
        .autocorrectionDisabled()
        .disabled(state.folderCopyInProgress || state.saving)
    }

    private var advancedConnection: some View {
        Section {
            DisclosureGroup("Advanced Nextcloud options", isExpanded: Binding(
                get: { advancedExpanded || state.folderCopyInProgress || folderCopyNeedsAttention },
                set: { advancedExpanded = $0 })) {
                field("Sync Folder") {
                    TextField("Sync Folder", text: $state.draft.folder)
                        .mobileFont()
                        .accessibilityLabel("Sync Folder")
                        .accessibilityIdentifier("sync-folder")
                }.disabled(state.folderCopyInProgress)
                Text("Use the same folder on every device. New connections use momentum; keep your existing folder when connecting to existing tasks.")
                    .mobileFont(.footnote).foregroundStyle(AccentTheme.secondaryText)
                field("Encryption Password (Optional)") {
                    SecureField("Encryption Password (Optional)", text: $state.draft.encryptionPassword)
                        .mobileFont()
                        .accessibilityLabel("Encryption Password (Optional)")
                        .accessibilityIdentifier("sync-encryption-password")
                }.disabled(state.folderCopyInProgress)
                Text("Use the same encryption password on every device. This is separate from your Nextcloud app password.")
                    .mobileFont(.footnote).foregroundStyle(AccentTheme.secondaryText)
                Toggle("Compress Sync File", isOn: $state.draft.compress).settingsTarget("sync.compression")
                    .disabled(state.folderCopyInProgress)
                if state.optimizedSyncEnabled {
                    Label("Optimized sync enabled", systemImage: "checkmark.circle")
                } else {
                    Button("Upgrade to optimized sync…") {
                        optimizedUpgradeIdentity = state.draft.identity
                        confirmingOptimizedUpgrade = true
                    }
                        .disabled(state.hasUnsavedChanges || !state.canSync || state.isSyncing || state.folderCopyInProgress)
                }
                Text("Upgrade every participating device and enable optimized sync on each one. This connection cannot return to legacy sync. Existing legacy files stay intact. Turning sync off remains available.")
                    .mobileFont(.caption).foregroundStyle(AccentTheme.secondaryText)

                folderCopyControls
            }
        }
        .textInputAutocapitalization(.never)
        .autocorrectionDisabled()
        .disabled(state.saving)
    }

    @ViewBuilder private var folderCopyControls: some View {
        if state.draft.folder == "momentum", settingsDestination == "sync.folder-copy" {
            Text("The Momentum folder is already selected.").settingsTarget("sync.folder-copy")
        }
        if state.draft.folder != "momentum" || state.folderCopy != .idle {
            Group {
                switch state.folderCopy {
                case .copying:
                    ProgressView("Copying and verifying files…")
                    Button("Cancel") { state.cancelFolderCopy() }
                case .saving:
                    ProgressView("Saving connection…")
                case .copied:
                    Label("Sync folder copied and verified. This device now uses momentum.", systemImage: "checkmark.circle")
                case .failure(let message):
                    AccessibleErrorMessage(message)
                case .idle: EmptyView()
                }
                if !state.folderCopyInProgress, state.draft.folder != "momentum" {
                    Button("Copy to Momentum folder…") { confirmingFolderCopy = true }
                        .disabled(!state.canCopyFolder || model.isRestoringBackup)
                        .accessibilityIdentifier("sync-copy-folder").settingsTarget("sync.folder-copy")
                }
                Text("The original folder stays intact. The saved folder changes only after every copied file is verified.")
                    .mobileFont(.footnote).foregroundStyle(AccentTheme.secondaryText)
            }
        }

    }

}

extension NextcloudSyncState.Failure {
    var explanation: LocalizedStringKey {
        switch self {
        case .credentialsRead: "The saved connection couldn’t be read. Unlock your device and try again. Your saved details have not been replaced."
        case .credentialsWrite: "The connection couldn’t be saved. Your changes are still here. Unlock your device and try again."
        case .configuration: "Check the connection fields, then save again."
        case .connection: "Check your server address, app password, encryption password, and the sync file’s compatibility, then try again."
        case .network: "Sync couldn’t finish. Check your connection and server, then try again. Your local changes are safe."
        case .busy: "Another exchange is finishing. Wait a moment, then try again."
        }
    }
}

/// What went wrong in one sentence, what to do, a visible retry, and the core's own
/// words behind Details. A damaged server copy also offers Replace Server Copy.
struct SyncFailureSection: View {
    @Bindable var state: NextcloudSyncState
    let failure: NextcloudSyncState.Failure
    var focus: AccessibilityFocusState<Bool>.Binding? = nil
    @State private var confirmReplace = false
    @State private var showFailureDetails = false

    var body: some View {
        Section {
            headline
            Group {
                if let kind = state.failureKind {
                    Text(Strings.syncFailureRemedy(kind))
                } else {
                    Text(failure.explanation)
                }
            }
            .fixedSize(horizontal: false, vertical: true)
            if state.isSyncing {
                ProgressView("Trying again…").accessibilityIdentifier("sync-retry-progress")
            } else if let at = state.lastAttemptAt {
                Text("Last tried \(at, format: .relative(presentation: .named))")
                    .mobileFont(.footnote).foregroundStyle(AccentTheme.secondaryText)
                    .accessibilityIdentifier("sync-last-attempt")
            }
            Button {
                Task {
                    switch failure {
                    case .credentialsRead: await state.load()
                    case .credentialsWrite: await state.save()
                    default: await state.syncNow()
                    }
                }
            } label: { SyncSettingsLabel("Try Again", symbol: "arrow.clockwise") }
            .disabled(state.loading || state.saving || state.isSyncing ||
                      (failure != .credentialsRead && failure != .credentialsWrite && !state.canSync))
            .accessibilityIdentifier("sync-retry")
            if state.canReplaceServerCopy {
                Button(role: .destructive) { confirmReplace = true } label: {
                    SyncSettingsLabel("Replace Server Copy…", symbol: "arrow.up.doc.on.clipboard")
                }
                .disabled(state.isSyncing || !state.canSync)
                .accessibilityIdentifier("sync-replace-server-copy")
                .confirmationDialog("Replace the copy on the server with this device’s tasks?",
                                    isPresented: $confirmReplace, titleVisibility: .visible) {
                    Button("Replace Server Copy", role: .destructive) { Task { await state.replaceServerCopy() } }
                    Button("Cancel", role: .cancel) {}
                } message: {
                    Text("Your other devices will download this device’s tasks on their next sync and add any edits they still have waiting. The damaged copy stays on the server as sync-data.json.damaged.")
                }
            }
            if let message = state.failureMessage {
                DisclosureGroup("Details", isExpanded: $showFailureDetails) {
                    Text(message).mobileFont(.footnote).foregroundStyle(AccentTheme.secondaryText)
                        .textSelection(.enabled)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityIdentifier("sync-failure-details")
                }
                .accessibilityIdentifier("sync-failure-details-toggle")
            }
        } footer: {
            Text("Your tasks are safe on this device until sync succeeds.").mobileFont(.footnote)
                .foregroundStyle(AccentTheme.secondaryText)
        }
    }

    @ViewBuilder private var headline: some View {
        let label = Label(state.failureKind.map(Strings.syncFailureHeadline) ?? String(localized: "Sync Needs Attention"),
                          systemImage: "exclamationmark.arrow.trianglehead.2.clockwise.rotate.90")
            .mobileFont(.headline)
            .accessibilityIdentifier("sync-error")
        if let focus {
            label.accessibilityFocused(focus)
        } else {
            label
        }
    }
}

struct NextcloudConfigurationError: View {
    let issue: NextcloudConnectionIssue

    var body: some View {
        AccessibleErrorMessage(issue.explanation)
        .accessibilityIdentifier("sync-configuration-error")
    }
}

private extension NextcloudConnectionIssue {
    var explanation: LocalizedStringKey {
        switch self {
        case .serverURLRequired: "Enter your Nextcloud server URL."
        case .serverURLInvalid: "Enter a complete server URL without login details, a query, or a fragment."
        case .secureServerRequired: "Use HTTPS. HTTP is allowed only for local test servers."
        case .userNameRequired: "Enter your Nextcloud username."
        case .passwordRequired: "Enter a Nextcloud app password."
        case .folderRequired: "Enter the folder where Momentum should store its sync file."
        }
    }
}

private extension SyncMethod {
    var setupExplanation: LocalizedStringKey {
        switch self {
        case .off: "Your tasks stay on this device. Choose Nextcloud for a server or LibreSync for nearby devices."
        case .nextcloud: "Sync through your Nextcloud server. Use the same account and sync folder on every device."
        case .libresync: "Sync directly with linked nearby devices. No server or account is needed."
        }
    }

}

private struct SyncProviderSettings: View {
    @Bindable var state: NextcloudSyncState
    @Environment(\.dismiss) private var dismiss
    var body: some View {
        List {
            ForEach([SyncMethod.off, .nextcloud, .libresync]) { provider in
                Button {
                    Task { await state.select(provider); dismiss() }
                } label: {
                    HStack {
                        VStack(alignment: .leading, spacing: 4) {
                            Text(provider.label)
                            Text(provider.setupExplanation)
                                .mobileFont(.footnote).foregroundStyle(AccentTheme.secondaryText)
                        }
                        .fixedSize(horizontal: false, vertical: true)
                        Spacer()
                        if state.provider == provider {
                            Image(systemName: "checkmark").accessibilityHidden(true)
                        }
                    }
                    .foregroundStyle(Color.primary)
                    .frame(minHeight: 44)
                }
                .accessibilityAddTraits(state.provider == provider ? .isSelected : [])
                .accessibilityIdentifier("sync-provider-\(provider.rawValue)")
                .disabled(!state.allowed || state.folderCopyInProgress || state.isStopping || state.nearby?.phase == .stopping)
            }
            if state.isStopping { ProgressView("Stopping Sync…") }
        }
        .navigationTitle("Sync Provider")
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// Compact list footer; its minute cadence runs only while the list is visible.
/// The facts behind every sync status surface: the toolbar badge, the bottom capsule
/// and the Settings row. One place decides the symbol and wording.
@MainActor struct SyncStatusPresentation {
    let state: NextcloudSyncState

    var syncing: Bool {
        state.provider == .libresync ? state.nearby?.isSyncing == true : state.isSyncing
    }

    var needsAttention: Bool {
        state.provider == .libresync
            ? state.nearby?.failure != nil || state.nearby?.transportError != nil
            : state.failure != nil
    }

    var symbol: String {
        if needsAttention { return "exclamationmark.circle" }
        if syncing { return "arrow.trianglehead.2.clockwise.rotate.90" }
        if state.provider == .libresync { return "arrow.triangle.2.circlepath" }
        return lastSync == nil ? "clock" : "checkmark.circle"
    }

    private var lastSync: Date? {
        guard let status = state.status else { return nil }
        let milliseconds = state.provider == .libresync ? status.lastNearbyMs : status.lastNextcloudMs
        guard milliseconds > 0 else { return nil }
        return Date(timeIntervalSince1970: Double(milliseconds) / 1000)
    }

    var pending: UInt32? {
        guard state.provider == .nextcloud, let count = state.status?.pendingOps, count > 0 else { return nil }
        return count
    }

    /// The full sentence, for Settings and accessibility.
    func text(now: Date) -> String {
        if syncing { return state.isStopping ? String(localized: "Stopping sync…") : String(localized: "Syncing…") }
        if needsAttention { return String(localized: "Sync needs attention") }
        if state.provider == .libresync, state.nearby?.waitingForPeer == true {
            return String(localized: "Waiting for a linked device")
        }
        guard state.status != nil else { return String(localized: "Sync status unavailable") }
        guard let date = lastSync else { return String(localized: "Not synced yet") }
        let seconds = max(0, now.timeIntervalSince(date))
        if seconds < 60 { return String(localized: "Last synced just now") }
        let minutes = max(1, Int(seconds / 60))
        if minutes == 1 { return String(localized: "Last synced 1 minute ago") }
        if minutes < 60 { return String(localized: "Last synced \(minutes) minutes ago") }
        return String(localized: "Last synced \(date.formatted(date: .abbreviated, time: .shortened))")
    }
}

/// The Settings row: the whole sentence, centered.
struct SyncStatusLink: View {
    var state: NextcloudSyncState

    var body: some View {
        if state.provider != .off {
            let presentation = SyncStatusPresentation(state: state)
            NavigationLink { SyncSettings(state: state) } label: {
                TimelineView(.periodic(from: .now, by: 60)) { context in
                    HStack(spacing: 7) {
                        Image(systemName: presentation.symbol).accessibilityHidden(true)
                        VStack(alignment: .leading, spacing: 3) {
                            Text(presentation.text(now: context.date))
                            if let pending = presentation.pending {
                                Text("Waiting to sync: \(pending.formatted())")
                                    .accessibilityIdentifier("pending-sync-changes")
                            }
                        }
                        .lineLimit(nil)
                        .fixedSize(horizontal: false, vertical: true)
                    }
                    .mobileFont(.footnote)
                    .foregroundStyle(presentation.needsAttention ? Color.primary : AccentTheme.secondaryText)
                    .frame(maxWidth: .infinity, alignment: .center)
                }
                .frame(minHeight: 44)
                .accessibilityElement(children: .combine)
            }
            .accessibilityIdentifier("sync-status")
        }
    }
}

/// The navigation bar's sync badge: a spinner while syncing, the provider symbol
/// otherwise, orange when something needs attention. Opens Settings › Sync.
struct SyncStatusToolbarButton: View {
    var state: NextcloudSyncState

    var body: some View {
        if state.provider != .off {
            let presentation = SyncStatusPresentation(state: state)
            NavigationLink { SyncSettings(state: state) } label: {
                if presentation.syncing {
                    ProgressView().controlSize(.small)
                } else {
                    Image(systemName: presentation.symbol)
                        .foregroundStyle(presentation.needsAttention ? AnyShapeStyle(Color.orange) : AnyShapeStyle(.tint))
                }
            }
            .accessibilityLabel(presentation.text(now: .now))
            .accessibilityValue(presentation.pending.map { String(localized: "Waiting to sync: \($0.formatted())") } ?? "")
            .accessibilityIdentifier("sync-status-toolbar")
        }
    }
}

struct LibreSyncSettings: View {
    @Bindable var state: NearbyLifecycle
    let automaticallyPairs: Bool
    @State private var bonjour = LibreSyncBonjour()
    @State private var linking: NearbyDevice?
    @State private var unlinking: NearbyDevice?

    init(state: NearbyLifecycle, automaticallyPairs: Bool = true) {
        self.state = state
        self.automaticallyPairs = automaticallyPairs
    }

    var body: some View {
        LibreSyncDeviceList(state: state, linking: $linking, unlinking: $unlinking, nativeDevices: bonjour.devices)
            .navigationTitle("Nearby Devices")
            .navigationBarTitleDisplayMode(.inline)
            .momentumNavigationCanvas()
            .task { if automaticallyPairs { _ = await state.beginPairing() } }
            .task(id: state.pairingCode) {
                bonjour.stop()
                guard automaticallyPairs, let code = state.pairingCode, let info = state.info else { return }
                bonjour.start(info)
                do { try await Task.sleep(for: .seconds(300)) } catch { return }
                if state.pairingCode == code { await state.endPairing() }
            }
            .onDisappear {
                bonjour.stop()
                if automaticallyPairs { Task { await state.endPairing() } }
            }
            .sheet(isPresented: Binding(get: { linking != nil }, set: { if !$0 { linking = nil } })) {
                if let device = linking {
                    LibreSyncLinkSheet(state: state, device: device) { linking = nil }
                }
            }
            .confirmationDialog("Unlink this device?", isPresented: Binding(
                get: { unlinking != nil }, set: { if !$0 { unlinking = nil } }
            ), presenting: unlinking) { device in
                Button("Unlink \(device.name)", role: .destructive) {
                    Task { await state.unlink(id: device.deviceId); unlinking = nil }
                }
                Button("Cancel", role: .cancel) { unlinking = nil }
            } message: { device in
                Text("\(device.name) will need a new pairing code before it can sync again.")
            }
    }
}

struct LibreSyncDeviceList: View {
    @Bindable var state: NearbyLifecycle
    @Binding var linking: NearbyDevice?
    @Binding var unlinking: NearbyDevice?
    var nativeDevices: [NearbyDevice] = []
    private var candidates: [NearbyDevice] {
        LibreSyncBonjour.combine(nativeDevices, state.discovered, linked: state.linked)
    }
    @State private var manual = false

    var body: some View {
        Form {
            Section("This Device") {
                Text(state.info?.deviceName ?? String(localized: "This Device"))
                if let code = state.pairingCode {
                    LabeledContent("Pairing Code") {
                        Text(formatted(code))
                            .mobileFont(.title2).monospacedDigit()
                            .textSelection(.enabled)
                            .accessibilityLabel("Pairing code \(code.map(String.init).joined(separator: " "))")
                    }
                }
                Button("Show a new code") { Task { await state.beginPairing() } }
                    .disabled(state.info == nil)
            }

            TailnetPreference(enabled: state.preferTailscale) { try await state.setPreferTailscale($0) }
                .disabled(state.phase != .running)
            if state.pairingCode != nil {
                Section {
                    if state.pairingFailed {
                        AccessibleErrorMessage("Check the address and the other device’s code, then try again.")
                    }
                    if candidates.isEmpty {
                        Label("Searching for nearby devices…", systemImage: "arrow.triangle.2.circlepath")
                            .foregroundStyle(AccentTheme.secondaryText)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    ForEach(candidates, id: \.deviceId) { device in
                        Button {
                            linking = device
                        } label: {
                            HStack(alignment: .firstTextBaseline, spacing: 12) {
                                Image(systemName: "iphone.gen3")
                                    .foregroundStyle(.tint)
                                    .frame(width: 28)
                                    .accessibilityHidden(true)
                                VStack(alignment: .leading, spacing: 3) {
                                    Text(verbatim: device.name).foregroundStyle(Color.primary)
                                    if let address = device.address {
                                        Text(verbatim: address)
                                            .mobileFont(.footnote)
                                            .foregroundStyle(AccentTheme.secondaryText)
                                    }
                                }
                                .fixedSize(horizontal: false, vertical: true)
                            }
                                .frame(minHeight: 44)
                        }
                        .disabled(device.address == nil)
                        .accessibilityLabel("Link with \(device.name)")
                    }
                    Button("Link by IP address", systemImage: "network") { manual = true }
                        .sheet(isPresented: $manual) {
                            LibreSyncLinkSheet(state: state, device: nil) { manual = false }
                        }
                    DisclosureGroup("This device’s addresses") {
                        ForEach(nearbyAddresses(port: state.info?.port ?? 0), id: \.self) { address in
                            Text(verbatim: address).monospacedDigit().textSelection(.enabled)
                        }
                    }
                } header: { Text("Nearby Devices").mobileFont(.footnote) }
                footer: {
                    Text("Open this screen on another Momentum device, then enter its six-digit code here.").mobileFont(.footnote)
                        .foregroundStyle(AccentTheme.secondaryText)
                }

            }

            Section("Linked Devices") {
                if state.linked.isEmpty {
                    Text("No linked devices yet.").foregroundStyle(AccentTheme.secondaryText)
                }
                ForEach(state.linked, id: \.deviceId) { device in
                    HStack(alignment: .firstTextBaseline) {
                        VStack(alignment: .leading, spacing: 4) {
                            Text(device.name)
                            LastSyncAddress(device).mobileFont(.caption)
                            if let lastSeen = device.lastSeenMs {
                                Text(Date(timeIntervalSince1970: Double(lastSeen) / 1000),
                                     format: .dateTime.month().day().hour().minute())
                                    .mobileFont(.caption)
                                    .foregroundStyle(AccentTheme.secondaryText)
                            } else {
                                Text("Not synced yet")
                                    .mobileFont(.caption)
                                    .foregroundStyle(AccentTheme.secondaryText)
                            }
                        }
                        .fixedSize(horizontal: false, vertical: true)
                        Spacer()
                        PeerEditButton(device: device) { name, address in
                            try await state.edit(id: device.deviceId, name: name, address: address)
                        }
                        Button("Unlink", systemImage: "link.badge.minus", role: .destructive) {
                            unlinking = device
                        }
                        .labelStyle(.iconOnly)
                        .frame(minWidth: 44, minHeight: 44)
                        .buttonStyle(.borderless)
                        .accessibilityLabel("Unlink \(device.name)")
                    }
                }
            }
        }
    }

    private func formatted(_ code: String) -> String {
        guard code.count > 3 else { return code }
        return "\(code.prefix(3)) \(code.dropFirst(3))"
    }
}

private struct LibreSyncLinkSheet: View {
    @Bindable var state: NearbyLifecycle
    let device: NearbyDevice?
    @State private var manualAddress = ""
    private var address: String { device?.address ?? manualAddress }
    let dismiss: () -> Void
    @State private var code = ""
    @State private var saving = false
    @State private var failed = false

    var body: some View {
        NavigationStack {
            Form {
                Section {
                    if let device {
                        Text("Enter the six-digit pairing code shown on \(device.name).")
                            .fixedSize(horizontal: false, vertical: true)
                    } else {
                        Text("Use the other device’s LAN or Tailscale address. Include the port if shown.")
                        TextField("IP address", text: $manualAddress)
                            .textInputAutocapitalization(.never).autocorrectionDisabled()
                            .keyboardType(.numbersAndPunctuation)
                    }
                    TextField("Pairing Code", text: $code)
                        .mobileFont()
                        .keyboardType(.numberPad)
                        .textContentType(.oneTimeCode)
                        .multilineTextAlignment(.center)
                        .mobileFont(.title2).monospacedDigit()
                        .accessibilityIdentifier("libresync-pairing-code")
                    if failed {
                        AccessibleErrorMessage("Pairing failed. Check the code and try again.")
                            .accessibilityIdentifier("libresync-pairing-error")
                    }
                }
            }
            .navigationTitle("Link Device")
            .navigationBarTitleDisplayMode(.inline)
            .momentumNavigationCanvas()
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Cancel", systemImage: "xmark", action: dismiss)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Link", systemImage: "link") {
                        let address = self.address
                        saving = true
                        failed = false
                        Task {
                            do {
                                try await state.link(address: address,
                                                     code: code)
                                dismiss()
                            } catch {
                                failed = true
                                saving = false
                            }
                        }
                    }
                    .disabled(code.filter(\.isNumber).count != 6 || saving || address.isEmpty)
                }
            }
            .disabled(saving)
        }
        .presentationDetents([.medium, .large])
    }
}
