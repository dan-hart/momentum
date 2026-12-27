// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
import AppIntents
import Foundation
import MomentumKit

/// Keep the original intent and title parameter identifiers for existing shortcuts.
struct CreateTaskIntent: AppIntent {
    static let title: LocalizedStringResource = "Create Task"
    static let description = IntentDescription("Create a Momentum task and return it to the next action. Supports #tags and estimates. An optional due date overrides the plan's date.")
    #if os(iOS)
    static var authenticationPolicy: IntentAuthenticationPolicy { .requiresAuthentication }
    #endif
    static var supportedModes: IntentModes { .background }
    @Parameter(title: "Title") var taskTitle: String
    @Parameter(title: "Notes") var notes: String?
    @Parameter(title: "Plan", default: .today) var planning: ShortcutTaskPlanning
    @Parameter(title: "Project") var project: MomentumProjectEntity?
    @Parameter(title: "Due Date", kind: .date) var dueDate: Date?
    @Parameter(title: "Auto-categorize Shared Link", default: false) var autoCategorize: Bool
    static var parameterSummary: some ParameterSummary {
        Summary("Create \(\.$taskTitle) for \(\.$planning)") {
            \.$notes
            \.$project
            \.$dueDate
            \.$autoCategorize
        }
    }
    @MainActor func perform() async throws -> some IntentResult & ReturnsValue<MomentumTaskEntity> {
        let taskNotes = notes ?? ""
        let categorization: SharedLinkCategorization
        if autoCategorize, let host = SharedLinkCategories.linkHost(in: taskNotes),
           let options = try? await MomentumAutomationRuntime.sharedLinkCategories() {
            categorization = await options.categorize(title: taskTitle, host: host, inferProject: project == nil)
        } else {
            categorization = .init()
        }
        try Task.checkCancellation()
        let task = try await MomentumAutomationRuntime.create(title: taskTitle, notes: taskNotes,
            planning: planning.model, projectId: project?.id, dueDate: dueDate, categorization: categorization)
        return .result(value: MomentumTaskEntity(task))
    }
}
