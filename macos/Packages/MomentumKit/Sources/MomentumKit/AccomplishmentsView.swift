// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
import Accessibility
import Charts
import Foundation
import MomentumCore
import SwiftUI

/// The Apple apps render the same read-only report with their own native colors,
/// appearance, selection controls and date formatting.
public struct AccomplishmentsView: SwiftUI.View {
    public static let title = String(localized: "Accomplishments", bundle: .module)
    public static let preferenceDescription = String(
        localized: "Show charts and a history of completed tasks on this device.", bundle: .module)

    private enum Breakdown: CaseIterable {
        case time, project

        var title: String {
            switch self {
            case .time: String(localized: "By time", bundle: .module)
            case .project: String(localized: "By project", bundle: .module)
            }
        }
    }

    private struct Query: Equatable {
        let period: AccomplishmentPeriod
        let offset: Int32
        let weekStart: UInt8
        let revision: Int
        let localDay: Date
        let timeZone: TimeZone
    }

    private let revision: Int
    private let load: @Sendable (AccomplishmentPeriod, Int32, UInt8) async -> Accomplishments?
    @Environment(\.calendar) private var calendar
    @Environment(\.locale) private var locale
    @Environment(\.timeZone) private var timeZone
    @Environment(\.dynamicTypeSize) private var typeSize
    @Environment(\.accessibilityReduceMotion) private var reduceMotion
    @State private var clockDate = Date()
    @State private var period: AccomplishmentPeriod = .day
    @State private var offset: Int32 = 0
    @State private var breakdown: Breakdown = .time
    @State private var loadedQuery: Query?
    @State private var report: Accomplishments?
    @State private var selectedBucket: Int?
    @State private var selectedProject: String?
    @State private var showsTasks = true
    @State private var paradeStart: Date?
    @State private var paradeRun = 0

    public init(
        revision: Int,
        load: @escaping @Sendable (AccomplishmentPeriod, Int32, UInt8) async -> Accomplishments?
    ) {
        self.revision = revision
        self.load = load
    }

    public var body: some SwiftUI.View {
        let query = Query(period: period, offset: offset,
                          weekStart: UInt8((calendar.firstWeekday + 5) % 7 + 1),
                          revision: revision, localDay: calendar.startOfDay(for: clockDate),
                          timeZone: timeZone)
        ScrollView {
            VStack(alignment: .leading, spacing: 16) {
                periodPicker
                periodNavigation(for: visibleReport)
                if let report = visibleReport {
                    if report.tasks.isEmpty {
                        ContentUnavailableView(String(localized: "No completed tasks in this period", bundle: .module),
                                               systemImage: "chart.bar.xaxis")
                            .padding(.vertical, 22)
                    } else {
                        chartCard(report)
                        completedTasks(report)
                    }
                } else if loadedQuery == query {
                    ContentUnavailableView(String(localized: "Accomplishments unavailable", bundle: .module),
                                           systemImage: "chart.bar.xaxis")
                        .padding(.vertical, 22)
                } else {
                    ProgressView()
                        .frame(maxWidth: .infinity, minHeight: 120)
                        .accessibilityLabel(String(localized: "Loading Accomplishments", bundle: .module))
                }
            }
            .frame(maxWidth: 680)
            .padding(20)
            .frame(maxWidth: .infinity, alignment: .top)
        }
        .task(id: query) {
            let snapshot = await load(query.period, query.offset, query.weekStart)
            guard !Task.isCancelled else { return }
            report = snapshot
            loadedQuery = query
            if let selectedBucket, snapshot?.timeBuckets.indices.contains(selectedBucket) != true {
                self.selectedBucket = nil
            }
            if let selectedProject, snapshot?.projects.contains(where: { $0.id == selectedProject }) != true {
                self.selectedProject = nil
            }
        }
        .task {
            while !Task.isCancelled {
                do { try await Task.sleep(for: .seconds(60)) }
                catch { return }
                clockDate = .now
            }
        }
        .overlay {
            if let paradeStart {
                AccomplishmentsParade(start: paradeStart, reduceMotion: reduceMotion)
                    .accessibilityHidden(true)
                    .allowsHitTesting(false)
            }
        }
        .clipped()
        .task(id: paradeRun) {
            guard paradeStart != nil else { return }
            do { try await Task.sleep(for: .seconds(AccomplishmentsParade.duration)) }
            catch { return }
            paradeStart = nil
        }
    }

    private var visibleReport: Accomplishments? {
        guard loadedQuery?.period == period, loadedQuery?.offset == offset else { return nil }
        return report
    }

    private var periodSelection: Binding<AccomplishmentPeriod> {
        Binding { period } set: { value in
            guard period != value else { return }
            period = value
            offset = 0
            selectedBucket = nil
            selectedProject = nil
            paradeStart = nil
        }
    }

    private var periodPicker: some SwiftUI.View {
        let picker = Picker(String(localized: "Period", bundle: .module), selection: periodSelection) {
            ForEach([AccomplishmentPeriod.day, .week, .month, .year, .allTime], id: \.self) {
                Text(periodTitle($0)).tag($0)
            }
        }
        .accessibilityIdentifier("accomplishments-period")
        return Group {
            if typeSize.isAccessibilitySize {
                picker.pickerStyle(.menu)
            } else {
                ViewThatFits(in: .horizontal) {
                    picker.pickerStyle(.segmented)
                        .labelsHidden()
                        .fixedSize(horizontal: true, vertical: false)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    picker.pickerStyle(.menu)
                }
            }
        }
    }

    private func periodNavigation(for report: Accomplishments?) -> some SwiftUI.View {
        HStack(spacing: 12) {
            VStack(alignment: .leading, spacing: 3) {
                Text(heading(report)).font(.headline)
                if let report, let caption = dateCaption(report) {
                    Text(caption).font(.subheadline).foregroundStyle(.secondary)
                }
            }
            .accessibilityElement(children: .combine)
            .accessibilityAddTraits(.isHeader)
            Spacer(minLength: 4)
            if period != .allTime {
                Button { changeOffset(-1) } label: {
                    Image(systemName: "chevron.backward").frame(minWidth: arrowTarget, minHeight: arrowTarget)
                }
                .accessibilityLabel(String(localized: "Previous period", bundle: .module))
                .disabled(offset == .min)
                Button { changeOffset(1) } label: {
                    Image(systemName: "chevron.forward").frame(minWidth: arrowTarget, minHeight: arrowTarget)
                }
                .accessibilityLabel(String(localized: "Next period", bundle: .module))
                .disabled(offset >= 0)
            }
        }
    }

    private var arrowTarget: CGFloat {
        #if os(iOS)
        44
        #else
        24
        #endif
    }

    private func changeOffset(_ delta: Int32) {
        offset += delta
        selectedBucket = nil
        selectedProject = nil
        paradeStart = nil
    }

    private func chartCard(_ report: Accomplishments) -> some SwiftUI.View {
        VStack(alignment: .leading, spacing: 12) {
            ViewThatFits(in: .horizontal) {
                HStack(spacing: 16) { breakdownPicker; Spacer(minLength: 0); celebrateButton }
                VStack(alignment: .leading, spacing: 8) { breakdownPicker; celebrateButton }
            }
            switch breakdown {
            case .time: timeChart(report)
            case .project: projectChart(report.projects)
            }
        }
        .padding(14)
        .background(.background, in: RoundedRectangle(cornerRadius: 14))
        .overlay { RoundedRectangle(cornerRadius: 14).strokeBorder(.quaternary).allowsHitTesting(false) }
    }

    private var breakdownPicker: some SwiftUI.View {
        Picker(String(localized: "Chart view", bundle: .module), selection: $breakdown) {
            ForEach(Breakdown.allCases, id: \.self) { Text($0.title).tag($0) }
        }
        .labelsHidden()
        .pickerStyle(.segmented)
        .fixedSize(horizontal: true, vertical: false)
    }

    private var celebrateButton: some SwiftUI.View {
        Button {
            paradeStart = .now
            paradeRun &+= 1
            AccessibilityNotification.Announcement(
                String(localized: "Celebrating your accomplishments", bundle: .module)
            ).post()
        } label: {
            Label(String(localized: "Celebrate", bundle: .module), systemImage: "party.popper")
        }
        .buttonStyle(.borderedProminent)
        .accessibilityLabel(String(localized: "Celebrate", bundle: .module))
        .accessibilityIdentifier("accomplishments-celebrate")
    }

    private var chartSelection: Binding<String?> {
        Binding { selectedBucket.map(String.init) } set: { selectedBucket = $0.flatMap(Int.init) }
    }

    private func timeChart(_ report: Accomplishments) -> some SwiftUI.View {
        let buckets = report.timeBuckets
        let validSelection = selectedBucket.flatMap { buckets.indices.contains($0) ? $0 : nil }
        let largest = Double(buckets.map(\.count).max() ?? 1)
        let gridStep = max(1, Int(ceil(largest / 4)))
        let gridMax = ((Int(largest) + gridStep - 1) / gridStep) * gridStep
        let axisStep = max(1, (buckets.count + 6) / 7)
        return VStack(alignment: .leading, spacing: 7) {
            Chart {
                ForEach(buckets.indices, id: \.self) { index in
                    let bucket = buckets[index]
                    BarMark(x: .value(String(localized: "Period", bundle: .module), String(index)),
                            y: .value(String(localized: "Completed tasks", bundle: .module), Int(bucket.count)),
                            width: .ratio(0.68))
                        .cornerRadius(4)
                        .foregroundStyle(Color.accentColor)
                        .accessibilityLabel(Text(bucketLabel(bucket)))
                        .accessibilityValue(Text(completionCount(bucket.count)))
                }
                if let validSelection {
                    RuleMark(x: .value(String(localized: "Period", bundle: .module), String(validSelection)))
                        .lineStyle(StrokeStyle(lineWidth: 1, dash: [3, 4]))
                        .foregroundStyle(.secondary)
                        .accessibilityHidden(true)
                }
            }
            .chartXScale(domain: buckets.indices.map(String.init))
            .chartYScale(domain: 0...max(1, gridMax))
            .chartXAxis {
                AxisMarks(values: stride(from: 0, to: buckets.count, by: axisStep).map(String.init)) { value in
                    if let position = value.as(String.self), let index = Int(position), buckets.indices.contains(index) {
                        AxisValueLabel { Text(bucketLabel(buckets[index], short: true)) }
                    }
                }
            }
            .chartYAxis {
                AxisMarks(position: .leading, values: Array(stride(from: 0, through: max(1, gridMax), by: gridStep))) {
                    AxisGridLine()
                    AxisValueLabel()
                }
            }
            .chartXSelection(value: chartSelection)
            .chartGesture { proxy in
                SpatialTapGesture().onEnded { value in
                    proxy.selectXValue(at: value.location.x)
                }
            }
            .frame(minHeight: 128, idealHeight: 155)
            .accessibilityLabel(String(localized: "Completed tasks by time", bundle: .module))
            .accessibilityIdentifier("accomplishments-time-chart")
            if let validSelection {
                Text(completionCount(buckets[validSelection].count))
                    .font(.caption).foregroundStyle(.secondary)
            }
        }
    }

    private func projectChart(_ projects: [AccomplishmentProject]) -> some SwiftUI.View {
        let palette: [Color] = [.accentColor, .teal, .purple, .indigo, .orange, .mint]
        let chart = Chart(projects.indices, id: \.self) { index in
            let project = projects[index]
            SectorMark(angle: .value(String(localized: "Completed tasks", bundle: .module), Int(project.count)),
                       innerRadius: .ratio(0.62), angularInset: 2)
                .cornerRadius(3)
                .foregroundStyle(palette[index % palette.count])
                .accessibilityLabel(Text(projectName(project)))
                .accessibilityValue(Text(completionCount(project.count)))
        }
        .frame(width: 125, height: 125)
        .accessibilityLabel(String(localized: "Completed tasks by project", bundle: .module))
        let legend = VStack(alignment: .leading, spacing: 4) {
            ForEach(projects.indices, id: \.self) { index in
                let project = projects[index]
                Button {
                    selectedProject = selectedProject == project.id ? nil : project.id
                    if selectedProject != nil { showsTasks = true }
                } label: {
                    HStack(alignment: .firstTextBaseline, spacing: 7) {
                        Image(systemName: selectedProject == project.id ? "checkmark.circle.fill" : "circle.fill")
                            .font(.caption)
                            .foregroundStyle(palette[index % palette.count])
                            .accessibilityHidden(true)
                        Text(projectName(project))
                        Spacer(minLength: 4)
                        Text(project.count.formatted()).font(.caption).monospacedDigit().foregroundStyle(.secondary)
                    }
                }
                .buttonStyle(.plain)
                .padding(.vertical, 4)
                .accessibilityLabel(projectName(project))
                .accessibilityValue(completionCount(project.count))
                .accessibilityAddTraits(selectedProject == project.id ? .isSelected : [])
            }
        }
        return ViewThatFits(in: .horizontal) {
            HStack(alignment: .center, spacing: 18) {
                chart
                legend.frame(minWidth: 106)
            }
            VStack(alignment: .leading) { chart; legend }
        }
    }

    private func completedTasks(_ report: Accomplishments) -> some SwiftUI.View {
        let selectedProject = report.projects.first { $0.id == selectedProject }
        let projectNames = Dictionary(uniqueKeysWithValues: report.projects.map { ($0.id, projectName($0)) })
        let tasks = report.tasks.filter { task in
            switch breakdown {
            case .time: selectedBucket == nil || Int(task.bucketIndex) == selectedBucket
            case .project: selectedProject == nil || task.projectId == selectedProject?.id
            }
        }
        let grouped = Dictionary(grouping: tasks, by: \.finishedDay)
        return VStack(alignment: .leading, spacing: 8) {
            if breakdown == .time {
                Picker(String(localized: "Filter completed tasks", bundle: .module), selection: $selectedBucket) {
                    Text(String(localized: "All completed tasks", bundle: .module)).tag(nil as Int?)
                    ForEach(report.timeBuckets.indices, id: \.self) { index in
                        let bucket = report.timeBuckets[index]
                        Text(bucketLabel(bucket)).tag(Optional(index))
                    }
                }
                .pickerStyle(.menu)
            }
            DisclosureGroup(isExpanded: $showsTasks) {
                if tasks.isEmpty {
                    Text(String(localized: "No completed tasks here", bundle: .module))
                        .foregroundStyle(.secondary)
                } else {
                    LazyVStack(alignment: .leading, spacing: 8) {
                        ForEach(grouped.keys.sorted(by: >), id: \.self) { day in
                            Text(localDate(day, .dateTime.weekday(.wide).month().day()))
                                .font(.caption).foregroundStyle(.secondary).accessibilityAddTraits(.isHeader)
                            ForEach(grouped[day, default: []], id: \.id) { task in
                                HStack(alignment: .firstTextBaseline, spacing: 7) {
                                    Image(systemName: "checkmark.circle")
                                        .foregroundStyle(Color.accentColor)
                                        .accessibilityHidden(true)
                                    VStack(alignment: .leading, spacing: 2) {
                                        Text(task.title)
                                        if let project = projectNames[task.projectId] {
                                            Text(project).font(.caption).foregroundStyle(.secondary)
                                        }
                                    }
                                    Spacer(minLength: 0)
                                }
                                .padding(.leading, task.parentId == nil ? 0 : 13)
                                .accessibilityElement(children: .combine)
                            }
                            Divider()
                        }
                    }
                }
            } label: {
                Text(String(localized: "Completed tasks", bundle: .module)).font(.headline)
            }
        }
        .onChange(of: selectedBucket) { _, value in if value != nil { showsTasks = true } }
    }

    private func heading(_ report: Accomplishments?) -> String {
        guard offset == 0 else {
            if let report {
                switch period {
                case .day: return localDate(report.startDay, .dateTime.weekday(.wide))
                case .week: return String(localized: "Week of \(localDate(report.startDay, .dateTime.month().day()))", bundle: .module)
                case .month: return localDate(report.startDay, .dateTime.month(.wide))
                case .year: return localDate(report.startDay, .dateTime.year())
                case .allTime: break
                }
            }
            return periodTitle(period)
        }
        switch period {
        case .day: return String(localized: "Today", bundle: .module)
        case .week: return String(localized: "This week", bundle: .module)
        case .month: return String(localized: "This month", bundle: .module)
        case .year: return String(localized: "This year", bundle: .module)
        case .allTime: return periodTitle(period)
        }
    }

    private func periodTitle(_ period: AccomplishmentPeriod) -> String {
        switch period {
        case .day: String(localized: "Day", bundle: .module)
        case .week: String(localized: "Week", bundle: .module)
        case .month: String(localized: "Month", bundle: .module)
        case .year: String(localized: "Year", bundle: .module)
        case .allTime: String(localized: "All time", bundle: .module)
        }
    }

    private func dateCaption(_ report: Accomplishments) -> String? {
        switch period {
        case .day: return localDate(report.startDay, .dateTime.month().day().year())
        case .week: return dateRange(report.startDay, report.endDay)
        case .month: return localDate(report.startDay, .dateTime.month(.wide).year())
        case .year: return localDate(report.startDay, .dateTime.year())
        case .allTime: return String(localized: "Available task history", bundle: .module)
        }
    }

    private func bucketLabel(_ bucket: AccomplishmentBucket, short: Bool = false) -> String {
        switch period {
        case .day:
            guard let hour = bucket.startHour,
                  let first = date(bucket.startDay, hour: Int(hour)),
                  let last = date(bucket.startDay, hour: Int(hour) + 6) else { return bucket.startDay }
            if short {
                var format = Date.FormatStyle().hour().locale(locale)
                format.timeZone = timeZone
                return first.formatted(format)
            }
            let format = Date.IntervalFormatStyle(locale: locale, timeZone: timeZone).hour()
            return format.format(first..<last)
        case .week:
            return localDate(bucket.startDay, short ? .dateTime.weekday(.short) : .dateTime.weekday(.wide).month().day())
        case .month:
            return short ? localDate(bucket.startDay, .dateTime.day()) : dateRange(bucket.startDay, bucket.endDay)
        case .year:
            return localDate(bucket.startDay, short ? .dateTime.month(.abbreviated) : .dateTime.month(.wide))
        case .allTime:
            return localDate(bucket.startDay, .dateTime.year())
        }
    }

    private func completionCount(_ value: UInt32) -> String {
        if value == 1 { return String(localized: "1 task completed", bundle: .module) }
        return String(localized: "\(Int(value)) tasks completed", bundle: .module)
    }

    private func projectName(_ project: AccomplishmentProject) -> String {
        if project.id == "INBOX_PROJECT" { return String(localized: "Inbox", bundle: .module) }
        return project.name.isEmpty ? String(localized: "Unknown project", bundle: .module) : project.name
    }

    private func dateRange(_ start: String, _ end: String) -> String {
        guard let first = date(start), let last = date(end) else { return start }
        let layout = Date.IntervalFormatStyle(date: .abbreviated, time: .omitted, locale: locale, timeZone: timeZone)
        return first == last ? localDate(start, .dateTime.month().day()) : layout.format(first..<last)
    }

    private func localDate(_ day: String, _ format: Date.FormatStyle) -> String {
        var style = format.locale(locale)
        style.timeZone = timeZone
        return date(day)?.formatted(style) ?? day
    }

    private func date(_ day: String, hour: Int = 12) -> Date? {
        let components = day.split(separator: "-").compactMap { Int($0) }
        guard components.count == 3 else { return nil }
        var gregorian = Calendar(identifier: .gregorian)
        gregorian.timeZone = timeZone
        return gregorian.date(from: DateComponents(year: components[0], month: components[1], day: components[2], hour: hour))
    }
}
