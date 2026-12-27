// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
use crate::portable::{apply_preferences, Document, PortableState};
use crate::{CoreError, Engine, Message, Outcome};
use momentum_model::{new_id, now_ms, AppData};
use momentum_oplog::Action;
use momentum_store::{Pending, Store};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize)]
struct Recovery<T> {
    data: T,
    pending: Vec<Action>,
}

fn invalid_backup(_: serde_json::Error) -> CoreError {
    CoreError::Invalid {
        message: "Invalid backup or recovery data".into(),
    }
}

fn backup_notice(message: Message, changed: bool) -> Outcome {
    Outcome {
        message: Some(message),
        changed,
        ..Outcome::none()
    }
}

#[cfg_attr(feature = "ffi", uniffi::export)]
impl Engine {
    /// Replace local tasks from a backup after journaling a private, verified copy.
    pub fn import_backup(&self, path: String) -> Result<Outcome, CoreError> {
        self.import_backup_with_settings(path, false)
    }

    pub fn import_backup_with_settings(&self, path: String, restore_settings: bool) -> Result<Outcome, CoreError> {
        let backup: Value = serde_json::from_slice(&fs::read(path)?).map_err(invalid_backup)?;
        let settings = if restore_settings {
            backup
                .get("momentumSettings")
                .map(|v| Document::parse(&v.to_string()))
                .transpose()?
        } else {
            None
        };
        let data = AppData::from_backup(backup).map_err(invalid_backup)?;
        self.replace_from_backup(move |_| Ok((data, Vec::new())), settings)?;
        Ok(backup_notice(Message::BackupImported, true))
    }

    pub fn has_backup_recovery(&self) -> bool {
        self.lock().store.has_backup_recovery()
    }

    /// Restore tasks and requeue unsynced actions from the latest private recovery copy.
    pub fn restore_backup_recovery(&self) -> Result<Outcome, CoreError> {
        self.replace_from_backup(
            |store| {
                let bytes = store.read_backup_recovery()?.ok_or_else(|| CoreError::Invalid {
                    message: "No backup recovery copy is available".into(),
                })?;
                let image: Recovery<Value> = serde_json::from_slice(&bytes).map_err(invalid_backup)?;
                let data = AppData::from_snapshot(image.data).map_err(invalid_backup)?;
                Ok((data, image.pending))
            },
            None,
        )?;
        Ok(backup_notice(Message::BackupRecoveryRestored, true))
    }

    /// Reset only this device. The caller must first persist its provider choice
    /// as Off and drain scheduled or in-flight work. No sync mutations are queued.
    pub fn reset_local_data(&self, erase_tasks: bool, reset_settings: bool) -> Result<(), CoreError> {
        if !erase_tasks && !reset_settings {
            return Err(CoreError::Invalid {
                message: "Choose what to reset".into(),
            });
        }
        #[cfg(feature = "p2p")]
        let mut nearby = self.p2p.lock().unwrap_or_else(|e| e.into_inner());
        if self.is_syncing() {
            return Err(CoreError::Busy);
        }
        #[cfg(feature = "p2p")]
        self.stop_p2p_locked(&mut nearby);
        self.stop_nextcloud_push();
        let mut g = self.lock();
        if self.is_syncing() {
            return Err(CoreError::Busy);
        }

        let mut store = g.store.clone();
        store.meta.p2p_restore_epoch = store.meta.p2p_restore_epoch.wrapping_add(1);
        store.meta.p2p_applied_ops.clear();
        store.meta.p2p_bootstrapped = false;
        store.meta.last_nearby_ms = 0;
        store.meta.last_nextcloud_ms = 0;
        store.meta.last_sync_version = 0;
        store.meta.last_etag = None;
        store.meta.nextcloud_optimized_cursors.clear();
        store.meta.last_summary_day.clear();

        let portable = reset_settings.then(|| PortableState {
            revision: g.portable.revision.saturating_add(1),
            ..PortableState::default()
        });
        let portable_bytes = portable.as_ref().map(PortableState::bytes).transpose()?;
        momentum_sync::clear_validated_baseline(store.dir())?;
        clear_local_transport_files(store.dir(), reset_settings)?;
        if erase_tasks {
            for path in automatic_backups(store.dir())? {
                fs::remove_file(path)?;
            }
            store.state = AppData::fresh();
            store.pending.clear();
            store.save_without_backup_recovery(portable_bytes.as_deref())?;
            g.undo.clear();
        } else if let Some(bytes) = &portable_bytes {
            store.save_with_portable(bytes)?;
        }

        g.store = store;
        if let Some(portable) = portable {
            g.portable = portable;
            g.prefs = Default::default();
            g.notification_badges = Default::default();
            *self.settings_error.lock().unwrap_or_else(|error| error.into_inner()) = None;
        }
        g.sync_generation = g.sync_generation.wrapping_add(1);
        self.clear_nextcloud_caches();
        g.invalidate();
        Ok(())
    }

    pub fn export_backup(&self, path: String) -> Result<Outcome, CoreError> {
        self.export_backup_with_settings(path, false)
    }

    pub fn export_backup_with_settings(&self, path: String, include_settings: bool) -> Result<Outcome, CoreError> {
        let path = Path::new(&path);
        let body = {
            let g = self.lock();
            if g.store.protects_backup_destination(path)? {
                return Err(CoreError::Invalid {
                    message: "Choose a destination outside the live task store".into(),
                });
            }
            let mut data = json!({"data": g.store.state, "timestamp": now_ms(), "crossModelVersion": 4.5});
            if include_settings {
                data["momentumSettings"] = json!(g.portable.payload.document());
            }
            serde_json::to_vec_pretty(&data).map_err(invalid_backup)?
        };
        let verification = write_backup(path, &body)?;
        Ok(backup_notice(verification, false))
    }
}

impl Engine {
    fn replace_from_backup(
        &self,
        load: impl FnOnce(&Store) -> Result<(AppData, Vec<Action>), CoreError>,
        settings: Option<Document>,
    ) -> Result<(), CoreError> {
        // Hold provider admission through the replacement journal commit. A stopped
        // runtime may have queued events, so the new epoch rejects those events.
        #[cfg(feature = "p2p")]
        let mut nearby = self.p2p.lock().unwrap_or_else(|e| e.into_inner());
        #[cfg(feature = "p2p")]
        self.stop_p2p_locked(&mut nearby);
        let mut g = self.lock();
        let (data, pending) = load(&g.store)?;
        let recovery = serde_json::to_vec(&Recovery {
            data: &g.store.state,
            pending: g.store.pending.iter().map(|pending| pending.action.clone()).collect(),
        })
        .map_err(invalid_backup)?;

        let mut store = g.store.clone();
        store.state = data;
        // A provider can publish our clock while the imported image is live. Queue
        // the original edits with new operations that follow the current clock.
        store.pending = pending
            .into_iter()
            .map(|action| {
                let op = action.to_op(&store.meta.client_id, &mut store.meta.vector_clock);
                Pending { op, action }
            })
            .collect();
        store.meta.p2p_restore_epoch = store.meta.p2p_restore_epoch.wrapping_add(1);
        store.meta.p2p_bootstrapped = true;
        store.meta.p2p_applied_ops.clear();
        let portable = settings.map(|document| {
            let mut portable = g.portable.clone();
            portable.stage(document, &store.meta.client_id);
            if portable.payload.document() != g.portable.payload.document() {
                portable.revision = g.portable.revision.saturating_add(1);
            }
            portable
        });
        let portable_bytes = portable.as_ref().map(|p| p.bytes()).transpose()?;
        store.save_with_backup_recovery(&recovery, portable_bytes.as_deref())?;
        g.sync_generation = g.sync_generation.wrapping_add(1);
        self.clear_nextcloud_caches();
        g.store = store;
        if let Some(portable) = portable {
            g.portable = portable;
            apply_preferences(&mut g);
        }
        g.undo.clear();
        g.invalidate();
        Ok(())
    }
}

fn remove_if_present(result: io::Result<()>) -> io::Result<()> {
    match result {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

// Never rotate unrelated exports or follow a replaced directory on erase.
fn automatic_backups(root: &Path) -> io::Result<Vec<PathBuf>> {
    let dir = root.join("libresync-backups");
    match fs::symlink_metadata(&dir) {
        Ok(meta) if meta.is_dir() => {}
        Ok(_) => return Err(io::Error::other("Invalid LibreSync backup directory")),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(e) => return Err(e),
    }
    let mut paths = vec![];
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(day) = name
            .to_str()
            .and_then(|s| s.strip_prefix("momentum-"))
            .and_then(|s| s.strip_suffix(".json"))
        else {
            continue;
        };
        if day.len() == 10 && momentum_model::parse_day(day).is_some() && entry.file_type()?.is_file() {
            paths.push(entry.path());
        }
    }
    paths.sort();
    Ok(paths)
}

#[cfg(all(feature = "p2p", any(target_os = "linux", target_os = "macos")))]
pub(crate) fn daily_backup(store: &Store, day: &str) -> Result<(), CoreError> {
    use std::os::unix::fs::DirBuilderExt;
    let dir = store.dir().join("libresync-backups");
    match fs::DirBuilder::new().mode(0o700).create(&dir) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
        result => result?,
    }
    let mut paths = automatic_backups(store.dir())?;
    let path = dir.join(format!("momentum-{day}.json"));
    if !paths.contains(&path) {
        let body = serde_json::to_vec(&json!({"data": store.state, "timestamp": now_ms(), "crossModelVersion": 4.5}))
            .map_err(invalid_backup)?;
        if !matches!(write_backup(&path, &body)?, Message::BackupExported) {
            return Err(io::Error::other("Could not verify LibreSync backup").into());
        }
        paths.push(path);
    }
    for old in paths.iter().rev().skip(30) {
        fs::remove_file(old)?;
    }
    Ok(())
}

fn clear_local_transport_files(dir: &Path, reset_settings: bool) -> io::Result<()> {
    let nearby = dir.join("p2p");
    match fs::symlink_metadata(&nearby) {
        Ok(metadata) if metadata.is_dir() => {}
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
        Ok(_) => {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "Nearby sync directory is invalid",
            ))
        }
    }
    // Only remove transport-owned files. A user may have exported into this directory.
    let pairings = reset_settings.then_some(["devices.json", "devices.tmp"]);
    for name in ["journal.json", "journal.tmp", "state.bin", "state.tmp"]
        .into_iter()
        .chain(pairings.into_iter().flatten())
    {
        remove_if_present(fs::remove_file(nearby.join(name)))?;
    }
    File::open(&nearby)?.sync_all()?;
    if reset_settings {
        match fs::remove_dir(nearby) {
            Err(error) if error.kind() == ErrorKind::DirectoryNotEmpty => {}
            result => remove_if_present(result)?,
        }
    }
    Ok(())
}

struct BackupScratch(PathBuf);

impl Drop for BackupScratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn write_backup(path: &Path, expected: &[u8]) -> Result<Message, CoreError> {
    write_backup_with(path, expected, File::write_all)
}

fn write_backup_with(
    path: &Path,
    expected: &[u8],
    write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
) -> Result<Message, CoreError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if !metadata.is_file() => {
            return Err(io::Error::new(ErrorKind::InvalidInput, "backup destination must be a regular file").into());
        }
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let staged = parent.join(format!(".momentum-backup-{}.tmp", new_id()));
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&staged)?;
    let staged = BackupScratch(staged);
    write(&mut file, expected)?;
    file.sync_all()?;
    drop(file);

    if fs::read(&staged.0)? != expected {
        return Err(io::Error::other("staged backup did not match the exported data").into());
    }
    // Keep a previously exported file intact on write or verification failure.
    fs::rename(&staged.0, path)?;
    match File::open(parent).and_then(|file| file.sync_all()) {
        Err(error) if !matches!(error.kind(), ErrorKind::Unsupported | ErrorKind::PermissionDenied) => {
            return Err(error.into());
        }
        _ => {}
    }
    match fs::read(path) {
        Ok(actual) if actual == expected => Ok(Message::BackupExported),
        Ok(_) => Err(io::Error::other("saved backup did not match the exported data").into()),
        Err(error) if matches!(error.kind(), ErrorKind::PermissionDenied | ErrorKind::Unsupported) => {
            Ok(Message::BackupExportVerificationUnavailable)
        }
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(all(feature = "p2p", any(target_os = "linux", target_os = "macos")))]
    #[test]
    fn daily_exports_rotate_restore_and_erase_only_managed_files() {
        let root = tempfile::tempdir().unwrap();
        let engine = Engine::open_checked(root.path().to_string_lossy().into_owned()).unwrap();
        engine.add_task_for_today("Before".into());
        for day in 1..=31 {
            daily_backup(&engine.lock().store, &format!("2026-01-{day:02}")).unwrap();
        }
        let paths = automatic_backups(root.path()).unwrap();
        assert_eq!(paths.len(), 30);
        assert!(paths[0].ends_with("momentum-2026-01-02.json"));
        let other = paths[0].with_file_name("manual.json");
        fs::write(&other, "keep").unwrap();
        engine.add_task_for_today("After".into());
        daily_backup(&engine.lock().store, "2026-01-31").unwrap();
        engine.import_backup(paths[29].to_string_lossy().into_owned()).unwrap();
        let state = serde_json::to_string(&engine.lock().store.state).unwrap();
        assert!(state.contains("Before") && !state.contains("After"));
        engine.reset_local_data(true, false).unwrap();
        assert!(automatic_backups(root.path()).unwrap().is_empty());
        assert!(other.exists());
    }

    #[cfg(unix)]
    #[test]
    fn export_rejects_live_store_paths_and_symlinks_without_mutating_them() {
        let directory = tempfile::tempdir().unwrap();
        let engine = Engine::open_checked(directory.path().to_string_lossy().into_owned()).unwrap();
        engine.add_task_for_today("Preserve me".into());
        let live = directory.path().join("state.json");
        let alias = directory.path().join("alias.json");
        std::os::unix::fs::symlink(&live, &alias).unwrap();
        let before = fs::read(&live).unwrap();

        for path in [&live, &alias] {
            assert!(engine.export_backup(path.to_string_lossy().into_owned()).is_err());
        }
        assert_eq!(fs::read(&live).unwrap(), before);
        assert!(alias.is_symlink());
    }

    #[test]
    fn interrupted_export_write_preserves_previous_destination_and_removes_scratch() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("backup.json");
        fs::write(&path, b"previous backup").unwrap();

        let result = write_backup_with(&path, b"new backup", |file, _| {
            file.write_all(b"partial")?;
            Err(io::Error::other("fixture write failure"))
        });

        assert!(result.is_err());
        assert_eq!(fs::read(&path).unwrap(), b"previous backup");
        assert_eq!(fs::read_dir(directory.path()).unwrap().count(), 1);
    }
}

#[cfg(test)]
mod reset_tests {
    use super::*;

    #[test]
    fn task_erase_clears_local_recovery_and_pending_without_changing_preferences() {
        let directory = tempfile::tempdir().unwrap();
        let store = directory.path().join("store");
        let path = store.to_string_lossy().into_owned();
        let engine = Engine::open_checked(path.clone()).unwrap();
        engine.add_task_for_today("Prior workspace".into());
        let export = directory.path().join("export.json");
        let export_path = export.to_string_lossy().into_owned();
        engine.export_backup(export_path.clone()).unwrap();
        engine.import_backup(export_path).unwrap();
        engine.add_task_for_today("Unsynced task".into());
        engine
            .stage_portable_settings(r#"{"version":1,"values":{"upcomingDays":30}}"#.into())
            .unwrap();
        let nearby = store.join("p2p");
        fs::create_dir(&nearby).unwrap();
        fs::write(nearby.join("journal.json"), b"old task snapshot").unwrap();
        fs::write(nearby.join("devices.json"), b"saved pairings").unwrap();

        engine.reset_local_data(true, false).unwrap();

        assert!(engine.lock().undo.is_empty());
        let reopened = Engine::open_checked(path).unwrap();
        assert!(reopened.lock().store.state.task.ids.is_empty());
        assert!(reopened.lock().store.pending.is_empty());
        assert!(!reopened.has_backup_recovery());
        assert_eq!(reopened.preferences().upcoming_days, 30);
        assert!(!nearby.join("journal.json").exists());
        assert!(nearby.join("devices.json").exists());
        assert!(export.exists());
    }

    #[test]
    fn settings_reset_preserves_pending_tasks_and_drops_local_pairings() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().to_string_lossy().into_owned();
        let engine = Engine::open_checked(path.clone()).unwrap();
        engine.add_task_for_today("Keep this task".into());
        engine
            .stage_portable_settings(r#"{"version":1,"values":{"upcomingDays":30}}"#.into())
            .unwrap();
        let nearby = directory.path().join("p2p");
        fs::create_dir(&nearby).unwrap();
        fs::write(nearby.join("devices.json"), b"saved pairings").unwrap();

        engine.reset_local_data(false, true).unwrap();

        assert_eq!(engine.preferences(), crate::Preferences::default());
        let reopened = Engine::open_checked(path).unwrap();
        assert_eq!(reopened.lock().store.state.task.ids.len(), 1);
        assert!(!reopened.lock().store.pending.is_empty());
        assert_eq!(reopened.preferences(), crate::Preferences::default());
        assert!(!nearby.exists());
    }

    #[test]
    fn combined_erase_leaves_a_fresh_workspace_after_reopening() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().to_string_lossy().into_owned();
        let engine = Engine::open_checked(path.clone()).unwrap();
        engine.add_task_for_today("Local task".into());
        engine
            .stage_portable_settings(r#"{"version":1,"values":{"upcomingDays":30}}"#.into())
            .unwrap();
        engine.set_settings_sync_enabled(true).unwrap();
        let nearby = directory.path().join("p2p");
        fs::create_dir(&nearby).unwrap();
        fs::write(nearby.join("devices.json"), b"old pairings").unwrap();
        let external_export = nearby.join("manual-export.json");
        engine
            .export_backup(external_export.to_string_lossy().into_owned())
            .unwrap();
        fs::write(
            directory.path().join("notification-schedule.json"),
            b"old scheduling data",
        )
        .unwrap();
        for name in [
            ".nextcloud-validated-baseline.json",
            ".nextcloud-validated-baseline.json.10.20.tmp",
        ] {
            fs::write(directory.path().join(name), b"cached task data").unwrap();
        }
        fs::write(
            directory.path().join(".nextcloud-validated-baseline.json.other.tmp"),
            b"unrelated",
        )
        .unwrap();

        engine.reset_local_data(true, true).unwrap();

        let reopened = Engine::open_checked(path).unwrap();
        assert!(reopened.all_tasks().is_empty());
        assert_eq!(reopened.pending_count(), 0);
        assert_eq!(reopened.preferences(), crate::Preferences::default());
        assert!(!reopened.settings_sync_status().enabled);
        assert!(!nearby.join("devices.json").exists());
        assert!(external_export.exists());
        assert!(!directory.path().join("notification-schedule.json").exists());
        for name in [
            ".nextcloud-validated-baseline.json",
            ".nextcloud-validated-baseline.json.10.20.tmp",
        ] {
            assert!(
                !directory.path().join(name).exists(),
                "{name} still contains cached tasks"
            );
        }
        assert!(directory
            .path()
            .join(".nextcloud-validated-baseline.json.other.tmp")
            .exists());
    }

    #[test]
    fn active_sync_rejects_reset_before_changing_tasks() {
        use std::sync::atomic::Ordering;

        let directory = tempfile::tempdir().unwrap();
        let engine = Engine::open_checked(directory.path().to_string_lossy().into_owned()).unwrap();
        engine.add_task_for_today("Keep during sync".into());
        engine.syncing.store(true, Ordering::SeqCst);

        assert!(matches!(engine.reset_local_data(true, true), Err(CoreError::Busy)));
        assert_eq!(engine.all_tasks().len(), 1);
        assert_eq!(engine.pending_count(), 1);
    }
}
