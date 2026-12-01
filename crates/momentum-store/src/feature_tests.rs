// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Persistence: files on disk, pending queue, peer ops and snapshots.
use super::*;
use momentum_model::{Task, INBOX_PROJECT_ID};
use momentum_oplog::Action;

fn add(store: &mut Store, title: &str) -> Task {
    let t = Task::new(title, INBOX_PROJECT_ID);
    store.dispatch(Action::AddTask {
        task: t.clone(),
        bottom: true,
    });
    t
}

#[test]
fn fresh_store_creates_files_and_a_stable_client_id() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = Store::load(dir.path().to_path_buf());
    assert!(s.meta.client_id.starts_with("momentum_") && s.meta.client_id.len() > 12);
    assert_eq!(s.state.project.ids, vec![INBOX_PROJECT_ID.to_string()]);
    s.save().unwrap();
    for f in ["state.json", "pending.json", "meta.json"] {
        assert!(dir.path().join(f).exists(), "{f}");
    }
    let again = Store::load(dir.path().to_path_buf());
    assert_eq!(again.meta.client_id, s.meta.client_id, "client id survives restarts");
    assert_eq!(again.dir(), dir.path());
}
#[test]
fn dispatch_applies_persists_and_queues_one_op() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = Store::load(dir.path().to_path_buf());
    let t = add(&mut s, "a");
    assert_eq!(s.pending.len(), 1);
    assert_eq!(s.pending[0].op.c, s.meta.client_id);
    assert_eq!(s.meta.vector_clock[&s.meta.client_id], 1);
    let reloaded = Store::load(dir.path().to_path_buf());
    assert_eq!(reloaded.state.task.entities[&t.id].title, "a");
    assert_eq!(reloaded.pending.len(), 1, "pending survives a restart");
    assert_eq!(reloaded.meta.vector_clock, s.meta.vector_clock);
}

#[test]
fn sync_timestamp_write_preserves_tasks_and_pending_and_reports_failure() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::load(dir.path().to_path_buf());
    add(&mut store, "keep pending");
    let state = std::fs::read(dir.path().join("state.json")).unwrap();
    let pending = std::fs::read(dir.path().join("pending.json")).unwrap();
    let before = std::fs::read(dir.path().join("meta.json")).unwrap();
    std::fs::create_dir(dir.path().join("meta.json.tmp")).unwrap();
    assert!(store.record_nextcloud_success(42).is_err());
    assert_eq!(store.meta.last_nextcloud_ms, 0);
    assert_eq!(std::fs::read(dir.path().join("meta.json")).unwrap(), before);
    std::fs::remove_dir(dir.path().join("meta.json.tmp")).unwrap();
    store.record_nextcloud_success(42).unwrap();
    assert_eq!(Store::load(dir.path().to_path_buf()).meta.last_nextcloud_ms, 42);
    assert_eq!(std::fs::read(dir.path().join("state.json")).unwrap(), state);
    assert_eq!(std::fs::read(dir.path().join("pending.json")).unwrap(), pending);
    assert_eq!(store.pending.len(), 1);
}
#[test]
fn corrupt_existing_files_fail_without_discarding_their_contents() {
    for name in ["state.json", "pending.json", "meta.json"] {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::load(dir.path().to_path_buf());
        add(&mut store, "Preserve local work");
        std::fs::write(dir.path().join(name), b"{not json").unwrap();
        let before: Vec<_> = ["state.json", "pending.json", "meta.json"]
            .iter()
            .map(|file| std::fs::read(dir.path().join(file)).unwrap())
            .collect();
        assert!(Store::try_load(dir.path().to_path_buf()).is_err(), "{name}");
        let after: Vec<_> = ["state.json", "pending.json", "meta.json"]
            .iter()
            .map(|file| std::fs::read(dir.path().join(file)).unwrap())
            .collect();
        assert_eq!(before, after, "failure preserves every file");
    }
}

#[test]
fn missing_state_with_pending_or_acknowledged_task_history_is_not_a_fresh_store() {
    for pending in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let mut store = Store::load(dir.path().to_path_buf());
        add(&mut store, "Preserve task history");
        if !pending {
            store.pending.clear();
            store.save().unwrap();
        }
        std::fs::remove_file(dir.path().join("state.json")).unwrap();
        let queue = std::fs::read(dir.path().join("pending.json")).unwrap();
        assert!(Store::try_load(dir.path().to_path_buf()).is_err());
        assert!(!dir.path().join("state.json").exists());
        assert_eq!(queue, std::fs::read(dir.path().join("pending.json")).unwrap());
    }
}

#[test]
fn unreadable_existing_state_is_not_an_empty_writable_store() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir(dir.path().join("state.json")).unwrap();
    assert!(Store::try_load(dir.path().to_path_buf()).is_err());
    assert!(dir.path().join("state.json").is_dir());
}

#[test]
fn incomplete_task_snapshots_fail_but_legacy_optional_fields_and_opaque_values_load() {
    for invalid in [
        serde_json::json!({}),
        serde_json::json!({"task":{}}),
        serde_json::json!({"task":{"ids":[]}}),
        serde_json::json!({"task":{"entities":{}}}),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let bytes = serde_json::to_vec(&invalid).unwrap();
        std::fs::write(dir.path().join("state.json"), &bytes).unwrap();
        assert!(Store::try_load(dir.path().to_path_buf()).is_err());
        assert_eq!(std::fs::read(dir.path().join("state.json")).unwrap(), bytes);
    }
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("state.json"),
        serde_json::json!({"task":{"ids":[],"entities":{}},
        "globalConfig":{"opaque":"retained"},"futureSlice":{"unknown":true}})
        .to_string(),
    )
    .unwrap();
    let loaded = Store::try_load(dir.path().to_path_buf()).unwrap();
    assert!(loaded.state.task.ids.is_empty());
    assert_eq!(loaded.state.rest["globalConfig"]["opaque"], "retained");
    assert_eq!(loaded.state.rest["futureSlice"]["unknown"], true);
}
#[test]
fn replace_state_drops_pending_ops() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = Store::load(dir.path().to_path_buf());
    add(&mut s, "a");
    let mut fresh = AppData::fresh();
    let t = Task::new("imported", INBOX_PROJECT_ID);
    fresh.task.insert(&t.id.clone(), t);
    s.replace_state(fresh).unwrap();
    assert!(s.pending.is_empty());
    assert_eq!(s.state.task.ids.len(), 1);
}
#[test]
fn apply_remote_skips_own_and_duplicate_ops_and_queues_foreign_ones() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = Store::load(dir.path().to_path_buf());
    let own = add(&mut s, "mine");
    // Our own op echoed back by a peer: ignored.
    let (op, action) = (s.pending[0].op.clone(), s.pending[0].action.clone());
    assert!(!s.apply_remote(op, action));
    // A foreign op: applied, clock merged, queued for the server.
    let mut clock: VectorClock = Default::default();
    let theirs = Task::new("theirs", INBOX_PROJECT_ID);
    let action = Action::AddTask {
        task: theirs.clone(),
        bottom: true,
    };
    let op = action.to_op("peer", &mut clock);
    assert!(s.apply_remote(op.clone(), action.clone()));
    assert!(s.state.task.entities.contains_key(&theirs.id) && s.state.task.entities.contains_key(&own.id));
    assert_eq!(s.meta.vector_clock["peer"], 1);
    assert_eq!(s.pending.len(), 2);
    assert!(!s.apply_remote(op, action), "the same op id is never applied twice");
    assert_eq!(s.pending.len(), 2);
}
#[test]
fn adopt_snapshot_replaces_a_fresh_store_and_unions_into_a_used_one() {
    let dir = tempfile::tempdir().unwrap();
    let mut fresh = Store::load(dir.path().to_path_buf());
    let mut snap = AppData::fresh();
    let t = Task::new("remote", INBOX_PROJECT_ID);
    snap.task.insert(&t.id.clone(), t.clone());
    snap.rest.insert("globalConfig".into(), serde_json::json!({"x": 1}));
    assert_eq!(fresh.adopt_snapshot(snap.clone()), usize::MAX, "whole snapshot adopted");
    assert!(fresh.meta.p2p_bootstrapped);
    assert_eq!(fresh.state.rest["globalConfig"]["x"], 1);

    let dir2 = tempfile::tempdir().unwrap();
    let mut used = Store::load(dir2.path().to_path_buf());
    let mine = add(&mut used, "mine");
    let pending_before = used.pending.len();
    let mut snap2 = snap.clone();
    let mut sub = Task::new("sub", INBOX_PROJECT_ID);
    sub.parent_id = Some(t.id.clone());
    snap2
        .task
        .entities
        .get_mut(&t.id)
        .unwrap()
        .sub_task_ids
        .push(sub.id.clone());
    snap2.task.insert(&sub.id.clone(), sub.clone());
    let p = momentum_model::Project::new("Extra");
    snap2.project.insert(&p.id.clone(), p.clone());
    let added = used.adopt_snapshot(snap2);
    assert_eq!(added, 3, "project, task and subtask were added");
    assert!(used.state.task.entities.contains_key(&mine.id) && used.state.task.entities.contains_key(&t.id));
    assert_eq!(used.state.task.entities[&t.id].sub_task_ids, vec![sub.id.clone()]);
    assert_eq!(used.state.project.entities[&p.id].task_ids, Vec::<String>::new());
    assert_eq!(used.pending.len(), pending_before, "merging a snapshot emits no ops");
    assert!(
        !used.state.rest.contains_key("globalConfig"),
        "unions never overwrite local slices"
    );
}

#[test]
fn failed_save_preserves_all_three_previous_files() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::load(dir.path().to_path_buf());
    add(&mut store, "Original");
    let files = ["state.json", "pending.json", "meta.json"];
    let original: Vec<_> = files
        .iter()
        .map(|f| std::fs::read(dir.path().join(f)).unwrap())
        .collect();
    let replacement = Task::new("Replacement", INBOX_PROJECT_ID);
    store.state.task.insert(&replacement.id.clone(), replacement);
    store.pending.clear();
    store.meta.last_nextcloud_ms = 42;
    // Fail after the old implementation had already overwritten state.json.
    std::fs::create_dir(dir.path().join("pending.json.tmp")).unwrap();
    assert!(store.save().is_err());
    for (file, bytes) in files.iter().zip(original) {
        assert_eq!(
            std::fs::read(dir.path().join(file)).unwrap(),
            bytes,
            "partial write changed {file}"
        );
    }
}

#[test]
fn batch_persists_ordered_actions_and_clock_as_one_complete_image() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = Store::load(dir.path().to_path_buf());
    let task = momentum_model::Task::new("Before", momentum_model::INBOX_PROJECT_ID);
    let id = task.id.clone();
    store.dispatch_batch([
        momentum_oplog::Action::AddTask { task, bottom: true },
        momentum_oplog::Action::UpdateTask {
            id: id.clone(),
            changes: serde_json::json!({ "title": "After" }).as_object().unwrap().clone(),
        },
    ]);
    let reopened = Store::try_load(dir.path().to_path_buf()).unwrap();
    assert_eq!(reopened.state.task.entities[&id].title, "After");
    assert_eq!(reopened.pending.len(), 2);
    assert_eq!(reopened.meta.vector_clock[&reopened.meta.client_id], 2);
    assert_eq!(reopened.pending[0].op.v[&reopened.meta.client_id], 1);
    assert_eq!(reopened.pending[1].op.v[&reopened.meta.client_id], 2);
}

#[test]
fn a_stale_writer_cannot_replace_another_writers_commit() {
    let dir = tempfile::tempdir().unwrap();
    let first = Store::load(dir.path().into());
    first.save().unwrap();
    let mut stale = Store::load(dir.path().into());
    let mut next = Store::load(dir.path().into());
    next.meta.last_nextcloud_ms = 42;
    next.save().unwrap();
    stale.meta.last_nearby_ms = 100;
    assert_eq!(stale.save().unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
    let actual = Store::load(dir.path().into());
    assert_eq!(actual.meta.last_nextcloud_ms, 42);
    assert_eq!(actual.meta.last_nearby_ms, 0);
}
