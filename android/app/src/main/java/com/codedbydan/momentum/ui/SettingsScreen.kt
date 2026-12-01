// SPDX-License-Identifier: GPL-3.0-or-later
package com.codedbydan.momentum.ui

import com.codedbydan.momentum.R

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.BackHandler
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLocale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.semantics.*
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.codedbydan.momentum.*
import com.codedbydan.momentum.data.*
import kotlinx.coroutines.launch
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

private enum class LocalReset(val title: Int, val detail: Int, val eraseTasks: Boolean, val resetSettings: Boolean) {
    Tasks(R.string.local_reset_tasks, R.string.local_reset_tasks_detail, true, false),
    Settings(R.string.local_reset_settings, R.string.local_reset_settings_detail, false, true),
    Everything(R.string.local_reset_all, R.string.local_reset_all_detail, true, true),
}

@Composable fun SettingsScreen(state: UiState, vm: MomentumViewModel) {
    val snapshot = state.snapshot ?: return
    val settings = snapshot.settings
    val preferences = snapshot.preferences
    val page = state.settingsPage
    val context = LocalContext.current
    val locale = LocalLocale.current.platformLocale
    val searchStatus by vm.platform.state.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    var confirmSearch by remember { mutableStateOf(false) }
    var searchDetails by remember { mutableStateOf(false) }
    val notifications = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { allowed ->
        // Retain the explicit opt-in; Android permission remains the delivery gate.
        vm.settings { it.copy(notifications = true) }
    }
    var includeSettings by rememberSaveable { mutableStateOf(false) }
    var restoreSettings by rememberSaveable { mutableStateOf(false) }
    var confirmRecovery by rememberSaveable { mutableStateOf(false) }
    var localReset by rememberSaveable { mutableStateOf<LocalReset?>(null) }
    val draftBlocksRestore = state.editor != null || state.editorLoading || state.draftRecoveryPending
    val canRestore = !draftBlocksRestore && !state.busy
    val canReset = canRestore && !state.importPreparing && !state.importReady && !state.exportingBackup && !searchStatus.migratingFolder
    val export = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { it?.let { uri -> vm.export(uri, includeSettings) } }
    val restore = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { it?.let { uri -> vm.prepareImport(uri) } }
    val settingsExport = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/json")) { it?.let { uri -> vm.export(uri, settingsOnly = true) } }
    val settingsImport = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { it?.let { uri -> vm.prepareImport(uri, settingsOnly = true) } }
    if(page == "sync") {
        BackHandler { vm.settingsPage("main") }
        CompositionLocalProvider(LocalSettingsAnchorLabel provides settingsAnchorLabel(state.settingsDestination, settings.provider)) { Column { SettingsSearch(state, vm); TextButton({ vm.settingsPage("main") }) { Text(stringResource(R.string.settings)) }; SyncScreen(state, vm) } }
        return
    }
    if(page == "main") { SettingsBrowse(state, vm); return }
    BackHandler { vm.settingsPage("main") }
    CompositionLocalProvider(LocalSettingsAnchorLabel provides settingsAnchorLabel(state.settingsDestination, settings.provider)) {
    Column(Modifier.widthIn(max = 720.dp).fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
        snapshot.appSettingsError?.let {
            Text(stringResource(R.string.app_settings_apply_failed), color = MaterialTheme.colorScheme.error)
            TextButton(vm::refresh) { Text(stringResource(R.string.retry)) }
        }
        SettingsSearch(state, vm)
        TextButton({ vm.settingsPage("main") }) { Text(stringResource(R.string.settings)) }
        if(page == "appearance") {
        SettingHeading(R.string.appearance)
        Appearance.entries.forEach { appearance -> ChoiceRow(stringResource(when(appearance) {
            Appearance.System -> R.string.system; Appearance.Light -> R.string.light; Appearance.Dark -> R.string.dark
        }), appearance == settings.appearance) { vm.settings { it.copy(appearance = appearance) } } }
        SettingSwitch(R.string.dynamic_color, settings.dynamicColor, Build.VERSION.SDK_INT >= 31) { enabled -> vm.settings { it.copy(dynamicColor = enabled) } }
        AccentSettings(settings, vm::settings)
        SettingSwitch(R.string.colorful_labels, settings.colorfulLabels) { enabled -> vm.settings { it.copy(colorfulLabels = enabled) } }
        Text(stringResource(R.string.colorful_labels_hint), style = MaterialTheme.typography.bodyMedium)
        if(Build.VERSION.SDK_INT >= 36) Text(stringResource(R.string.colorful_labels_high_contrast_hint), style = MaterialTheme.typography.bodyMedium)
        SettingSwitch(R.string.compact, settings.compact) { enabled -> vm.settings { it.copy(compact = enabled) } }
        TypographySettings(settings, vm::settings)
        }
        if(page == "integrations") { KeyboardModifierSettings(settings, vm::settings) }
        if(page == "tasks") {
        PlanningSettings(state, vm)
        SettingHeading(R.string.lists)
        SettingSwitch(R.string.show_day_period_tasks_in_today, preferences.showDayPeriodTasksInToday) { visible ->
            vm.preferences { it.copy(showDayPeriodTasksInToday = visible) }
        }
        SettingSwitch(R.string.dynamic_empty_messages, settings.dynamicEmptyMessages) { enabled -> vm.settings { it.copy(dynamicEmptyMessages = enabled) } }
        AccomplishmentsSetting(settings.accomplishments) { enabled -> vm.settings { it.copy(accomplishments = enabled) } }
        SettingSwitch(R.string.auto_archive, preferences.autoArchive) { enabled -> vm.preferences { it.copy(autoArchive = enabled) } }
        }
        if(page == "sounds") { CompletionSoundSettings(settings, vm::settings, vm::previewCompletionSound, vm::stopCompletionSound) }
        if(page == "integrations") {
        SettingHeading(R.string.system_search)
        SettingSwitch(R.string.system_search_enabled, settings.systemSearch,
            Build.VERSION.SDK_INT >= 31 && (!searchStatus.searchUpdating || settings.systemSearch)) { enabled ->
            if(enabled) confirmSearch = true
            else scope.launch { vm.platform.setSystemSearch(false); vm.refresh() }
        }
        Text(stringResource(R.string.system_search_hint), style = MaterialTheme.typography.bodyMedium)
        if(Build.VERSION.SDK_INT < 31) Text(stringResource(R.string.system_search_unavailable))
        if(searchStatus.searchUpdating) LinearProgressIndicator(Modifier.fillMaxWidth())
        if(searchStatus.searchError != null) {
            Text(stringResource(R.string.system_search_failed), color = MaterialTheme.colorScheme.error,
                modifier = Modifier.semantics { liveRegion = LiveRegionMode.Assertive })
            Row {
                TextButton(vm.platform::retrySystemSearch) { Text(stringResource(R.string.retry)) }
                TextButton({ searchDetails = !searchDetails }) { Text(stringResource(R.string.details)) }
            }
            if(searchDetails) Text(searchStatus.searchError!!, style = MaterialTheme.typography.bodySmall)
        } else if(searchStatus.searchUpdatedAt > 0) {
            if(!settings.systemSearch && searchStatus.searchCleared) Text(stringResource(R.string.system_search_removed))
            else Text(pluralStringResource(R.plurals.system_search_last_update, searchStatus.searchIndexed,
                Instant.ofEpochMilli(searchStatus.searchUpdatedAt).atZone(ZoneId.systemDefault()).format(DateTimeFormatter.ofLocalizedDateTime(FormatStyle.SHORT).withLocale(locale)),
                searchStatus.searchIndexed), style = MaterialTheme.typography.bodySmall)
        }
        }
        if(page == "notifications") {
        SettingHeading(R.string.notifications)
        SettingSwitch(R.string.enable_notifications, settings.notifications) { enabled ->
            if(enabled && Build.VERSION.SDK_INT >= 33 && context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED) {
                notifications.launch(Manifest.permission.POST_NOTIFICATIONS)
            } else vm.settings { it.copy(notifications = enabled) }
        }
        Text(stringResource(R.string.notification_hint), style = MaterialTheme.typography.bodyMedium)
        if(settings.notifications && (!androidx.core.app.NotificationManagerCompat.from(context).areNotificationsEnabled() ||
            (Build.VERSION.SDK_INT >= 33 && context.checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED))) {
            Text(stringResource(R.string.notification_denied), color = MaterialTheme.colorScheme.error)
            TextButton({ context.startActivity(Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, context.packageName)) }) { Text(stringResource(R.string.settings)) }
        }
        if(Build.VERSION.SDK_INT >= 31) SettingAnchor(R.string.exact_alarms) { TextButton({
            context.startActivity(Intent(Settings.ACTION_REQUEST_SCHEDULE_EXACT_ALARM, Uri.parse("package:${context.packageName}")))
        }) { Text(stringResource(R.string.exact_alarms)) } }
        if(Build.VERSION.SDK_INT >= 31 && !context.getSystemService(android.app.AlarmManager::class.java).canScheduleExactAlarms())
            Text(stringResource(R.string.exact_hint), style = MaterialTheme.typography.bodyMedium)
        MorningSummarySettings(snapshot, vm)
        SettingHeading(R.string.notification_badges)
        SettingSwitch(R.string.badge_task_reminders, settings.badgeTaskReminders) { enabled ->
            vm.settings { it.copy(badgeTaskReminders = enabled) }
        }
        SettingSwitch(R.string.badge_morning_summary, settings.badgeMorningSummary) { enabled ->
            vm.settings { it.copy(badgeMorningSummary = enabled) }
        }
        Text(stringResource(R.string.notification_badges_hint), style = MaterialTheme.typography.bodyMedium)
        TaskCountSettings(state, vm)
        }
        if(page == "data") {
        AutomationSettings()
        SettingHeading(R.string.backups)
        if(state.importPreparing) {
            Text(stringResource(R.string.backup_reading), modifier = Modifier.semantics { liveRegion = LiveRegionMode.Polite })
            LinearProgressIndicator(Modifier.fillMaxWidth())
            TextButton(vm::cancelImport, enabled = !state.restoring) { Text(stringResource(R.string.cancel)) }
        }
        TransferCheck(R.string.include_app_settings, includeSettings, !state.busy) { includeSettings = it }
        SettingAnchor(R.string.export_backup) { OutlinedButton({ export.launch("momentum-backup.json") }, Modifier.fillMaxWidth(), enabled = !state.busy && !state.exportingBackup) { Text(stringResource(R.string.export_backup)) } }
        SettingAnchor(R.string.import_backup) { OutlinedButton({ restore.launch(arrayOf("application/json", "text/plain")) }, Modifier.fillMaxWidth(), enabled = state.editor == null && !state.restoring) { Text(stringResource(R.string.import_backup)) } }
        if(snapshot.hasBackupRecovery) OutlinedButton(
            onClick = { confirmRecovery = true },
            modifier = Modifier.fillMaxWidth(),
            enabled = canRestore && !state.importPreparing && !state.importReady,
        ) { Text(stringResource(R.string.restore_recovery)) }
        if(state.restoring && !state.importReady) LinearProgressIndicator(Modifier.fillMaxWidth())
        Text(stringResource(R.string.app_settings_scope), style = MaterialTheme.typography.bodyMedium)
        SettingAnchor(R.string.export_app_settings) { OutlinedButton({ settingsExport.launch("momentum-settings.json") }, Modifier.fillMaxWidth(), enabled = !state.busy && !state.exportingBackup) { Text(stringResource(R.string.export_app_settings)) } }
        SettingAnchor(R.string.import_app_settings) { OutlinedButton({ settingsImport.launch(arrayOf("application/json", "text/plain")) }, Modifier.fillMaxWidth(), enabled = !state.busy && !state.importPreparing) { Text(stringResource(R.string.import_app_settings)) } }
        SettingHeading(R.string.local_reset_heading)
        Text(stringResource(R.string.local_reset_overview), style = MaterialTheme.typography.bodyMedium)
        if (draftBlocksRestore) Text(stringResource(R.string.local_reset_draft_blocked), style = MaterialTheme.typography.bodyMedium)
        LocalReset.entries.forEach { action ->
            SettingAnchor(action.title) {
                OutlinedButton(
                    onClick = { localReset = action },
                    modifier = Modifier.fillMaxWidth(),
                    enabled = canReset,
                    colors = if (action.eraseTasks) ButtonDefaults.outlinedButtonColors(contentColor = MaterialTheme.colorScheme.error)
                        else ButtonDefaults.outlinedButtonColors(),
                ) { Text(stringResource(action.title)) }
            }
        }
        }
        if(page == "about") { AboutMomentum() }
        Spacer(Modifier.height(32.dp))
    }
    }
    if(confirmSearch) AlertDialog(onDismissRequest = { confirmSearch = false },
        title = { Text(stringResource(R.string.system_search_confirm_title)) },
        text = { Text(stringResource(R.string.system_search_confirm_hint)) },
        confirmButton = { TextButton({ confirmSearch = false; scope.launch { vm.platform.setSystemSearch(true); vm.refresh() } }) {
            Text(stringResource(R.string.system_search_confirm))
        } }, dismissButton = { TextButton({ confirmSearch = false }) { Text(stringResource(R.string.cancel)) } })
    if(page == "data" && confirmRecovery) AlertDialog(
        onDismissRequest = { confirmRecovery = false },
        title = { Text(stringResource(R.string.restore_recovery_title)) },
        text = { Text(stringResource(R.string.restore_recovery_hint)) },
        confirmButton = { TextButton({
            confirmRecovery = false
            vm.restoreRecoveryCopy()
        }, enabled = canRestore) { Text(stringResource(R.string.restore_recovery)) } },
        dismissButton = { TextButton({ confirmRecovery = false }) { Text(stringResource(R.string.cancel)) } },
    )
    if (page == "data") localReset?.let { action ->
        AlertDialog(
            onDismissRequest = { localReset = null },
            title = { Text(stringResource(action.title)) },
            text = { Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(stringResource(action.detail))
                Text(stringResource(R.string.local_reset_scope))
            } },
            confirmButton = {
                TextButton(
                    onClick = { localReset = null; vm.resetOnThisDevice(action.eraseTasks, action.resetSettings) },
                    enabled = canReset,
                    colors = if (action.eraseTasks) ButtonDefaults.textButtonColors(contentColor = MaterialTheme.colorScheme.error)
                        else ButtonDefaults.textButtonColors(),
                ) { Text(stringResource(if (action.eraseTasks) R.string.local_reset_confirm else R.string.local_reset_settings_confirm)) }
            },
            dismissButton = { TextButton({ localReset = null }) { Text(stringResource(R.string.cancel)) } },
        )
    }
    if(state.importReady) AlertDialog(onDismissRequest = vm::cancelImport, title = { Text(stringResource(R.string.restore_title)) },
        text = { Column { Text(stringResource(if(draftBlocksRestore) R.string.draft_restore_hint else R.string.restore_hint)); TransferCheck(R.string.restore_app_settings, restoreSettings, !state.restoring) { restoreSettings = it }; if(state.restoring) LinearProgressIndicator(Modifier.fillMaxWidth().padding(top = 12.dp)) } },
        confirmButton = { TextButton({ vm.restore(restoreSettings) }, enabled = canRestore) { Text(stringResource(R.string.restore)) } },
        dismissButton = { TextButton(vm::cancelImport, enabled = !state.restoring) { Text(stringResource(R.string.cancel)) } })
}

@Composable fun SettingHeading(label: Int) = SettingAnchor(label) { Text(stringResource(label), Modifier.padding(top = 16.dp).semantics { heading() }, style = MaterialTheme.typography.titleMedium) }
@Composable fun SettingSwitch(label: Int, checked: Boolean, enabled: Boolean = true, change: (Boolean) -> Unit) {
    val title = stringResource(label)
    SettingAnchor(label) { ListItem(headlineContent = { Text(title) }, trailingContent = {
        Switch(checked, change, enabled = enabled, modifier = Modifier.sizeIn(minHeight = 48.dp).semantics { contentDescription = title })
    }) }
}

@Composable internal fun TransferCheck(label: Int, checked: Boolean, enabled: Boolean = true, change: (Boolean) -> Unit) {
    val title = stringResource(label)
    ListItem(headlineContent = { Text(title) }, leadingContent = {
        Checkbox(checked, change, enabled = enabled, modifier = Modifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp).semantics { contentDescription = title })
    })
}
