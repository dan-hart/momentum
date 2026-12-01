// SPDX-License-Identifier: GPL-3.0-or-later
package com.codedbydan.momentum.ui

import android.text.format.DateFormat
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowLeft
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.CheckCircle
import androidx.compose.material.icons.filled.Star
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLocale
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.codedbydan.momentum.R
import com.codedbydan.momentum.core.AccomplishmentBucket
import com.codedbydan.momentum.core.AccomplishmentPeriod
import com.codedbydan.momentum.core.AccomplishmentProject
import com.codedbydan.momentum.core.AccomplishmentTask
import com.codedbydan.momentum.core.Accomplishments
import java.time.LocalDate
import java.time.LocalTime
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.time.temporal.WeekFields
import java.util.Locale
import kotlinx.coroutines.CancellationException

private data class HistoryRequest(val period: AccomplishmentPeriod, val offset: Int, val weekStart: UByte)
private data class HistoryResponse(val request: HistoryRequest, val report: Accomplishments?)

@Composable internal fun AccomplishmentsSetting(enabled: Boolean, change: (Boolean) -> Unit) {
    val title = stringResource(R.string.accomplishments)
    SettingAnchor(R.string.accomplishments) {
        ListItem(
            headlineContent = { Text(title) },
            supportingContent = { Text(stringResource(R.string.accomplishments_settings_hint)) },
            trailingContent = {
                Switch(enabled, change, modifier = Modifier.sizeIn(minHeight = 48.dp).semantics { contentDescription = title })
            },
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable internal fun AccomplishmentsScreen(
    revision: Long,
    load: suspend (AccomplishmentPeriod, Int, UByte) -> Accomplishments?,
    modifier: Modifier = Modifier,
) {
    val locale = LocalLocale.current.platformLocale
    val weekStart = remember(locale) { WeekFields.of(locale).firstDayOfWeek.value.toUByte() }
    var period by rememberSaveable { mutableStateOf(AccomplishmentPeriod.DAY) }
    var offset by rememberSaveable { mutableIntStateOf(0) }
    var showProjects by rememberSaveable { mutableStateOf(false) }
    var bucketSelection by rememberSaveable { mutableStateOf<String?>(null) }
    var projectSelection by rememberSaveable { mutableStateOf<String?>(null) }
    var revealTasks by rememberSaveable { mutableStateOf(true) }
    var replay by remember { mutableLongStateOf(0) }
    var retry by remember { mutableIntStateOf(0) }
    val request = HistoryRequest(period, offset, weekStart)
    var response by remember { mutableStateOf<HistoryResponse?>(null) }
    var failure by remember { mutableStateOf<HistoryRequest?>(null) }
    val latestLoad by rememberUpdatedState(load)

    LaunchedEffect(request, revision, retry) {
        failure = null
        try {
            response = HistoryResponse(request, latestLoad(period, offset, weekStart))
        } catch (cancelled: CancellationException) {
            throw cancelled
        } catch (_: Exception) {
            failure = request
        }
    }
    val current = response?.takeIf { it.request == request }
    val report = current?.report
    if (current != null && report == null && failure != request) return

    val selectedBucket = report?.timeBuckets?.indexOfFirst { it.key() == bucketSelection }?.takeIf { it >= 0 }
    val selectedProject = report?.projects?.firstOrNull { it.id == projectSelection }
    val projectsById = remember(report) { report?.projects.orEmpty().associateBy { it.id } }
    val rows = remember(report, showProjects, selectedBucket, selectedProject) {
        report?.tasks.orEmpty().filter { task ->
            if (showProjects) selectedProject == null || task.projectId == selectedProject.id
            else selectedBucket == null || task.bucketIndex == selectedBucket.toUInt()
        }.groupBy { it.finishedDay }
    }

    Box(modifier.fillMaxWidth().clipToBounds(), contentAlignment = Alignment.TopCenter) {
        LazyColumn(
            Modifier.widthIn(max = 840.dp).fillMaxSize(),
            contentPadding = PaddingValues(horizontal = 16.dp, vertical = 12.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            item("history-controls") {
                PeriodPicker(period) {
                    period = it
                    offset = 0
                    bucketSelection = null
                    projectSelection = null
                }
                if (report != null) AccomplishmentRange(period, report, offset, locale) { change ->
                    offset += change
                    bucketSelection = null
                    projectSelection = null
                }
            }
            when {
                failure == request -> item("history-error") {
                    Column {
                        Text(stringResource(R.string.accomplishments_load_failed), color = MaterialTheme.colorScheme.error)
                        TextButton({ retry++ }) { Text(stringResource(R.string.retry)) }
                    }
                }
                report == null -> item("history-loading") { LinearProgressIndicator(Modifier.fillMaxWidth()) }
                report.tasks.isEmpty() -> item("history-empty") { Text(
                    stringResource(R.string.accomplishments_empty), color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(vertical = 16.dp),
                ) }
                else -> {
                    item("history-chart") {
                        OutlinedCard(Modifier.fillMaxWidth()) {
                            Column(Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalArrangement = Arrangement.Center,
                                    itemVerticalAlignment = Alignment.CenterVertically) {
                                    FilterChip(!showProjects, { showProjects = false }, { Text(stringResource(R.string.accomplishments_by_time)) })
                                    FilterChip(showProjects, { showProjects = true }, { Text(stringResource(R.string.accomplishments_by_project)) })
                                    TextButton({ replay++ }) {
                                        Icon(Icons.Default.Star, null, Modifier.size(18.dp))
                                        Spacer(Modifier.width(6.dp))
                                        Text(stringResource(R.string.celebrate))
                                    }
                                }
                                if (showProjects) ProjectChart(report.projects, selectedProject?.id) { id ->
                                    projectSelection = id.takeUnless { it == selectedProject?.id }
                                    revealTasks = true
                                } else TimeChart(report.timeBuckets, selectedBucket, period, locale) { index, bucket ->
                                    bucketSelection = bucket.key().takeUnless { index == selectedBucket }
                                    revealTasks = true
                                }
                                Text(
                                    when {
                                        showProjects && selectedProject != null -> chartValue(projectName(selectedProject), selectedProject.count)
                                        !showProjects && selectedBucket != null -> report.timeBuckets[selectedBucket].let {
                                            chartValue(bucketLabel(it, period, locale, true), it.count)
                                        }
                                        showProjects -> stringResource(R.string.accomplishments_project_hint)
                                        else -> stringResource(R.string.accomplishments_bar_hint)
                                    },
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    style = MaterialTheme.typography.bodySmall,
                                    modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite },
                                )
                            }
                        }
                    }
                    item("task-list-toggle") {
                        TextButton({ revealTasks = !revealTasks }) {
                            Text(stringResource(if(revealTasks) R.string.accomplishments_hide_tasks else R.string.accomplishments_show_tasks))
                        }
                    }
                    if (revealTasks && rows.isEmpty()) item("no-matching-tasks") {
                        Text(stringResource(R.string.accomplishments_empty_selection))
                    }
                    if (revealTasks) rows.forEach { (day, tasks) ->
                        item("completed-day-$day") {
                            Text(
                                fullDate(LocalDate.parse(day), locale), style = MaterialTheme.typography.titleSmall,
                                modifier = Modifier.padding(top = 4.dp).semantics { heading() },
                            )
                        }
                        items(tasks, key = { "completed-task-${it.id}" }) { task ->
                            CompletedTaskRow(task, projectsById[task.projectId])
                        }
                    }
                }
            }
        }
        AccomplishmentsParade(replay, Modifier.matchParentSize())
    }
}

private fun AccomplishmentBucket.key() = "$startDay/$endDay/$startHour"

private fun periodLabel(period: AccomplishmentPeriod) = when (period) {
    AccomplishmentPeriod.DAY -> R.string.accomplishments_day
    AccomplishmentPeriod.WEEK -> R.string.accomplishments_week
    AccomplishmentPeriod.MONTH -> R.string.accomplishments_month
    AccomplishmentPeriod.YEAR -> R.string.accomplishments_year
    AccomplishmentPeriod.ALL_TIME -> R.string.accomplishments_all_time
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable private fun PeriodPicker(period: AccomplishmentPeriod, select: (AccomplishmentPeriod) -> Unit) {
    var expanded by remember { mutableStateOf(false) }
    val fontScale = LocalDensity.current.fontScale
    BoxWithConstraints(Modifier.fillMaxWidth()) {
        val periods = AccomplishmentPeriod.entries
        if (maxWidth < 330.dp * fontScale) {
            OutlinedButton({ expanded = true }) {
                Text(stringResource(R.string.accomplishments_period_option, stringResource(periodLabel(period))))
            }
            DropdownMenu(expanded, { expanded = false }) {
                periods.forEach { option ->
                    DropdownMenuItem(
                        text = { Text(stringResource(periodLabel(option))) },
                        onClick = { select(option); expanded = false },
                        leadingIcon = if (option == period) { { Icon(Icons.Default.CheckCircle, null) } } else null,
                    )
                }
            }
        } else SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
            periods.forEachIndexed { index, option ->
                SegmentedButton(
                    selected = option == period,
                    onClick = { select(option) },
                    shape = SegmentedButtonDefaults.itemShape(index, periods.size),
                    icon = {},
                    contentPadding = PaddingValues(horizontal = 4.dp, vertical = 8.dp),
                ) {
                    Text(stringResource(periodLabel(option)), maxLines = 1)
                }
            }
        }
    }
}

private fun localizedDate(date: LocalDate, skeleton: String, locale: Locale) =
    date.format(DateTimeFormatter.ofPattern(DateFormat.getBestDateTimePattern(locale, skeleton), locale))

private fun fullDate(date: LocalDate, locale: Locale) =
    date.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM).withLocale(locale))

@Composable private fun dateRange(start: LocalDate, end: LocalDate, locale: Locale): String =
    if (start == end) fullDate(start, locale)
    else stringResource(R.string.accomplishments_date_range, fullDate(start, locale), fullDate(end, locale))

@Composable private fun AccomplishmentRange(
    period: AccomplishmentPeriod,
    report: Accomplishments,
    offset: Int,
    locale: Locale,
    change: (Int) -> Unit,
) {
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f).padding(vertical = 6.dp)) {
            val start = LocalDate.parse(report.startDay)
            val end = LocalDate.parse(report.endDay)
            val title = when (period) {
                AccomplishmentPeriod.DAY -> if (offset == 0) stringResource(R.string.today) else fullDate(start, locale)
                AccomplishmentPeriod.WEEK -> if (offset == 0) stringResource(R.string.accomplishments_this_week)
                    else stringResource(R.string.accomplishments_week_of, localizedDate(start, "MMMd", locale))
                AccomplishmentPeriod.MONTH -> localizedDate(start, "yMMMM", locale)
                AccomplishmentPeriod.YEAR -> localizedDate(start, "y", locale)
                AccomplishmentPeriod.ALL_TIME -> stringResource(R.string.accomplishments_all_time)
            }
            Text(title, style = MaterialTheme.typography.titleMedium, modifier = Modifier.semantics { heading() })
            if (period == AccomplishmentPeriod.DAY || period == AccomplishmentPeriod.WEEK) {
                if (period == AccomplishmentPeriod.WEEK || offset == 0) {
                    Text(dateRange(start, end, locale), style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
        if (period != AccomplishmentPeriod.ALL_TIME) {
            val label = stringResource(periodLabel(period))
            IconButton({ change(-1) }, enabled = offset > Int.MIN_VALUE) {
                Icon(Icons.AutoMirrored.Filled.KeyboardArrowLeft, stringResource(R.string.accomplishments_previous, label))
            }
            IconButton({ change(1) }, enabled = offset < 0) {
                Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, stringResource(R.string.accomplishments_next, label))
            }
        }
    }
}

@Composable private fun chartValue(label: String, count: UInt): String {
    val number = count.coerceAtMost(Int.MAX_VALUE.toUInt()).toInt()
    val completed = pluralStringResource(R.plurals.accomplishments_count, number, number)
    return stringResource(R.string.accomplishments_chart_value, label, completed)
}

@Composable private fun bucketLabel(
    bucket: AccomplishmentBucket, period: AccomplishmentPeriod, locale: Locale, verbose: Boolean,
): String {
    val start = LocalDate.parse(bucket.startDay)
    val hour = bucket.startHour
    return when (period) {
        AccomplishmentPeriod.DAY -> if (hour != null) {
            LocalTime.of(hour.toInt(), 0).format(DateTimeFormatter.ofLocalizedTime(FormatStyle.SHORT).withLocale(locale))
        } else localizedDate(start, "d", locale)
        AccomplishmentPeriod.WEEK -> if (verbose) fullDate(start, locale) else localizedDate(start, "EEE", locale)
        AccomplishmentPeriod.MONTH -> if (verbose) dateRange(start, LocalDate.parse(bucket.endDay), locale)
            else localizedDate(start, "d", locale)
        AccomplishmentPeriod.YEAR -> localizedDate(start, if (verbose) "MMMM" else "MMM", locale)
        AccomplishmentPeriod.ALL_TIME -> {
            val end = LocalDate.parse(bucket.endDay)
            if (end.year == start.year) localizedDate(start, "y", locale)
            else stringResource(R.string.accomplishments_date_range, localizedDate(start, "y", locale), localizedDate(end, "y", locale))
        }
    }
}

@Composable private fun TimeChart(
    buckets: List<AccomplishmentBucket>, selectedIndex: Int?, period: AccomplishmentPeriod, locale: Locale,
    select: (Int, AccomplishmentBucket) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    val max = buckets.maxOfOrNull { it.count }?.coerceAtLeast(1u) ?: 1u
    val axis = remember(locale) { java.text.NumberFormat.getIntegerInstance(locale) }
    val fontScale = LocalDensity.current.fontScale.coerceAtLeast(1f)
    Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.Top) {
        Column(Modifier.height(132.dp).padding(end = 6.dp), verticalArrangement = Arrangement.SpaceBetween,
            horizontalAlignment = Alignment.End) {
            Text(axis.format(max.toLong()), style = MaterialTheme.typography.labelSmall, color = colors.onSurfaceVariant)
            Text(axis.format(0), style = MaterialTheme.typography.labelSmall, color = colors.onSurfaceVariant)
        }
        BoxWithConstraints(Modifier.weight(1f)) {
            val chartWidth = maxOf(maxWidth, 48.dp * fontScale * buckets.size)
            val scroll = rememberScrollState()
            Column(Modifier.horizontalScroll(scroll).width(chartWidth)) {
                Box(Modifier.fillMaxWidth().height(132.dp)) {
                    val outline = colors.outlineVariant
                    Canvas(Modifier.matchParentSize().clearAndSetSemantics { }) {
                        listOf(0f, .5f, 1f).forEach { fraction ->
                            val y = (size.height - 1f) * fraction
                            drawLine(outline, Offset(0f, y), Offset(size.width, y), strokeWidth = 1.dp.toPx())
                        }
                    }
                    Row(Modifier.matchParentSize()) {
                        buckets.forEachIndexed { index, bucket ->
                            val label = chartValue(bucketLabel(bucket, period, locale, true), bucket.count)
                            Box(
                                Modifier.weight(1f).fillMaxHeight().clip(RoundedCornerShape(8.dp))
                                    .selectable(selectedIndex == index, role = Role.RadioButton) { select(index, bucket) }
                                    .semantics { contentDescription = label }
                                    .background(if (selectedIndex == index) colors.primaryContainer else Color.Transparent),
                                contentAlignment = Alignment.BottomCenter,
                            ) {
                                if(bucket.count != 0u) Box(
                                    Modifier.fillMaxWidth(0.65f).widthIn(max = 44.dp)
                                        .fillMaxHeight(bucket.count.toFloat() / max.toFloat())
                                        .clip(RoundedCornerShape(topStart = 6.dp, topEnd = 6.dp))
                                        .background(colors.primary)
                                )
                            }
                        }
                    }
                }
                Row(Modifier.fillMaxWidth().clearAndSetSemantics { }) {
                    buckets.forEach { bucket ->
                        Text(bucketLabel(bucket, period, locale, false),
                            Modifier.weight(1f).padding(top = 4.dp, start = 2.dp, end = 2.dp),
                            textAlign = TextAlign.Center, color = colors.onSurfaceVariant,
                            style = MaterialTheme.typography.labelSmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    }
                }
            }
        }
    }
}

@Composable private fun projectName(project: AccomplishmentProject?) = when {
    project?.id == "INBOX_PROJECT" -> stringResource(R.string.inbox)
    project == null || project.name.isBlank() -> stringResource(R.string.accomplishments_unknown_project)
    else -> project.name
}

@OptIn(ExperimentalLayoutApi::class)
@Composable private fun ProjectChart(
    projects: List<AccomplishmentProject>, selectedId: String?, select: (String) -> Unit,
) {
    val scheme = MaterialTheme.colorScheme
    val colors = listOf(scheme.primary, scheme.secondary, scheme.tertiary).distinct().let { accents ->
        accents + listOf(lerp(scheme.primary, scheme.onSurface, .42f), lerp(scheme.primary, scheme.surface, .28f), scheme.onSurfaceVariant)
    }
    val total = projects.sumOf { it.count.toLong() }.coerceAtLeast(1L)
    val locale = LocalLocale.current.platformLocale
    val format = remember(locale) { java.text.NumberFormat.getIntegerInstance(locale) }
    FlowRow(horizontalArrangement = Arrangement.spacedBy(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp),
        itemVerticalAlignment = Alignment.CenterVertically) {
        Canvas(Modifier.size(96.dp).clearAndSetSemantics { }) {
            val stroke = 16.dp.toPx()
            var from = -90f
            projects.forEachIndexed { index, project ->
                val sweep = (project.count.toDouble() / total * 360).toFloat()
                val gap = if(projects.size == 1) 0f else minOf(2f, sweep / 2f)
                val color = colors[index % colors.size]
                drawArc(color.copy(alpha = if (selectedId == null || selectedId == project.id) 1f else .38f),
                    from + gap / 2f, sweep - gap, false, Offset(stroke / 2, stroke / 2),
                    Size(size.width - stroke, size.height - stroke), style = Stroke(stroke, cap = StrokeCap.Butt))
                from += sweep
            }
        }
        Column {
            projects.forEachIndexed { index, project ->
                val name = projectName(project)
                val label = chartValue(name, project.count)
                Row(Modifier.clip(RoundedCornerShape(8.dp)).selectable(selectedId == project.id, role = Role.RadioButton) {
                    select(project.id)
                }.semantics { contentDescription = label }
                    .background(if(selectedId == project.id) scheme.secondaryContainer else Color.Transparent)
                    .heightIn(min = 48.dp).padding(horizontal = 8.dp, vertical = 6.dp),
                    horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
                    Box(Modifier.size(10.dp).clip(RoundedCornerShape(50)).background(colors[index % colors.size]))
                    Text(name, Modifier.clearAndSetSemantics { }, style = MaterialTheme.typography.bodySmall)
                    Text(format.format(project.count.toLong()), Modifier.clearAndSetSemantics { },
                        color = scheme.onSurfaceVariant, style = MaterialTheme.typography.labelMedium)
                }
            }
        }
    }
}

@Composable private fun CompletedTaskRow(task: AccomplishmentTask, project: AccomplishmentProject?) {
    val leading = if (task.parentId == null) 0.dp else 18.dp
    val name = if (task.projectId == "INBOX_PROJECT") stringResource(R.string.inbox) else projectName(project)
    Row(Modifier.fillMaxWidth().padding(start = leading, top = 5.dp, bottom = 5.dp),
        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp)) {
        Icon(Icons.Default.CheckCircle, null, Modifier.size(18.dp), MaterialTheme.colorScheme.primary)
        Column {
            Text(task.title, style = MaterialTheme.typography.bodyMedium)
            Text(name, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}
