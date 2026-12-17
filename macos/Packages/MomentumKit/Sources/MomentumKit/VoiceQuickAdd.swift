// SPDX-License-Identifier: GPL-3.0-or-later
import AVFoundation
import MomentumCore
import Speech
import SwiftUI

@MainActor @Observable
public final class VoiceQuickAdd {
    public static let preferenceKey = VoiceCaptureSetup.preference
    public var isCapturing: Bool { phase == .starting || phase == .listening }
    public var canStart: Bool { phase == .idle || phase == .failed }
    public var allowsManualAdd: Bool {
        canStart && (lastHoldCompletion.map { $0.duration(to: .now) > .milliseconds(120) } ?? true)
    }
    private var lastHoldCompletion: ContinuousClock.Instant?

    public func endHold() {
        lastHoldCompletion = .now
        stop()
    }

    public func cancelHold() {
        if isCapturing {
            lastHoldCompletion = .now
            cancel()
        }
    }

    public struct Destination: Sendable {
        let view: MomentumCore.View
        let projects: [ProjectRef]
        let tags: [TagRef]
        let defaultProject: String

        public init(view: MomentumCore.View, projects: [ProjectRef], tags: [TagRef]) {
            let defaults = TaskFormModel(view: view, projects: projects)
            if case .tag(let id) = view, !tags.contains(where: { $0.id == id }) {
                self.view = .project(id: defaults.projectId)
            } else {
                self.view = view
            }
            self.projects = projects
            self.tags = tags
            self.defaultProject = defaults.projectId
        }
    }

    enum Phase { case idle, starting, listening, processing, reviewing, failed }
    private(set) var phase = Phase.idle
    private(set) var transcript = ""
    private(set) var readyCount = 0
    private(set) var failure: VoiceCaptureError?
    var drafts: [VoiceTaskDraft] = []
    var reviewPresented = false
    private(set) var destination: Destination?
    private var context: (@MainActor () async -> Destination?)?
    private var commit: (@MainActor ([TaskDraft], MomentumCore.View) async throws -> Void)?
    private var recording: VoiceTranscription?
    private var operation: Task<Void, Never>?
    private var deadline: Task<Void, Never>?
    private var generation = UUID()
    public private(set) var saving = false

    public init() {}

    public func start(
        context: @escaping @MainActor () async -> Destination?,
        commit: @escaping @MainActor ([TaskDraft], MomentumCore.View) async throws -> Void
    ) {
        guard phase == .idle || phase == .failed else { return }
        cancel()
        self.context = context
        self.commit = commit
        phase = .starting
        let generation = generation
        operation = Task { [weak self] in await self?.startRecording(generation) }
    }

    private func startRecording(_ generation: UUID) async {
        do {
            let transcriber = try await VoiceCaptureSetup.transcriber()
            guard isCurrent(generation) else { return }
            guard AVCaptureDevice.authorizationStatus(for: .audio) == .authorized else {
                throw VoiceCaptureError.microphonePermission
            }
            guard await AssetInventory.status(forModules: [transcriber]) == .installed else {
                throw VoiceCaptureError.assets
            }
            guard isCurrent(generation) else { return }
            let recording = VoiceTranscription(transcriber: transcriber)
            self.recording = recording
            try await recording.start { [weak self] text in
                guard self?.generation == generation else { return }
                self?.transcript = text
            } failed: { [weak self] in
                guard self?.generation == generation else { return }
                self?.fail(.microphone)
            }
            guard isCurrent(generation) else { return }
            phase = .listening
            readyCount += 1
            deadline = Task { [weak self] in
                try? await Task.sleep(for: .seconds(60))
                guard self?.isCurrent(generation) == true else { return }
                self?.finish(reachedLimit: true)
            }
        } catch {
            guard isCurrent(generation) else { return }
            fail(error as? VoiceCaptureError ?? .microphone)
        }
    }

    public func stop() {
        if phase == .starting { cancel() }
        else { finish(reachedLimit: false) }
    }

    private func finish(reachedLimit: Bool) {
        guard phase == .listening, let recording else { return }
        deadline?.cancel()
        phase = .processing
        let generation = generation
        operation = Task { [weak self] in
            await self?.finishRecording(recording, generation: generation, reachedLimit: reachedLimit)
        }
    }

    private func finishRecording(_ recording: VoiceTranscription, generation: UUID, reachedLimit: Bool) async {
        do {
            let text = try await recording.finish()
            guard isCurrent(generation) else { return }
            self.recording = nil
            guard !text.isEmpty else { fail(.empty); return }
            transcript = text
            guard let destination = await context?(), isCurrent(generation) else {
                if isCurrent(generation) { fail(.save) }
                return
            }
            self.destination = destination
            if reachedLimit || text.utf8.count > 4_000 {
                review([], reason: .limit)
                return
            }
            do {
                let drafts = try await VoiceTaskExtraction.drafts(
                    text, projects: destination.projects, tags: destination.tags, defaultProject: destination.defaultProject
                )
                guard isCurrent(generation) else { return }
                guard !drafts.isEmpty else { fail(.empty); return }
                self.drafts = drafts
                if drafts.allSatisfy(\.canSave) { await save() }
                else { review(drafts) }
            } catch {
                if isCurrent(generation) { review([], reason: .extraction) }
            }
        } catch {
            if isCurrent(generation) { fail(.microphone) }
        }
    }

    func save() async {
        guard !saving, let destination, let commit, !drafts.isEmpty, drafts.allSatisfy(\.canSave) else { return }
        saving = true
        do {
            try await commit(drafts.map { $0.coreDraft(in: destination.view) }, destination.view)
            saving = false
            cancel()
        } catch {
            if let current = await context?() {
                let currentTagIDs = Set(current.tags.map(\.id))
                self.destination = current
                for index in drafts.indices {
                    if !current.projects.contains(where: { $0.id == drafts[index].projectID }) {
                        drafts[index].projectID = ""
                    }
                    let removed = drafts[index].tagIDs.subtracting(currentTagIDs)
                    let missingNames = destination.tags.filter { removed.contains($0.id) }.map(\.title)
                    for name in missingNames where !drafts[index].unresolvedTags.contains(name) {
                        drafts[index].unresolvedTags.append(name)
                    }
                    drafts[index].tagIDs.formIntersection(currentTagIDs)
                }
            }
            saving = false
            review(drafts, reason: .save)
        }
    }

    private func review(_ drafts: [VoiceTaskDraft], reason: VoiceCaptureError? = nil) {
        self.drafts = drafts
        failure = reason
        phase = .reviewing
        reviewPresented = true
    }

    func addDraft() {
        guard let destination else { return }
        drafts.append(VoiceTaskDraft(
            SpokenTask(title: "", project: "", explicitTags: [], suggestedTags: []),
            projects: destination.projects, tags: destination.tags, defaultProject: destination.defaultProject
        ))
    }

    public func cancel() {
        guard !saving else { return }
        generation = UUID()
        operation?.cancel()
        operation = nil
        deadline?.cancel()
        deadline = nil
        recording?.cancel()
        recording = nil
        destination = nil
        context = nil
        commit = nil
        drafts = []
        transcript = ""
        failure = nil
        phase = .idle
        reviewPresented = false
    }

    func audioConfigurationChanged(_ object: Any?) {
        if phase == .listening && recording?.ownsAudioEngine(object) == true { fail(.microphone) }
    }

    private func fail(_ error: VoiceCaptureError) {
        cancel()
        failure = error
        phase = .failed
    }

    private func isCurrent(_ generation: UUID) -> Bool {
        self.generation == generation && !Task.isCancelled
    }
}
