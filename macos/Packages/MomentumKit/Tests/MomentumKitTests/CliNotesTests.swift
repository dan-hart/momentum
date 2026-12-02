// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import MomentumCore
import Testing
@testable import MomentumKit

@MainActor @Suite struct CliNotesTests {
    @Test(.enabled(if: ProcessInfo.processInfo.environment["MO_NOTES_TEST_BINARY"] != nil))
    func cliNotesRefreshTheDesktopStateAndReadBackNativeEdits() async throws {
        let binary = try #require(ProcessInfo.processInfo.environment["MO_NOTES_TEST_BINARY"])
        let profile = try Self.makeProfile()
        defer { profile.cleanup() }
        let (dir, engine, state) = (profile.path, profile.engine, profile.state)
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

    @Test(.enabled(if: ProcessInfo.processInfo.environment["MO_NOTES_TEST_BINARY"] != nil))
    func cliCrudUpdatesTheDesktopAndPersistsTheSameProfileOffline() async throws {
        let binary = try #require(ProcessInfo.processInfo.environment["MO_NOTES_TEST_BINARY"])
        let profile = try Self.makeProfile()
        defer { profile.cleanup() }
        let (dir, engine, state) = (profile.path, profile.engine, profile.state)
        try engine.serveCli(delegate: CliBridge(state: state))

        _ = try await Self.run(binary, dir, ["project", "create", "CLI Studio"])
        _ = try await Self.run(binary, dir, ["tag", "create", "Review"])
        _ = try await Self.run(binary, dir, [
            "task", "create", "CLI draft", "--project", "CLI Studio", "--tag", "Review", "--due", today()
        ])
        let task = try #require(engine.allTasks().first { $0.title == "CLI draft" })
        _ = try await Self.run(binary, dir, ["subtask", "create", task.id, "Check figures"])
        _ = try await Self.run(binary, dir, ["task", "update", task.id, "--title", "CLI revised"])
        for _ in 0..<100 where state.row(task.id)?.title != "CLI revised" {
            try await Task.sleep(for: .milliseconds(10))
        }
        #expect(state.row(task.id)?.title == "CLI revised")

        let nativeChild = try #require(engine.taskDetail(id: task.id)?.subTasks.first)
        #expect(nativeChild.title == "Check figures")
        let live = try await Self.run(binary, dir, ["subtask", "show", nativeChild.id])
        #expect(live.contains("Check figures"))

        engine.stopCliServer()
        _ = try await Self.run(binary, dir, ["subtask", "delete", nativeChild.id])
        _ = try await Self.run(binary, dir, ["tag", "delete", "Review"])
        _ = try await Self.run(binary, dir, ["project", "delete", "CLI Studio", "--yes"])
        let reopened = try Engine.openChecked(dir: dir)
        #expect(reopened.allTasks().isEmpty)
        #expect(reopened.tags().isEmpty)
    }

    private struct Profile {
        let folder: URL
        let suite: String
        let defaults: UserDefaults
        let engine: Engine
        let state: AppState
        var path: String { folder.path }

        func cleanup() {
            engine.stopCliServer()
            defaults.removePersistentDomain(forName: suite)
            try? FileManager.default.removeItem(at: folder)
        }
    }

    private static func makeProfile() throws -> Profile {
        let suite = "momentum-cli-test-" + UUID().uuidString
        let defaults = try #require(UserDefaults(suiteName: suite))
        // Keep the disposable profile below Darwin's Unix socket path limit.
        let folder = URL(fileURLWithPath: "/tmp", isDirectory: true).appendingPathComponent(suite)
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: false,
                                                attributes: [.posixPermissions: 0o700])
        do {
            let engine = try Engine.openChecked(dir: folder.path)
            let state = AppState(engine: engine, defaults: defaults, keychain: Keychain(service: suite), services: false)
            return Profile(folder: folder, suite: suite, defaults: defaults, engine: engine, state: state)
        } catch {
            defaults.removePersistentDomain(forName: suite)
            try? FileManager.default.removeItem(at: folder)
            throw error
        }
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
