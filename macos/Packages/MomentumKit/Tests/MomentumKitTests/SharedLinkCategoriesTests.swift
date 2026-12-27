// SPDX-License-Identifier: GPL-3.0-or-later
import MomentumCore
import Testing
@testable import MomentumKit

struct SharedLinkCategoriesTests {
    private let options = SharedLinkCategories(
        projects: [ProjectRef(id: "work", title: "Work", color: nil)],
        tags: [TagRef(id: "swift", title: "Swift", color: nil),
               TagRef(id: "read", title: "Read Later", color: nil)]
    )

    @Test func acceptsOnlyExistingNumberedCategoriesAndKeepsExactTags() {
        let result = options.resolve(title: "Swift release notes", inferProject: true,
                                     guess: .init(project: 1, tags: [2, 2, 99]))
        #expect(result.projectID == "work")
        #expect(result.tagIDs == ["swift", "read"])
    }

    @Test func respectsExplicitProjectAndDropsUncertainOrUnavailableOutput() {
        let explicit = options.resolve(title: "Swift release notes", inferProject: false,
                                        guess: .init(project: 1, tags: [-1, 99]))
        #expect(explicit.projectID == nil)
        #expect(explicit.tagIDs == ["swift"])
        let fallback = options.resolve(title: "Swift release notes", inferProject: true, guess: nil)
        #expect(fallback.projectID == nil)
        #expect(fallback.tagIDs == ["swift"])
    }

    @Test func onlyUsesHostFromASingleWebURL() {
        #expect(SharedLinkCategories.linkHost(in: " https://example.org/private?token=opaque#ref ") == "example.org")
        #expect(SharedLinkCategories.linkHost(in: "Notes https://example.org") == nil)
        #expect(SharedLinkCategories.linkHost(in: "file:///tmp/data") == nil)
    }
}
