// SPDX-License-Identifier: GPL-3.0-or-later
import MomentumCore
import MomentumKit
import MomentumMobile
import Observation
import SwiftUI
import UIKit
import XCTest

@MainActor final class ViewRenderingTests: XCTestCase {
    func testVoiceQuickAddSettingsStartOptedOut() async throws {
        let name = "momentum-voice-settings-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
        let mounted = try HostingFixture.mount(
            Form { VoiceQuickAddSettings() }, defaults: defaults, defaultsName: name
        )
        defer { mounted.unmount() }
        try await mounted.wait(until: "Voice Quick Add settings") {
            mounted.hasAccessibilityElement(label: "Enable Voice Quick Add")
        }
        XCTAssertFalse(defaults.bool(forKey: VoiceQuickAdd.preferenceKey))
        XCTAssertFalse(mounted.hasAccessibilityElement(label: "Set Up Voice Capture"))
    }

    func testFloatingAddGivesVoiceTouchControlBothTapAndHoldOnlyWhenOptedInAtStandardSizes() async throws {
        let name = "momentum-voice-hold-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
        var taps = 0
        let hold = VoiceAddButtonInput.Hold(start: {}, stop: {}, cancel: {})

        let configurations: [(VoiceAddButtonInput.Hold?, DynamicTypeSize)] = [
            (hold, .large), (hold, .accessibility5), (nil, .large)
        ]
        for (voiceHold, size) in configurations {
            let view = FloatingAddTaskButton(voiceHold: voiceHold) { taps += 1 }
                .environment(\.dynamicTypeSize, size)
            let mounted = try HostingFixture.mount(view, defaults: defaults, defaultsName: name)
            defer { mounted.unmount() }
            await mounted.settle()

            func controls(in view: UIView) -> [VoiceAddButtonInput.TouchButton] {
                let current = (view as? VoiceAddButtonInput.TouchButton).map { [$0] } ?? []
                return current + view.subviews.flatMap { controls(in: $0) }
            }

            let touchControls = controls(in: mounted.controller.view)
            if voiceHold != nil, !size.isAccessibilitySize {
                let control = try XCTUnwrap(touchControls.first)
                XCTAssertEqual(touchControls.count, 1)
                XCTAssertFalse(control.isAccessibilityElement, "the visible SwiftUI button supplies accessibility")
                let press = try XCTUnwrap(control.gestureRecognizers?.compactMap { $0 as? UILongPressGestureRecognizer }.first)
                XCTAssertTrue(press.cancelsTouchesInView, "a recognized hold must not also submit a touch-up")
                XCTAssertEqual(press.minimumPressDuration, 0.35)
                control.sendActions(for: .touchUpInside)
            } else {
                XCTAssertTrue(touchControls.isEmpty, "leave the native button and Large Content Viewer alone")
            }
        }
        XCTAssertEqual(taps, 1)
    }

    func testAccomplishmentsRendersAPopulatedDayChart() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: directory) }
        let engine = Engine.open(dir: directory.path)
        _ = engine.addTask(text: "Celebrate this finished task", view: .today)
        let id = try XCTUnwrap(engine.listing(view: .today, archiveLimit: 100).sections
            .flatMap(\.rows).compactMap { row -> String? in
                if case .task(let task) = row { return task.id }
                return nil
            }.first)
        XCTAssertTrue(engine.setDone(id: id, done: true).changed)
        let completed = engine.accomplishments(period: .day, offset: 0, weekStart: 1)
        XCTAssertEqual(completed.tasks.map(\.id), [id])
        let name = "momentum-accomplishments-view-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
        let mounted = try HostingFixture.mount(
            AccomplishmentsView(revision: 0) { period, offset, weekStart in
                engine.accomplishments(period: period, offset: offset, weekStart: weekStart)
            }, defaults: defaults, defaultsName: name
        )
        defer { mounted.unmount() }
        defer {
            let screenshot = XCTAttachment(image: mounted.renderedImage())
            screenshot.name = "Accomplishments day view"
            screenshot.lifetime = .keepAlways
            add(screenshot)
        }
        // A real bar contributes a substantial orange column. Accent-colored
        // text, chevrons and the shorter Celebrate button cannot satisfy this.
        try await mounted.wait(until: "the chart displays a visible completion bar") {
            guard let rendered = mounted.renderedImage().cgImage else { return false }
            var pixels = [UInt8](repeating: 0, count: rendered.width * rendered.height * 4)
            let captured = pixels.withUnsafeMutableBytes { buffer in
                guard let context = CGContext(data: buffer.baseAddress,
                    width: rendered.width, height: rendered.height, bitsPerComponent: 8,
                    bytesPerRow: rendered.width * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                    bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue | CGBitmapInfo.byteOrder32Big.rawValue)
                else { return false }
                context.draw(rendered, in: CGRect(x: 0, y: 0, width: rendered.width, height: rendered.height))
                return true
            }
            guard captured else { return false }
            var rows = 0
            for y in 0..<rendered.height {
                let ink = (rendered.width / 9..<(rendered.width * 9 / 10)).count { x in
                    let offset = (y * rendered.width + x) * 4
                    return pixels[offset] > 180 && pixels[offset + 1] < 170 && pixels[offset + 2] < 100
                }
                rows = ink >= rendered.width / 12 ? rows + 1 : 0
                if rows >= rendered.height / 14 { return true }
            }
            return false
        }
    }

    func testStartupSkeletonMotionPolicyCapsAndPausesAnimation() {
        let animated = StartupSkeletonMotionPolicy(
            isComplete: false,
            reduceMotion: false,
            lowPowerMode: false,
            sceneIsActive: true
        )
        XCTAssertTrue(animated.shimmers)
        XCTAssertEqual(animated.minimumInterval, 1.0 / 30.0, accuracy: 0.000_001)
        XCTAssertEqual(animated.fadeDuration, 0.2, accuracy: 0.000_001)

        for policy in [
            StartupSkeletonMotionPolicy(isComplete: true, reduceMotion: false,
                                        lowPowerMode: false, sceneIsActive: true),
            StartupSkeletonMotionPolicy(isComplete: false, reduceMotion: true,
                                        lowPowerMode: false, sceneIsActive: true),
            StartupSkeletonMotionPolicy(isComplete: false, reduceMotion: false,
                                        lowPowerMode: true, sceneIsActive: true),
            StartupSkeletonMotionPolicy(isComplete: false, reduceMotion: false,
                                        lowPowerMode: false, sceneIsActive: false),
        ] {
            XCTAssertFalse(policy.shimmers)
        }
        XCTAssertEqual(
            StartupSkeletonMotionPolicy(isComplete: false, reduceMotion: true,
                                        lowPowerMode: false, sceneIsActive: true).fadeDuration,
            0
        )
    }

    func testTodaySkeletonRendersAdaptiveSystemPlaceholders() throws {
        let policy = StartupSkeletonMotionPolicy(
            isComplete: false,
            reduceMotion: false,
            lowPowerMode: false,
            sceneIsActive: true
        )
        let name = "momentum-skeleton-structure-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
        let mounted = try HostingFixture.mount(
            TodaySkeletonView(motion: policy),
            defaults: defaults,
            defaultsName: name
        )
        defer { mounted.unmount() }

        XCTAssertTrue(mounted.containsView(ofType: UIScrollView.self))
        XCTAssertTrue(mounted.accessibilitySnapshot().isEmpty)
        XCTAssertGreaterThan(try XCTUnwrap(mounted.renderedImage().pngData()).count, 1_000)

        for scheme in [ColorScheme.light, .dark] {
            for contrast in [ColorSchemeContrast.standard, .increased] {
                let render = try HostingFixture.render(
                    TodaySkeletonView(motion: policy).frame(height: 700),
                    width: 390,
                    scheme: scheme,
                    contrast: contrast
                )
                XCTAssertEqual(render.size.width, 390, accuracy: 0.5)
                XCTAssertGreaterThan(try XCTUnwrap(render.image.pngData()).count, 1_000)
                if scheme == .light, contrast == .standard {
                    let attachment = XCTAttachment(image: render.image)
                    attachment.name = "Today skeleton component"
                    attachment.lifetime = .keepAlways
                    add(attachment)
                }
            }
        }
        let accessible = try HostingFixture.render(
            TodaySkeletonView(motion: policy).frame(height: 700),
            width: 320,
            size: .accessibility5
        )
        XCTAssertLessThanOrEqual(accessible.size.width, 320)
        XCTAssertGreaterThan(try XCTUnwrap(accessible.image.pngData()).count, 1_000)
    }

    func testRootStartupSkeletonOwnsLoadingAccessibilityAndKeepsRealTabsMounted() async throws {
        let fixture = try await rootStartupFixture()
        defer { fixture.cleanup(); fixture.mounted.unmount() }
        await fixture.gate.waitForArrival(1)
        await fixture.mounted.settle()

        XCTAssertTrue(fixture.mounted.hasVisibleView(identifier: "today-loading-skeleton"))
        XCTAssertEqual(fixture.mounted.tabBarItemTitles().count, MobileTab.allCases.count)
        XCTAssertEqual(fixture.mounted.accessibilityLabels(), ["Loading Momentum"])
        XCTAssertFalse(fixture.mounted.hasAccessibilityElement(label: "Add task"))
    }

    func testRootStartupSkeletonTransitionsOnceAfterFirstTodaySnapshot() async throws {
        let fixture = try await rootStartupFixture()
        defer { fixture.cleanup(); fixture.mounted.unmount() }
        await fixture.gate.waitForArrival(1)
        await fixture.mounted.settle()

        XCTAssertTrue(fixture.mounted.hasVisibleView(identifier: "today-loading-skeleton"))
        let loadingAttachment = XCTAttachment(image: fixture.mounted.renderedImage())
        loadingAttachment.name = "Momentum Today startup skeleton"
        loadingAttachment.lifetime = .keepAlways
        add(loadingAttachment)
        await fixture.gate.releaseNext()
        try await fixture.mounted.wait(until: "initial Today snapshot") {
            !fixture.mounted.hasVisibleView(identifier: "today-loading-skeleton")
                && fixture.mounted.hasAccessibilityElement(label: "Add task")
        }
        await fixture.mounted.settle()
        let readyAttachment = XCTAttachment(image: fixture.mounted.renderedImage())
        readyAttachment.name = "Momentum Today ready"
        readyAttachment.lifetime = .keepAlways
        add(readyAttachment)
        let readyButtonFrame = try XCTUnwrap(
            fixture.mounted.accessibilityElement(label: "Add task")?.frame
        )

        fixture.model.refreshAfterEdit()
        await fixture.gate.waitForArrival(2)
        XCTAssertFalse(fixture.mounted.hasVisibleView(identifier: "today-loading-skeleton"))
        XCTAssertEqual(fixture.mounted.accessibilityElement(label: "Add task")?.frame, readyButtonFrame)
        await fixture.gate.releaseNext()
    }

    func testNonTodayTaskScreensNeverUseStartupSkeleton() async throws {
        let views: [MomentumCore.View] = [
            .upcoming, .search, .archive, .project(id: "project"), .tag(id: "tag"),
        ]
        for view in views {
            let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
            let defaultsName = "momentum-non-today-loading-tests-\(UUID())"
            let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
            let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
            await model.foreground()
            let gate = SnapshotDeliveryGate()
            let mounted = try HostingFixture.mount(
                NavigationStack {
                    TaskScreen(
                        view: view,
                        snapshotLoader: { worker, view, query, archiveLimit in
                            await gate.wait()
                            return await worker.snapshot(
                                view: view, query: query, archiveLimit: archiveLimit
                            )
                        }
                    )
                }
                .environment(model)
                .environment(model.sync),
                defaults: defaults,
                defaultsName: defaultsName
            )
            await gate.waitForArrival(1)
            XCTAssertFalse(mounted.hasVisibleView(identifier: "today-loading-skeleton"))
            XCTAssertTrue(
                mounted.accessibilityLabels().contains { $0.contains("Loading tasks") },
                "Mounted \(view) accessibility: \(mounted.accessibilitySnapshot())"
            )
            await gate.releaseNext()
            mounted.unmount()
            try? FileManager.default.removeItem(at: directory)
        }
    }

    func testInteractionMotionRespectsReduceMotion() async throws {
        let standard = InteractionMotionPolicy.presentation(reduceMotion: false)
        XCTAssertEqual(standard.duration, 0.18, accuracy: 0.001)
        XCTAssertEqual(standard.pressedScale, 0.96, accuracy: 0.001)
        XCTAssertTrue(standard.usesScaleTransition)
        XCTAssertTrue(standard.usesSymbolTransition)

        let reduced = InteractionMotionPolicy.presentation(reduceMotion: true)
        XCTAssertLessThanOrEqual(reduced.duration, 0.14)
        XCTAssertEqual(reduced.pressedScale, 1, accuracy: 0.001)
        XCTAssertFalse(reduced.usesScaleTransition)
        XCTAssertFalse(reduced.usesSymbolTransition)

        let addDefaultsName = "momentum-reduced-motion-add-tests-\(UUID())"
        let addDefaults = try XCTUnwrap(UserDefaults(suiteName: addDefaultsName))
        let add = try HostingFixture.mount(
            FloatingAddTaskButton(action: {})
                .environment(\._accessibilityReduceMotion, true),
            defaults: addDefaults,
            defaultsName: addDefaultsName,
            animationsEnabled: true
        )
        let addElement = try XCTUnwrap(add.accessibilityElement(label: "Add task"))
        XCTAssertFalse(addElement.frame.isEmpty)
        add.unmount()

        let accentDefaultsName = "momentum-reduced-motion-accent-tests-\(UUID())"
        let accentDefaults = try XCTUnwrap(UserDefaults(suiteName: accentDefaultsName))
        let choice = try XCTUnwrap(AccentPalette.all.first?.colors.first)
        let accentProbe = AccentSelectionProbe(selected: AccentChoice.momentum.id)
        let accentSelection = Binding(
            get: { accentProbe.selected },
            set: { accentProbe.selected = $0 }
        )
        let accents = try HostingFixture.mount(
            VStack {
                AccentChoiceRow(choice: .momentum, selected: accentSelection)
                AccentChoiceRow(choice: choice, selected: accentSelection)
            }
            .environment(\._accessibilityReduceMotion, true),
            defaults: accentDefaults,
            defaultsName: accentDefaultsName,
            animationsEnabled: true
        )
        let defaultLabel = "\(AccentChoice.momentum.name.localizedCapitalized), \(AccentChoice.momentum.hex)"
        let choiceLabel = "\(choice.name.localizedCapitalized), \(choice.hex)"
        XCTAssertTrue(accents.accessibilityElement(label: defaultLabel)?.traits.contains(.selected) == true)
        accentProbe.selected = choice.id
        try await accents.wait(until: "reduced-motion accent selection") {
            accents.accessibilityElement(label: choiceLabel)?.traits.contains(.selected) == true
                && accents.accessibilityElement(label: defaultLabel)?.traits.contains(.selected) == false
        }
        accents.unmount()

        let workspace = try await taskWorkspaceFixture(
            size: CGSize(width: 844, height: 500),
            horizontalSizeClass: .regular,
            reduceMotion: true
        )
        try await workspace.mounted.wait(until: "reduced-motion selected sidebar list") {
            workspace.mounted.accessibilityElement(label: "Today")?.traits.contains(.selected) == true
        }
        let today = try XCTUnwrap(workspace.mounted.accessibilityElement(label: "Today"))
        XCTAssertFalse(today.frame.isEmpty)
        XCTAssertGreaterThan(try XCTUnwrap(workspace.mounted.renderedImage().pngData()).count, 1_000)
        workspace.mounted.unmount()
        workspace.cleanup()

        let selection = try await taskScreenRowFixture(
            title: "Reduced motion selection",
            isPad: true,
            reduceMotion: true
        )
        defer { selection.mounted.unmount(); selection.cleanup() }
        try await selection.mounted.wait(until: "reduced-motion task row") {
            selection.mounted.hasAccessibilityElement(label: "Complete Reduced motion selection")
        }
        await selection.mounted.settle()
        XCTAssertTrue(selection.mounted.selectAllTasks())
        try await selection.mounted.wait(until: "reduced-motion selection controls") {
            selection.mounted.hasAccessibilityElement(label: "Actions (1)")
                && selection.mounted.hasAccessibilityTrait(.selected)
                && !selection.mounted.hasAccessibilityElement(label: "Complete Reduced motion selection")
        }
        XCTAssertFalse(try XCTUnwrap(selection.mounted.accessibilityElement(label: "Actions (1)"))
            .frame.isEmpty)
    }

    /// B-093/B-184: completing Today with immediate archiving and tag grouping must
    /// keep the List alive. Archived completions still qualify for F-073's completed
    /// day state; adding another task returns the same mounted list to pending work.
    func testEmptyingTodayWithImmediateArchiveAndTagGroupsKeepsTheListAlive() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-empty-today-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        defer { defaults.removePersistentDomain(forName: defaultsName); try? FileManager.default.removeItem(at: directory) }
        defaults.set(true, forKey: PrefKey.autoArchive)
        defaults.set("tag", forKey: PrefKey.groupBy)
        let seed = await EngineWorker.open(directory: directory)
        for title in ["Water the plants #home", "Call the bank #errands", "Plain task"] {
            _ = await seed.perform(.add(title, .today))
        }
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let mounted = try HostingFixture.mount(
            NavigationStack { TaskScreen(view: .today) }.environment(model).environment(model.sync),
            defaults: defaults, defaultsName: defaultsName, animationsEnabled: true
        )
        defer { mounted.unmount() }
        try await mounted.wait(until: "the seeded rows are on screen") {
            mounted.hasAccessibilityElement(label: "Plain task")
        }
        let ids = await model.worker!.snapshot(view: .today, query: "", archiveLimit: 100).listing.sections.flatMap { section in
            section.rows.compactMap { row -> String? in
                if case .task(let task) = row { return task.id }
                return nil
            }
        }
        XCTAssertEqual(ids.count, 3)
        for id in ids {
            await model.perform(.complete([id], true))
            await mounted.settle()
        }
        let worker = try XCTUnwrap(model.worker)
        let completed = await worker.snapshot(view: .today)
        XCTAssertEqual(completed.dayStatus.completion, .dayComplete)
        let archive = await worker.snapshot(view: .archive)
        let archivedRows = archive.listing.sections.flatMap { $0.rows }.compactMap { row -> TaskRow? in
            if case .task(let task) = row { return task }
            return nil
        }
        XCTAssertEqual(Set(archivedRows.map(\.id)), Set(ids))
        XCTAssertTrue(archivedRows.allSatisfy { $0.isDone && $0.archived })
        let completionTitle = "Today's list is complete"
        try await mounted.wait(until: "the completed day state replaces the last row") {
            mounted.hasAccessibilityElement(label: completionTitle)
        }
        XCTAssertFalse(mounted.hasAccessibilityElement(label: "Plain task"))
        await model.perform(.add("Back again", .today))
        try await mounted.wait(until: "a new row replaces the completed day state") {
            mounted.hasAccessibilityElement(label: "Back again")
                && !mounted.hasAccessibilityElement(label: completionTitle)
        }
        let refilled = await worker.snapshot(view: .today)
        XCTAssertEqual(refilled.dayStatus.completion, .pending)
    }

    func testInitialTaskSnapshotDoesNotAnimate() async throws {
        let today = try await taskScreenSnapshotFixture(view: .today, reduceMotion: false)
        defer { today.mounted.unmount(); today.cleanup() }

        await today.gate.waitForArrival(1)
        let loadingFrame = try XCTUnwrap(addTaskButtonBounds(in: today.mounted.renderedImage()))
        await today.gate.releaseNext()
        let initial = await today.assignments.next()
        XCTAssertEqual(initial.transition, .immediate)
        XCTAssertTrue(initial.transaction.disablesAnimations)
        XCTAssertNil(initial.transaction.animation)
        let contentFrame = try XCTUnwrap(addTaskButtonBounds(in: today.mounted.renderedImage()))
        XCTAssertEqual(contentFrame.maxY, loadingFrame.maxY, accuracy: 0.5)
        XCTAssertEqual(contentFrame.height, loadingFrame.height, accuracy: 0.5)

        await today.model.perform(.add("Snapshot transition fixture", .today))
        await today.gate.waitForArrival(2)
        await today.gate.releaseNext()
        let refresh = await today.assignments.next()
        XCTAssertEqual(refresh.transition, .smooth(duration: 0.2))
        XCTAssertFalse(refresh.transaction.disablesAnimations)
        XCTAssertNotNil(refresh.transaction.animation)

        for (view, reduceMotion) in [(MomentumCore.View.search, false), (.today, true)] {
            let fixture = try await taskScreenSnapshotFixture(view: view, reduceMotion: reduceMotion)
            defer { fixture.mounted.unmount(); fixture.cleanup() }
            await fixture.gate.waitForArrival(1)
            await fixture.gate.releaseNext()
            let first = await fixture.assignments.next()
            XCTAssertEqual(first.transition, .immediate)
            XCTAssertTrue(first.transaction.disablesAnimations)
            XCTAssertNil(first.transaction.animation)

            await fixture.model.perform(.add("Snapshot transition fixture", .today))
            await fixture.gate.waitForArrival(2)
            await fixture.gate.releaseNext()
            let second = await fixture.assignments.next()
            XCTAssertEqual(second.transition, .immediate)
            XCTAssertTrue(second.transaction.disablesAnimations)
            XCTAssertNil(second.transaction.animation)
        }
    }

    func testUnchangedTaskSnapshotDoesNotStartAListTransition() async throws {
        let reassignment = expectation(description: "An unchanged listing was reassigned")
        reassignment.isInverted = true
        let fixture = try await taskScreenSnapshotFixture(view: .today, reduceMotion: false) {
            reassignment.fulfill()
        }
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        await fixture.gate.waitForArrival(1)
        await fixture.gate.releaseNext()
        _ = await fixture.assignments.next()
        fixture.model.refreshAfterEdit()
        await fixture.gate.waitForArrival(2)
        await fixture.gate.releaseNext()
        await fulfillment(of: [reassignment], timeout: 1)
    }

    func testTaskWorkspaceCollapsesAtPhonePortraitWidth() async throws {
        let fixture = try await taskWorkspaceFixture(
            size: CGSize(width: 390, height: 844),
            horizontalSizeClass: .compact
        )
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        try await fixture.mounted.wait(until: "collapsed portrait split") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
        }
        XCTAssertFalse(fixture.mounted.hasVisibleView(identifier: "task-workspace-sidebar"))
    }

    func testWidePhoneInLandscapeShowsSidebarBesideTheList() async throws {
        // An iPhone Pro in landscape keeps a compact size class at 874 points; the
        // workspace draws both columns itself instead of collapsing.
        let fixture = try await taskWorkspaceFixture(
            size: CGSize(width: 874, height: 402),
            horizontalSizeClass: .compact
        )
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        try await fixture.mounted.wait(until: "landscape split with both columns") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
                && fixture.mounted.hasVisibleView(identifier: "task-workspace-sidebar")
        }
    }

    func testCompactTaskWorkspaceUsesSidebarButtonInsteadOfBackButton() async throws {
        let fixture = try await taskWorkspaceFixture(
            size: CGSize(width: 390, height: 844),
            horizontalSizeClass: .compact
        )
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        XCTAssertNotNil(UIImage(systemName: "sidebar.leading"))
        await fixture.mounted.settle()
        let leadingControls = fixture.mounted.visibleControls(
            in: CGRect(x: 0, y: 0, width: 100, height: 160)
        ).filter { $0.allControlEvents.contains(.primaryActionTriggered) }
        let sidebarButton = try XCTUnwrap(leadingControls.first)
        XCTAssertEqual(leadingControls.count, 1)
        XCTAssertFalse(fixture.mounted.hasAccessibilityElement(label: "Back"))
        let attachment = XCTAttachment(image: fixture.mounted.renderedImage())
        attachment.name = "Today compact sidebar button"
        attachment.lifetime = .keepAlways
        add(attachment)

        sidebarButton.sendActions(for: .primaryActionTriggered)
        try await fixture.mounted.wait(until: "sidebar revealed") {
            fixture.probe.state.preferredCompactColumn == .sidebar
                && fixture.mounted.hasVisibleView(identifier: "task-workspace-sidebar")
                && !fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
        }
    }

    func testCompactSidebarMorningSelectionLoadsItsTasks() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-morning-navigation-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let seed = await EngineWorker.open(directory: directory)
        _ = await seed.perform(.add("Morning focus #Morning", .today))
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let probe = TaskWorkspaceProbe()
        let mounted = try HostingFixture.mount(
            TaskWorkspaceTestHost(probe: probe)
                .environment(model)
                .environment(model.sync),
            defaults: defaults,
            defaultsName: defaultsName,
            size: CGSize(width: 390, height: 844),
            horizontalSizeClass: .compact
        )
        defer {
            mounted.unmount()
            try? FileManager.default.removeItem(at: directory)
        }

        try await mounted.wait(until: "initial Today task") {
            mounted.hasAccessibilityElement(label: "Open Morning focus")
        }
        let leadingControls = mounted.visibleControls(
            in: CGRect(x: 0, y: 0, width: 100, height: 160)
        ).filter { $0.allControlEvents.contains(.primaryActionTriggered) }
        try XCTUnwrap(leadingControls.first).sendActions(for: .primaryActionTriggered)
        try await mounted.wait(until: "Morning sidebar destination") {
            mounted.hasAccessibilityElement(label: "Morning")
        }
        XCTAssertTrue(mounted.activateAccessibilityElement(label: "Morning"))
        try await mounted.wait(until: "Morning task detail") {
            probe.state.selection == .morning
                && mounted.hasVisibleView(identifier: "task-workspace-detail")
                && mounted.hasAccessibilityElement(label: "Open Morning focus")
                && !mounted.hasAccessibilityElement(label: "Loading tasks")
        }
    }

    func testCompactSidebarFirstProjectTapLoadsWithoutASecondTap() async throws {
        try await checkFirstProjectTap(delayed: false)
    }

    func testFirstProjectGroupingDuringInitialLoadReplacesTheSpinnerAndRejectsTheOldSnapshot() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let name = "momentum-first-project-grouping-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let worker = try XCTUnwrap(model.worker)
        let day = SharedTaskItem.captured(title: "Day fixture", notes: "", url: nil).plannedDay
        for title in ["First grouped project", "Second grouped project"] {
            let created = await worker.createProject(title)
            let project = try XCTUnwrap(created)
            _ = await worker.createTask(TaskDraft(title: title + " task", projectId: project, dueDay: day,
                time: nil, reminderMinutesBefore: nil, estimateMs: 0, notes: "", tagIds: [], newTags: []), view: .today)
        }
        let gate = SnapshotDeliveryGate()
        var requests = 0
        let loader: TaskSnapshotLoader = { worker, view, query, limit in
            requests += 1
            let first = requests == 1
            let result = await worker.snapshot(view: view, query: query, archiveLimit: limit)
            if first { await gate.wait() }
            return result
        }
        let mounted = try HostingFixture.mount(
            NavigationStack { TaskScreen(view: .today, snapshotLoader: loader) }.environment(model).environment(model.sync),
            defaults: defaults, defaultsName: name, size: CGSize(width: 390, height: 844))
        defer { mounted.unmount(); try? FileManager.default.removeItem(at: directory) }
        try await mounted.wait(until: "initial snapshot waits") { requests == 1 && mounted.hasAccessibilityElement(label: "Loading tasks") }
        defaults.set("project", forKey: PrefKey.groupBy)
        try await mounted.wait(until: "first grouping selection finishes loading") {
            mounted.hasAccessibilityElement(label: "First grouped project")
                && mounted.hasAccessibilityElement(label: "Second grouped project")
                && !mounted.hasAccessibilityElement(label: "Loading tasks")
        }
        await gate.releaseAll()
        for _ in 0..<20 { await Task.yield() }
        XCTAssertTrue(mounted.hasAccessibilityElement(label: "First grouped project"))
        XCTAssertTrue(mounted.hasAccessibilityElement(label: "Second grouped project"))
        XCTAssertFalse(mounted.hasAccessibilityElement(label: "Loading tasks"))
    }

    func testCompactSidebarDelayedProjectLoadSurvivesFirstNavigation() async throws {
        try await checkFirstProjectTap(delayed: true)
    }

    private func checkFirstProjectTap(delayed: Bool) async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-project-first-tap-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let seed = await EngineWorker.open(directory: directory)
        _ = await seed.perform(.add("Initial Today task", .today))
        let createdProject = await seed.createProject("First project")
        let projectID = try XCTUnwrap(createdProject)
        _ = await seed.createTaskFromText("Project-only task", view: .project(id: projectID))
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let probe = TaskWorkspaceProbe()
        let gate = SnapshotDeliveryGate()
        let loader: TaskSnapshotLoader = { worker, view, query, archiveLimit in
            if delayed, view == .project(id: projectID) {
                await MainActor.run { probe.projectRequests += 1 }
                await gate.wait()
                await MainActor.run { if Task.isCancelled { probe.cancelledProjectRequests += 1 } }
            }
            return await worker.snapshot(view: view, query: query, archiveLimit: archiveLimit)
        }
        let mounted = try HostingFixture.mount(
            TaskWorkspaceTestHost(probe: probe, snapshotLoader: loader).environment(model).environment(model.sync),
            defaults: defaults, defaultsName: defaultsName,
            size: CGSize(width: 390, height: 844), horizontalSizeClass: .compact
        )
        defer { mounted.unmount(); try? FileManager.default.removeItem(at: directory) }
        try await mounted.wait(until: "initial Today task") {
            mounted.hasAccessibilityElement(label: "Open Initial Today task")
        }
        let controls = mounted.visibleControls(in: CGRect(x: 0, y: 0, width: 100, height: 160))
            .filter { $0.allControlEvents.contains(.primaryActionTriggered) }
        try XCTUnwrap(controls.first).sendActions(for: .primaryActionTriggered)
        let projectName = "First project"
        let projectLabel = String(localized: "\(projectName), 1 task")
        try await mounted.wait(until: "project sidebar destination") {
            mounted.hasAccessibilityElement(label: projectLabel)
        }
        XCTAssertTrue(mounted.activateAccessibilityElement(label: projectLabel))
        if delayed {
            try await mounted.wait(until: "project navigation completed before snapshot delivery") {
                probe.projectRequests > 0 && !mounted.hasActiveTransition
                    && mounted.hasVisibleView(identifier: "task-workspace-detail")
                    && !mounted.hasVisibleView(identifier: "task-workspace-sidebar")
            }
            await gate.releaseAll()
        }
        try await mounted.wait(until: "project tasks after first tap") {
            probe.state.selection == .project(id: projectID)
                && mounted.hasVisibleView(identifier: "task-workspace-detail")
                && mounted.hasAccessibilityElement(label: "Open Project-only task")
                && !mounted.hasAccessibilityElement(label: "Loading tasks")
        }
        XCTAssertEqual(probe.cancelledProjectRequests, 0, "the initial project navigation must not discard its loaded snapshot")
    }

    func testUpcomingRecurringPreviewHasOnlyTheRepeatScheduleAction() async throws {
        try await checkUpcomingRecurringPreview(density: .regular)
    }

    func testCompactUpcomingRecurringPreviewMatchesTaskColumnAndRemainsEditOnly() async throws {
        try await checkUpcomingRecurringPreview(density: .compact)
    }

    private func checkUpcomingRecurringPreview(density: TaskRowDensity) async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-preview-row-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        defaults.set(density.rawValue, forKey: PrefKey.rowDensity)
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let worker = try XCTUnwrap(model.worker)
        let created = await worker.createTaskFromText("Future repeat fixture", view: .today)
        let id = try XCTUnwrap(created.createdTaskID)
        let loadedDraft = await worker.repeatDraft(id)
        var draft = try XCTUnwrap(loadedDraft)
        draft.cycle = .daily
        draft.startDate = dayOffset(day: today(), days: 1)
        _ = await worker.saveRepeat(id, draft: draft)
        let ordinary = await worker.createTaskFromText("Ordinary fixture", view: .today)
        _ = await worker.organize(.tomorrow([try XCTUnwrap(ordinary.createdTaskID)]))
        let mounted = try HostingFixture.mount(
            NavigationStack { TaskScreen(view: .upcoming) }.environment(model).environment(model.sync),
            defaults: defaults, defaultsName: defaultsName
        )
        defer { mounted.unmount(); try? FileManager.default.removeItem(at: directory) }
        let edit = String(localized: "Edit repeat schedule")
        try await mounted.wait(until: "recurrence preview schedule action") { mounted.hasAccessibilityElement(label: edit) }
        let ordinaryFrame = try XCTUnwrap(mounted.accessibilityElement(label: "Open Ordinary fixture")).frame
        let recurringFrame = try XCTUnwrap(mounted.accessibilitySnapshot().first {
            $0.label?.hasPrefix("Future repeat fixture") == true
        }).frame
        let editFrame = try XCTUnwrap(mounted.accessibilityElement(label: edit)).frame
        XCTAssertEqual(recurringFrame.minX, ordinaryFrame.minX, accuracy: 1,
                       "Repeat symbol and completion button must occupy the same leading column")
        XCTAssertEqual(editFrame.minX, ordinaryFrame.minX, accuracy: 1,
                       "The edit action must start at the ordinary title column")
        XCTAssertGreaterThanOrEqual(editFrame.height, 44, "Keep a comfortable schedule edit target")
        XCTAssertFalse(mounted.hasAccessibilityElement(label: "Complete Future repeat fixture"))
        XCTAssertFalse(mounted.hasAccessibilityElement(label: "Open Future repeat fixture"))
        XCTAssertTrue(mounted.activateAccessibilityElement(label: edit))
        try await mounted.wait(until: "repeat schedule editor presented") { mounted.presentedControllers.count == 1 }
        let detail = await worker.taskDetail(id)
        XCTAssertNotNil(detail, "opening a preview must preserve its stored seed task")
    }

    func testMissingMorningSnapshotDoesNotRemainLoading() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-missing-morning-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let assigned = expectation(description: "missing Morning snapshot assigned")
        let mounted = try HostingFixture.mount(
            NavigationStack {
                TaskScreen(
                    view: .morning,
                    dismissesWhenViewDisappears: false,
                    onSnapshotAssignment: { _, _ in assigned.fulfill() }
                )
            }
            .environment(model)
            .environment(model.sync),
            defaults: defaults,
            defaultsName: defaultsName
        )
        defer {
            mounted.unmount()
            try? FileManager.default.removeItem(at: directory)
        }

        await fulfillment(of: [assigned], timeout: 1)
        try await mounted.wait(until: "missing Morning loading completion") {
            !mounted.hasAccessibilityElement(label: "Loading tasks")
        }
    }

    func testTaskWorkspaceShowsBothColumnsAtCapableLandscapeWidth() async throws {
        let fixture = try await taskWorkspaceFixture(
            size: CGSize(width: 844, height: 390),
            horizontalSizeClass: .regular
        )
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        try await fixture.mounted.wait(until: "landscape workspace columns") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-sidebar")
                && fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
        }
    }

    func testListsShowColoredFilledSymbolsAndUniqueTaskCounts() async throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let name = "momentum-list-count-render-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
        defer { defaults.removePersistentDomain(forName: name); try? FileManager.default.removeItem(at: directory) }
        defaults.set(true, forKey: PrefKey.colorfulLabels)
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let worker = try XCTUnwrap(model.worker)
        let createdProjectID = await worker.createProject("Color Project")
        let projectID = try XCTUnwrap(createdProjectID)
        let createdTagID = await worker.createTag("Color Tag")
        let tagID = try XCTUnwrap(createdTagID)
        _ = await worker.organize(.updateProject(projectID, "Color Project", "#FF6600"))
        _ = await worker.organize(.updateTag(tagID, "Color Tag", "#1ABC9C"))
        _ = await worker.perform(.add("Counted task", .today))
        let lastAddedTaskID = await worker.lastAddedTaskID()
        let taskID = try XCTUnwrap(lastAddedTaskID)
        _ = await worker.organize(.project([taskID], projectID))
        _ = await worker.organize(.tag([taskID], "Color Tag"))
        let snapshot = await worker.snapshot(view: .today)

        let mounted = try HostingFixture.mount(
            NavigationStack {
                ListPicker(snapshot: snapshot, selection: .constant(.today))
            }
            .environment(model),
            defaults: defaults,
            defaultsName: name
        )
        defer { mounted.unmount() }
        await mounted.settle()

        XCTAssertNotNil(UIImage(systemName: "folder.fill"))
        XCTAssertNotNil(UIImage(systemName: "tag.fill"))
        XCTAssertTrue(mounted.hasAccessibilityElement(label: "Color Project, 1 task"))
        XCTAssertTrue(mounted.hasAccessibilityElement(label: "Color Tag, 1 task"))
    }

    func testTaskWorkspaceCollapsesJustBelowCombinedMinimumWidth() async throws {
        let fixture = try await taskWorkspaceFixture(
            size: CGSize(width: 699, height: 500),
            horizontalSizeClass: .regular
        )
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        try await fixture.mounted.wait(until: "detail below workspace width threshold") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
        }
        XCTAssertFalse(fixture.mounted.hasVisibleView(identifier: "task-workspace-sidebar"))
    }

    func testTaskWorkspaceShowsBothColumnsAtCombinedMinimumWidth() async throws {
        let fixture = try await taskWorkspaceFixture(
            size: CGSize(width: 700, height: 500),
            horizontalSizeClass: .regular
        )
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        try await fixture.mounted.wait(until: "both columns at workspace width threshold") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-sidebar")
                && fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
        }
    }

    func testTaskWorkspaceSelectionPersistsAcrossTabSwitchAndRotation() async throws {
        let fixture = try await taskWorkspaceLifecycleFixture()
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        try await fixture.mounted.wait(until: "compact archive detail") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
        }
        XCTAssertEqual(fixture.probe.workspace.selection, .archive)

        fixture.probe.selectedTab = 1
        try await fixture.mounted.wait(until: "independent tab selection") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-independent-tab")
        }
        XCTAssertEqual(fixture.probe.workspace.selection, .archive)

        fixture.probe.selectedTab = 0
        fixture.mounted.updateViewport(
            size: CGSize(width: 844, height: 390),
            horizontalSizeClass: .regular
        )
        try await fixture.mounted.wait(until: "wide workspace after tab return") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-sidebar")
                && fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
        }
        XCTAssertEqual(fixture.probe.workspace.selection, .archive)

        fixture.mounted.updateViewport(
            size: CGSize(width: 390, height: 844),
            horizontalSizeClass: .compact
        )
        try await fixture.mounted.wait(until: "compact workspace after rotation") {
            fixture.mounted.hasVisibleView(identifier: "task-workspace-detail")
                && !fixture.mounted.hasVisibleView(identifier: "task-workspace-sidebar")
        }
        XCTAssertEqual(fixture.probe.workspace.selection, .archive)
    }

    func testAccessibleErrorMessageWrapsAtLargestTextOnPhoneAndPad() throws {
        let message = String(localized: "The saved connection couldn’t be read. Unlock your device and try again. Your saved details have not been replaced.")
        for width: CGFloat in [320, 744] {
            let render = try HostingFixture.render(
                AccessibleErrorMessage(message),
                width: width,
                size: .accessibility5
            )
            XCTAssertLessThanOrEqual(render.size.width, width)
            XCTAssertGreaterThanOrEqual(render.size.height, 44)
            XCTAssertLessThan(render.size.height, 700)
        }
    }

    func testFourTabContractUsesRequestedOrderSymbolsAndStableIdentifiers() {
        XCTAssertEqual(MobileTab.allCases.map(\.titleKey), ["Today", "Upcoming", "Search", "Settings"])
        XCTAssertEqual(MobileTab.allCases.map(\.rawValue), [0, 1, 2, 3])
        XCTAssertEqual(MobileTab.allCases.map(\.symbol),
                       ["star.fill", "calendar", "magnifyingglass", "gearshape.fill"])
        XCTAssertEqual(MobileTab.allCases.map(\.accessibilityIdentifier),
                       ["tab-today", "tab-upcoming", "tab-search", "tab-settings"])
        XCTAssertEqual(Set(MobileTab.allCases.map(\.symbol)).count, MobileTab.allCases.count)
    }

    func testKeyboardSettingsAndHelpAreAvailableOnlyOnPad() async throws {
        let phone = try platformFixture(isPad: false)
        var mounted = try HostingFixture.mount(
            SettingsScreen(initialDestination: "integrations.")
                .environment(phone.model)
                .environment(phone.model.sync),
            defaults: phone.defaults,
            defaultsName: phone.defaultsName
        )
        await mounted.settle()
        XCTAssertFalse(mounted.hasAccessibilityElement(label: "Keyboard Shortcuts"))
        mounted.unmount()
        phone.cleanup()

        let pad = try platformFixture(isPad: true)
        mounted = try HostingFixture.mount(
            SettingsScreen(initialDestination: "integrations.")
                .environment(pad.model)
                .environment(pad.model.sync),
            defaults: pad.defaults,
            defaultsName: pad.defaultsName
        )
        try await mounted.wait(until: "iPad keyboard settings row") {
            mounted.hasAccessibilityElement(label: "Keyboard Shortcuts")
        }
        mounted.unmount()

        pad.model.showingKeyboardHelp = true
        mounted = try HostingFixture.mount(
            RootView()
                .environment(pad.model)
                .environment(pad.model.sync),
            defaults: pad.defaults,
            defaultsName: pad.defaultsName
        )
        try await mounted.wait(until: "iPad keyboard help") {
            !mounted.presentedControllers.isEmpty
        }
        mounted.unmount()
        pad.cleanup()

        let phoneHelp = try platformFixture(isPad: false)
        phoneHelp.model.showingKeyboardHelp = true
        mounted = try HostingFixture.mount(
            RootView()
                .environment(phoneHelp.model)
                .environment(phoneHelp.model.sync),
            defaults: phoneHelp.defaults,
            defaultsName: phoneHelp.defaultsName
        )
        await mounted.settle()
        XCTAssertTrue(mounted.presentedControllers.isEmpty)
        mounted.unmount()
        phoneHelp.cleanup()
    }

    func testKeyboardCommandsAndFallbackHandlersAreAvailableOnlyOnPad() async throws {
        let phone = try platformFixture(isPad: false)
        let pad = try platformFixture(isPad: true)
        defer { phone.cleanup(); pad.cleanup() }
        await phone.model.start()
        await pad.model.start()

        XCTAssertFalse(MobileKeyboardCommands(model: phone.model).includesMenus)
        XCTAssertTrue(MobileKeyboardCommands(model: pad.model).includesMenus)
        XCTAssertEqual(MobileKeyPressFallback.global(
            key: KeyEquivalent("f"), modifiers: .command,
            configuredModifier: .command, model: phone.model
        ), .ignored)
        XCTAssertEqual(MobileKeyPressFallback.global(
            key: KeyEquivalent("f"), modifiers: .command,
            configuredModifier: .command, model: pad.model
        ), .handled)

        var actions: [MobileTaskShortcut] = []
        let context = MobileTaskCommandContext(
            view: .today, taskIDs: ["one"], selectedIDs: ["one"],
            selectedTitle: "One", singleTaskMenu: nil,
            enabled: [.selectAll], reopensTask: false,
            perform: { actions.append($0) }
        )
        XCTAssertEqual(MobileKeyPressFallback.task(
            key: KeyEquivalent("a"), modifiers: .command,
            configuredModifier: .command, context: context,
            capabilities: phone.model.platformCapabilities
        ), .ignored)
        XCTAssertEqual(MobileKeyPressFallback.task(
            key: KeyEquivalent("a"), modifiers: .command,
            configuredModifier: .command, context: context,
            capabilities: pad.model.platformCapabilities
        ), .handled)
        XCTAssertEqual(actions, [.selectAll])
    }

    func testTaskSelectionResponderIsAvailableOnlyOnPad() async throws {
        let phone = try await taskScreenRowFixture(title: "Phone task", isPad: false)
        await phone.mounted.settle()
        XCTAssertFalse(phone.mounted.containsView(ofType: TaskSelectionKeyResponder.SelectionResponder.self))
        phone.mounted.unmount()
        phone.cleanup()

        let pad = try await taskScreenRowFixture(title: "Pad task", isPad: true)
        try await pad.mounted.wait(until: "iPad task selection responder") {
            pad.mounted.containsView(ofType: TaskSelectionKeyResponder.SelectionResponder.self)
        }
        pad.mounted.unmount()
        pad.cleanup()
    }

    func testExternalItemProvidersImportTextAndURLsThroughNativeTransferBoundary() async throws {
        let textProvider = NSItemProvider(object: "Plan the release" as NSString)
        let text = try await loadExternalTaskText(from: textProvider)
        XCTAssertEqual(text?.text, "Plan the release")

        let urlProvider = NSItemProvider(object: NSURL(string: "https://example.org/mobile-drop/")!)
        let url = try await loadExternalTaskText(from: urlProvider)
        XCTAssertEqual(url?.text, "https://example.org/mobile-drop/")
    }

    private func loadExternalTaskText(from provider: NSItemProvider) async throws -> ExternalTaskText? {
        try await withCheckedThrowingContinuation { continuation in
            provider.loadTransferable(type: ExternalTaskText.self) { result in
                continuation.resume(with: result)
            }
        }
    }

    func testFloatingAddIsARoundPlusThatKeepsA44PointTargetAndGrowsWithAccessibleText() throws {
        for scheme in [ColorScheme.light, .dark] {
            let button = FloatingAddTaskButton(action: {})
            let normal = try HostingFixture.render(button, width: 280, scheme: scheme)
            let large = try HostingFixture.render(button, width: 280, size: .accessibility5,
                                                  scheme: scheme, locale: "de")
            let circle = try XCTUnwrap(addTaskButtonBounds(in: normal.image, bottomTrailingOnly: false))
            let largeCircle = try XCTUnwrap(addTaskButtonBounds(in: large.image, bottomTrailingOnly: false))
            // The native style's outer fitting width includes padding on iOS26.
            // Compare the painted control, while checking its hit target separately.
            XCTAssertGreaterThanOrEqual(normal.size.width, 44, "HIG minimum hit target")
            XCTAssertGreaterThanOrEqual(normal.size.height, 44, "HIG minimum hit target")
            XCTAssertLessThanOrEqual(normal.size.height, 64, "a floating button, not a slab")
            XCTAssertEqual(circle.width, circle.height, accuracy: 2, "a circle, not a capsule with text")
            XCTAssertEqual(largeCircle.width, largeCircle.height, accuracy: 2, "accessible text keeps the painted circle")
            XCTAssertGreaterThanOrEqual(large.size.height, normal.size.height)
            XCTAssertLessThan(large.size.height, normal.size.height * 2)
            XCTAssertLessThanOrEqual(large.size.width, 280)
            if scheme == .dark {
                // The fixture paints black behind the control, so the only white ink is the glyph.
                let glyph = try XCTUnwrap(whiteInkBounds(in: normal.image))
                let largeGlyph = try XCTUnwrap(whiteInkBounds(in: large.image))
                XCTAssertGreaterThan(largeGlyph.height, glyph.height, "the plus symbol follows Dynamic Type")
                XCTAssertLessThan(glyph.width, normal.size.width * 0.7, "ink stays clear of the circle's edge")
            }
            let attachment = XCTAttachment(image: normal.image)
            attachment.name = "Add task white foreground \(scheme)"
            attachment.lifetime = .keepAlways
            add(attachment)
        }
    }

    func testSettingsSubtitleAndLargeTextIncreaseRequiredHeight() throws {
        let title = SettingsLabel("Task Lists", symbol: "checklist")
        let subtitle = SettingsLabel("Task Lists", symbol: "checklist", subtitle: "Grouping, sorting, and completed tasks")
        let plain = try HostingFixture.render(title)
        let detailed = try HostingFixture.render(subtitle)
        let accessible = try HostingFixture.render(subtitle, size: .accessibility5)
        XCTAssertGreaterThan(detailed.size.height, plain.size.height)
        XCTAssertGreaterThan(accessible.size.height, detailed.size.height)
        XCTAssertLessThanOrEqual(accessible.size.width, 320)
    }

    func testLongSettingsLabelWrapsOnCompactPhone() throws {
        let label = SettingsLabel("Abgeschlossene Aufgaben sofort archivieren", symbol: "archivebox.fill")
        let wide = try HostingFixture.render(label, width: 744, locale: "de")
        let narrow = try HostingFixture.render(label, width: 280, locale: "de")
        let accessible = try HostingFixture.render(label, width: 744, size: .accessibility5, locale: "de")
        XCTAssertGreaterThan(narrow.size.height, wide.size.height)
        XCTAssertGreaterThan(accessible.size.height, wide.size.height)
        XCTAssertLessThanOrEqual(narrow.size.width, 280)
        XCTAssertLessThanOrEqual(accessible.size.width, 744)
        XCTAssertGreaterThan(try XCTUnwrap(accessible.image.pngData()).count, 1_000)
    }

    func testAccentSelectionCheckmarkFollowsBinding() async throws {
        let name = "momentum-accent-selection-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
        let choice = try XCTUnwrap(AccentPalette.all.first?.colors.first)
        let probe = AccentSelectionProbe(selected: AccentChoice.momentum.id)
        let selected = Binding(
            get: { probe.selected },
            set: { probe.selected = $0 }
        )
        let mounted = try HostingFixture.mount(
            VStack {
                AccentChoiceRow(choice: .momentum, selected: selected)
                AccentChoiceRow(choice: choice, selected: selected)
            }
            .padding(),
            defaults: defaults,
            defaultsName: name
        )
        defer { mounted.unmount() }
        let defaultLabel = "\(AccentChoice.momentum.name.localizedCapitalized), \(AccentChoice.momentum.hex)"
        let choiceLabel = "\(choice.name.localizedCapitalized), \(choice.hex)"

        try await mounted.wait(until: "default accent selection") {
            mounted.accessibilityElement(label: defaultLabel)?.traits.contains(.selected) == true
        }
        XCTAssertFalse(mounted.accessibilityElement(label: choiceLabel)?.traits.contains(.selected) == true)

        probe.selected = choice.id

        try await mounted.wait(until: "updated accent selection") {
            mounted.accessibilityElement(label: choiceLabel)?.traits.contains(.selected) == true
                && mounted.accessibilityElement(label: defaultLabel)?.traits.contains(.selected) == false
        }
    }

    func testHapticFeedbackSettingUsesFullScopeLabelInEnglishAndGerman() async throws {
        let germanPath = try XCTUnwrap(Bundle.main.path(forResource: "de", ofType: "lproj"))
        let german = try XCTUnwrap(Bundle(path: germanPath))
        XCTAssertEqual(
            german.localizedString(forKey: "Haptic feedback", value: nil, table: nil),
            "Haptisches Feedback"
        )

        XCTAssertEqual(
            german.localizedString(forKey: "Completion sound", value: nil, table: nil),
            "Ton beim Erledigen"
        )

        for (locale, expected, sound, defaultLabel, previewLabel) in [
            ("en", "Haptic feedback", "Completion sound", "Little Lift", "Preview Little Lift"),
            ("de", "Haptisches Feedback", "Abschlussklang", "Kleiner Auftrieb", "Vorschau Kleiner Auftrieb"),
        ] {
            let name = "momentum-haptic-setting-label-tests-\(locale)-\(UUID())"
            let defaults = try XCTUnwrap(UserDefaults(suiteName: name))
            // Existing rendered checks must never produce audible feedback.
            defaults.set(0.0, forKey: PrefKey.completionSoundVolume)
            let mounted = try HostingFixture.mount(
                NavigationStack { MobileSoundSettings() }
                    .environment(\.locale, Locale(identifier: locale)),
                defaults: defaults,
                defaultsName: name,
                size: CGSize(width: 390, height: 1_100),
                locale: locale
            )
            defer { mounted.unmount() }
            XCTAssertTrue(mounted.hasAccessibilityElement(label: expected), "\(mounted.accessibilitySnapshot())")
            XCTAssertFalse(mounted.hasAccessibilityElement(label: "Completion haptics"))
            XCTAssertTrue(mounted.hasAccessibilityElement(label: sound), "\(mounted.accessibilitySnapshot())")
            let selectID = "completion-sound-select-little-lift"
            let previewID = "completion-sound-preview-little-lift"
            try await mounted.wait(until: "independent native sound controls") {
                mounted.accessibilityElement(identifier: selectID) != nil
                    && mounted.accessibilityElement(identifier: previewID) != nil
            }
            let selection = try XCTUnwrap(mounted.accessibilityElement(identifier: selectID))
            XCTAssertEqual(selection.label, defaultLabel)
            XCTAssertTrue(selection.traits.contains(.selected))
            XCTAssertFalse(selection.traits.contains(.notEnabled), "Selection is available while automatic feedback is off")
            let preview = try XCTUnwrap(mounted.accessibilityElement(identifier: previewID))
            XCTAssertEqual(preview.label, previewLabel)
            XCTAssertFalse(preview.traits.contains(.notEnabled), "Auditioning is independent of automatic feedback")
            let savedBeforePreview = defaults.string(forKey: PrefKey.completionSoundChoice)
            XCTAssertTrue(mounted.activateAccessibilityElement(label: previewLabel))
            XCTAssertFalse(defaults.bool(forKey: PrefKey.completionSound))
            XCTAssertEqual(defaults.string(forKey: PrefKey.completionSoundChoice), savedBeforePreview)

            let firstChoice = CompletionSoundChoice.softKnock
            XCTAssertTrue(mounted.activateAccessibilityElement(label: firstChoice.label(locale: Locale(identifier: locale))))
            try await mounted.wait(until: "deliberate sound selection saved") {
                defaults.string(forKey: PrefKey.completionSoundChoice) == firstChoice.rawValue
            }
            XCTAssertFalse(defaults.bool(forKey: PrefKey.completionSound))
            defaults.set("warm-spark", forKey: PrefKey.completionSoundChoice)
            try await mounted.wait(until: "saved legacy selection") {
                mounted.accessibilityElement(identifier: "completion-sound-select-warm-spark")?.traits.contains(.selected) == true
            }
            defaults.set("unknown-future-sound", forKey: PrefKey.completionSoundChoice)
            try await mounted.wait(until: "opaque future selection retained") {
                mounted.accessibilityElement(identifier: "completion-sound-select-warm-spark") == nil
            }
            XCTAssertEqual(defaults.string(forKey: PrefKey.completionSoundChoice), "unknown-future-sound")
        }
    }

    func testRealTaskRowScalesWithDynamicTypeAndUserTextPreference() async throws {
        let task = try await taskRow(title: "Review the release checklist with the team")
        let row = TaskRowContent(task: task, toggle: {}, open: {})
        let normal = try HostingFixture.render(row)
        let large = try HostingFixture.render(row, size: .accessibility5)
        let custom = try HostingFixture.render(row, contentScale: 1.5)
        XCTAssertGreaterThan(large.size.height, normal.size.height)
        XCTAssertGreaterThan(custom.size.height, normal.size.height)
        XCTAssertGreaterThanOrEqual(normal.size.height, 44)
        XCTAssertLessThanOrEqual(large.size.width, 320)
    }

    func testSelectionRowOmitsCompletionControl() async throws {
        let fixture = try await taskScreenRowFixture(title: "Choose release tasks", isPad: true)
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        XCTAssertTrue(
            fixture.mounted.hasAccessibilityElement(label: "Complete Choose release tasks"),
            "Mounted accessibility: \(fixture.mounted.accessibilitySnapshot())"
        )
        XCTAssertTrue(fixture.mounted.selectAllTasks())
        try await fixture.mounted.wait(until: "selected task row") {
            !fixture.mounted.hasAccessibilityElement(label: "Complete Choose release tasks")
                && fixture.mounted.hasAccessibilityTrait(.selected)
                && fixture.mounted.hasAccessibilityElement(label: "Actions (1)")
        }
        XCTAssertFalse(fixture.mounted.hasAccessibilityElement(label: "Complete Choose release tasks"))
        XCTAssertTrue(
            fixture.mounted.hasAccessibilityElement(label: "Open Choose release tasks"),
            "Mounted accessibility: \(fixture.mounted.accessibilitySnapshot())"
        )
    }

    func testBrowsingRowKeepsCompletionControl() async throws {
        let fixture = try await taskScreenRowFixture(title: "Review release tasks", isPad: true)
        defer { fixture.mounted.unmount(); fixture.cleanup() }

        XCTAssertTrue(
            fixture.mounted.hasAccessibilityElement(label: "Complete Review release tasks"),
            "Mounted accessibility: \(fixture.mounted.accessibilitySnapshot())"
        )
        XCTAssertTrue(
            fixture.mounted.hasAccessibilityElement(label: "Open Review release tasks"),
            "Mounted accessibility: \(fixture.mounted.accessibilitySnapshot())"
        )
        XCTAssertFalse(fixture.mounted.hasAccessibilityTrait(.selected))
    }

    func testMountedAccessibilityTraversalUsesReachableVisibleOrder() throws {
        let defaultsName = "momentum-accessibility-traversal-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let mounted = try HostingFixture.mount(
            AccessibilityTraversalProbe(),
            defaults: defaults,
            defaultsName: defaultsName
        )
        defer { mounted.unmount() }

        XCTAssertEqual(
            mounted.accessibilityLabels().filter { $0.hasPrefix("Traversal ") },
            ["Traversal second", "Traversal first"]
        )
    }

    func testTaskRowWrapsLongTitleRatherThanGrowingPastContainer() async throws {
        let task = try await taskRow(title: "Review the release checklist with the entire team before sending the update")
        let row = TaskRowContent(task: task, toggle: {}, open: {})
        let wide = try HostingFixture.render(row, width: 744)
        let narrow = try HostingFixture.render(row, width: 280)
        XCTAssertGreaterThan(narrow.size.height, wide.size.height)
        XCTAssertLessThanOrEqual(narrow.size.width, 280)
    }

    func testCompletionChangesRenderedRowInBothAppearances() async throws {
        var task = try await taskRow(title: "Completed task")
        let unfinishedLight = try HostingFixture.render(TaskRowContent(task: task, toggle: {}, open: {}))
        let unfinishedDark = try HostingFixture.render(TaskRowContent(task: task, toggle: {}, open: {}), scheme: .dark)
        task.isDone = true
        let row = TaskRowContent(task: task, toggle: {}, open: {})
        let light = try HostingFixture.render(row)
        let dark = try HostingFixture.render(row, scheme: .dark)
        XCTAssertEqual(light.size, dark.size)
        XCTAssertNotEqual(light.image.pngData(), dark.image.pngData())
        XCTAssertNotEqual(light.image.pngData(), unfinishedLight.image.pngData())
        XCTAssertNotEqual(dark.image.pngData(), unfinishedDark.image.pngData())
        XCTAssertGreaterThan(try XCTUnwrap(light.image.pngData()).count, 1000)
    }

    func testDefaultAccentAndCommitInkResolveExactlyUnderNativeTraits() {
        for style in [UIUserInterfaceStyle.light, .dark] {
            for contrast in [UIAccessibilityContrast.normal, .high] {
                let traits = UITraitCollection(traitsFrom: [
                    UITraitCollection(userInterfaceStyle: style),
                    UITraitCollection(accessibilityContrast: contrast)
                ])
                let accent = UIColor(AccentTheme.accent(.momentum)).resolvedColor(with: traits)
                var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, a: CGFloat = 0
                XCTAssertTrue(accent.getRed(&r, green: &g, blue: &b, alpha: &a))
                XCTAssertEqual(r, 1, accuracy: 0.001)
                XCTAssertEqual(g, 0.4, accuracy: 0.001)
                XCTAssertEqual(b, 0, accuracy: 0.001)
                let ink = UIColor(AccentTheme.onAccent(.momentum)).resolvedColor(with: traits)
                XCTAssertTrue(ink.getRed(&r, green: &g, blue: &b, alpha: &a))
                XCTAssertEqual(r + g + b, contrast == .high ? 0 : 3, accuracy: 0.001)
            }
        }
    }

    func testErrorInkMeetsTextContrastAcrossNativeSurfaces() throws {
        let surfaces: [UIColor] = [.systemBackground, .secondarySystemBackground,
            .tertiarySystemBackground, .systemGroupedBackground,
            .secondarySystemGroupedBackground, .tertiarySystemGroupedBackground]
        func rgb(_ color: UIColor, _ traits: UITraitCollection) throws -> RGBColor {
            var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, a: CGFloat = 0
            XCTAssertTrue(color.resolvedColor(with: traits).getRed(&r, green: &g, blue: &b, alpha: &a))
            XCTAssertEqual(a, 1, accuracy: 0.001)
            return RGBColor(red: r, green: g, blue: b)
        }
        for style in [UIUserInterfaceStyle.light, .dark] {
            for contrast in [UIAccessibilityContrast.normal, .high] {
                for level in [UIUserInterfaceLevel.base, .elevated] {
                    let traits = UITraitCollection(traitsFrom: [UITraitCollection(userInterfaceStyle: style),
                        UITraitCollection(accessibilityContrast: contrast), UITraitCollection(userInterfaceLevel: level)])
                    let foreground = try rgb(UIColor(AccentTheme.errorText), traits)
                    for surface in surfaces {
                        XCTAssertGreaterThanOrEqual(foreground.contrast(with: try rgb(surface, traits)),
                            contrast == .high ? 7 : 4.5,
                            "Error text must remain readable in ordinary and elevated native forms")
                    }
                }
            }
        }
    }

    func testSecondaryInkKeepsNativeRenderingMarginAcrossSurfaces() throws {
        let surfaces: [UIColor] = [.systemBackground, .secondarySystemBackground,
            .tertiarySystemBackground, .systemGroupedBackground,
            .secondarySystemGroupedBackground, .tertiarySystemGroupedBackground]
        func rgb(_ color: UIColor, _ traits: UITraitCollection) throws -> RGBColor {
            var r: CGFloat = 0, g: CGFloat = 0, b: CGFloat = 0, a: CGFloat = 0
            XCTAssertTrue(color.resolvedColor(with: traits).getRed(&r, green: &g, blue: &b, alpha: &a))
            return RGBColor(red: r, green: g, blue: b)
        }
        for style in [UIUserInterfaceStyle.light, .dark] {
            for contrast in [UIAccessibilityContrast.normal, .high] {
                let traits = UITraitCollection(traitsFrom: [UITraitCollection(userInterfaceStyle: style),
                    UITraitCollection(accessibilityContrast: contrast)])
                let foreground = try rgb(UIColor(AccentTheme.secondaryText), traits)
                for surface in surfaces {
                    XCTAssertGreaterThanOrEqual(foreground.contrast(with: try rgb(surface, traits)),
                        contrast == .high ? 7.05 : 5.5)
                }
            }
        }
    }

    func testCreateAndSaveSymbolsProduceDifferentRenderedContent() throws {
        let create = try HostingFixture.render(SheetCommitButton(title: "Create", symbol: "plus", action: {}))
        let save = try HostingFixture.render(SheetCommitButton(title: "Save", symbol: "checkmark", action: {}))
        XCTAssertNotEqual(create.image.pngData(), save.image.pngData())
        XCTAssertGreaterThan(try XCTUnwrap(create.image.pngData()).count, 500)
    }

    func testCelebrateRendersReadableSymbolAndLabelOnActualAccentFill() throws {
        // Inspect the actual shared production control, not an imitation swatch.
        for scheme in [ColorScheme.light, .dark] {
            for contrast in [ColorSchemeContrast.standard, .increased] {
                let rendered = try HostingFixture.render(
                    CompletionCelebration().accentColor(Color(.sRGB, red: 1, green: 0.4, blue: 0)),
                    scheme: scheme, contrast: contrast)
                let image = try XCTUnwrap(rendered.image.cgImage)
                let width = image.width, height = image.height
                var bytes = [UInt8](repeating: 0, count: width * height * 4)
                try bytes.withUnsafeMutableBytes { buffer in
                    let context = try XCTUnwrap(CGContext(data: buffer.baseAddress, width: width, height: height,
                        bitsPerComponent: 8, bytesPerRow: width * 4,
                        space: CGColorSpace(name: CGColorSpace.sRGB)!,
                        bitmapInfo: CGBitmapInfo.byteOrder32Big.rawValue | CGImageAlphaInfo.premultipliedLast.rawValue))
                    context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
                }
                var fillPixels: [(Int, Int)] = []
                for y in 0..<height {
                    for x in 0..<width {
                        let i = (y * width + x) * 4
                        if bytes[i] > 250 && (98...106).contains(bytes[i + 1]) && bytes[i + 2] < 5 {
                            fillPixels.append((x, y))
                        }
                    }
                }
                XCTAssertGreaterThan(fillPixels.count, 100, "The selected orange fill must remain exact")
                let minX = try XCTUnwrap(fillPixels.map(\.0).min())
                let maxX = try XCTUnwrap(fillPixels.map(\.0).max())
                let minY = try XCTUnwrap(fillPixels.map(\.1).min())
                let maxY = try XCTUnwrap(fillPixels.map(\.1).max())
                var symbolInk = 0, textInk = 0
                // Ignore the increased-contrast outline and rounded corners.
                for y in (minY + (maxY - minY) / 4)...(maxY - (maxY - minY) / 4) {
                    for x in (minX + (maxX - minX) / 8)...(maxX - (maxX - minX) / 8) {
                        let i = (y * width + x) * 4
                        if bytes[i] < 20 && bytes[i + 1] < 20 && bytes[i + 2] < 20 {
                            if x < minX + (maxX - minX) / 3 { symbolInk += 1 }
                            else { textInk += 1 }
                        }
                    }
                }
                XCTAssertGreaterThan(symbolInk, 10, "Sparkles must use the readable dark ink")
                XCTAssertGreaterThan(textInk, 30, "Celebrate must use the same readable dark ink")
                let attachment = XCTAttachment(image: rendered.image)
                attachment.name = "Celebrate \(scheme) \(contrast) exact orange with dark ink"
                attachment.lifetime = .keepAlways
                add(attachment)
            }
        }
    }

    func testCommitSymbolRendersWhiteInsideOrangeFill() throws {
        for scheme in [ColorScheme.light, .dark] {
            let rendered = try HostingFixture.render(
                SheetCommitButton(title: "Save", symbol: "checkmark", action: {}), scheme: scheme)
            let image = try XCTUnwrap(rendered.image.cgImage)
            let width = image.width, height = image.height
            var bytes = [UInt8](repeating: 0, count: width * height * 4)
            try bytes.withUnsafeMutableBytes { buffer in
                let context = try XCTUnwrap(CGContext(data: buffer.baseAddress, width: width, height: height,
                    bitsPerComponent: 8, bytesPerRow: width * 4, space: CGColorSpaceCreateDeviceRGB(),
                    bitmapInfo: CGBitmapInfo.byteOrder32Big.rawValue | CGImageAlphaInfo.premultipliedLast.rawValue))
                context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
            }
            var orange: [(Int, Int)] = []
            for y in 0..<height {
                for x in 0..<width {
                    let i = (y * width + x) * 4
                    if bytes[i] > 220 && (80...130).contains(bytes[i + 1]) && bytes[i + 2] < 40 {
                        orange.append((x, y))
                    }
                }
            }
            XCTAssertGreaterThan(orange.count, 100, "The real button must paint an orange fill")
            let minX = try XCTUnwrap(orange.map(\.0).min()), maxX = try XCTUnwrap(orange.map(\.0).max())
            let minY = try XCTUnwrap(orange.map(\.1).min()), maxY = try XCTUnwrap(orange.map(\.1).max())
            var whiteInk = 0
            // The symbol's optical bounds differ between iOS releases. Keep the
            // scan inside the capsule's solid middle while covering nearly its
            // full width so an off-center SF Symbol is still measured.
            let horizontalInset = max(2, (maxX - minX) / 20)
            let verticalInset = max(2, (maxY - minY) / 5)
            for y in (minY + verticalInset)...(maxY - verticalInset) {
                for x in (minX + horizontalInset)...(maxX - horizontalInset) {
                    let i = (y * width + x) * 4
                    if bytes[i] > 230 && bytes[i + 1] > 230 && bytes[i + 2] > 230 { whiteInk += 1 }
                }
            }
            XCTAssertGreaterThan(whiteInk, 5, "The rendered checkmark must use white ink in \(scheme)")
        }
    }

    private func taskRow(title: String) async throws -> TaskRow {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: directory) }
        let worker = await EngineWorker.open(directory: directory)
        _ = await worker.perform(.add(title, .today))
        let snapshot = await worker.snapshot(view: .today)
        return try XCTUnwrap(snapshot.tasks.first)
    }

    private func rootStartupFixture() async throws -> (
        mounted: HostingFixture.MountedView,
        model: MobileAppModel,
        gate: SnapshotDeliveryGate,
        cleanup: () -> Void
    ) {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-root-startup-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let gate = SnapshotDeliveryGate()
        let mounted = try HostingFixture.mount(
            RootView(snapshotLoader: { worker, view, query, archiveLimit in
                await gate.wait()
                return await worker.snapshot(view: view, query: query, archiveLimit: archiveLimit)
            })
            .environment(model)
            .environment(model.sync),
            defaults: defaults,
            defaultsName: defaultsName,
            animationsEnabled: true
        )
        return (mounted, model, gate, {
            defaults.removePersistentDomain(forName: defaultsName)
            try? FileManager.default.removeItem(at: directory)
        })
    }

    private func taskScreenSnapshotFixture(
        view: MomentumCore.View,
        reduceMotion: Bool,
        onReassignment: @escaping () -> Void = {}
    ) async throws -> (
        mounted: HostingFixture.MountedView,
        model: MobileAppModel,
        gate: SnapshotDeliveryGate,
        assignments: SnapshotAssignmentRecorder,
        cleanup: () -> Void
    ) {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-snapshot-transaction-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let gate = SnapshotDeliveryGate()
        let assignments = SnapshotAssignmentRecorder()
        let mounted = try HostingFixture.mount(
            TaskScreen(
                view: view,
                snapshotLoader: { worker, view, query, archiveLimit in
                    await gate.wait()
                    return await worker.snapshot(view: view, query: query, archiveLimit: archiveLimit)
                },
                onSnapshotAssignment: { transition, transaction in
                    if assignments.hasRecords { onReassignment() }
                    assignments.record(transition: transition, transaction: transaction)
                }
            )
            .environment(model)
            .environment(model.sync)
            .environment(\._accessibilityReduceMotion, reduceMotion),
            defaults: defaults,
            defaultsName: defaultsName,
            animationsEnabled: true
        )
        return (mounted, model, gate, assignments, {
            try? FileManager.default.removeItem(at: directory)
        })
    }

    private func taskScreenRowFixture(title: String, isPad: Bool, reduceMotion: Bool = false) async throws -> (
        mounted: HostingFixture.MountedView,
        cleanup: () -> Void
    ) {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-task-screen-row-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let seed = await EngineWorker.open(directory: directory)
        _ = await seed.perform(.add(title, .today))
        let model = MobileAppModel(
            isolatedDirectory: directory,
            defaults: defaults,
            platformCapabilities: MobilePlatformCapabilities(isPad: isPad)
        )
        await model.foreground()
        let gate = SnapshotDeliveryGate()
        let assignments = SnapshotAssignmentRecorder()
        let mounted = try HostingFixture.mount(
            NavigationStack {
                TaskScreen(
                    view: .today,
                    snapshotLoader: { worker, view, query, archiveLimit in
                        await gate.wait()
                        return await worker.snapshot(view: view, query: query, archiveLimit: archiveLimit)
                    },
                    onSnapshotAssignment: { transition, transaction in
                        assignments.record(transition: transition, transaction: transaction)
                    }
                )
            }
            .environment(model)
            .environment(model.sync)
            .environment(\._accessibilityReduceMotion, reduceMotion),
            defaults: defaults,
            defaultsName: defaultsName
        )
        await gate.waitForArrival(1)
        await gate.releaseNext()
        _ = await assignments.next()
        return (mounted, { try? FileManager.default.removeItem(at: directory) })
    }

    private func platformFixture(isPad: Bool) throws -> (
        model: MobileAppModel,
        defaults: UserDefaults,
        defaultsName: String,
        cleanup: () -> Void
    ) {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-platform-capability-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let model = MobileAppModel(
            isolatedDirectory: directory,
            defaults: defaults,
            platformCapabilities: MobilePlatformCapabilities(isPad: isPad)
        )
        return (model, defaults, defaultsName, {
            defaults.removePersistentDomain(forName: defaultsName)
            try? FileManager.default.removeItem(at: directory)
        })
    }

    /// Bounding box of the near-white pixels: the on-accent plus glyph over the accent fill.
    private func whiteInkBounds(in image: UIImage) -> CGRect? {
        guard let cgImage = image.cgImage else { return nil }
        let width = cgImage.width, height = cgImage.height
        var bytes = [UInt8](repeating: 0, count: width * height * 4)
        let drew = bytes.withUnsafeMutableBytes { buffer in
            guard let context = CGContext(
                data: buffer.baseAddress, width: width, height: height, bitsPerComponent: 8,
                bytesPerRow: width * 4, space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGBitmapInfo.byteOrder32Big.rawValue | CGImageAlphaInfo.premultipliedLast.rawValue
            ) else { return false }
            context.draw(cgImage, in: CGRect(x: 0, y: 0, width: width, height: height))
            return true
        }
        guard drew else { return nil }
        var minX = width, maxX = -1, minY = height, maxY = -1
        for y in 0..<height {
            for x in 0..<width {
                let index = (y * width + x) * 4
                if bytes[index] > 235, bytes[index + 1] > 235, bytes[index + 2] > 235 {
                    minX = min(minX, x); maxX = max(maxX, x)
                    minY = min(minY, y); maxY = max(maxY, y)
                }
            }
        }
        guard maxX >= minX, maxY >= minY else { return nil }
        return CGRect(x: minX, y: minY, width: maxX - minX + 1, height: maxY - minY + 1)
    }

    private func addTaskButtonBounds(in image: UIImage, bottomTrailingOnly: Bool = true) -> CGRect? {
        guard let cgImage = image.cgImage else { return nil }
        let width = cgImage.width
        let height = cgImage.height
        var bytes = [UInt8](repeating: 0, count: width * height * 4)
        let drew = bytes.withUnsafeMutableBytes { buffer in
            guard let context = CGContext(
                data: buffer.baseAddress,
                width: width,
                height: height,
                bitsPerComponent: 8,
                bytesPerRow: width * 4,
                space: CGColorSpaceCreateDeviceRGB(),
                bitmapInfo: CGBitmapInfo.byteOrder32Big.rawValue | CGImageAlphaInfo.premultipliedLast.rawValue
            ) else { return false }
            context.draw(cgImage, in: CGRect(x: 0, y: 0, width: width, height: height))
            return true
        }
        guard drew else { return nil }
        var minX = width, maxX = -1, minY = height, maxY = -1
        for y in (bottomTrailingOnly ? height / 2 : 0)..<height {
            for x in (bottomTrailingOnly ? width / 2 : 0)..<width {
                let index = (y * width + x) * 4
                if bytes[index] > 220, (75...135).contains(bytes[index + 1]), bytes[index + 2] < 45 {
                    minX = min(minX, x)
                    maxX = max(maxX, x)
                    minY = min(minY, y)
                    maxY = max(maxY, y)
                }
            }
        }
        guard maxX >= minX, maxY >= minY else { return nil }
        return CGRect(x: minX, y: minY, width: maxX - minX + 1, height: maxY - minY + 1)
    }

    private func taskWorkspaceFixture(
        size: CGSize,
        horizontalSizeClass: UIUserInterfaceSizeClass,
        reduceMotion: Bool = false
    ) async throws -> (
        mounted: HostingFixture.MountedView,
        probe: TaskWorkspaceProbe,
        cleanup: () -> Void
    ) {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-workspace-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let probe = TaskWorkspaceProbe()
        let mounted = try HostingFixture.mount(
            TaskWorkspaceTestHost(probe: probe)
                .environment(model)
                .environment(model.sync)
                .environment(\._accessibilityReduceMotion, reduceMotion),
            defaults: defaults,
            defaultsName: defaultsName,
            size: size,
            horizontalSizeClass: horizontalSizeClass
        )
        return (mounted, probe, {
            try? FileManager.default.removeItem(at: directory)
        })
    }

    private func taskWorkspaceLifecycleFixture() async throws -> (
        mounted: HostingFixture.MountedView,
        probe: TaskWorkspaceLifecycleProbe,
        cleanup: () -> Void
    ) {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        let defaultsName = "momentum-workspace-lifecycle-tests-\(UUID())"
        let defaults = try XCTUnwrap(UserDefaults(suiteName: defaultsName))
        let model = MobileAppModel(isolatedDirectory: directory, defaults: defaults)
        await model.foreground()
        let probe = TaskWorkspaceLifecycleProbe()
        let mounted = try HostingFixture.mount(
            TaskWorkspaceLifecycleHost(probe: probe)
                .environment(model)
                .environment(model.sync),
            defaults: defaults,
            defaultsName: defaultsName,
            size: CGSize(width: 390, height: 844),
            horizontalSizeClass: .compact
        )
        return (mounted, probe, {
            try? FileManager.default.removeItem(at: directory)
        })
    }
}

private actor SnapshotDeliveryGate {
    private var arrivals = 0
    private var arrivalWaiters: [(Int, CheckedContinuation<Void, Never>)] = []
    private var pending: [CheckedContinuation<Void, Never>] = []

    func wait() async {
        arrivals += 1
        let ready = arrivalWaiters.filter { $0.0 <= arrivals }
        arrivalWaiters.removeAll { $0.0 <= arrivals }
        ready.forEach { $0.1.resume() }
        await withCheckedContinuation { pending.append($0) }
    }

    func waitForArrival(_ count: Int) async {
        guard arrivals < count else { return }
        await withCheckedContinuation { arrivalWaiters.append((count, $0)) }
    }

    func releaseNext() {
        pending.removeFirst().resume()
    }
    func releaseAll() {
        let ready = pending
        pending.removeAll()
        ready.forEach { $0.resume() }
    }
}

@MainActor private final class SnapshotAssignmentRecorder {
    struct Record {
        let transition: TaskSnapshotTransition
        let transaction: Transaction
    }

    private var records: [Record] = []
    var hasRecords: Bool { !records.isEmpty }
    private var cursor = 0
    private var waiter: CheckedContinuation<Void, Never>?

    func record(transition: TaskSnapshotTransition, transaction: Transaction) {
        let record = Record(transition: transition, transaction: transaction)
        records.append(record)
        if let waiter {
            self.waiter = nil
            waiter.resume()
        }
    }

    func next() async -> Record {
        if cursor >= records.count {
            await withCheckedContinuation { waiter = $0 }
        }
        defer { cursor += 1 }
        return records[cursor]
    }
}

@MainActor @Observable private final class TaskWorkspaceProbe {
    var state = TaskWorkspaceState()
    var projectRequests = 0
    var cancelledProjectRequests = 0
}

private struct TaskWorkspaceTestHost: SwiftUI.View {
    @Bindable var probe: TaskWorkspaceProbe
    var snapshotLoader: TaskSnapshotLoader = { worker, view, query, archiveLimit in
        await worker.snapshot(view: view, query: query, archiveLimit: archiveLimit)
    }

    var body: some SwiftUI.View {
        TaskWorkspace(state: $probe.state, snapshotLoader: snapshotLoader)
    }
}

@MainActor @Observable private final class AccentSelectionProbe {
    var selected: String

    init(selected: String) {
        self.selected = selected
    }
}

@MainActor @Observable private final class TaskWorkspaceLifecycleProbe {
    var selectedTab = 0
    var workspace = TaskWorkspaceState(selection: .archive)
}

private struct TaskWorkspaceLifecycleHost: SwiftUI.View {
    @Bindable var probe: TaskWorkspaceLifecycleProbe

    var body: some SwiftUI.View {
        TabView(selection: $probe.selectedTab) {
            Tab("Today", systemImage: "star.fill", value: 0) {
                TaskWorkspace(state: $probe.workspace)
            }
            Tab("Other", systemImage: "gearshape.fill", value: 1) {
                NavigationStack { Text("Independent tab") }
                    .background(HostedVisibilityMarker(identifier: "task-workspace-independent-tab"))
            }
        }
    }
}

private struct HostedVisibilityMarker: UIViewRepresentable {
    let identifier: String

    func makeUIView(context: Context) -> UIView {
        let view = UIView()
        view.backgroundColor = .clear
        view.isUserInteractionEnabled = false
        view.accessibilityIdentifier = identifier
        return view
    }

    func updateUIView(_ view: UIView, context: Context) {
        view.accessibilityIdentifier = identifier
    }
}

private struct AccessibilityTraversalProbe: UIViewRepresentable {
    func makeUIView(context: Context) -> UIView {
        let root = UIView()
        let first = accessibleLabel("Traversal first", frame: CGRect(x: 16, y: 72, width: 180, height: 44))
        let second = accessibleLabel("Traversal second", frame: CGRect(x: 16, y: 16, width: 180, height: 44))
        let hidden = accessibleLabel("Traversal hidden", frame: CGRect(x: 16, y: 128, width: 180, height: 44))
        hidden.isHidden = true
        let transparent = accessibleLabel("Traversal transparent", frame: CGRect(x: 16, y: 184, width: 180, height: 44))
        transparent.alpha = 0
        let hiddenContainer = UIView(frame: CGRect(x: 16, y: 240, width: 180, height: 44))
        hiddenContainer.accessibilityElementsHidden = true
        let hiddenChild = accessibleLabel("Traversal hidden child", frame: hiddenContainer.bounds)
        hiddenContainer.addSubview(hiddenChild)
        let offscreen = accessibleLabel("Traversal offscreen", frame: CGRect(x: 16, y: 2_000, width: 180, height: 44))

        [first, second, hidden, transparent, hiddenContainer, offscreen].forEach(root.addSubview)
        root.accessibilityElements = [second, first, hidden, transparent, hiddenContainer, offscreen]
        return root
    }

    func updateUIView(_ view: UIView, context: Context) {}

    private func accessibleLabel(_ text: String, frame: CGRect) -> UILabel {
        let label = UILabel(frame: frame)
        label.text = text
        label.accessibilityLabel = text
        label.isAccessibilityElement = true
        return label
    }
}
