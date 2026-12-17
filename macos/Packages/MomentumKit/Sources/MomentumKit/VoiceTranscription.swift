// SPDX-License-Identifier: GPL-3.0-or-later
import AVFoundation
import FoundationModels
import Speech
import os

enum VoiceCaptureError: Error {
    case intelligence, language, microphonePermission, microphone, assets, limit, empty, extraction, save
}

@MainActor
enum VoiceCaptureSetup {
    static let preference = "voiceQuickAddEnabled"

    static func transcriber() async throws -> SpeechTranscriber {
        guard SystemLanguageModel.default.isAvailable else { throw VoiceCaptureError.intelligence }
        let locale = Locale.current
        guard SystemLanguageModel.default.supportsLocale(locale), SpeechTranscriber.isAvailable,
              let supported = await SpeechTranscriber.supportedLocale(equivalentTo: locale) else {
            throw VoiceCaptureError.language
        }
        return SpeechTranscriber(locale: supported, preset: .progressiveTranscription)
    }

    static func prepare() async throws {
        let transcriber = try await transcriber()
        guard !Task.isCancelled else { throw CancellationError() }
        guard await AVCaptureDevice.requestAccess(for: .audio) else { throw VoiceCaptureError.microphonePermission }
        guard !Task.isCancelled else { throw CancellationError() }
        if let request = try await AssetInventory.assetInstallationRequest(supporting: [transcriber]) {
            do { try await request.downloadAndInstall() }
            catch { throw VoiceCaptureError.assets }
        }
    }
}

/// One recording. Tap buffers are converted before they leave the audio callback.
@MainActor
final class VoiceTranscription {
    private let engine = AVAudioEngine()
    private let analyzer: SpeechAnalyzer
    private let transcriber: SpeechTranscriber
    private var continuation: AsyncStream<AnalyzerInput>.Continuation?
    private var reader: Task<Void, Error>?
    private var hasTap = false
    #if os(iOS)
    private var previousAudioSession: (AVAudioSession.Category, AVAudioSession.Mode, AVAudioSession.CategoryOptions)?
    private var activatedAudioSession = false
    #endif
    private(set) var finalized = ""
    private var volatile = ""

    init(transcriber: SpeechTranscriber) {
        self.transcriber = transcriber
        analyzer = SpeechAnalyzer(modules: [transcriber], options: .init(priority: .userInitiated, modelRetention: .lingering))
    }

    func start(update: @escaping @MainActor (String) -> Void, failed: @escaping @MainActor () -> Void) async throws {
        #if os(iOS)
        let session = AVAudioSession.sharedInstance()
        previousAudioSession = (session.category, session.mode, session.categoryOptions)
        try session.setCategory(.record, mode: .measurement)
        try session.setActive(true)
        activatedAudioSession = true
        #endif
        let input = engine.inputNode
        let natural = input.outputFormat(forBus: 0)
        guard natural.sampleRate > 0, natural.channelCount > 0,
              let format = await SpeechAnalyzer.bestAvailableAudioFormat(compatibleWith: [transcriber], considering: natural),
              let converter = VoiceAudioConverter(from: natural, to: format) else {
            throw VoiceCaptureError.microphone
        }
        try Task.checkCancellation()
        let stream = AsyncStream.makeStream(of: AnalyzerInput.self, bufferingPolicy: .bufferingOldest(128))
        continuation = stream.continuation
        try await analyzer.start(inputSequence: stream.stream)
        try Task.checkCancellation()
        reader = Task { [weak self, transcriber] in
            do {
                for try await result in transcriber.results {
                    try Task.checkCancellation()
                    guard let self else { return }
                    let text = String(result.text.characters)
                    if result.isFinal {
                        finalized = Self.join(finalized, text)
                        volatile = ""
                    } else {
                        volatile = text
                    }
                    update(Self.join(finalized, volatile))
                }
            } catch {
                if !Task.isCancelled { failed() }
                throw error
            }
        }
        input.installTap(onBus: 0, bufferSize: 1024, format: natural,
                         block: Self.tap(converter: converter, destination: stream.continuation) {
            Task { @MainActor in failed() }
        })
        hasTap = true
        engine.prepare()
        try engine.start()
    }

    func ownsAudioEngine(_ object: Any?) -> Bool { object as? AVAudioEngine === engine }

    func finish() async throws -> String {
        stopMicrophone()
        try await analyzer.finalizeAndFinishThroughEndOfInput()
        try await reader?.value
        reader = nil
        return finalized.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    func cancel() {
        stopMicrophone()
        reader?.cancel()
        reader = nil
        let analyzer = analyzer
        Task { await analyzer.cancelAndFinishNow() }
    }

    private func stopMicrophone() {
        if hasTap {
            engine.inputNode.removeTap(onBus: 0)
            engine.stop()
            hasTap = false
        }
        continuation?.finish()
        continuation = nil
        #if os(iOS)
        let session = AVAudioSession.sharedInstance()
        if activatedAudioSession {
            try? session.setActive(false, options: .notifyOthersOnDeactivation)
            activatedAudioSession = false
        }
        if let previousAudioSession {
            try? session.setCategory(previousAudioSession.0, mode: previousAudioSession.1, options: previousAudioSession.2)
            self.previousAudioSession = nil
        }
        #endif
    }

    private static func join(_ prefix: String, _ suffix: String) -> String {
        [prefix, suffix].filter { !$0.isEmpty }.joined(separator: " ")
    }

    private nonisolated static func tap(
        converter: VoiceAudioConverter, destination: AsyncStream<AnalyzerInput>.Continuation,
        overflow: @escaping @Sendable () -> Void
    ) -> AVAudioNodeTapBlock {
        { input, _ in
            guard let buffer = converter.convert(input) else {
                if input.frameLength != 0 { overflow() }
                return
            }
            if case .dropped = destination.yield(AnalyzerInput(buffer: buffer)) { overflow() }
        }
    }
}

/// AVAudioEngine invokes this converter serially on the input tap. Only the tap
/// accesses it after installation, and each returned buffer is independently owned.
final class VoiceAudioConverter: @unchecked Sendable {
    private let converter: AVAudioConverter
    private let format: AVAudioFormat

    init?(from input: AVAudioFormat, to output: AVAudioFormat) {
        guard let converter = AVAudioConverter(from: input, to: output) else { return nil }
        self.converter = converter
        format = output
    }

    func convert(_ input: AVAudioPCMBuffer) -> AVAudioPCMBuffer? {
        let frames = ceil(Double(input.frameLength) * format.sampleRate / input.format.sampleRate)
        guard frames > 0, let output = AVAudioPCMBuffer(pcmFormat: format, frameCapacity: AVAudioFrameCount(frames) + 32) else {
            return nil
        }
        // The synchronous converter may request input repeatedly. Hand off this
        // tap buffer exactly once, even with an SDK that imports a Sendable block.
        let pending = OSAllocatedUnfairLock(uncheckedState: Optional(input))
        let status = converter.convert(to: output, error: nil) { _, status in
            let buffer = pending.withLockUnchecked { value in
                defer { value = nil }
                return value
            }
            status.pointee = buffer == nil ? .noDataNow : .haveData
            return buffer
        }
        return status == .error ? nil : output
    }
}
