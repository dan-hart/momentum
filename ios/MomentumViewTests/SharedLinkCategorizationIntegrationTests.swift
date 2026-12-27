// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import FoundationModels
import MomentumCore
import MomentumKit
import MomentumMobile
import XCTest

@MainActor
final class SharedLinkCategorizationIntegrationTests: XCTestCase {
    func testSharedLinkSavesOnceToTodayWithNativeCategorizationOrFallback() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let name = "momentum-link-categories-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
        defer {
            defaults.removePersistentDomain(forName: name)
            try? FileManager.default.removeItem(at: directory)
        }
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        model.selectedTab = 3
        await model.start()
        let worker = try XCTUnwrap(model.worker)
        let appProject = await worker.createProject("App Development")
        let garden = await worker.createProject("Garden")
        let reading = try XCTUnwrap(garden)
        let swift = await worker.createTag("Swift")
        let irrelevant = await worker.createTag("Watering plants")
        let swiftTag = try XCTUnwrap(swift)
        let unrelatedTag = try XCTUnwrap(irrelevant)
        let automation = MobileTaskAutomation(model: model)
        let notes = "https://developer.apple.com/documentation/swift?example=keep#value"
        let host = try XCTUnwrap(SharedLinkCategories.linkHost(in: notes))
        let title = "Learn Swift concurrency for building iPhone apps"
        let options = try await automation.sharedLinkCategories()

        let start = ContinuousClock.now
        let guess = await options.categorize(title: title, host: host, inferProject: true)
        let elapsed = start.duration(to: .now)
        let first = try await automation.create(title: title, notes: notes, categorization: guess)
        let found = try await automation.find(scope: .today)
        XCTAssertEqual(found.map(\.id), [first.id])
        XCTAssertEqual(first.title, title)
        XCTAssertEqual(first.notes, notes)
        XCTAssertEqual(model.selectedTab, 3)
        let storedDetail = await worker.taskDetail(first.id)
        let detail = try XCTUnwrap(storedDetail)
        XCTAssertTrue(detail.tagIds.contains(swiftTag))
        XCTAssertFalse(detail.tagIds.contains(unrelatedTag))
        print("Simulator model availability: \(SystemLanguageModel.default.availability); category wait: \(elapsed); saved project: \(first.project); intended project: \(appProject != nil)")

        let explicitGuess = await options.categorize(title: title, host: host, inferProject: false)
        let second = try await automation.create(title: "Read \(title)", notes: notes, projectId: reading,
                                                categorization: explicitGuess)
        XCTAssertEqual(second.project, "Garden")
        let total = try await automation.find(scope: .today)
        XCTAssertEqual(total.count, 2)
    }
}
