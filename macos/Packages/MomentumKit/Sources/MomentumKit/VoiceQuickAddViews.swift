// SPDX-License-Identifier: GPL-3.0-or-later
import Accessibility
import AVFoundation
import MomentumCore
import SwiftUI

public struct VoiceQuickAddSettings: SwiftUI.View {
    @AppStorage(VoiceCaptureSetup.preference) private var enabled = false
    @State private var setup: Task<Void, Never>?
    @State private var failure: VoiceCaptureError?
    @State private var ready = false

    public init() {}

    public var body: some SwiftUI.View {
        Section {
            Toggle(isOn: $enabled) { Text("Enable Voice Quick Add", bundle: .module) }
                .settingsTarget("integrations.voice-quick-add")
            if enabled {
                if setup != nil {
                    ProgressView(String(localized: "Preparing voice capture…", bundle: .module))
                } else if ready {
                    Label(String(localized: "Ready to listen", bundle: .module), systemImage: "checkmark.circle")
                } else {
                    Button(String(localized: "Set Up Voice Capture", bundle: .module), action: prepare)
                }
                if let failure { Text(failure.message).foregroundStyle(.secondary) }
            }
        } header: {
            Text("Voice Quick Add", bundle: .module)
        } footer: {
            Text("Hold Add Task and speak. Your voice is processed on this device.", bundle: .module)
        }
        .onChange(of: enabled) { _, isEnabled in
            if isEnabled { prepare() }
            else { cancelSetup() }
        }
        .onDisappear(perform: cancelSetup)
    }

    private func prepare() {
        guard setup == nil else { return }
        failure = nil
        setup = Task {
            defer { if !Task.isCancelled { setup = nil } }
            do {
                try await VoiceCaptureSetup.prepare()
                if !Task.isCancelled { ready = true }
            } catch {
                if !Task.isCancelled { failure = error as? VoiceCaptureError ?? .assets }
            }
        }
    }

    private func cancelSetup() {
        setup?.cancel()
        setup = nil
        ready = false
        failure = nil
    }
}

extension VoiceCaptureError {
    var message: String {
        switch self {
        case .intelligence: String(localized: "Apple Intelligence must be available and ready on this device.", bundle: .module)
        case .language: String(localized: "On-device voice capture is unavailable for the current language or device.", bundle: .module)
        case .microphonePermission: String(localized: "Allow Momentum to use the microphone in System Settings.", bundle: .module)
        case .microphone: String(localized: "Voice capture stopped. Try again when the microphone is available.", bundle: .module)
        case .assets: String(localized: "Set up voice capture in Momentum Settings to download speech support.", bundle: .module)
        case .limit: String(localized: "The recording reached its limit. Use the transcript to add tasks.", bundle: .module)
        case .empty: String(localized: "No tasks were heard.", bundle: .module)
        case .extraction: String(localized: "Momentum couldn’t split the recording into tasks. Use the transcript to add them.", bundle: .module)
        case .save: String(localized: "Momentum couldn’t save these tasks. Check the project and tags, then try again.", bundle: .module)
        }
    }
}

public struct VoiceQuickAddSurface: ViewModifier {
    @Bindable var voice: VoiceQuickAdd
    @Environment(\.scenePhase) private var scenePhase
    @AppStorage(VoiceCaptureSetup.preference) private var enabled = false
    let haptics: Bool

    public init(voice: VoiceQuickAdd, haptics: Bool = false) {
        self.voice = voice
        self.haptics = haptics
    }

    public func body(content: Content) -> some SwiftUI.View {
        content
            .safeAreaInset(edge: .top) {
                if voice.phase != .idle && voice.phase != .reviewing { status }
            }
            .sheet(isPresented: $voice.reviewPresented, onDismiss: {
                if voice.phase == .reviewing { voice.cancel() }
            }) {
                VoiceDraftReview(voice: voice)
                    .interactiveDismissDisabled(voice.saving)
            }
            .onChange(of: voice.phase) { _, phase in
                if phase == .processing {
                    AccessibilityNotification.Announcement(String(localized: "Adding tasks…", bundle: .module)).post()
                } else if phase == .failed, let failure = voice.failure {
                    AccessibilityNotification.Announcement(failure.message).post()
                }
            }
            .onChange(of: enabled) { _, value in if !value { voice.cancel() } }
            .onChange(of: scenePhase) { _, value in if value != .active { voice.cancel() } }
            .onDisappear { voice.cancel() }
            .onReceive(NotificationCenter.default.publisher(for: .AVAudioEngineConfigurationChange)) { message in
                voice.audioConfigurationChanged(message.object)
            }
            #if os(iOS)
            .sensoryFeedback(.start, trigger: voice.readyCount) { _, _ in haptics }
            .onReceive(NotificationCenter.default.publisher(for: AVAudioSession.interruptionNotification)) { message in
                if message.userInfo?[AVAudioSessionInterruptionTypeKey] as? UInt == AVAudioSession.InterruptionType.began.rawValue {
                    voice.cancel()
                }
            }
            #endif
    }

    private var status: some SwiftUI.View {
        VStack(alignment: .leading, spacing: 8) {
            switch voice.phase {
            case .starting:
                ProgressView(String(localized: "Starting microphone…", bundle: .module))
            case .listening:
                Label(String(localized: "Listening", bundle: .module), systemImage: "mic.fill")
            case .processing:
                ProgressView(String(localized: "Adding tasks…", bundle: .module))
            case .failed:
                if let failure = voice.failure { Text(failure.message) }
            case .idle, .reviewing:
                EmptyView()
            }
            if !voice.transcript.isEmpty {
                Text(voice.transcript).lineLimit(3)
                    .foregroundStyle(.secondary)
            }
            HStack {
                if voice.phase == .listening {
                    Button(String(localized: "Stop", bundle: .module)) { voice.stop() }
                }
                Button(voice.phase == .failed
                       ? String(localized: "Dismiss", bundle: .module)
                       : String(localized: "Cancel", bundle: .module)) { voice.cancel() }
                    .keyboardShortcut(.cancelAction)
                    .disabled(voice.saving)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding()
        .background(.regularMaterial)
    }
}

private struct VoiceDraftReview: SwiftUI.View {
    @Bindable var voice: VoiceQuickAdd

    var body: some SwiftUI.View {
        NavigationStack {
            Form {
                if let failure = voice.failure { Text(failure.message) }
                if !voice.transcript.isEmpty {
                    DisclosureGroup {
                        Text(voice.transcript).textSelection(.enabled)
                    } label: {
                        Text("Transcript", bundle: .module)
                    }
                }
                ForEach($voice.drafts) { $draft in
                    Section {
                        TextField(String(localized: "Task title", bundle: .module), text: $draft.title)
                        Picker(String(localized: "Project", bundle: .module), selection: $draft.projectID) {
                            Text("Choose a project", bundle: .module).tag("")
                            ForEach(voice.destination?.projects ?? [], id: \.id) { project in
                                Text(project.title).tag(project.id)
                            }
                        }
                        .onChange(of: draft.projectID) { _, value in if !value.isEmpty { draft.unresolvedProject = nil } }
                        if let project = draft.unresolvedProject {
                            Text("Check project “\(project)”", bundle: .module)
                                .foregroundStyle(.secondary)
                        }
                        tagMenu($draft)
                        ForEach(draft.unresolvedTags, id: \.self) { name in
                            Menu {
                                ForEach(voice.destination?.tags ?? [], id: \.id) { tag in
                                    Button(tag.title) {
                                        draft.tagIDs.insert(tag.id)
                                        draft.unresolvedTags.removeAll { $0 == name }
                                    }
                                }
                                Button(String(localized: "Create Tag", bundle: .module)) {
                                    draft.newTags.insert(name)
                                    draft.unresolvedTags.removeAll { $0 == name }
                                }
                                Button(String(localized: "Skip Tag", bundle: .module)) {
                                    draft.unresolvedTags.removeAll { $0 == name }
                                }
                            } label: {
                                Text("Choose a tag for “\(name)”", bundle: .module)
                            }
                        }
                        Button(String(localized: "Remove Task", bundle: .module), role: .destructive) {
                            voice.drafts.removeAll { $0.id == draft.id }
                        }
                    }
                }
                Button(String(localized: "Add Draft", bundle: .module)) { voice.addDraft() }
            }
            #if os(macOS)
            .formStyle(.grouped)
            .frame(minWidth: 460, idealWidth: 520, minHeight: 340)
            #endif
            .disabled(voice.saving)
            .navigationTitle(Text("Review Tasks", bundle: .module))
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button(String(localized: "Cancel", bundle: .module)) { voice.cancel() }.disabled(voice.saving)
                }
                ToolbarItem(placement: .confirmationAction) {
                    Button(String(localized: "Add Tasks", bundle: .module)) { Task { await voice.save() } }
                        .disabled(voice.saving || voice.drafts.isEmpty || !voice.drafts.allSatisfy(\.canSave))
                }
            }
        }
    }

    private func tagMenu(_ draft: Binding<VoiceTaskDraft>) -> some SwiftUI.View {
        let selected = (voice.destination?.tags ?? []).filter { draft.wrappedValue.tagIDs.contains($0.id) }
            .map(\.title) + draft.wrappedValue.newTags.sorted()
        return Menu {
            ForEach(voice.destination?.tags ?? [], id: \.id) { tag in
                Toggle(tag.title, isOn: Binding(get: { draft.wrappedValue.tagIDs.contains(tag.id) }, set: { included in
                    if included { draft.wrappedValue.tagIDs.insert(tag.id) }
                    else { draft.wrappedValue.tagIDs.remove(tag.id) }
                }))
            }
            ForEach(draft.wrappedValue.newTags.sorted(), id: \.self) { name in
                Button(String(localized: "Remove “\(name)”", bundle: .module)) { draft.wrappedValue.newTags.remove(name) }
            }
        } label: {
            if selected.isEmpty { Text("Tags", bundle: .module) } else { Text(selected.joined(separator: ", ")) }
        }
    }
}
