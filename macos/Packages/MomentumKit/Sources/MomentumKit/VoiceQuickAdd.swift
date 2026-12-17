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

    enum Phase { case idle, starting, listening, processing, failed }
    private(set) var phase = Phase.idle
    private(set) var transcript = ""
    private(set) var readyCount = 0
    private(set) var failure: VoiceCaptureError?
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
            guard let context, let commit else { fail(.save); return }
            await processTranscript(text, reachedLimit: reachedLimit, context: context, extract: { text, destination in
                try await VoiceTaskExtraction.drafts(
                    text, projects: destination.projects, tags: destination.tags, defaultProject: destination.defaultProject
                )
            }, commit: commit)
        } catch {
            if isCurrent(generation) { fail(.microphone) }
        }
    }

    // Keep the parser and the one transactional write independently testable without a mic.
    func processTranscript(
        _ text: String,
        reachedLimit: Bool,
        context: @MainActor () async -> Destination?,
        extract: @MainActor (String, Destination) async throws -> [VoiceTaskDraft],
        commit: @MainActor ([TaskDraft], MomentumCore.View) async throws -> Void
    ) async {
        guard !saving else { return }
        let generation = generation
        phase = .processing
        transcript = text
        guard !text.isEmpty else { fail(.empty); return }
        guard !reachedLimit, text.utf8.count <= 4_000 else { fail(.limit, keepingTranscript: true); return }
        guard let destination = await context(), isCurrent(generation) else {
            if isCurrent(generation) { fail(.save, keepingTranscript: true) }
            return
        }
        let drafts: [VoiceTaskDraft]
        do {
            drafts = try await extract(text, destination)
        } catch {
            if isCurrent(generation) { fail(.extraction, keepingTranscript: true) }
            return
        }
        guard isCurrent(generation) else { return }
        let batch = drafts.filter(\.canSave).map { $0.coreDraft(in: destination.view) }
        guard !batch.isEmpty else { fail(.empty, keepingTranscript: true); return }
        saving = true
        do {
            try await commit(batch, destination.view)
            saving = false
            cancel()
        } catch {
            saving = false
            fail(.save, keepingTranscript: true)
        }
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
        context = nil
        commit = nil
        transcript = ""
        failure = nil
        phase = .idle
    }

    func audioConfigurationChanged(_ object: Any?) {
        if phase == .listening && recording?.ownsAudioEngine(object) == true { fail(.microphone) }
    }

    private func fail(_ error: VoiceCaptureError, keepingTranscript: Bool = false) {
        let capturedText = keepingTranscript ? transcript : ""
        cancel()
        transcript = capturedText
        failure = error
        phase = .failed
    }

    private func isCurrent(_ generation: UUID) -> Bool {
        self.generation == generation && !Task.isCancelled
    }
}
