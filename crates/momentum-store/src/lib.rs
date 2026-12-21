// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Local persistence: JSON snapshot + pending (unsynced) ops + sync metadata.
mod durability;
use momentum_model::AppData;
use momentum_oplog::{apply, merge_clocks, Action, Op, VectorClock};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug)]
struct CommitVersion(Mutex<durability::Version>);

impl Clone for CommitVersion {
    fn clone(&self) -> Self {
        Self(Mutex::new(*self.0.lock().unwrap()))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pending {
    pub op: Op,
    pub action: Action,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Meta {
    pub client_id: String,
    pub vector_clock: VectorClock,
    pub last_sync_version: u64,
    pub last_etag: Option<String>,
    /// Per-collection acknowledged v3 manifest (strong ETag, ciphertext digest).
    /// Local transport metadata survives task backup import, like the v2 cursor.
    #[serde(default)]
    pub nextcloud_optimized_cursors: std::collections::BTreeMap<String, (String, String)>,
    /// A peer snapshot was adopted or judged unnecessary; later peer snapshots are ignored.
    #[serde(default)]
    pub p2p_bootstrapped: bool,
    /// Durable boundary for discarding queued transport data after an explicit restore.
    /// Default zero keeps existing stores/journals compatible without a migration.
    #[serde(default)]
    pub p2p_restore_epoch: u64,
    /// Exact receipts for the most recent inbox, independent of the upload queue.
    /// The next receive prunes IDs no longer in the transport's unacknowledged inbox.
    #[serde(default)]
    pub p2p_applied_ops: std::collections::BTreeSet<String>,
    /// Epoch ms of the last successful Nextcloud cycle (0 = never), for the status caption.
    #[serde(default)]
    pub last_nextcloud_ms: u64,
    /// Epoch ms of the last exchange with a nearby device (0 = never).
    #[serde(default)]
    pub last_nearby_ms: u64,
    /// The day the morning summary notification was last shown.
    #[serde(default)]
    pub last_summary_day: String,
}

#[derive(Debug, Clone)]
pub struct Store {
    dir: PathBuf,
    version: CommitVersion,
    pub state: AppData,
    pub pending: Vec<Pending>,
    pub meta: Meta,
}

fn read<T: for<'a> Deserialize<'a>>(p: &Path, fingerprint: &mut Option<u64>) -> std::io::Result<Option<T>> {
    let filename = p.file_name().and_then(|name| name.to_str()).unwrap_or("local data");
    let bytes = match std::fs::read(p) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(std::io::Error::new(error.kind(), format!("could not read {filename}"))),
    };
    // Decoder diagnostics can include private field values. Surface the file
    // requiring recovery while retaining its exact bytes for that recovery.
    *fingerprint = Some(durability::Version::fingerprint(&bytes));
    serde_json::from_slice(&bytes).map(Some).map_err(|_| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("{filename} is damaged; original data has been preserved"),
        )
    })
}

impl Store {
    /// Compatibility entry point. Recovery failure must never silently become a fresh
    /// writable store. New application boundaries should surface `try_load` errors.
    pub fn load(dir: PathBuf) -> Self {
        Self::try_load(dir).expect("store recovery failed; original files have been preserved")
    }
    pub fn try_load(dir: PathBuf) -> std::io::Result<Self> {
        std::fs::create_dir_all(&dir)?;
        // Another process may be saving: recovery, cleanup and the reads happen under
        // the same lock that `save` takes, so a load never sees or disturbs a half-save.
        let _lock = durability::lock_dir(&dir)?;
        durability::recover(&dir)?;
        durability::cleanup(&dir);
        Self::read_locked(dir)
    }

    /// Check file stamps first so an unchanged profile does not have to be
    /// parsed again when the desktop starts its CLI server or file watcher.
    pub fn reload_if_changed(&self) -> std::io::Result<Option<Self>> {
        let previous = *self.version.0.lock().unwrap();
        let _lock = durability::lock_dir(&self.dir)?;
        durability::recover(&self.dir)?;
        let current = durability::Version::read(&self.dir, Some(previous))?;
        if previous.same_contents(current) {
            return Ok(None);
        }
        durability::cleanup(&self.dir);
        Self::read_locked(self.dir.clone()).map(Some)
    }

    fn read_locked(dir: PathBuf) -> std::io::Result<Self> {
        let mut contents = [None; 3];
        let state = read(&dir.join("state.json"), &mut contents[0])?
            .map(AppData::from_snapshot)
            .transpose()
            .map_err(|_| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "state.json is incomplete; original data has been preserved",
                )
            })?;
        let pending: Vec<Pending> = read(&dir.join("pending.json"), &mut contents[1])?.unwrap_or_default();
        let mut meta: Meta = read(&dir.join("meta.json"), &mut contents[2])?.unwrap_or_default();
        // A settings-only first save writes identity metadata without a task
        // snapshot. Task history proves a missing snapshot is data loss instead.
        if state.is_none()
            && (!pending.is_empty()
                || !meta.vector_clock.is_empty()
                || meta.p2p_bootstrapped
                || meta.last_sync_version != 0
                || meta.last_etag.is_some())
        {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "state.json is missing from an existing task store; original data has been preserved",
            ));
        }
        let state = state.unwrap_or_else(AppData::fresh);
        let version = CommitVersion(Mutex::new(durability::Version::from_contents(&dir, contents)?));
        if meta.client_id.is_empty() {
            meta.client_id = format!("momentum_{}", &momentum_model::new_id()[24..]);
        } // random tail of a v7 uuid
        Ok(Self {
            dir,
            version,
            state,
            pending,
            meta,
        })
    }
    /// Commit only a candidate based on the current disk image. The file lock
    /// covers the version check through journal retirement so another process
    /// cannot commit between the two.
    fn commit(
        &self,
        contents: Option<[Option<u64>; 3]>,
        write: impl FnOnce(&Path) -> std::io::Result<()>,
    ) -> std::io::Result<()> {
        let mut version = self.version.0.lock().unwrap();
        let _lock = durability::lock_dir(&self.dir)?;
        durability::recover(&self.dir)?;
        let before = durability::Version::read(&self.dir, Some(*version))?;
        if !version.same_contents(before) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::WouldBlock,
                "Momentum data changed in another process; reload and retry",
            ));
        }
        write(&self.dir)?;
        *version = match contents {
            Some(contents) => durability::Version::from_contents(&self.dir, contents)?,
            None => durability::Version::read(&self.dir, Some(before))?,
        };
        Ok(())
    }

    fn images(&self) -> std::io::Result<[Vec<u8>; 3]> {
        Ok([
            serde_json::to_vec(&self.state)?,
            serde_json::to_vec(&self.pending)?,
            serde_json::to_vec(&self.meta)?,
        ])
    }
    fn commit_images(&self, write: impl FnOnce(&Path, [Vec<u8>; 3]) -> std::io::Result<()>) -> std::io::Result<()> {
        let images = self.images()?;
        let contents = images
            .each_ref()
            .map(|bytes| Some(durability::Version::fingerprint(bytes)));
        self.commit(Some(contents), |dir| write(dir, images))
    }

    pub fn save(&self) -> std::io::Result<()> {
        self.commit_images(durability::save)
    }
    /// Save a sync result after the caller has merged intervening changes
    /// while holding the current owner. External commits still fail the disk check.
    pub fn save_rebased_on(&mut self, owner: &Self) -> std::io::Result<()> {
        debug_assert_eq!(self.dir, owner.dir);
        self.version = owner.version.clone();
        self.save()
    }

    /// Commit private portable settings without changing the task or backup schema.
    /// The owner publishes both candidates only after this transaction succeeds.
    pub fn save_with_portable(&self, portable: &[u8]) -> std::io::Result<()> {
        self.commit_images(|dir, images| durability::save_with_portable(dir, images, portable))
    }
    /// Keep user-facing exports from overwriting live store and recovery files.
    pub fn protects_backup_destination(&self, path: &std::path::Path) -> std::io::Result<bool> {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            return Ok(false);
        };
        let protected = name.starts_with(".momentum-")
            || durability::FILES
                .into_iter()
                .chain([durability::PORTABLE, durability::BACKUP_RECOVERY])
                .any(|file| name == file || name.strip_prefix(file).is_some_and(|suffix| suffix.ends_with(".tmp")));
        if !protected {
            return Ok(false);
        }
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| std::path::Path::new("."));
        Ok(std::fs::canonicalize(parent)? == std::fs::canonicalize(&self.dir)?)
    }
    pub fn has_backup_recovery(&self) -> bool {
        durability::has_backup_recovery(&self.dir)
    }
    pub fn read_backup_recovery(&self) -> std::io::Result<Option<Vec<u8>>> {
        durability::read_backup_recovery(&self.dir)
    }
    /// Commit the replacement and its verified private recovery copy together.
    pub fn save_with_backup_recovery(&self, recovery: &[u8], portable: Option<&[u8]>) -> std::io::Result<()> {
        self.commit_images(|dir, images| durability::save_with_recovery(dir, images, recovery, portable))
    }
    /// Erase the private recovery copy in the same transaction as task data.
    pub fn save_without_backup_recovery(&self, portable: Option<&[u8]>) -> std::io::Result<()> {
        self.commit_images(|dir, images| durability::save_without_recovery(dir, images, portable))
    }
    /// Durably replace only private settings under the same recovery/owner lock.
    pub fn save_portable(&self, portable: &[u8]) -> std::io::Result<()> {
        self.commit(None, |dir| durability::save_portable_only(dir, portable, &self.meta))
    }
    /// An empty authenticated exchange changes only the success timestamp
    /// and retires receipts from the previously acknowledged inbox.
    pub fn record_nearby_success(&mut self, timestamp: u64) -> std::io::Result<()> {
        let mut meta = self.meta.clone();
        meta.last_nearby_ms = timestamp;
        meta.p2p_applied_ops.clear();
        let bytes = serde_json::to_vec(&meta)?;
        self.commit(None, |dir| durability::save_metadata(dir, &bytes))?;
        self.meta = meta;
        Ok(())
    }
    /// An unchanged network poll changes only its success timestamp. Keep task and
    /// pending files intact, and publish the timestamp only after an atomic write.
    pub fn record_nextcloud_success(&mut self, timestamp: u64) -> std::io::Result<()> {
        let mut meta = self.meta.clone();
        meta.last_nextcloud_ms = timestamp;
        let bytes = serde_json::to_vec(&meta)?;
        self.commit(None, |dir| durability::save_metadata(dir, &bytes))?;
        self.meta = meta;
        Ok(())
    }
    /// Apply locally, record as pending for sync, persist.
    pub fn dispatch(&mut self, action: Action) {
        self.dispatch_batch([action]);
    }
    /// Stage one local operation in memory. The owner must commit with `save` before
    /// publishing this candidate; vector-clock and pending-op rules stay centralized.
    pub fn stage(&mut self, action: Action) {
        apply(&mut self.state, &action);
        let op = action.to_op(&self.meta.client_id, &mut self.meta.vector_clock);
        self.pending.push(Pending { op, action });
    }
    /// Apply an ordered logical batch and persist its complete image once.
    pub fn dispatch_batch(&mut self, actions: impl IntoIterator<Item = Action>) {
        for action in actions {
            self.stage(action);
        }
        if let Err(e) = self.save() {
            eprintln!("save failed: {e}");
        }
    }
    pub fn dir(&self) -> &std::path::Path {
        &self.dir
    }
    /// Applies an op that arrived from a peer. Ops from other clients are also queued for
    /// the Nextcloud upload so a device without Nextcloud still reaches the server through
    /// one that has it. Returns false when the op was already applied here.
    pub fn apply_remote(&mut self, op: Op, action: Action) -> bool {
        if op.c == self.meta.client_id || self.pending.iter().any(|p| p.op.id == op.id) {
            return false;
        }
        apply(&mut self.state, &action);
        self.meta.vector_clock = merge_clocks(&self.meta.vector_clock, &op.v);
        self.pending.push(Pending { op, action });
        true
    }
    /// Takes a peer's snapshot on board. A store with no tasks and nothing pending adopts it
    /// whole; otherwise entities missing here are added without generating ops (their owner
    /// already syncs them). Returns how many entities were added.
    pub fn adopt_snapshot(&mut self, snap: AppData) -> usize {
        let added = self.stage_snapshot(snap);
        self.save().ok();
        added
    }
    /// Merge a peer snapshot into a private candidate; the owner commits the entire
    /// received batch, including operations and metadata, with one `save`.
    pub fn stage_snapshot(&mut self, snap: AppData) -> usize {
        self.meta.p2p_bootstrapped = true;
        if self.state.task.ids.is_empty() && self.pending.is_empty() {
            self.state = snap;
            return usize::MAX;
        }
        let mut n = 0;
        let projects: Vec<_> = snap
            .project
            .iter()
            .filter(|p| !self.state.project.entities.contains_key(&p.id))
            .cloned()
            .collect();
        for project in projects {
            apply(&mut self.state, &Action::AddProject { project });
            n += 1;
        }
        let tags: Vec<_> = snap
            .tag
            .iter()
            .filter(|t| !self.state.tag.entities.contains_key(&t.id))
            .cloned()
            .collect();
        for tag in tags {
            apply(&mut self.state, &Action::AddTag { tag });
            n += 1;
        }
        for c in snap.task_repeat_cfg.iter() {
            if !self.state.task_repeat_cfg.entities.contains_key(&c.id) {
                self.state.task_repeat_cfg.insert(&c.id.clone(), c.clone());
                n += 1;
            }
        }
        let missing: Vec<_> = snap
            .task
            .iter()
            .filter(|t| !self.state.task.entities.contains_key(&t.id))
            .cloned()
            .collect();
        for t in missing.iter().filter(|t| t.parent_id.is_none()) {
            let mut parent = t.clone();
            parent.sub_task_ids.clear(); // re-linked below by AddSubTask, exactly once
            apply(
                &mut self.state,
                &Action::AddTask {
                    task: parent,
                    bottom: true,
                },
            );
            n += 1;
        }
        for t in missing.iter().filter(|t| t.parent_id.is_some()) {
            apply(
                &mut self.state,
                &Action::AddSubTask {
                    task: t.clone(),
                    parent_id: t.parent_id.clone().unwrap_or_default(),
                },
            );
            n += 1;
        }
        n
    }
    /// Replace the snapshot (backup import): pending ops are dropped, they no longer apply.
    pub fn replace_state(&mut self, state: AppData) -> std::io::Result<()> {
        let mut replacement = self.clone();
        replacement.state = state;
        replacement.pending.clear();
        replacement.meta.p2p_restore_epoch = replacement.meta.p2p_restore_epoch.wrapping_add(1);
        // A restored backup is authoritative locally; a later bootstrap snapshot
        // must not union back entities that the user deliberately replaced.
        replacement.meta.p2p_bootstrapped = true;
        replacement.meta.p2p_applied_ops.clear();
        replacement.save()?;
        *self = replacement;
        Ok(())
    }
}

#[cfg(test)]
mod feature_tests;
