// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart

import MomentumCore
import SwiftUI

/// Shows the links in a saved task above its editable fields.
public struct TaskLinkSection: SwiftUI.View {
    @Environment(\.openURL) private var openURL
    @State private var failedToOpen = false
    private let links: [TaskLink]

    public init(title: String, notes: String) {
        links = taskLinks(title: title, notes: notes)
    }

    public var body: some SwiftUI.View {
        if !links.isEmpty {
            Section {
                ForEach(links, id: \.url) { link in
                    let title = link.source == .title
                        ? String(localized: "Open link in title", bundle: .module)
                        : String(localized: "Open link in notes", bundle: .module)
                    Button {
                        guard let url = URL(string: link.url) else {
                            failedToOpen = true
                            return
                        }
                        openURL(url) { accepted in
                            if !accepted { failedToOpen = true }
                        }
                    } label: {
                        HStack(spacing: 12) {
                            Image(systemName: "link")
                                .accessibilityHidden(true)
                            VStack(alignment: .leading, spacing: 2) {
                                Text(title)
                                    .font(.body.weight(.semibold))
                                    .fixedSize(horizontal: false, vertical: true)
                                Text(verbatim: link.url)
                                    .font(.footnote)
                                    .foregroundStyle(.secondary)
                                    .lineLimit(2)
                                    .truncationMode(.middle)
                            }
                            Spacer(minLength: 0)
                            Image(systemName: "arrow.up.right")
                                .font(.footnote)
                                .accessibilityHidden(true)
                        }
                        .multilineTextAlignment(.leading)
                        .frame(minHeight: 44)
                        .contentShape(Rectangle())
                    }
                    .buttonStyle(.bordered)
                    .accessibilityLabel(title)
                    .accessibilityValue(link.url)
                }
            }
            .alert(String(localized: "Could not open link", bundle: .module), isPresented: $failedToOpen) {
                Button(String(localized: "OK", bundle: .module), role: .cancel) {}
            }
        }
    }
}
