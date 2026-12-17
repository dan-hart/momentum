// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import MomentumCore
import Testing
@testable import MomentumKit

struct VoiceQuickAddTests {
    let projects = [
        ProjectRef(id: "inbox", title: "Inbox", color: nil),
        ProjectRef(id: "house", title: "House", color: nil),
        ProjectRef(id: "other", title: "House", color: nil),
    ]
    let tags = [TagRef(id: "maintenance", title: "Maintenance", color: nil)]

    @Test func missingExplicitTagsAndAmbiguousProjectsRequireReview() {
        let request = SpokenTask(title: "Book sweep", project: "HOUSE",
                                 explicitTags: ["maintenance", "Chimney"], suggestedTags: [1, 999])
        let draft = VoiceTaskDraft(request, projects: projects, tags: tags, defaultProject: "inbox")
        #expect(draft.projectID.isEmpty)
        #expect(draft.unresolvedProject == "HOUSE")
        #expect(draft.tagIDs == ["maintenance"])
        #expect(draft.unresolvedTags == ["Chimney"])
        #expect(!draft.canSave)
    }

    @Test func modelCannotAutoRouteToAnUnspokenProject() {
        let request = SpokenTask(title: "Buy filters", project: "Inbox", explicitTags: [], suggestedTags: [])
        let draft = VoiceTaskDraft(request, projects: projects, tags: tags, defaultProject: "house",
                                   transcript: "In Inbox, buy filters.")
        #expect(draft.projectID == "inbox")
        let unspoken = VoiceTaskDraft(request, projects: projects, tags: tags, defaultProject: "house",
                                      transcript: "Buy filters for my inboxes.")
        #expect(unspoken.unresolvedProject == "Inbox")
        #expect(!unspoken.canSave)
    }

    @Test func clearRoutingUsesExistingIDsAndSourceDefaults() {
        let request = SpokenTask(title: " Buy filters ", project: "", explicitTags: [], suggestedTags: [1, 1, -1])
        let draft = VoiceTaskDraft(request, projects: projects, tags: tags, defaultProject: "house")
        #expect(draft.canSave)
        #expect(draft.coreDraft(in: .tag(id: "other-tag")).title == "Buy filters")
        #expect(draft.coreDraft(in: .tag(id: "other-tag")).tagIds == ["maintenance", "other-tag"])
        #expect(draft.coreDraft(in: .today).dueDay != nil)
    }
}

extension VoiceQuickAddTests {
    @Test(.enabled(if: ProcessInfo.processInfo.environment["MOMENTUM_TEST_VOICE_MODEL"] == "1"))
    func onDeviceModelRoutesEnglishAndGermanBatches() async throws {
        let projects = [
            ProjectRef(id: "house", title: "House", color: nil),
            ProjectRef(id: "home", title: "Haushalt", color: nil),
        ]
        let tags = [
            TagRef(id: "maintenance", title: "Maintenance", color: nil),
            TagRef(id: "errands", title: "Besorgungen", color: nil),
        ]
        let samples = [
            ("For House, book the chimney sweep and order furnace filters. Tag both Maintenance.", "house", "maintenance"),
            ("Für Haushalt, bestell einen neuen Filter und kauf Spülmittel. Beide mit dem Schlagwort Besorgungen.", "home", "errands"),
        ]
        for (transcript, project, tag) in samples {
            let drafts = try await VoiceTaskExtraction.drafts(
                transcript, projects: projects, tags: tags, defaultProject: "inbox"
            )
            #expect(drafts.count == 2)
            #expect(drafts.allSatisfy { $0.canSave && $0.projectID == project && $0.tagIDs.contains(tag) })
            #expect(Set(drafts.map(\.title)).count == 2)
        }
    }
}
