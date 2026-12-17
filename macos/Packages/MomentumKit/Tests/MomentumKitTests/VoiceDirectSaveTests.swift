// SPDX-License-Identifier: GPL-3.0-or-later
import MomentumCore
import Testing
@testable import MomentumKit

@MainActor struct VoiceDirectSaveTests {
    private let destination = VoiceQuickAdd.Destination(
        view: .today, projects: [.init(id: "inbox", title: "Inbox", color: nil)], tags: []
    )

    @Test func testVoiceSavesOneBatchWithoutReview() async throws {
        let voice = VoiceQuickAdd()
        var commits: [[String]] = []
        await voice.processTranscript("Call Sam. Buy tea.", reachedLimit: false, context: { destination },
                                      extract: { _, destination in
            ["Call Sam", "Buy tea"].map { title in
                VoiceTaskDraft(.init(title: title, project: "", explicitTags: [], suggestedTags: []),
                               projects: destination.projects, tags: [], defaultProject: destination.defaultProject)
            }
        }, commit: { drafts, _ in
            #expect(voice.phase == .processing)
            #expect(voice.saving)
            commits.append(drafts.map(\.title))
        })
        #expect(commits == [["Call Sam", "Buy tea"]])
        #expect(voice.phase == .idle)
        #expect(voice.transcript.isEmpty)
    }

    @Test func testVoiceSaveFailureKeepsTranscriptAndDoesNotResubmit() async {
        let voice = VoiceQuickAdd()
        var commits = 0
        await voice.processTranscript("Buy tea.", reachedLimit: false, context: { destination },
                                      extract: { _, destination in
            [VoiceTaskDraft(.init(title: "Buy tea", project: "", explicitTags: [], suggestedTags: []),
                            projects: destination.projects, tags: [], defaultProject: destination.defaultProject)]
        }, commit: { _, _ in
            commits += 1
            throw VoiceCaptureError.save
        })
        #expect(commits == 1)
        #expect(voice.phase == .failed)
        #expect(voice.failure == .save)
        #expect(voice.transcript == "Buy tea.")
        voice.cancel()
        #expect(voice.transcript.isEmpty)
    }

    @Test func testVoiceCancellationAndLimitsNeverSave() async {
        let voice = VoiceQuickAdd()
        await voice.processTranscript("Unfinished thought", reachedLimit: true, context: { destination },
                                      extract: { _, _ in Issue.record("Truncated speech was extracted"); return [] },
                                      commit: { _, _ in Issue.record("Truncated speech was saved") })
        #expect(voice.failure == .limit)
        await voice.processTranscript("Cancelled", reachedLimit: false, context: { destination },
                                      extract: { _, _ in voice.cancel(); return [] },
                                      commit: { _, _ in Issue.record("Cancelled speech was saved") })
        #expect(voice.phase == .idle)
    }
}
