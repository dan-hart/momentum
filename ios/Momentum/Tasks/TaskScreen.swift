// SPDX-License-Identifier: GPL-3.0-or-later
import CoreTransferable
import MomentumCore
import MomentumKit
import MomentumMobile
import SwiftUI
import UIKit

enum TaskSnapshotTransition: Equatable {
    case immediate
    case smooth(duration: TimeInterval)

    static func decision(hasSnapshot: Bool, reduceMotion: Bool, isSearch: Bool) -> Self {
        hasSnapshot && !reduceMotion && !isSearch ? .smooth(duration: 0.2) : .immediate
    }

    var transaction: Transaction {
        let animation: Animation?
        switch self {
        case .immediate: animation = nil
        case .smooth(let duration): animation = .smooth(duration: duration)
        }
        var transaction = Transaction(animation: animation)
        transaction.disablesAnimations = animation == nil
        return transaction
    }
}

enum TaskSelectionTransitionFeedback: Equatable {
    case selection
    case coveredBySuccess
    case silent

    var emitsSelectionFeedback: Bool { self == .selection }

    static func afterOrganization(_ command: OrganizationCommand, outcome: Outcome?) -> Self {
        guard outcome?.changed == true else { return .silent }
        return command.emitsMovementSuccessFeedback ? .coveredBySuccess : .selection
    }

    static func afterTaskCommand(_ command: TaskCommand, outcome: Outcome?) -> Self {
        switch TaskCommandFeedback.after(command, outcome: outcome) {
        case .completionSuccess: return .coveredBySuccess
        case .selectionExit: return .selection
        case .silent: return .silent
        }
    }
}

typealias TaskSnapshotLoader = @MainActor (
    EngineWorker, MomentumCore.View, String, UInt32
) async -> TaskSnapshot

enum TaskLoadingPresentation: Equatable {
    case progress
    case todaySkeleton
}

struct TaskScreen: SwiftUI.View {
    @Environment(MobileAppModel.self) private var model
    @Environment(NextcloudSyncState.self) private var sync
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorSchemeContrast) private var contrast
    @Environment(\.accessibilityDifferentiateWithoutColor) private var differentiate
    @Environment(\.dismiss) private var dismiss
    @Environment(\.scenePhase) private var scenePhase
    @AppStorage(PrefKey.colorfulLabels) private var colorful = true
    @AppStorage(VoiceQuickAdd.preferenceKey) private var voiceEnabled = false
    @AppStorage(MobileAppearance.hapticsKey) private var voiceHaptics = true
    @State private var voice = VoiceQuickAdd()
    @AppStorage(PrefKey.modifierKey) private var modifierRaw = ModifierKey.command.rawValue
    let view: MomentumCore.View
    var dismissesWhenViewDisappears = true
    var loadingPresentation = TaskLoadingPresentation.progress
    var onSnapshotChange: (TaskSnapshot) -> Void = { _ in }
    var snapshotLoader: TaskSnapshotLoader = {
        worker, view, query, archiveLimit in
        await worker.snapshot(view: view, query: query, archiveLimit: archiveLimit)
    }
    var onInitialSnapshotReady: @MainActor () -> Void = {}
    var showsSidebarButton = false
    var onSnapshotAssignment: @MainActor (TaskSnapshotTransition, Transaction) -> Void = { _, _ in }
    @State private var hiddenDestination: MomentumCore.View?
    @State private var snapshot: TaskSnapshot?
    @State private var query = ""
    @State private var archiveLimit: UInt32 = 100
    @State private var selection: Set<String> = []
    @State private var editMode = EditMode.inactive
    @State private var taskSheet: TaskSheet?
    @State private var addingTagTo: [String] = []
    @State private var showingNewTag = false
    @State private var newTag = ""
    @State private var isVisible = false
    @State private var selectedTaskMenu: TaskMenuInfo?
    @State private var reportedInitialSnapshotReady = false
    private struct MenuRequest: Equatable { let id: String; let revision: Int }
    private var menuRequest: MenuRequest? {
        guard isVisible, !searchFocused, taskSheet == nil, model.activeTaskEditors == 0 else { return nil }
        let ids = snapshot?.tasks.filter { !$0.archived && selection.contains($0.id) }.map(\.id) ?? []
        return ids.count == 1 ? MenuRequest(id: ids[0], revision: model.revision) : nil
    }
    private enum TaskFocusFallback: Hashable { case empty, add }
    @AccessibilityFocusState private var taskFocusFallback: TaskFocusFallback?
    @AccessibilityFocusState private var focusedTaskID: String?
    @State private var focusRequest: FocusRequest?
    private struct FocusRequest {
        let before: [String]
        let affected: [String]
    }
    @FocusState private var searchFocused: Bool
    private enum TaskSheet: Identifiable {
        case edit(String), repeatSchedule(String), repeatConfiguration(String), moveToProject([String])
        var id: String {
            switch self {
            case .edit(let id): "edit-" + id
            case .repeatSchedule(let id): "repeat-" + id
            case .repeatConfiguration(let id): "repeat-config-" + id
            case .moveToProject(let ids): "move-" + ids.joined(separator: ",")
            }
        }
    }


    @AppStorage(PrefKey.showDayPeriodTasksInToday) private var showDayPeriods = true
    @AppStorage(PrefKey.groupBy) private var groupBy = "morning-night"
    @AppStorage(PrefKey.taskSort) private var sortKey = "manual"
    @AppStorage(PrefKey.sortDirection) private var sortDirection = "ascending"
    @AppStorage(PrefKey.upcomingRange) private var upcomingRange = "7"
    @AppStorage(AccentChoice.preferenceKey) private var accentChoice = AccentChoice.momentum.id
    @AppStorage(PrefKey.rowDensity) private var rowDensity = TaskRowDensity.regular.rawValue

    /// The same choices as Settings › Task Lists, on the list they change, like the Mac's
    /// View Options. Upcoming is always one section per day, so Group By is disabled there.
    @ViewBuilder private var viewOptions: some SwiftUI.View {
        Picker("Group By", selection: $groupBy) {
            Text("Morning & Night").tag("morning-night")
            Text("None").tag("none")
            Text("Project").tag("project")
            Text("Tag").tag("tag")
            Text("Time Estimate").tag("estimate")
        }
        .pickerStyle(.menu)
        .disabled(view == .upcoming)
        Toggle("Show Morning and Evening tasks in Today", isOn: $showDayPeriods)
        Picker("Sort By", selection: $sortKey) {
            Text("Manual Order").tag("manual")
            Text("Title").tag("title")
            Text("Due Day").tag("due")
            Text("Estimate").tag("estimate")
            Text("Created").tag("created")
        }
        .pickerStyle(.menu)
        Picker("Order", selection: $sortDirection) {
            Text("Ascending").tag("ascending")
            Text("Descending").tag("descending")
        }
        .pickerStyle(.menu)
        if view == .upcoming {
            Picker("Upcoming", selection: $upcomingRange) {
                Text("Next 7 Days").tag("7")
                Text("Next 30 Days").tag("30")
            }
            .pickerStyle(.menu)
        }
        Picker("Layout", selection: $rowDensity) {
            Text("Regular").tag(TaskRowDensity.regular.rawValue)
            Text("Compact").tag(TaskRowDensity.compact.rawValue)
        }
        .pickerStyle(.menu)
    }

    private var calmLayout: Bool { view == .today && Preferences(model.defaults).core.groupBy == .morningNight }
    private var refreshKey: String { "\(view)-\(model.worker != nil)-\(model.revision)-\(query)-\(archiveLimit)" }
    private var title: String {
        view == .upcoming ? String(localized: "Upcoming")
            : snapshot.map { Strings.viewTitle($0.listing.title) } ?? Strings.sidebarTitle(view)
    }

    var body: some SwiftUI.View {
        Group {
            if let snapshot {
                List(selection: $selection) {
                    if view == .project(id: "INBOX_PROJECT"), !editMode.isEditing {
                        InboxCleanupButton(foreground: AccentTheme.onAccent(AccentChoice.resolve(accentChoice))) {
                            await model.worker?.inboxCleanupInput()
                        } apply: { changes in
                            guard let worker = model.worker else { return nil }
                            let outcome = await worker.applyInboxCleanup(changes)
                            if outcome.changed { model.accept(outcome) }
                            return outcome
                        }
                        .selectionDisabled(true)
                        .listRowBackground(Color.clear)
                        .listRowSeparator(.hidden)
                    }
                    if view == .search && !query.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                        SettingsSearchResults(query: query).selectionDisabled(true)
                    }
                    if let empty = snapshot.listing.empty, snapshot.dayStatus.completion != .dayComplete, snapshot.dayStatus.completion != .periodComplete, snapshot.dayStatus.hiddenMorning == 0, snapshot.dayStatus.hiddenEvening == 0 {
                        let copy = Strings.empty(empty, modifier: "⌘", syncConfigured: false)
                        ContentUnavailableView {
                            Label {
                                Text(copy.title)
                                    .mobileFont(.title2).bold()
                                    .lineLimit(nil)
                                    .fixedSize(horizontal: false, vertical: true)
                            } icon: {
                                Image(systemName: copy.symbol)
                            }
                        } description: {
                            Text(emptyDescription)
                                .mobileFont(.callout)
                                .foregroundStyle(AccentTheme.secondaryText)
                                .fixedSize(horizontal: false, vertical: true)
                        }
                        .listRowBackground(Color.clear)
                        .accessibilityFocused($taskFocusFallback, equals: .empty)
                    }
                    if CompletedListPresentation.resolve(view: view, completion: snapshot.dayStatus.completion) == .dayCompletion {
                        DayCompletionView(view: view, completion: snapshot.dayStatus.completion)
                            .listRowBackground(Color.clear)
                        if snapshot.listing.allDone != nil {
                            Button("Archive Completed") { act(.archive) }
                        }
                    } else if let allDone = snapshot.listing.allDone {
                        if CompletedListPresentation.resolve(view: view, completion: snapshot.dayStatus.completion) == .neutralDay {
                            VStack(spacing: 12) {
                                Text("This list is clear for now.").foregroundStyle(AccentTheme.secondaryText)
                                Button("Archive Completed") { act(.archive) }
                            }.frame(maxWidth: .infinity).padding(.vertical)
                        } else {
                            let copy = Strings.allDone(allDone)
                            VStack(spacing: 12) {
                                Image(systemName: "checkmark.circle.fill")
                                    .font(.largeTitle).foregroundStyle(.tint).accessibilityHidden(true)
                                Text(copy.title).mobileFont(.title2).bold()
                                Text(copy.description).foregroundStyle(AccentTheme.secondaryText)
                                Button("Archive Completed") { act(.archive) }
                            }
                            .frame(maxWidth: .infinity).padding(.vertical)
                        }
                    }
                    ForEach(Array(snapshot.listing.sections.enumerated()), id: \.offset) { index, section in
                        Section {
                            ForEach(section.rows, id: \.mobileID) { row in
                                switch row {
                                case .task(let task):
                                    taskRow(task, snapshot: snapshot)
                                        .listRowInsets(TaskRowDensity.from(rowDensity).rowInsets)
                                        .listRowSeparator(calmLayout && section.kind != .completed ? .hidden : .automatic)
                                        .padding(.leading, calmLayout && (section.group == .morning || section.group == .evening) ? 8 : 0)
                                        .tag(task.id)
                                        .selectionDisabled(task.archived || task.occurrence != nil)
                                case .project(let project):
                                    NavigationLink(project.title) { TaskScreen(view: .project(id: project.id)) }
                                case .tag(let tag):
                                    NavigationLink("#" + tag.title) { TaskScreen(view: .tag(id: tag.id)) }
                                }
                            }
                            if let note = section.note {
                                Text(Strings.sectionNote(note)).mobileFont(.footnote).foregroundStyle(AccentTheme.secondaryText)
                            }
                        } header: {
                            VStack(alignment: .leading, spacing: 8) {
                                if let title = Strings.sectionTitle(section) {
                                    HStack {
                                        if calmLayout && (section.group == .morning || section.group == .evening) {
                                            Image(systemName: section.group == .morning ? "sun.max" : "moon").accessibilityHidden(true)
                                        }
                                        Text(title)
                                    }.padding(.top, calmLayout && index > 0 && section.kind != .completed ? 24 : 0)
                                        .foregroundStyle(sectionColor(section.group))
                                        .accessibilityAddTraits(.isHeader)
                                }
                            }
                        }
                        .listSectionSeparator(calmLayout && section.kind != .completed ? .hidden : .automatic)
                    }
                    if snapshot.dayStatus.hiddenMorning > 0 || snapshot.dayStatus.hiddenEvening > 0 {
                        Section {
                            if snapshot.listing.empty != nil {
                                Text("This list is clear for now.").foregroundStyle(AccentTheme.secondaryText)
                                    .frame(maxWidth: .infinity).listRowBackground(Color.clear)
                            }
                            if snapshot.dayStatus.hiddenMorning > 0 {
                                HiddenDayTaskHint(count: snapshot.dayStatus.hiddenMorning, morning: true, usesEveningName: true) { hiddenDestination = .morning }
                                    .listRowBackground(Color.clear).listRowSeparator(.hidden).selectionDisabled(true)
                            }
                            if snapshot.dayStatus.hiddenEvening > 0 {
                                HiddenDayTaskHint(count: snapshot.dayStatus.hiddenEvening, morning: false, usesEveningName: true) { hiddenDestination = .tonight }
                                    .listRowBackground(Color.clear).listRowSeparator(.hidden).selectionDisabled(true)
                            }

                        }
                    }
                    if snapshot.listing.moreAvailable > 0 {
                        Button("Show More") { archiveLimit += 100 }
                    }
                    if sync.provider != .off {
                        // Sits close under the last task instead of a full section gap.
                        Section {
                            SyncStatusLink(state: sync)
                                .listRowBackground(Color.clear)
                                .listRowInsets(EdgeInsets(top: 0, leading: 20, bottom: 0, trailing: 20))
                                .selectionDisabled(true)
                        }
                        .listSectionSpacing(6)
                    }
                }
                .listStyle(.insetGrouped)
                .navigationDestination(isPresented: Binding(get: { hiddenDestination != nil }, set: { if !$0 { hiddenDestination = nil } })) {
                    if let hiddenDestination { TaskScreen(view: hiddenDestination) }
                }
                .modifier(PullToRefresh(enabled: sync.provider != .off) { await model.pullToRefresh() })
                .contentMargins(.bottom, editMode.isEditing ? 0 : 76, for: .scrollContent)
                .dropDestination(for: ExternalTaskText.self) { items, _ in
                    guard view != .archive else { return false }
                    // A task row also exports its ids as plain text for other apps; a row
                    // released on the list background must not become a task named by its id.
                    let known = Set(snapshot.tasks.map(\.id))
                    let external = items.filter { item in
                        !item.text.split(separator: "\n").allSatisfy { known.contains(String($0)) }
                    }
                    Task {
                        for item in external { await model.organize(.importText(item.text, view)) }
                    }
                    return !external.isEmpty
                }
                .environment(\.editMode, $editMode)
            } else {
                loadingView
            }
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .modifier(TaskKeyboardPresentation(
            capabilities: model.platformCapabilities,
            view: view,
            commands: keyboardCommands,
            modifierRaw: modifierRaw
        ))
        .onAppear { isVisible = true }
        .onDisappear { isVisible = false }
        .onChange(of: "\(groupBy)-\(showDayPeriods)-\(sortKey)-\(sortDirection)-\(upcomingRange)") {
            Task { await model.preferencesChanged() }
        }
        .navigationTitle(editMode.isEditing && !selection.isEmpty
            ? String(localized: "\(selection.count) selected") : title)
        .navigationBarBackButtonHidden(showsSidebarButton)
        .momentumNavigationCanvas()
        .overlay(alignment: .bottomTrailing) {
            if !editMode.isEditing, view != .archive {
                addTaskButton
                    .padding(.horizontal, 20)
                    .padding(.bottom, 12)
            }
        }
        .modifier(VoiceQuickAddSurface(voice: voice, haptics: voiceHaptics))
        .onChange(of: view) { _, _ in voice.cancel() }
        .safeAreaInset(edge: .bottom, spacing: 0) {
            if editMode.isEditing, !selection.isEmpty, let snapshot {
                TaskDropDestinations(
                    selectedIDs: snapshot.tasks.filter { selection.contains($0.id) }.map(\.id),
                    projects: snapshot.projects,
                    tags: snapshot.tags,
                    move: moveSelection
                )
                .padding(.horizontal, 20)
                .padding(.vertical, 6)
                .background(Color(uiColor: .systemGroupedBackground))
            }
        }
        .sheet(item: $taskSheet, onDismiss: model.presentPendingNotification) { sheet in
            taskSheetContent(sheet)
        }
        .alert("Add Tag", isPresented: $showingNewTag) {
            TextField("Tag name", text: $newTag)
            Button("Cancel", role: .cancel) {}
            Button("Add") {
                Task { @MainActor in
                    let command = OrganizationCommand.tag(addingTagTo, newTag)
                    let outcome = await model.organize(command)
                    transitionSelection(
                        to: [],
                        editing: false,
                        feedback: .afterOrganization(command, outcome: outcome)
                    )
                }
            }.disabled(newTag.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
        }
        .modifier(SearchPresentation(enabled: view == .search, query: $query, focused: $searchFocused))
        .toolbar {
            if editMode.isEditing {
                ToolbarItem(placement: .topBarLeading) {
                    Button("Done Selecting", systemImage: "checkmark") {
                        transitionSelection(to: [], editing: false, feedback: .selection)
                    }
                    .labelStyle(.iconOnly)
                    .accessibilityIdentifier("task-selection-done")
                }
                ToolbarItem(placement: .topBarTrailing) {
                    selectionActions
                }
            } else if showsSidebarButton {
                ToolbarItem(placement: .topBarLeading) {
                    Button {
                        dismiss()
                    } label: {
                        Label("Show lists", systemImage: "sidebar.leading")
                    }
                    .accessibilityIdentifier("task-workspace-show-sidebar")
                }
            }
            if !editMode.isEditing {
                ToolbarItemGroup(placement: .topBarTrailing) {
                    // Sync status without scrolling: a badge here and a capsule at the bottom.
                    SyncStatusToolbarButton(state: sync)
                    if view != .archive {
                        Menu {
                            if voiceEnabled {
                                Button("Voice Quick Add", systemImage: "mic") { toggleVoiceQuickAdd() }
                                    .disabled(model.worker == nil || !voice.canStart)
                            }
                            Button("Select Tasks") {
                                transitionSelection(to: [], editing: true, feedback: .selection)
                            }
                            Button("Select All") {
                                transitionSelection(
                                    to: Set(snapshot?.tasks.filter { !$0.archived && $0.occurrence == nil }.map(\.id) ?? []),
                                    editing: true,
                                    feedback: .selection
                                )
                            }
                            Button("Archive Completed") { act(.archive) }
                                .disabled(snapshot?.listing.canArchive != true)
                            Divider()
                            viewOptions
                        } label: { Label("View Options", systemImage: "ellipsis") }
                        .accessibilityIdentifier("task-view-options")
                    }
                    if snapshot?.canUndo == true {
                        Button { act(.undo) } label: { Label("Undo", systemImage: "arrow.uturn.backward") }
                    }
                }
            }
        }
        .task(id: menuRequest) {
            selectedTaskMenu = nil
            guard let request = menuRequest, let worker = model.worker else { return }
            let menu = await worker.taskMenu(request.id)
            guard !Task.isCancelled, menuRequest == request else { return }
            selectedTaskMenu = menu
        }
        .task(id: refreshKey) {
            guard let worker = model.worker else { return }
            if view == .search {
                do { try await Task.sleep(for: .milliseconds(120)) } catch { return }
            }
            let result = await snapshotLoader(worker, view, query, archiveLimit)
            guard !Task.isCancelled else { return }
            if let snapshot, result.hasSamePresentation(as: snapshot) { return }
            onSnapshotChange(result)
            selection.formIntersection(result.tasks.filter { !$0.archived && $0.occurrence == nil }.map(\.id))
            let transition = TaskSnapshotTransition.decision(
                hasSnapshot: snapshot != nil,
                reduceMotion: reduceMotion,
                isSearch: view == .search
            )
            let startupTransition: TaskSnapshotTransition = if snapshot == nil,
                                                               loadingPresentation == .todaySkeleton,
                                                               !reduceMotion {
                .smooth(duration: StartupSkeletonMotionPolicy.standardFadeDuration)
            } else {
                transition
            }
            let transaction = startupTransition.transaction
            onSnapshotAssignment(startupTransition, transaction)
            withTransaction(transaction) { snapshot = result }
            if let request = focusRequest {
                focusRequest = nil
                let taskOrder = result.tasks.filter { !$0.archived && $0.occurrence == nil }.map(\.id)
                let target = TaskMutationFocus.replacement(before: request.before, after: taskOrder, affected: request.affected)
                // The target must be mounted after the List diff.
                await Task.yield()
                if isVisible && !searchFocused && !Task.isCancelled {
                    let showsEmpty = result.listing.empty != nil
                        && result.dayStatus.completion != .dayComplete && result.dayStatus.completion != .periodComplete
                        && result.dayStatus.hiddenMorning == 0 && result.dayStatus.hiddenEvening == 0
                    if let target { focusedTaskID = target }
                    else { taskFocusFallback = showsEmpty ? .empty : .add }
                }
            }
            let completedPeriod = (view == .morning || view == .tonight)
                && (result.dayStatus.completion == .periodComplete || result.dayStatus.completion == .dayComplete)
            guard result.viewExists || completedPeriod else {
                if dismissesWhenViewDisappears { dismiss() }
                return
            }
            if view == .today, !reportedInitialSnapshotReady {
                reportedInitialSnapshotReady = true
                onInitialSnapshotReady()
            }
        }
    }

    @ViewBuilder private var loadingView: some SwiftUI.View {
        switch loadingPresentation {
        case .progress:
            ProgressView("Loading tasks")
        case .todaySkeleton:
            TodaySkeletonView(motion: StartupSkeletonMotionPolicy(
                isComplete: false,
                reduceMotion: reduceMotion,
                lowPowerMode: model.lowPowerMode,
                sceneIsActive: scenePhase == .active
            ))
        }
    }

    @ViewBuilder private func taskSheetContent(_ sheet: TaskSheet) -> some SwiftUI.View {
        if let worker = model.worker {
            switch sheet {
            case .edit(let id):
                TaskEditor(worker: worker, view: view, taskID: id) { model.refreshAfterEdit() }
            case .repeatSchedule(let id):
                RepeatEditor(worker: worker, taskID: id) { model.refreshAfterEdit() }
                    .onAppear { model.activeTaskEditors += 1 }
                    .onDisappear { model.activeTaskEditors = max(0, model.activeTaskEditors - 1) }
            case .repeatConfiguration(let id):
                RepeatEditor(worker: worker, taskID: id, configuration: true) { model.refreshAfterEdit() }
                    .onAppear { model.activeTaskEditors += 1 }
                    .onDisappear { model.activeTaskEditors = max(0, model.activeTaskEditors - 1) }
            case .moveToProject(let ids):
                MoveToProjectSheet(ids: ids, projects: snapshot?.projects ?? []) {
                    queueFocus(affected: ids)
                    transitionSelection(to: [], editing: false, feedback: .coveredBySuccess)
                }
                    .onAppear { model.activeTaskEditors += 1 }
                    .onDisappear { model.activeTaskEditors = max(0, model.activeTaskEditors - 1) }
            }
        }
    }

    private var addTaskButton: some SwiftUI.View {
        Group {
            if voiceEnabled {
                floatingAddButton
                    .modifier(VoiceHoldGesture(enabled: true, start: startVoiceQuickAdd,
                                               stop: voice.endHold, cancel: voice.cancelHold))
                    .accessibilityAction(named: Text("Voice Quick Add"), toggleVoiceQuickAdd)
            } else {
                floatingAddButton
            }
        }
            .disabled(model.worker == nil)
            .accessibilityFocused($taskFocusFallback, equals: .add)
    }

    private var floatingAddButton: some SwiftUI.View {
        FloatingAddTaskButton { if voice.allowsManualAdd { model.add(in: view) } }
    }

    private func toggleVoiceQuickAdd() {
        if voice.isCapturing { voice.stop() }
        else { startVoiceQuickAdd() }
    }

    private func startVoiceQuickAdd() {
        guard let worker = model.worker, !model.showingAdd else { return }
        let sourceView = view
        voice.start {
            await worker.voiceQuickAddDestination(in: sourceView)
        } commit: { drafts, view in
            let outcome = try await worker.createTaskBatch(drafts, in: view)
            model.accept(outcome)
        }
    }

    private var selectionActions: some SwiftUI.View {
        Menu {
            Button("Select All") {
                transitionSelection(
                    to: Set(snapshot?.tasks.filter { !$0.archived && $0.occurrence == nil }.map(\.id) ?? []),
                    editing: true,
                    feedback: .selection
                )
            }
            if !selection.isEmpty {
                Divider()
                TaskActionsMenu(ids: snapshot?.tasks.filter { selection.contains($0.id) }.map(\.id) ?? [],
                                projects: snapshot?.projects ?? [], tags: snapshot?.tags ?? [],
                                onNewTag: { requestTag(selection.sorted()) },
                                onChanged: queueFocus,
                                onFinished: {
                                    transitionSelection(to: [], editing: false, feedback: $0)
                                })
            }
        } label: {
            Label("Actions (\(selection.count))", systemImage: "ellipsis.circle")
                .labelStyle(.iconOnly)
        }
        .accessibilityIdentifier("task-selection-actions")
    }

    @ViewBuilder private func taskRow(_ task: TaskRow, snapshot: TaskSnapshot) -> some SwiftUI.View {
        let parentTitle = task.parentId.flatMap { snapshot.parentTitles[$0] }
        if let occurrence = task.occurrence {
            TaskRowContent(task: task, parentTitle: parentTitle, toggle: {},
                open: { taskSheet = .repeatConfiguration(occurrence.repeatCfgId) })
        } else if task.archived {
            TaskRowContent(task: task, parentTitle: parentTitle, toggle: {}, open: {})
        } else {
            let transfer = TaskTransfer(ids: selection.contains(task.id)
                ? snapshot.tasks.filter { selection.contains($0.id) }.map(\.id) : [task.id])
            let content = TaskRowContent(
                task: task, parentTitle: parentTitle,
                presentation: editMode.isEditing ? .selection : .browsing,
                focus: editMode.isEditing ? nil : $focusedTaskID,
                toggle: { act(.complete([task.id], !task.isDone)) },
                open: { taskSheet = .edit(task.id) }
            )
            Group {
                if editMode.isEditing {
                    HStack(spacing: 0) {
                        content
                        TaskDragHandle(transfer: transfer,
                                       label: String(localized: "Reorder \(task.title)"))
                            .frame(minWidth: 44, minHeight: 44)
                    }
                } else {
                    content.draggable(transfer)
                }
            }
                .dropDestination(for: TaskTransfer.self) { transfers, _ in
                    Task { await model.organize(.reorder(transfers.flatMap(\.ids), before: task.id, view: view)) }
                    return true
                }
                .contextMenu {
                    if !editMode.isEditing {
                        TaskActionsMenu(ids: [task.id], row: task, projects: snapshot.projects,
                                        tags: snapshot.tags,
                                        onEdit: { taskSheet = .edit(task.id) },
                                        onNewTag: { requestTag([task.id]) },
                                        onChanged: queueFocus)
                    }
                }
                .swipeActions(edge: .trailing) {
                    Button("Delete", systemImage: "trash", role: .destructive) { act(.delete([task.id])) }
                }
                .swipeActions(edge: .leading) {
                    Button(task.isDone ? "Mark as Not Done" : "Mark as Done",
                           systemImage: task.isDone ? "arrow.uturn.backward.circle" : "checkmark") {
                        act(.complete([task.id], !task.isDone))
                    }.tint(Color.accentColor)
                    Button("Open", systemImage: "square.and.pencil") { taskSheet = .edit(task.id) }
                        .tint(.secondary)
                }
                .accessibilityAction(named: "Move Up") { Task { await model.organize(.nudge(task.id, -1, view)) } }
                .accessibilityAction(named: "Move Down") { Task { await model.organize(.nudge(task.id, 1, view)) } }
        }
    }

    private func requestTag(_ ids: [String]) {
        addingTagTo = ids
        newTag = ""
        showingNewTag = true
    }

    private var emptyDescription: String {
        switch view {
        case .search: String(localized: "Search tasks, projects, tags, and notes.")
        case .archive: String(localized: "Completed tasks appear here after you archive them.")
        case .today: String(localized: "Add a task or bring one into Today from your lists.")
        case .upcoming: String(localized: "Tasks planned for future dates appear here.")
        default: String(localized: "Add a task to this list, or move one here.")
        }
    }

    private func sectionColor(_ group: TaskGroup?) -> Color {
        guard colorful, contrast != .increased, !differentiate,
              let color = group?.savedColor else { return AccentTheme.secondaryText }
        return AccentTheme.ink(hex: color)
    }

    private func queueFocus(affected: [String]) {
        guard isVisible, !searchFocused, !affected.isEmpty else { return }
        let before = snapshot?.tasks.filter { !$0.archived && $0.occurrence == nil }.map(\.id) ?? []
        guard before.contains(where: affected.contains) else { return }
        focusRequest = FocusRequest(before: before, affected: affected)
    }

    private func performWithFocus(_ command: TaskCommand) async -> Outcome? {
        let outcome = await model.perform(command)
        if outcome?.changed == true {
            switch command {
            case .complete(let ids, _), .delete(let ids): queueFocus(affected: ids)
            case .archive:
                queueFocus(affected: snapshot?.tasks.filter(\.isDone).map(\.id) ?? [])
            case .add, .undo: break
            }
        }
        return outcome
    }

    private func act(_ command: TaskCommand) {
        Task { _ = await performWithFocus(command) }
    }

    private func organize(_ command: OrganizationCommand) {
        Task {
            guard await model.organize(command)?.changed == true else { return }
            switch command {
            case .today(let ids), .toggleToday(let ids), .slot(let ids, _), .tomorrow(let ids),
                 .day(let ids, _), .nextWeek(let ids), .project(let ids, _), .drop(let ids, _):
                queueFocus(affected: ids)
            case .removeToday(let id):
                queueFocus(affected: [id])
            default: break
            }
        }
    }

    private func moveSelection(_ ids: [String], to destination: MomentumCore.View) {
        Task { @MainActor in
            guard await model.organize(.drop(ids, destination))?.changed == true else { return }
            queueFocus(affected: ids)
            transitionSelection(to: [], editing: false, feedback: .coveredBySuccess)
        }
    }

    private func transitionSelection(to newSelection: Set<String>, editing: Bool,
                                     feedback: TaskSelectionTransitionFeedback) {
        let wasEditing = editMode.isEditing
        selection = newSelection
        editMode = editing ? .active : .inactive
        if wasEditing != editing, feedback.emitsSelectionFeedback {
            model.selectionModeDidChange(from: wasEditing, to: editing)
        }
    }

    private func performSelectionAction(_ command: TaskCommand) {
        Task { @MainActor in
            let outcome = await performWithFocus(command)
            transitionSelection(to: [], editing: false,
                                feedback: .afterTaskCommand(command, outcome: outcome))
        }
    }

    private var keyboardCommands: MobileTaskCommandContext? {
        guard isVisible, !searchFocused, taskSheet == nil, !showingNewTag,
              !model.showingAdd, !model.showingNewProject, model.activeTaskEditors == 0, model.notificationTask == nil,
              !model.showingKeyboardHelp, !model.isRestoringBackup, let snapshot else { return nil }
        let tasks = snapshot.tasks.filter { !$0.archived && $0.occurrence == nil }
        let selected = tasks.filter { selection.contains($0.id) }
        let topLevel = selected.filter { !$0.isSubtask }
        let reopens = selected.count == 1 && selected[0].isDone
        var enabled: Set<MobileTaskShortcut> = []
        if !tasks.isEmpty { enabled.insert(.selectAll) }
        if !selected.isEmpty { enabled.formUnion([.deselectAll, .markDone, .deleteTask, .planToday, .morning, .tonight, .tomorrow, .nextWeek]) }
        if selected.count == 1 {
            enabled.formUnion([.openTask, .duplicateTask, .copyTitle, .moveUp, .moveDown])
            if !topLevel.isEmpty { enabled.insert(.repeatSchedule) }
        }
        if !topLevel.isEmpty { enabled.insert(.moveToProject) }
        if snapshot.listing.canArchive { enabled.insert(.archive) }
        if snapshot.canUndo { enabled.insert(.undo) }
        return MobileTaskCommandContext(view: view, taskIDs: tasks.map(\.id), selectedIDs: selected.map(\.id),
                                        selectedTitle: selected.count == 1 ? selected[0].title : nil,
                                        singleTaskMenu: selected.count == 1 && selectedTaskMenu?.id == selected[0].id ? selectedTaskMenu : nil,
                                        enabled: enabled, reopensTask: reopens) { action in
            switch action {
            case .selectAll:
                transitionSelection(to: Set(tasks.map(\.id)), editing: true, feedback: .selection)
            case .deselectAll:
                transitionSelection(to: [], editing: false, feedback: .selection)
            case .openTask:
                if let task = selected.first { taskSheet = .edit(task.id) }
            case .duplicateTask:
                guard let task = selected.first else { return }
                Task {
                    guard let worker = model.worker else { return }
                    let result = await worker.duplicateTaskWithID(task.id)
                    model.accept(result.outcome)
                    if let newID = result.taskID { selection = [newID] }
                }
            case .copyTitle:
                guard let task = selected.first else { return }
                UIPasteboard.general.string = task.title
                model.showFeedback(String(localized: "Title copied"))
            case .planToday: organize(.toggleToday(selected.map(\.id)))
            case .morning: organize(.slot(selected.map(\.id), .morning))
            case .tonight: organize(.slot(selected.map(\.id), .tonight))
            case .tomorrow: organize(.tomorrow(selected.map(\.id)))
            case .nextWeek: organize(.nextWeek(selected.map(\.id)))
            case .moveToProject: taskSheet = .moveToProject(topLevel.map(\.id))
            case .repeatSchedule:
                if let task = topLevel.first { taskSheet = .repeatSchedule(task.id) }
            case .moveUp, .moveDown:
                if let task = selected.first { organize(.nudge(task.id, action == .moveUp ? -1 : 1, view)) }
            case .archive: act(.archive)
            case .markDone: performSelectionAction(.complete(selected.map(\.id), !reopens))
            case .deleteTask: performSelectionAction(.delete(selected.map(\.id)))
            case .undo: act(.undo)
            }
        }
    }
}

private struct TaskKeyboardPresentation: ViewModifier {
    let capabilities: MobilePlatformCapabilities
    let view: MomentumCore.View
    let commands: MobileTaskCommandContext?
    let modifierRaw: String

    @ViewBuilder func body(content: Content) -> some SwiftUI.View {
        if capabilities.showsKeyboardShortcuts {
            content
                .focusedSceneValue(\.mobileTaskView, view)
                .focusedSceneValue(\.mobileTaskCommands, commands)
                .background {
                    TaskSelectionKeyResponder(enabled: commands?.enabled.contains(.selectAll) == true) {
                        commands?.perform(.selectAll)
                    }
                    .frame(width: 0, height: 0)
                    .accessibilityHidden(true)
                }
                .onKeyPress(keys: [KeyEquivalent("a"), .delete], phases: .down) { press in
                    MobileKeyPressFallback.task(
                        key: press.key, modifiers: press.modifiers,
                        configuredModifier: ModifierKey(rawValue: modifierRaw) ?? .command,
                        context: commands,
                        capabilities: capabilities
                    )
                }
        } else {
            content
        }
    }
}

private extension TaskGroup {
    var savedColor: String? {
        switch self {
        case .project(_, _, let color), .tag(_, _, let color): color
        default: nil
        }
    }
}

extension Row {
    var mobileID: String {
        switch self {
        case .task(let task): "task:" + task.id
        case .project(let project): "project:" + project.id
        case .tag(let tag): "tag:" + tag.id
        }
    }
}

enum TaskRowPresentation {
    case browsing
    case selection
}

struct TaskRowContent: SwiftUI.View {
    let task: TaskRow
    var parentTitle: String? = nil
    var presentation: TaskRowPresentation = .browsing
    var focus: AccessibilityFocusState<String?>.Binding? = nil
    let toggle: () -> Void
    let open: () -> Void
    @AppStorage(PrefKey.colorfulLabels) private var colorful = true
    @AppStorage(PrefKey.rowDensity) private var rowDensity = TaskRowDensity.regular.rawValue
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.colorSchemeContrast) private var contrast
    @Environment(\.accessibilityDifferentiateWithoutColor) private var differentiate
    private var density: TaskRowDensity { TaskRowDensity.from(rowDensity) }
    private let leadingControlWidth: CGFloat = 44

    var body: some SwiftUI.View {
        HStack(spacing: 10) {
            if task.occurrence != nil {
                // A preview's symbol takes the same space as the completion control.
                Image(systemName: "repeat")
                    .foregroundStyle(AccentTheme.secondaryText)
                    .frame(width: leadingControlWidth)
                    .accessibilityHidden(true)
            } else if !task.archived, presentation == .browsing {
                Button(action: toggle) {
                    Image(systemName: task.isDone ? "checkmark.circle.fill" : "circle")
                        .font(.title2)
                        .frame(minWidth: leadingControlWidth, maxWidth: leadingControlWidth, minHeight: density.minimumRowHeight)
                        .contentShape(Rectangle().size(width: leadingControlWidth, height: 44, anchor: .center))
                        .symbolRenderingMode(.hierarchical)
                        .contentTransition(.symbolEffect(.replace, options: .nonRepeating))
                        .symbolEffect(.bounce, options: .nonRepeating, value: reduceMotion ? false : task.isDone)
                        .transaction { if reduceMotion { $0.animation = nil; $0.disablesAnimations = true } }
                }
                .buttonStyle(.borderless)
                .accessibilityLabel(actionLabel(task.isDone ? Text("Reopen \(task.title)") : Text("Complete \(task.title)")))
            } else if task.archived {
                Image(systemName: "checkmark.circle").accessibilityHidden(true)
            }
            if task.occurrence != nil {
                VStack(alignment: .leading, spacing: 8) {
                    details.accessibilityElement(children: .combine).accessibilityValue(accessibleDetails)
                    Button(action: open) {
                        Text("Edit repeat schedule")
                            .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
                            .contentShape(Rectangle())
                    }
                    .buttonStyle(.borderless)
                }
            } else if task.archived {
                details
                    .accessibilityElement(children: .combine)
                    .accessibilityLabel(actionLabel(Text(task.title)))
                    .accessibilityValue(accessibleDetails)
            } else {
                if let focus {
                    openButton.accessibilityFocused(focus, equals: task.id)
                } else {
                    openButton
                }
            }
        }
        .padding(.leading, task.isSubtask ? 20 : 0)
    }

    private var openButton: some SwiftUI.View {
        Button(action: open) {
            details
                .frame(minHeight: density.minimumRowHeight)
                .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .accessibilityLabel(actionLabel(Text("Open \(task.title)")))
        .accessibilityValue(accessibleDetails)
    }

    private var details: some SwiftUI.View {
        HStack(spacing: 10) {
            VStack(alignment: .leading, spacing: density.subtitleSpacing) {
                if task.overdue {
                    Label("Overdue", systemImage: "exclamationmark.triangle.fill")
                        .foregroundStyle(.red).mobileFont(content: true, caption: true).accessibilityHidden(true)
                }
                Text(task.title).mobileFont(content: true)
                    .lineLimit(density.titleLines)
                    .strikethrough(task.isDone && !task.archived)
                    .foregroundStyle(task.isDone || task.archived ? AccentTheme.secondaryText : Color.primary)
                if task.occurrence != nil {
                    Text("Recurring preview")
                        .mobileFont(content: true, caption: true)
                        .foregroundStyle(AccentTheme.secondaryText)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityHidden(true)
                }
                if let match = Strings.searchMatch(task) {
                    Text(verbatim: match)
                        .mobileFont(content: true, caption: true)
                        .foregroundStyle(AccentTheme.secondaryText)
                        .fixedSize(horizontal: false, vertical: true)
                        .accessibilityHidden(true)
                }
                let parts = TaskSubtitle.parts(for: task).filter { $0.kind != .overdue && $0.kind != .occurrence }
                if !parts.isEmpty {
                    parts.enumerated().reduce(Text("")) { result, item in
                        let color = colorful && contrast != .increased && !differentiate
                            ? item.element.color.map(AccentTheme.ink(hex:)) ?? AccentTheme.secondaryText : AccentTheme.secondaryText
                        let part = Text(verbatim: (item.offset == 0 ? "" : " · ") + item.element.text)
                            .foregroundColor(color)
                        return Text("\(result)\(part)")
                    }.mobileFont(content: true, caption: true)
                    .lineLimit(density.subtitleLines)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            if task.notesPreview != nil {
                Image(systemName: "note.text").foregroundStyle(AccentTheme.secondaryText)
                    .accessibilityLabel("Has notes")
            }
            if let reminder = task.reminder {
                Image(systemName: "bell.badge").foregroundStyle(AccentTheme.secondaryText)
                    .accessibilityLabel("Reminder at \(Strings.time(reminder))")
            }
        }
    }

    private func actionLabel(_ action: Text) -> Text {
        guard task.isSubtask else { return action }
        if let parentTitle { return Text("\(action), subtask of \(parentTitle)") }
        // Preserve the subtask relationship even if its parent record is unavailable.
        return Text("\(action), subtask")
    }

    // The explicit Open label names the action; retain its visual metadata as
    // a single spoken value rather than separate, undersized row elements.
    private var accessibleDetails: Text {
        var values = TaskSubtitle.parts(for: task).map { Text($0.text) }
        if let match = Strings.searchMatch(task) { values.insert(Text(verbatim: match), at: 0) }
        if task.notesPreview != nil { values.append(Text("Has notes")) }
        if let reminder = task.reminder { values.append(Text("Reminder at \(Strings.time(reminder))")) }
        return values.enumerated().reduce(Text("")) { result, item in
            item.offset == 0 ? item.element : Text("\(result), \(item.element)")
        }
    }
}

/// Pulling down runs one exchange, so the control exists only while a provider is
/// selected; with sync Off there is nothing a pull could fetch.
private struct PullToRefresh: ViewModifier {
    let enabled: Bool
    let action: @Sendable () async -> Void
    func body(content: Content) -> some SwiftUI.View {
        if enabled { content.refreshable { await action() } } else { content }
    }
}

private struct SearchPresentation: ViewModifier {
    @Environment(MobileAppModel.self) private var model
    let enabled: Bool
    @Binding var query: String
    var focused: FocusState<Bool>.Binding
    func body(content: Content) -> some SwiftUI.View {
        if enabled {
            content.searchable(text: $query, placement: .navigationBarDrawer(displayMode: .always), prompt: "Search")
                .searchFocused(focused)
                .task(id: model.searchFocusRevision) {
                    if model.searchFocusRevision > 0 { focused.wrappedValue = true }
                }
                .task(id: model.systemSearchRequest) {
                    guard let request = model.systemSearchRequest else { return }
                    query = request.title
                    focused.wrappedValue = true
                    model.consumeSystemSearchRequest()
                }
        } else { content }
    }
}

/// Native text and URL transfers feed the existing Rust paste classifier.
struct ExternalTaskText: Transferable {
    let text: String
    static var transferRepresentation: some TransferRepresentation {
        ProxyRepresentation(importing: { (text: String) in Self(text: text) })
        ProxyRepresentation(importing: { (url: URL) in Self(text: url.absoluteString) })
    }
}
