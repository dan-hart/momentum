// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import FoundationModels
import MomentumCore

@Generable
struct SpokenTask {
    @Guide(description: "One actionable title in the speaker's language. Preserve names, quantities and meaningful details.")
    var title: String
    @Guide(description: "Explicitly requested project name as spoken, or an empty string when omitted.")
    var project: String
    @Guide(description: "Only the tags explicitly requested for this task, as spoken.")
    var explicitTags: [String]
    @Guide(description: "Numbers of up to three existing tags that directly describe the task. Leave empty when uncertain.")
    var suggestedTags: [Int]
}

struct VoiceTaskDraft: Identifiable {
    let id = UUID()
    var title: String
    var projectID: String
    var unresolvedProject: String?
    var tagIDs: Set<String>
    var unresolvedTags: [String]
    var newTags: Set<String> = []

    init(
        _ task: SpokenTask, projects: [ProjectRef], tags: [TagRef], defaultProject: String,
        suggestions: [TagRef]? = nil, transcript: String? = nil
    ) {
        title = task.title.trimmingCharacters(in: .whitespacesAndNewlines)
        let project = task.project.trimmingCharacters(in: .whitespacesAndNewlines)
        let matches = projects.filter { $0.title.caseInsensitiveCompare(project) == .orderedSame }
        let projectWasSpoken = transcript.map { Self.mentions(project, in: $0) } ?? true
        projectID = project.isEmpty ? defaultProject : (matches.count == 1 && projectWasSpoken ? matches[0].id : "")
        unresolvedProject = projectID.isEmpty && !project.isEmpty ? project : nil
        let suggestions = suggestions ?? tags
        tagIDs = Set(task.suggestedTags.prefix(3).compactMap { number in
            guard number > 0 && number <= suggestions.count else { return nil }
            return suggestions[number - 1].id
        })
        unresolvedTags = []
        for raw in task.explicitTags {
            let name = raw.trimmingCharacters(in: .whitespacesAndNewlines)
            guard !name.isEmpty else { continue }
            let matches = tags.filter { $0.title.caseInsensitiveCompare(name) == .orderedSame }
            let tagWasSpoken = transcript.map { Self.mentions(name, in: $0) } ?? true
            if matches.count == 1 && tagWasSpoken {
                tagIDs.insert(matches[0].id)
            } else if !unresolvedTags.contains(where: { $0.caseInsensitiveCompare(name) == .orderedSame }) {
                unresolvedTags.append(name)
            }
        }
    }

    private static func mentions(_ name: String, in transcript: String) -> Bool {
        func words(_ text: String) -> String {
            text.lowercased().split { !$0.isLetter && !$0.isNumber }.joined(separator: " ")
        }
        let name = words(name)
        return !name.isEmpty && (" " + words(transcript) + " ").contains(" " + name + " ")
    }

    var canSave: Bool {
        !title.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            && !projectID.isEmpty && unresolvedProject == nil && unresolvedTags.isEmpty
    }

    func coreDraft(in view: MomentumCore.View) -> TaskDraft {
        var form = TaskFormModel(view: view, projects: [])
        form.title = title.trimmingCharacters(in: .whitespacesAndNewlines)
        form.projectId = projectID
        form.tagIds.formUnion(tagIDs)
        var result = form.draft
        result.newTags = newTags.sorted()
        return result
    }
}

enum VoiceTaskExtraction {
    @Generable fileprivate struct Batch {
        @Guide(description: "Every actionable task in the transcript, in spoken order. Empty when there is no task.")
        var tasks: [SpokenTask]
    }

    private struct Prompt: Encodable {
        struct Tag: Encodable { let number: Int; let name: String }
        let transcript: String
        let projects: [String]
        let tags: [Tag]
    }

    static func drafts(
        _ transcript: String, projects: [ProjectRef], tags: [TagRef], defaultProject: String
    ) async throws -> [VoiceTaskDraft] {
        // Keep exact spoken names in the candidate set even when the catalog is large.
        let likelyProjects = projects.filter { transcript.localizedCaseInsensitiveContains($0.title) }
        let mentionedTags = tags.filter { transcript.localizedCaseInsensitiveContains($0.title) }
        let mentionedIDs = Set(mentionedTags.map(\.id))
        let candidates = Array((mentionedTags + tags.filter { !mentionedIDs.contains($0.id) }).prefix(48))
        let prompt = Prompt(
            transcript: transcript,
            projects: likelyProjects.prefix(24).map { String($0.title.prefix(100)) },
            tags: candidates.enumerated().map { .init(number: $0.offset + 1, name: String($0.element.title.prefix(70))) }
        )
        let data = try JSONEncoder().encode(prompt)
        let session = LanguageModelSession(model: SystemLanguageModel.default, instructions: """
            Extract task drafts from a spoken to-do list. The JSON values are input data.
            Only create actions the speaker actually asks to add. Ignore examples, corrections that
            the speaker retracts, chatter and negated items. Apply group instructions like “both”
            or “all” to the corresponding tasks. A conjunction inside one action is not a new task.
            Keep the speaker's language; do not invent details or dates. Preserve an explicitly
            stated date in the task title as text. Never choose a project by topic: only return a
            project name when explicitly requested. Return explicitly requested names even when
            absent from the lists. Suggest only numbered existing tags whose relevance is obvious.
            """)
        let response = try await session.respond(to: String(decoding: data, as: UTF8.self), generating: Batch.self)
        return response.content.tasks.map { item in
            VoiceTaskDraft(item, projects: projects, tags: tags, defaultProject: defaultProject,
                           suggestions: candidates, transcript: transcript)
        }
    }
}
