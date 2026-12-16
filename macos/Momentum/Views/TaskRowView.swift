// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
import MomentumCore
import MomentumKit
import SwiftUI

struct TaskRowView: SwiftUI.View {
    @Environment(AppState.self) private var state
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @Environment(\.appTypography) private var typography
    @LabelColors private var colorful: Bool
    let row: TaskRow
    let layout: TaskRowLayout
    @State private var targeted = false
    private var compact: Bool { layout.compact }
    private let leadingControlWidth: CGFloat = 16
    private let columnSpacing: CGFloat = 10

    var body: some SwiftUI.View {
        Group {
            if let configuration = row.occurrence?.repeatCfgId {
                VStack(alignment: .leading, spacing: compact ? 2 : 6) {
                    rowContent
                    Button {
                        state.sheet = .repeatConfiguration(configuration)
                    } label: {
                        Text(String(localized: "Edit repeat schedule"))
                            .appFont(.body, area: .interface)
                            .fixedSize(horizontal: false, vertical: true)
                    }
                    .buttonStyle(.plain)
                    .foregroundStyle(.tint)
                    .fixedSize(horizontal: false, vertical: true)
                    .padding(.leading, leadingControlWidth + columnSpacing)
                }
                .fixedSize(horizontal: false, vertical: true)
            } else {
                rowContent
            }
        }
        .appFont(.body, area: .content)
        .padding(.leading, row.isSubtask ? 28 : 0)
        .padding(.vertical, layout.verticalPadding)
        .contentShape(Rectangle())
        .listRowBackground(targeted ? Color.accentColor.opacity(0.15) : nil)
        .modifier(TaskDragSource(id: row.id))
        .modifier(ReorderTarget(row: row, targeted: $targeted))
        .accessibilityElement(children: .combine)
    }

    private var rowContent: some SwiftUI.View {
        HStack(alignment: .center, spacing: columnSpacing) {
            // Checkboxes, archived checks and preview symbols share one native gutter.
            Group {
                if row.occurrence != nil {
                    Image(systemName: "repeat")
                        .font(.system(size: 13))
                        .foregroundStyle(.secondary)
                        .accessibilityHidden(true)
                } else if row.archived {
                    Image(systemName: "checkmark")
                        .foregroundStyle(.secondary)
                } else {
                    Toggle(isOn: Binding(get: { row.isDone }, set: { done in
                        // Finish AppKit's table callback before moving/removing this row.
                        Task { @MainActor in
                            withAnimation(reduceMotion ? nil : .easeInOut(duration: 0.2)) {
                                state.setDone(row.id, done)
                            }
                        }
                    })) {
                        EmptyView()
                    }
                    .toggleStyle(.checkbox)
                    .labelsHidden()
                    .accessibilityLabel(String(localized: "Done: \(row.title)"))
                }
            }
            .frame(width: leadingControlWidth)
            VStack(alignment: .leading, spacing: layout.textSpacing) {
                Text(row.title)
                    .appFont(.body, area: .content)
                    .foregroundStyle(row.isDone ? .secondary : .primary)
                    .strikethrough(row.isDone, color: .secondary)
                    .lineLimit(compact ? 1 : 2)
                    .fixedSize(horizontal: false, vertical: true)
                if row.occurrence != nil {
                    Text(String(localized: "Recurring preview"))
                        .appFont(.caption, area: .content)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                if let match = Strings.searchMatch(row) {
                    Text(verbatim: match)
                        .appFont(.caption, area: .content)
                        .foregroundStyle(.secondary)
                        .fixedSize(horizontal: false, vertical: true)
                }
                if let subtitle = subtitle {
                    subtitle
                        .appFont(.caption, area: .content)
                        .foregroundStyle(.secondary)
                        .lineLimit(compact ? 1 : typography.contentSize > 18 ? 3 : 2)
                        .fixedSize(horizontal: false, vertical: true)
                }
            }
            Spacer(minLength: 0)
            badges
        }
    }

    /// Project · ~estimate · day time · repeat · #tags, the order every list uses.
    /// One attributed run per part, so the project dot and each tag keep their own colour.
    private var subtitle: Text? {
        func tinted(_ text: String, _ hex: String?) -> AttributedString {
            var run = AttributedString(text)
            run.foregroundColor = color(hex)
            return run
        }
        let parts = TaskSubtitle.parts(for: row).filter { $0.kind != .occurrence }.map { part -> AttributedString in
            switch part.kind {
            case .project: return tinted("●", part.color) + AttributedString(" " + part.text)
            case .tag: return tinted(part.text, part.color)
            case .overdue:
                var text = AttributedString(part.text)
                text.foregroundColor = .red
                return text
            default: return AttributedString(part.text)
            }
        }
        guard let first = parts.first else { return nil }
        let separator = AttributedString("  ·  ")
        return Text(parts.dropFirst().reduce(first) { $0 + separator + $1 })
    }

    @ViewBuilder
    private var badges: some SwiftUI.View {
        HStack(spacing: 8) {
            if row.overdue {
                Image(systemName: "exclamationmark.triangle.fill").foregroundStyle(.red)
                    .accessibilityHidden(true)
            }
            if let notes = row.notesPreview {
                Image(systemName: "note.text")
                    .help(notes)
                    .accessibilityLabel(String(localized: "Has notes"))
            }
            if let r = row.reminder {
                Image(systemName: "bell")
                    .help(String(localized: "Reminder at \(Strings.time(r))"))
                    .accessibilityLabel(String(localized: "Reminder at \(Strings.time(r))"))
            }
            if let rep = row.repeat {
                Image(systemName: "repeat")
                    .help(Strings.repeatText(rep))
                    .accessibilityLabel(Strings.repeatText(rep))
            }
        }
        .foregroundStyle(.secondary)
        .appFont(.caption, area: .content)
    }

    private func color(_ hex: String?) -> Color {
        if colorful, let h = hex, let c = Color(hex: h) { return c }
        return .secondary
    }
}

/// A live row lifts as one item of the list's drag container (see TaskListView), which
/// carries the whole selection when a selected row is dragged. Archived rows expose no
/// drag interaction, including archived results in Search.
private struct TaskDragSource: ViewModifier {
    @Environment(AppState.self) private var state
    let id: String
    func body(content: Content) -> some SwiftUI.View {
        if let row = state.row(id), !row.archived, row.occurrence == nil {
            content.draggable(containerItemID: id)
        } else {
            content
        }
    }
}

/// Dropping tasks on a top-level row places them before it (Manual Order only).
private struct ReorderTarget: ViewModifier {
    @Environment(AppState.self) private var state
    let row: TaskRow
    @Binding var targeted: Bool

    func body(content: Content) -> some SwiftUI.View {
        if row.archived || row.isSubtask || row.occurrence != nil {
            content
        } else {
            content.dropDestination(for: TaskTransfer.self) { items, _ in
                state.reorder(items.flatMap(\.ids), before: row.id)
            } isTargeted: { targeted = $0 }
        }
    }
}
