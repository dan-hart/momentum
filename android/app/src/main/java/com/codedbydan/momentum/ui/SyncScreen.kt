// SPDX-License-Identifier: GPL-3.0-or-later
package com.codedbydan.momentum.ui

import com.codedbydan.momentum.R

import android.content.pm.PackageManager
import android.os.Build
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalLocale
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.codedbydan.momentum.*
import com.codedbydan.momentum.core.NextcloudSettings
import com.codedbydan.momentum.core.SyncFailureKind
import com.codedbydan.momentum.data.SyncProvider
import kotlinx.coroutines.launch
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle

@Composable fun SyncScreen(state: UiState, vm: MomentumViewModel) {
    val settings = state.snapshot?.settings ?: return
    val context = LocalContext.current
    val locale = LocalLocale.current.platformLocale
    val platform = vm.platform
    val status by platform.state.collectAsStateWithLifecycle()
    val scope = rememberCoroutineScope()
    var server by remember { mutableStateOf("") }
    var user by remember { mutableStateOf("") }
    var password by remember { mutableStateOf("") }
    var folder by remember { mutableStateOf("momentum") }
    var encryption by remember { mutableStateOf("") }
    var compress by remember { mutableStateOf(true) }
    var address by remember { mutableStateOf("") }
    var code by remember { mutableStateOf("") }
    var detail by remember { mutableStateOf(false) }
    var providerMenu by remember { mutableStateOf(false) }
    var pendingProvider by remember { mutableStateOf<SyncProvider?>(null) }
    var localError by remember { mutableStateOf(false) }
    var unlink by remember { mutableStateOf<String?>(null) }
    var discovery by remember { mutableStateOf(false) }
    var replace by remember { mutableStateOf(false) }
    var upgrade by remember { mutableStateOf(false) }
    var upgradeIdentity by remember { mutableStateOf("") }
    var storedConnection by remember { mutableStateOf<NextcloudSettings?>(null) }
    var migrationSource by remember { mutableStateOf<NextcloudSettings?>(null) }
    var migrationError by remember { mutableStateOf(false) }
    val permission = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { allowed ->
        val requested = pendingProvider; pendingProvider = null
        localError = !allowed
        if(allowed) scope.launch {
            if(requested != null) platform.selectProvider(requested)
            platform.foreground(true); vm.refresh()
        }
    }
    LaunchedEffect(Unit) {
        platform.connection()?.let { storedConnection = it; server = it.serverUrl; user = it.userName; password = it.password; folder = it.folder; compress = it.compress; encryption = it.encryptionPassword.orEmpty() }
    }
    val sameSavedTarget = storedConnection?.let {
        com.codedbydan.momentum.core.nextcloudConnectionIdentity(server, user, folder) ==
            com.codedbydan.momentum.core.nextcloudConnectionIdentity(it.serverUrl, it.userName, it.folder)
    } == true
    val optimized = sameSavedTarget && storedConnection?.optimized == true
    val draft = NextcloudSettings(server.trim(), user.trim(), password, folder.trim(), compress, encryption.takeIf { it.isNotEmpty() }, optimized)
    val matchesSaved = savedConnectionMatchesDraft(storedConnection, draft)
    val unsavedChanges = !matchesSaved && (storedConnection != null || server.isNotEmpty() || user.isNotEmpty() || password.isNotEmpty() || folder != "momentum" || encryption.isNotEmpty() || !compress)
    var advancedExpanded by rememberSaveable { mutableStateOf(false) }
    val information = status.information?.takeUnless {
        settings.provider == SyncProvider.Nextcloud && !matchesSaved &&
            it in listOf(R.string.connection_ok, R.string.connection_saved)
    }
    val advancedFailure = migrationError || status.failureKind == SyncFailureKind.ENCRYPTION_PASSWORD_MISSING ||
        status.failureKind == SyncFailureKind.ENCRYPTION_PASSWORD_WRONG
    LaunchedEffect(state.settingsDestination, status.migratingFolder, advancedFailure) {
        if (revealAdvancedNextcloud(state.settingsDestination, status.migratingFolder, advancedFailure)) advancedExpanded = true
    }
    DisposableEffect(Unit) { onDispose { platform.pairing(false); platform.cancelFolderMigration() } }
    Column(Modifier.widthIn(max = 720.dp).fillMaxSize().verticalScroll(rememberScrollState()).padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        if((state.settingsDestination in listOf("sync.nextcloud", "sync.automatic", "sync.background", "sync.compression", "sync.folder-copy") && settings.provider != SyncProvider.Nextcloud) ||
            (state.settingsDestination in listOf("sync.libresync", "sync.devices") && settings.provider != SyncProvider.LibreSync)) Text(stringResource(R.string.inactive_provider_hint))
        if(localError) Text(stringResource(R.string.local_network_denied), color = MaterialTheme.colorScheme.error)
        if(status.statusPersistenceError != null) {
            Text(stringResource(R.string.sync_status_save_failed), color = MaterialTheme.colorScheme.error)
            OutlinedButton(platform::retryStatusPersistence) { Text(stringResource(R.string.sync_status_save_retry)) }
        }
        SettingHeading(R.string.provider)
        Box(Modifier.fillMaxWidth()) {
            OutlinedButton(
                onClick = { providerMenu = true },
                enabled = !status.syncing && !status.migratingFolder,
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(stringResource(settings.provider.displayName), Modifier.weight(1f))
                Icon(Icons.Default.ArrowDropDown, contentDescription = null)
            }
            DropdownMenu(expanded = providerMenu, onDismissRequest = { providerMenu = false }) {
                SyncProvider.entries.forEach { provider ->
                    DropdownMenuItem(
                        text = {
                            Column {
                                Text(stringResource(provider.displayName))
                                Text(stringResource(provider.description), style = MaterialTheme.typography.bodySmall)
                            }
                        },
                        leadingIcon = { RadioButton(selected = settings.provider == provider, onClick = null) },
                        onClick = {
                            providerMenu = false
                            if (provider != settings.provider) {
                                val permissionName = "android.permission.ACCESS_LOCAL_NETWORK"
                                if (provider == SyncProvider.LibreSync && Build.VERSION.SDK_INT >= 37 &&
                                    context.checkSelfPermission(permissionName) != PackageManager.PERMISSION_GRANTED) {
                                    pendingProvider = provider
                                    permission.launch(permissionName)
                                } else scope.launch { platform.selectProvider(provider); vm.refresh() }
                            }
                        },
                    )
                }
            }
        }
        if (settings.provider == SyncProvider.Off) {
            Text(stringResource(R.string.sync_off_explanation))
        } else if (status.error != null) {
            Text(stringResource(syncRemedy(status.failureKind)), color = MaterialTheme.colorScheme.error)
            TextButton({ detail = !detail }) { Text(stringResource(R.string.details)) }
            if (detail) Text(status.errorDetails ?: status.error.orEmpty(), style = MaterialTheme.typography.bodySmall)
            if (settings.provider == SyncProvider.Nextcloud && status.failureKind == SyncFailureKind.REMOTE_FILE_DAMAGED) {
                OutlinedButton({ replace = true }, enabled = !status.syncing && !status.migratingFolder) {
                    Text(stringResource(R.string.replace_server))
                }
            }
        }
        if(settings.provider == SyncProvider.Nextcloud) {
            SettingHeading(R.string.nextcloud)
            Text(stringResource(R.string.nextcloud_setup_hint), style = MaterialTheme.typography.bodyMedium)
            OutlinedTextField(server, { server = it }, label = { Text(stringResource(R.string.server)) }, modifier = Modifier.fillMaxWidth(), singleLine = true,
                placeholder = { Text("https://cloud.example.com") },
                supportingText = { Text(stringResource(R.string.nextcloud_server_hint)) },
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, autoCorrectEnabled = false))
            OutlinedTextField(user, { user = it }, label = { Text(stringResource(R.string.username)) }, modifier = Modifier.fillMaxWidth(), singleLine = true)
            OutlinedTextField(password, { password = it }, label = { Text(stringResource(R.string.password)) }, modifier = Modifier.fillMaxWidth(), visualTransformation = PasswordVisualTransformation(), singleLine = true,
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false))
            Text(stringResource(R.string.nextcloud_app_password_hint), style = MaterialTheme.typography.bodySmall)
            if(unsavedChanges) Text(stringResource(R.string.sync_unsaved_connection), color = MaterialTheme.colorScheme.primary)
            TextButton({ advancedExpanded = !advancedExpanded }, enabled = !status.migratingFolder && !advancedFailure) {
                Text(stringResource(if(advancedExpanded) R.string.nextcloud_advanced_hide else R.string.nextcloud_advanced_show))
            }
            if(advancedExpanded) {
                OutlinedTextField(folder, { folder = it }, label = { Text(stringResource(R.string.folder)) }, modifier = Modifier.fillMaxWidth(), singleLine = true)
                Text(stringResource(R.string.nextcloud_folder_hint), style = MaterialTheme.typography.bodySmall)
                OutlinedTextField(encryption, { encryption = it }, label = { Text(stringResource(R.string.encryption_password)) }, modifier = Modifier.fillMaxWidth(), visualTransformation = PasswordVisualTransformation(), singleLine = true,
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false))
                SettingSwitch(R.string.compress, compress) { compress = it }
                if (optimized) Text(stringResource(R.string.optimized_sync_enabled))
                else OutlinedButton({ upgradeIdentity = com.codedbydan.momentum.core.nextcloudConnectionIdentity(server, user, folder); upgrade = true }, enabled = matchesSaved && !status.syncing && !status.migratingFolder) {
                    Text(stringResource(R.string.optimized_sync_upgrade))
                }
                Text(stringResource(R.string.optimized_sync_hint), style = MaterialTheme.typography.bodySmall)

                if(state.settingsDestination == "sync.folder-copy") {
                    SettingHeading(R.string.folder_migration_action)
                    if(storedConnection?.folder == null || storedConnection?.folder == "momentum") Text(stringResource(R.string.folder_copy_unavailable))
                }
                if(storedConnection?.folder != null && storedConnection?.folder != "momentum") OutlinedButton({ migrationSource = storedConnection },
                    Modifier.fillMaxWidth(), enabled = matchesSaved && !status.syncing && !status.migratingFolder) { Text(stringResource(R.string.folder_migration_action)) }
                if(status.migratingFolder) {
                    Text(stringResource(R.string.folder_migration_progress))
                    LinearProgressIndicator(Modifier.fillMaxWidth())
                    TextButton(platform::cancelFolderMigration) { Text(stringResource(R.string.cancel)) }
                }
                if(migrationError) Text(stringResource(R.string.folder_migration_failed), color = MaterialTheme.colorScheme.error)
            }
            OutlinedButton({ scope.launch { platform.saveConnection(draft); storedConnection = platform.connection(); vm.refresh() } },
                Modifier.fillMaxWidth(), enabled = !status.syncing && !status.migratingFolder && server.isNotBlank() && user.isNotBlank() && password.isNotEmpty() && folder.isNotBlank()) { Text(stringResource(R.string.save_connection)) }
            OutlinedButton({ platform.syncNow(test = true) }, Modifier.fillMaxWidth(), enabled = matchesSaved && !status.syncing && !status.migratingFolder) { Text(stringResource(R.string.test_connection)) }
            Text(stringResource(R.string.nextcloud_test_saved_hint), style = MaterialTheme.typography.bodySmall)
            information?.let { Text(stringResource(it)) }
        }
        if (settings.provider != SyncProvider.Off) {
            SettingHeading(R.string.sync_status_heading)
            if (status.syncing) LinearProgressIndicator(Modifier.fillMaxWidth())
            if (settings.provider == SyncProvider.LibreSync) information?.let { Text(stringResource(it)) }
            val sync = state.snapshot.sync
            val last = if (settings.provider == SyncProvider.Nextcloud) sync.lastNextcloudMs else sync.lastNearbyMs
            Text(if (last == 0uL) stringResource(R.string.sync_never) else stringResource(R.string.last_sync,
                Instant.ofEpochMilli(last.toLong()).atZone(ZoneId.systemDefault()).format(DateTimeFormatter.ofLocalizedDateTime(FormatStyle.SHORT).withLocale(locale))))
            if(settings.provider == SyncProvider.Nextcloud) {
                Text(stringResource(R.string.waiting_to_sync, sync.pendingOps.toLong()),
                    modifier = Modifier.testTag("pending-sync-changes"))
                if(sync.pendingOps > 0u) Text(stringResource(R.string.waiting_changes_saved),
                    style = MaterialTheme.typography.bodySmall)
            } else {
                if (sync.linkedDevices > 0u && status.nearbyWaitingSince?.let { last <= it } == true && !status.syncing && status.error == null) {
                    Text(stringResource(R.string.nearby_waiting_for_peer))
                }
                Text(stringResource(R.string.nearby_waiting_hint), style = MaterialTheme.typography.bodySmall)
            }
            Button(
                onClick = { platform.syncNow(); vm.refresh() },
                enabled = !status.syncing && !status.migratingFolder && (settings.provider != SyncProvider.Nextcloud || matchesSaved),
                modifier = Modifier.fillMaxWidth(),
            ) { Text(stringResource(R.string.sync_now)) }
        }
        if (settings.provider == SyncProvider.Nextcloud) {
            SettingHeading(R.string.sync_timing_heading)
            Text(stringResource(R.string.sync_timing_hint), style = MaterialTheme.typography.bodySmall)
            SettingSwitch(R.string.automatic_sync, settings.automaticSync) { enabled -> vm.settings { it.copy(automaticSync = enabled) } }
            SettingSwitch(R.string.background_sync, settings.backgroundSync) { enabled -> vm.settings { it.copy(backgroundSync = enabled) } }
            if(Build.VERSION.SDK_INT >= 37) OutlinedButton({ permission.launch("android.permission.ACCESS_LOCAL_NETWORK") }, Modifier.fillMaxWidth()) { Text(stringResource(R.string.allow_local_network)) }
        }
        if(settings.provider == SyncProvider.LibreSync) {
            SettingHeading(R.string.libresync)
            Text(stringResource(R.string.nearby_foreground), style = MaterialTheme.typography.bodyMedium)
            SettingSwitch(R.string.prefer_tailscale, status.preferTailscale) { enabled ->
                scope.launch { platform.preferTailscale(enabled) }
            }
            Text(stringResource(R.string.tailscale_hint), style = MaterialTheme.typography.bodySmall)
            var manual by remember { mutableStateOf(false) }
            var selectedName by remember { mutableStateOf("") }
            LaunchedEffect(status.pairingCode) {
                if (status.pairingCode != null) {
                    kotlinx.coroutines.delay(300_000)
                    platform.pairing(false)
                }
                discovery = false
                address = ""
                code = ""
                manual = false
                selectedName = ""
            }
            if (Build.VERSION.SDK_INT >= 37 && context.checkSelfPermission("android.permission.ACCESS_LOCAL_NETWORK") != PackageManager.PERMISSION_GRANTED) {
                OutlinedButton({ permission.launch("android.permission.ACCESS_LOCAL_NETWORK") }, Modifier.fillMaxWidth()) { Text(stringResource(R.string.allow_local_network)) }
            } else Button({
                discovery = !discovery
                platform.pairing(discovery)
            }, Modifier.fillMaxWidth()) { Text(stringResource(if(discovery) R.string.close else R.string.nearby)) }
            status.pairingCode?.let { ownCode ->
                Text(stringResource(R.string.pairing_code, ownCode.chunked(3).joinToString(" ")), style = MaterialTheme.typography.titleLarge)
                Text(stringResource(R.string.pair_hint))
                if (status.discovered.isEmpty()) Text(stringResource(R.string.pair_search))
                status.discovered.forEach { device ->
                    OutlinedButton({
                        manual = false
                        address = device.address.orEmpty()
                        selectedName = device.name
                        code = ""
                    }, Modifier.fillMaxWidth(), enabled = device.address != null) { Text(device.name) }
                }
                TextButton({ manual = !manual; address = ""; code = ""; selectedName = "" }) { Text(stringResource(R.string.pair_manual)) }
                if (manual) {
                    Text(stringResource(R.string.pair_address_hint))
                    status.nearbyAddresses.forEach { Text(it, style = MaterialTheme.typography.bodyLarge) }
                    OutlinedTextField(address, { address = it }, label = { Text(stringResource(R.string.device_address)) },
                        singleLine = true, modifier = Modifier.fillMaxWidth())
                } else if (selectedName.isNotEmpty()) Text(stringResource(R.string.pair_with, selectedName))
                if (manual || address.isNotEmpty()) {
                    OutlinedTextField(code, { code = it.filterNot(Char::isWhitespace) },
                        label = { Text(stringResource(R.string.pair_code)) }, singleLine = true,
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        modifier = Modifier.fillMaxWidth())
                    Button({ scope.launch { platform.link(address.trim(), code); vm.refresh() } },
                        enabled = address.isNotBlank() && code.matches(Regex("[0-9]{6}")),
                        modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.link)) }
                }
            }
            if (status.devices.isNotEmpty()) SettingHeading(R.string.pair_linked)
            status.devices.forEach { device -> key(device.deviceId) {
                var editing by remember { mutableStateOf(false) }
                ListItem(headlineContent = { Text(device.name) }, supportingContent = {
                    Column {
                        device.lastSyncIp?.let { Text(stringResource(R.string.last_sync_ip, it)) }
                        TextButton({ editing = true }) { Text(stringResource(R.string.edit_device)) }
                    }
                }, trailingContent = {
                    TextButton({ unlink = device.deviceId }) { Text(stringResource(R.string.unlink)) }
                })
                if (editing) {
                    var name by remember { mutableStateOf(device.name) }
                    var ip by remember { mutableStateOf(device.manualAddress.orEmpty()) }
                    var failed by remember { mutableStateOf(false) }
                    AlertDialog(onDismissRequest = { editing = false },
                        title = { Text(stringResource(R.string.edit_device)) },
                        text = { Column(Modifier.verticalScroll(rememberScrollState())) {
                            OutlinedTextField(name, { name = it }, singleLine = true,
                                label = { Text(stringResource(R.string.local_name)) })
                            OutlinedTextField(ip, { ip = it }, singleLine = true,
                                label = { Text(stringResource(R.string.manual_ip)) })
                            device.address?.let { Text(stringResource(R.string.saved_address, it)) }
                            Text(stringResource(R.string.manual_hint))
                            if (failed) Text(stringResource(R.string.edit_peer_error), color = MaterialTheme.colorScheme.error)
                        } },
                        confirmButton = { TextButton({ scope.launch {
                            try {
                                platform.editPeer(device.deviceId, name, ip)
                                editing = false
                            } catch (cancel: kotlinx.coroutines.CancellationException) {
                                throw cancel
                            } catch (_: Exception) { failed = true }
                        } }) { Text(stringResource(R.string.save)) } },
                        dismissButton = { TextButton({ editing = false }) { Text(stringResource(R.string.cancel)) } })
                }
            } }
        }
        AppSettingsSync(state, vm)
        Spacer(Modifier.height(24.dp))
    }
    migrationSource?.let { source -> AlertDialog(onDismissRequest = { migrationSource = null },
        title = { Text(stringResource(R.string.folder_migration_action)) },
        text = { Text(stringResource(R.string.folder_migration_hint, source.folder)) },
        confirmButton = { TextButton({ migrationSource = null; migrationError = false
            scope.launch {
                try { val result = platform.migrateConnection(source); folder = result.targetFolder; storedConnection = platform.connection(); vm.refresh() }
                catch(error: Exception) { migrationError = true; vm.refresh() }
            }
        }) { Text(stringResource(R.string.folder_migration_confirm)) } },
        dismissButton = { TextButton({ migrationSource = null }) { Text(stringResource(R.string.cancel)) } }) }
    unlink?.let { id -> AlertDialog(onDismissRequest = { unlink = null }, title = { Text(stringResource(R.string.unlink)) },
        text = { Text(stringResource(R.string.unlink_hint)) }, confirmButton = { TextButton({ scope.launch { platform.unlink(id); vm.refresh() }; unlink = null }) { Text(stringResource(R.string.unlink)) } },
        dismissButton = { TextButton({ unlink = null }) { Text(stringResource(R.string.cancel)) } }) }
    if(upgrade) AlertDialog(onDismissRequest = { upgrade = false },
        title = { Text(stringResource(R.string.optimized_sync_title)) },
        text = { Text(stringResource(R.string.optimized_sync_hint)) },
        confirmButton = { TextButton({
            upgrade = false
            val connection = storedConnection
            if(connection != null && matchesSaved && com.codedbydan.momentum.core.nextcloudConnectionIdentity(connection.serverUrl, connection.userName, connection.folder) == upgradeIdentity && !status.syncing && !status.migratingFolder) scope.launch {
                platform.saveConnection(connection.copy(optimized = true))
                storedConnection = platform.connection()
                if(storedConnection?.optimized == true) platform.syncNow()
                vm.refresh()
            }
        }) { Text(stringResource(R.string.upgrade)) } },
        dismissButton = { TextButton({ upgrade = false }) { Text(stringResource(R.string.cancel)) } })
    if(replace) AlertDialog(onDismissRequest = { replace = false }, title = { Text(stringResource(R.string.replace_server_title)) },
        text = { Text(stringResource(R.string.replace_server_hint)) },
        confirmButton = { TextButton({ platform.replaceServerCopy(); replace = false }, enabled = !status.syncing && status.failureKind == SyncFailureKind.REMOTE_FILE_DAMAGED) { Text(stringResource(R.string.replace_server_confirm)) } },
        dismissButton = { TextButton({ replace = false }) { Text(stringResource(R.string.cancel)) } })
}

private val SyncProvider.displayName: Int
    get() = when (this) {
        SyncProvider.Off -> R.string.off
        SyncProvider.Nextcloud -> R.string.nextcloud
        SyncProvider.LibreSync -> R.string.libresync
    }

private val SyncProvider.description: Int
    get() = when (this) {
        SyncProvider.Off -> R.string.sync_provider_off_description
        SyncProvider.Nextcloud -> R.string.sync_provider_nextcloud_description
        SyncProvider.LibreSync -> R.string.sync_provider_libresync_description
    }

private fun syncRemedy(kind: SyncFailureKind?): Int = when(kind) {
    SyncFailureKind.UNREACHABLE -> R.string.sync_unreachable
    SyncFailureKind.UNAUTHORIZED -> R.string.sync_unauthorized
    SyncFailureKind.SERVER_ERROR -> R.string.sync_server_error
    SyncFailureKind.TIMED_OUT -> R.string.sync_timed_out
    SyncFailureKind.ENCRYPTION_PASSWORD_MISSING -> R.string.sync_encryption_missing
    SyncFailureKind.ENCRYPTION_PASSWORD_WRONG -> R.string.sync_encryption_wrong
    SyncFailureKind.REMOTE_FILE_DAMAGED -> R.string.sync_damaged
    SyncFailureKind.INCOMPATIBLE -> R.string.sync_incompatible
    SyncFailureKind.NOTHING_TO_START_FROM -> R.string.sync_empty
    SyncFailureKind.CONFLICT -> R.string.sync_conflict
    SyncFailureKind.CANCELLED -> R.string.sync_cancelled
    SyncFailureKind.UPLOAD_INCOMPLETE -> R.string.sync_upload_incomplete
    SyncFailureKind.OTHER, null -> R.string.sync_failed
}
