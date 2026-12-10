// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import MomentumCore
import Testing
@testable import MomentumKit

@MainActor
@Suite struct ExternalTaskObservationTests {
    @Test func desktopWithoutCLISocketRefreshesExternalTask() async throws {
        let h = Harness(demo: false)
        h.state.startServices(serveCLI: false)
        defer { h.state.stopServices() }

        let external = Engine.open(dir: h.engine.dataDir())
        let created = external.createTaskWithId(draft: TaskDraft(title: "External task", projectId: "",
            dueDay: today(), time: nil, reminderMinutesBefore: nil, estimateMs: 0, notes: "", tagIds: [],
            newTags: []), view: .today)
        let id = try #require(created.id)

        let clock = ContinuousClock()
        let deadline = clock.now + .seconds(20)
        while h.state.row(id) == nil && clock.now < deadline {
            try await clock.sleep(for: .milliseconds(25))
        }
        #expect(h.state.row(id)?.title == "External task")
        #expect(h.engine.allTasks().map(\.id) == [id])
        #expect(h.indexer.indexed.last?.map(\.id) == [id])
        let socket = URL(fileURLWithPath: h.engine.dataDir()).appendingPathComponent("momentum.sock")
        #expect(!FileManager.default.fileExists(atPath: socket.path))
    }
}
