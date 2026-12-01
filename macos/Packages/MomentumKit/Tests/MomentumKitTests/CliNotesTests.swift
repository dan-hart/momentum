// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import MomentumCore
import Testing
@testable import MomentumKit

@MainActor @Suite struct CliNotesTests {
    @Test(.enabled(if: ProcessInfo.processInfo.environment["MO_NOTES_TEST_BINARY"] != nil))
    func cliNotesRefreshTheDesktopStateAndReadBackNativeEdits() async throws {
        let binary = try #require(ProcessInfo.processInfo.environment["MO_NOTES_TEST_BINARY"])
        let suite = "momentum-notes-test-" + UUID().uuidString
        let defaults = try #require(UserDefaults(suiteName: suite))
        // Keep the disposable profile below Darwin's Unix socket path limit.
        let folder = URL(fileURLWithPath: "/tmp", isDirectory: true).appendingPathComponent(suite)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false,
                                                attributes: [.posixPermissions: 0o700])
        defer {
            defaults.removePersistentDomain(forName: suite)
            try? FileManager.default.removeItem(at: folder)
        }
        let dir = folder.path
        let engine = try Engine.openChecked(dir: dir)
        let state = AppState(engine: engine, defaults: defaults, keychain: Keychain(service: suite), services: false)
        _ = engine.addTaskForToday(text: "CLI notes fixture")
        let id = try #require(engine.lastAddedId())
        state.refresh()
        try engine.serveCli(delegate: CliBridge(state: state))
        defer { engine.stopCliServer() }

        let text = "Edited from mo — Grüße\nSecond line\n"
        _ = try await Self.run(binary, dir, ["notes", "set", id, "--text", text])
        for _ in 0..<100 where state.row(id)?.notesPreview == nil {
            try await Task.sleep(for: .milliseconds(10))
        }
        #expect(state.row(id)?.notesPreview == "Edited from mo — Grüße")
        #expect(engine.taskDetail(id: id)?.notes == text)

        let detail = try #require(engine.taskDetail(id: id))
        let draft = TaskDraft(
            title: detail.title, projectId: detail.projectId, dueDay: detail.dueDay,
            time: detail.time, reminderMinutesBefore: detail.reminderMinutesBefore,
            estimateMs: detail.estimateMs, notes: "Native edit\n", tagIds: detail.tagIds, newTags: []
        )
        #expect(state.saveTask(id, draft).changed)
        let readback = try await Self.run(binary, dir, ["notes", "show", id])
        #expect(readback == "Native edit\n")

        engine.stopCliServer()
        _ = try await Self.run(binary, dir, ["notes", "clear", id])
        #expect(try Engine.openChecked(dir: dir).taskDetail(id: id)?.notes == "")
    }

    nonisolated private static func run(_ binary: String, _ dir: String, _ arguments: [String]) async throws -> String {
        try await Task.detached {
            let process = Process()
            let output = Pipe()
            process.executableURL = URL(fileURLWithPath: binary)
            process.arguments = ["--data-dir", dir] + arguments
            process.standardOutput = output
            try process.run()
            let bytes = output.fileHandleForReading.readDataToEndOfFile()
            process.waitUntilExit()
            try #require(process.terminationStatus == 0)
            return String(decoding: bytes, as: UTF8.self)
        }.value
    }
}
