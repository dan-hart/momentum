// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import MomentumCore
import Testing
@testable import MomentumKit

struct VoiceTaskExtractionTests {
    private let projects = [
        ProjectRef(id: "inbox", title: "Inbox", color: nil),
        ProjectRef(id: "house", title: "House", color: nil),
        ProjectRef(id: "work", title: "Work", color: nil),
    ]
    private let tags = [
        TagRef(id: "follow-up", title: "Follow Up", color: nil),
        TagRef(id: "c-plus-plus", title: "C++", color: nil),
        TagRef(id: "home", title: "Home", color: nil),
        TagRef(id: "errands", title: "Errands", color: nil),
        TagRef(id: "swift", title: "Swift", color: nil),
    ]

    @Test func wholePhraseMatchesLiteralPunctuationAndStaysWithItsTask() {
        let a = "Review the FOLLOW UP for Work in C++"
        let b = "Shop for homeware"
        let items = [
            SpokenTask(title: "Review response", project: "WORK", explicitTags: [], suggestedTags: [], source: a),
            SpokenTask(title: "Shop for homeware", project: "Work", explicitTags: ["Home", "C++"], suggestedTags: [1, 2, 4],
                       source: b, suggestedProject: 3),
        ]
        let drafts = VoiceTaskExtraction.resolve(items, transcript: "\(a). \(b).", projects: projects, tags: tags,
                                                defaultProject: "inbox")
        #expect(drafts.map(\.projectID) == ["work", "inbox"])
        #expect(drafts.map(\.tagIDs) == [["follow-up", "c-plus-plus"], ["errands"]])
        #expect(drafts.allSatisfy { $0.canSave })
    }

    @Test func overlappingQuotesCannotMoveTagsOrDatesToAnotherTask() {
        let a = "Call the bank"
        let b = "Set up Follow Up tomorrow at 3pm"
        let all = "\(a) and \(b)"
        let items = [
            SpokenTask(title: a, project: "", explicitTags: ["Follow Up"], suggestedTags: [1],
                       source: all, duePhrase: "tomorrow", timePhrase: "3pm"),
            SpokenTask(title: b, project: "", explicitTags: ["Follow Up"], suggestedTags: [1], source: b,
                       duePhrase: "tomorrow", timePhrase: "3pm"),
        ]
        let drafts = VoiceTaskExtraction.resolve(items, transcript: all, projects: projects, tags: tags,
                                                defaultProject: "inbox", now: reference, calendar: calendar)
        #expect(drafts[0].tagIDs.isEmpty)
        #expect(drafts[0].coreDraft(in: .tag(id: "active")).dueDay == nil)
        #expect(drafts[0].coreDraft(in: .tag(id: "active")).time == nil)
        #expect(drafts[1].tagIDs == ["follow-up"])
        #expect(drafts[1].coreDraft(in: .today).dueDay == "2026-12-18")
        #expect(drafts[1].coreDraft(in: .today).time == ClockTime(hour: 15, minute: 0))
    }

    @Test func knownSemanticProjectAndTagAreAcceptedButUnknownRoutesFallBack() {
        let a = "Review the pull request"
        let b = "Call Taylor"
        let drafts = VoiceTaskExtraction.resolve([
            SpokenTask(title: a, project: "", explicitTags: [], suggestedTags: [5, 99], source: a, suggestedProject: 3),
            SpokenTask(title: b, project: "New team", explicitTags: ["Invented tag"], suggestedTags: [],
                       source: b, suggestedProject: 3),
        ], transcript: "\(a). \(b) for New team with Invented tag.", projects: projects, tags: tags, defaultProject: "inbox")
        #expect(drafts.map(\.projectID) == ["work", "inbox"])
        #expect(drafts.map(\.tagIDs) == [["swift"], []])
        #expect(drafts.allSatisfy { $0.canSave && $0.coreDraft(in: .today).newTags.isEmpty })
    }

    @Test func explicitlySharedMetadataDoesNotGiveIndividualTagsToOtherTasks() {
        let a = "buy supplies"
        let b = "call Follow Up"
        let transcript = "For House, \(a) and \(b). Tag both Errands."
        let resolved = VoiceTaskExtraction.resolve([
            SpokenTask(title: a, project: "", explicitTags: [], suggestedTags: [1], source: a),
            SpokenTask(title: b, project: "", explicitTags: [], suggestedTags: [], source: b),
        ], transcript: transcript, projects: projects, tags: tags, defaultProject: "inbox",
           sharedProjectSource: "For House", sharedTagSource: "Tag both Errands")
        #expect(resolved.map(\.projectID) == ["house", "house"])
        #expect(resolved.map(\.tagIDs) == [["errands"], ["errands", "follow-up"]])
    }

    @Test func invalidAndUnsupportedDatesAndClocksRemainTextRatherThanChangingSchedules() {
        let a = "Call Sam on 2026-02-30"
        let b = "Call Remy sometime next winter at 4"
        let drafts = VoiceTaskExtraction.resolve([
            SpokenTask(title: "Call Sam", project: "", explicitTags: [], suggestedTags: [],
                       source: a, duePhrase: "2026-02-30", timePhrase: "not spoken"),
            SpokenTask(title: "Call Remy", project: "", explicitTags: [], suggestedTags: [],
                       source: b, duePhrase: "sometime next winter", timePhrase: "4"),
        ], transcript: "\(a). \(b).", projects: projects, tags: tags, defaultProject: "inbox",
            now: reference, calendar: calendar)
        let core = drafts.map { $0.coreDraft(in: .project(id: "inbox")) }
        #expect(core.allSatisfy { $0.dueDay == nil && $0.time == nil })
        #expect(core[0].title.contains("2026-02-30"))
        #expect(!core[0].title.contains("not spoken"))
        #expect(core[1].title.contains("sometime next winter"))
        #expect(core[1].title.contains("4"))
    }

    @Test func concreteAndRelativeDatesValidateAtTheLocalCalendarBoundary() {
        #expect(VoiceTaskExtraction.day("tomorrow", now: reference, calendar: calendar) == "2026-12-18")
        #expect(VoiceTaskExtraction.day("2028-02-29", now: reference, calendar: calendar) == "2028-02-29")
        #expect(VoiceTaskExtraction.day("2026-02-30", now: reference, calendar: calendar) == nil)
        #expect(VoiceTaskExtraction.day("December 23", now: reference, calendar: calendar) == "2026-12-23")
        #expect(VoiceTaskExtraction.day("December 23, 2026", now: reference, calendar: calendar) == "2026-12-23")
        #expect(VoiceTaskExtraction.day("23. Dezember", now: reference, calendar: calendar) == "2026-12-23")
        #expect(VoiceTaskExtraction.day("February 30", now: reference, calendar: calendar) == nil)
        #expect(VoiceTaskExtraction.day("in 3 days", now: reference, calendar: calendar) == "2026-12-20")
        #expect(VoiceTaskExtraction.day("next Thursday", now: reference, calendar: calendar) == "2026-12-24")
        #expect(VoiceTaskExtraction.clock("12 a.m.") == ClockTime(hour: 0, minute: 0))
        #expect(VoiceTaskExtraction.clock("16:59") == ClockTime(hour: 16, minute: 59))
        #expect(VoiceTaskExtraction.clock("25:11") == nil)
        #expect(VoiceTaskExtraction.clock("14pm") == nil)
        #expect(VoiceTaskExtraction.clock("4") == nil)
    }

    @Test(.enabled(if: ProcessInfo.processInfo.environment["MOMENTUM_TEST_VOICE_MODEL"] == "1"))
    func onDeviceModelKeepsDifferentSchedulesWithTheirOwnTasks() async throws {
        let drafts = try await VoiceTaskExtraction.drafts(
            "Call Jordan on December 23, 2030 at 3pm. Send the invoice on December 24, 2030 at 10am.",
            projects: projects, tags: tags, defaultProject: "inbox"
        ).map { $0.coreDraft(in: .project(id: "inbox")) }
        #expect(drafts.map(\.dueDay) == ["2030-12-23", "2030-12-24"])
        #expect(drafts.map(\.time) == [ClockTime(hour: 15, minute: 0), ClockTime(hour: 10, minute: 0)])
    }

    private let reference = Date(timeIntervalSince1970: 1797530400) // Dec 17, 2026, 12:00 CST.
    private var calendar: Calendar {
        var result = Calendar(identifier: .gregorian)
        result.timeZone = TimeZone(secondsFromGMT: -6 * 3600)!
        return result
    }
}
