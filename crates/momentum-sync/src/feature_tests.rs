// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! The sync cycle against the in-process WebDAV mock: first upload, download-only,
//! convergence of two clients, conflict retry, relayed-op dedup, archives, errors.
use super::mock_dav::MockDav;
use super::*;
use momentum_model::{Task, INBOX_PROJECT_ID};
use momentum_oplog::Action;
use std::sync::atomic::Ordering;

fn cfg(server: &MockDav, encrypt: bool) -> NextcloudCfg {
    NextcloudCfg {
        server_url: server.url.clone(),
        user_name: "u".into(),
        password: "p".into(),
        folder: "legacy".into(),
        compress: true,
        encrypt_key: encrypt.then(|| "k".to_string()),
    }
}
fn store(with_config: bool) -> (Store, tempfile::TempDir) {
    let dir = tempfile::tempdir().unwrap();
    let mut s = Store::load(dir.path().to_path_buf());
    if with_config {
        s.state.rest.insert("globalConfig".into(), serde_json::json!({}));
    }
    (s, dir)
}
fn add(s: &mut Store, title: &str) -> Task {
    let t = Task::new(title, INBOX_PROJECT_ID);
    s.dispatch(Action::AddTask {
        task: t.clone(),
        bottom: true,
    });
    t
}
fn titles(s: &Store) -> Vec<String> {
    let mut v: Vec<String> = s.state.task.iter().map(|t| t.title.clone()).collect();
    v.sort();
    v
}

#[test]
fn transient_reads_recover_in_the_same_exchange() {
    let dav = MockDav::start();
    let (mut a, _dir) = store(true);
    add(&mut a, "offline edit");
    dav.fail_gets.store(2, Ordering::SeqCst);
    dav.fail_propfinds.store(2, Ordering::SeqCst);
    let report = sync(&cfg(&dav, false), &mut a).unwrap();
    assert!(report.uploaded);
    assert_eq!(dav.gets.load(Ordering::SeqCst), 3);
    assert_eq!(dav.propfinds.load(Ordering::SeqCst), 3);
    assert!(a.pending.is_empty());
    let (mut b, _peer_dir) = store(false);
    sync(&cfg(&dav, false), &mut b).unwrap();
    assert_eq!(titles(&b), ["offline edit"]);
}

#[test]
fn missing_upload_verification_preserves_pending_edits() {
    let dav = MockDav::start();
    let (mut a, _dir) = store(true);
    add(&mut a, "must remain queued");
    dav.hide_after_put.store(true, Ordering::SeqCst);
    assert!(matches!(
        sync(&cfg(&dav, false), &mut a),
        Err(SyncError::UploadIncomplete { kept: 0, .. })
    ));
    assert_eq!(a.pending.len(), 1);
    assert_eq!(a.meta.last_sync_version, 0);
}

#[test]
fn upload_needs_both_validators_before_pending_edits_are_acknowledged() {
    for fault in 0..3 {
        let dav = MockDav::start();
        let (mut a, _dir) = store(true);
        add(&mut a, "unverified");
        dav.omit_put_etag.store(fault == 0, Ordering::SeqCst);
        dav.omit_verified_etag.store(fault == 1, Ordering::SeqCst);
        dav.different_verified_etag.store(fault == 2, Ordering::SeqCst);
        assert!(matches!(
            exchange(&cfg(&dav, false), &mut a),
            Err(SyncError::UploadUnverified)
        ));
        assert_eq!(a.pending.len(), 1);
        assert_eq!(a.meta.last_sync_version, 0);
        assert_eq!(
            dav.puts.load(Ordering::SeqCst),
            1,
            "never retry a write whose effect is uncertain"
        );
    }
}

#[test]
fn retry_waits_obey_cancellation_deadline_and_attempt_limit() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _dir) = store(true);
    add(&mut a, "keep through retries");
    dav.fail_gets.store(10, Ordering::SeqCst);
    assert!(matches!(
        exchange_guarded(&c, &mut a, Duration::from_millis(100), || true),
        Err(SyncError::Deadline)
    ));
    assert_eq!(dav.gets.load(Ordering::SeqCst), 1);
    dav.gets.store(0, Ordering::SeqCst);
    assert!(matches!(
        exchange_guarded(&c, &mut a, DEFAULT_EXCHANGE_TIMEOUT, || dav.gets.load(Ordering::SeqCst)
            == 0),
        Err(SyncError::Cancelled)
    ));
    assert_eq!(dav.gets.load(Ordering::SeqCst), 1);
    dav.gets.store(0, Ordering::SeqCst);
    assert!(matches!(
        exchange(&c, &mut a),
        Err(SyncError::Http(ureq::Error::StatusCode(503)))
    ));
    assert_eq!(dav.gets.load(Ordering::SeqCst), 3);
    assert_eq!(dav.puts.load(Ordering::SeqCst), 0);
    assert_eq!(a.pending.len(), 1);
}

#[test]
fn corrupt_gzip_is_a_damaged_remote_copy_with_a_recovery_action() {
    let body = base64::engine::general_purpose::STANDARD.encode(b"broken gzip");
    assert_eq!(
        decode(&format!("pf_C2__{body}"), None).unwrap_err().kind(),
        SyncFailureKind::RemoteFileDamaged
    );
}

#[test]
fn missing_etag_never_causes_an_unconditional_overwrite() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _dir) = store(true);
    add(&mut a, "remote");
    sync(&c, &mut a).unwrap();
    let before = dav.raw("/remote.php/dav/files/u/legacy/sync-data.json").unwrap();
    add(&mut a, "pending");
    dav.omit_etag.store(true, Ordering::SeqCst);
    assert!(matches!(sync(&c, &mut a), Err(SyncError::Conflict)));
    assert_eq!(
        dav.raw("/remote.php/dav/files/u/legacy/sync-data.json").unwrap(),
        before
    );
    assert_eq!(dav.puts.load(Ordering::SeqCst), 1);
    assert_eq!(a.pending.len(), 1);
}

#[test]
fn unchanged_poll_and_pending_edits_use_validation_but_changed_credentials_use_the_body() {
    let dav = MockDav::start();
    let c = cfg(&dav, true);
    let (mut a, _dir) = store(true);
    add(&mut a, "cached");
    let mut session = SyncSession::default();
    session
        .exchange_guarded(&c, &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true)
        .unwrap();
    dav.downloaded_bytes.store(0, Ordering::SeqCst);
    let r = session
        .exchange_guarded(&c, &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true)
        .unwrap();
    assert!(!r.downloaded && !r.uploaded);
    assert_eq!(dav.downloaded_bytes.load(Ordering::SeqCst), 0);
    assert_eq!(dav.not_modified.load(Ordering::SeqCst), 1);
    add(&mut a, "uncached edit");
    assert!(
        session
            .exchange_guarded(&c, &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true)
            .unwrap()
            .uploaded
    );
    assert_eq!(dav.downloaded_bytes.load(Ordering::SeqCst), 0);
    assert_eq!(dav.not_modified.load(Ordering::SeqCst), 1);
    let wrong_key = NextcloudCfg {
        encrypt_key: Some("wrong".into()),
        ..c.clone()
    };
    assert!(matches!(
        session.exchange_guarded(&wrong_key, &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true),
        Err(SyncError::WrongEncryptionPassword)
    ));
    // An error discards the old validation, even when the old settings return.
    let before = dav.downloaded_bytes.load(Ordering::SeqCst);
    session
        .exchange_guarded(&c, &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true)
        .unwrap();
    assert!(dav.downloaded_bytes.load(Ordering::SeqCst) > before);
}

#[test]
fn same_version_remote_replacement_is_still_adopted() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _dir) = store(true);
    add(&mut a, "old");
    sync(&c, &mut a).unwrap();
    let (mut file, _) = download(&c).unwrap().unwrap();
    file.state.task.entities.values_mut().next().unwrap().title = "server replacement".into();
    dav.set_raw(
        "/remote.php/dav/files/u/legacy/sync-data.json",
        encode(&file, true, None).unwrap().into_bytes(),
    );
    assert!(sync(&c, &mut a).unwrap().downloaded);
    assert_eq!(titles(&a), ["server replacement"]);
}

/// Run explicitly; timings are reported rather than asserted on a busy host.
#[test]
#[ignore]
fn benchmark_idle_sync() {
    let dav = MockDav::start();
    let c = cfg(&dav, true);
    let (mut a, _dir) = store(true);
    for i in 0..10_000 {
        a.stage(Action::AddTask {
            task: Task::new(&format!("Benchmark task {i}"), INBOX_PROJECT_ID),
            bottom: true,
        });
    }
    let mut session = SyncSession::default();
    session
        .exchange_guarded(&c, &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true)
        .unwrap();
    let full = Instant::now();
    for _ in 0..10 {
        exchange(&c, &mut a).unwrap();
    }
    let full = full.elapsed();
    let bytes = dav.downloaded_bytes.load(Ordering::SeqCst);
    let cached = Instant::now();
    for _ in 0..10 {
        session
            .exchange_guarded(&c, &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true)
            .unwrap();
    }
    let cached = cached.elapsed();
    eprintln!("10,000 tasks / 10 encrypted compressed idle exchanges: full={full:?}, validated={cached:?}, speedup={:.1}x, full_bytes={bytes}, validated_bytes={}",
        full.as_secs_f64() / cached.as_secs_f64(), dav.downloaded_bytes.load(Ordering::SeqCst) - bytes);
}

#[test]
#[ignore]
fn benchmark_transient_recovery() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _dir) = store(true);
    add(&mut a, "recovery fixture");
    exchange(&c, &mut a).unwrap();
    let mut baseline_successes = 0;
    let mut recovered_successes = 0;
    let mut worst_recovery = Duration::ZERO;
    // Identical matrix: ten healthy exchanges and ten with one transient 503.
    // The reference is the original single-attempt GET; no waiting is simulated.
    for i in 0..20 {
        let fault = usize::from(i % 2 == 1);
        dav.fail_gets.store(fault, Ordering::SeqCst);
        let guard: ExchangeGuard<'_> = ExchangeGuard {
            current: &|| true,
            deadline: Instant::now() + DEFAULT_EXCHANGE_TIMEOUT,
        };
        baseline_successes += usize::from(download_once(&c, &guard, None).is_ok());
        dav.fail_gets.store(fault, Ordering::SeqCst);
        let started = Instant::now();
        recovered_successes += usize::from(exchange(&c, &mut a).is_ok());
        if fault != 0 {
            worst_recovery = worst_recovery.max(started.elapsed());
        }
    }
    assert_eq!(baseline_successes, 10);
    assert_eq!(recovered_successes, 20);
    assert!(worst_recovery < Duration::from_secs(2));
    eprintln!("20 exchanges (10 healthy / 10 transient 503): single-attempt={baseline_successes}/20, bounded-retry={recovered_successes}/20, worst same-cycle recovery={worst_recovery:?}");
}

#[test]
fn fresh_device_without_data_refuses_to_create_the_file() {
    let dav = MockDav::start();
    let (mut s, _d) = store(false);
    assert!(matches!(sync(&cfg(&dav, false), &mut s), Err(SyncError::FreshState)));
    assert_eq!(dav.file_count(), 0);
}
#[test]
fn first_upload_then_download_only() {
    let dav = MockDav::start();
    let c = cfg(&dav, true);
    let (mut a, _da) = store(true);
    add(&mut a, "from A");
    let r = sync(&c, &mut a).unwrap();
    assert!(r.uploaded && r.ops_uploaded == 1 && !r.downloaded);
    assert!(a.pending.is_empty() && a.meta.last_etag.is_some() && a.meta.last_sync_version == 1);
    assert!(dav
        .raw("/remote.php/dav/files/u/legacy/sync-data.json")
        .unwrap()
        .starts_with(b"pf_CE2__"));
    // Nothing changed: the next cycle only downloads headers and uploads nothing.
    let r = sync(&c, &mut a).unwrap();
    assert!(!r.uploaded && !r.downloaded);
    let (mut b, _db) = store(false);
    let r = sync(&c, &mut b).unwrap();
    assert!(r.downloaded && !r.uploaded);
    assert_eq!(titles(&b), ["from A"]);
    assert_eq!(b.meta.last_sync_version, 1);
}
#[test]
fn two_clients_converge_by_rebasing() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _da) = store(true);
    let (mut b, _db) = store(false);
    add(&mut a, "from A");
    sync(&c, &mut a).unwrap();
    sync(&c, &mut b).unwrap();
    add(&mut b, "from B");
    add(&mut a, "from A2");
    sync(&c, &mut b).unwrap();
    sync(&c, &mut a).unwrap(); // rebases A2 onto B's upload
    sync(&c, &mut b).unwrap();
    assert_eq!(titles(&a), ["from A", "from A2", "from B"]);
    assert_eq!(titles(&a), titles(&b));
    assert_eq!(a.meta.last_sync_version, 3);
    assert!(a.pending.is_empty() && b.pending.is_empty());
    let (f, _) = download(&c).unwrap().unwrap();
    assert_eq!(f.recent_ops.len(), 3);
    assert_eq!(f.recent_ops[0].a, "HA");
    assert_eq!(f.recent_ops[2].sv, Some(3));
    assert_eq!(f.vector_clock.len(), 2);
}
#[test]
fn conflict_on_upload_is_retried() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _da) = store(true);
    add(&mut a, "x");
    dav.fail_next_put.store(true, Ordering::SeqCst);
    let r = sync(&c, &mut a).unwrap();
    assert!(r.uploaded);
    assert_eq!(dav.puts.load(Ordering::SeqCst), 2, "one 412, one success");
}
#[test]
fn relayed_ops_the_server_already_has_are_not_uploaded_twice() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _da) = store(true);
    let t = add(&mut a, "x");
    sync(&c, &mut a).unwrap();
    // The same op arrives again through a peer (same id, foreign client): queued locally,
    // but the server's op list must not grow.
    let mut b_clock = Default::default();
    let action = Action::UpdateTask {
        id: t.id.clone(),
        changes: [("title".to_string(), serde_json::json!("y"))].into_iter().collect(),
    };
    let mut op = action.to_op("peer", &mut b_clock);
    let (f, _) = download(&c).unwrap().unwrap();
    op.id = f.recent_ops[0].id.clone();
    assert!(a.apply_remote(op, action));
    let r = sync(&c, &mut a).unwrap();
    assert!(r.uploaded);
    let (f, _) = download(&c).unwrap().unwrap();
    assert_eq!(f.recent_ops.len(), 1, "no duplicate op id on the server");
    assert_eq!(
        f.state.task.entities[&t.id].title, "y",
        "the state still carries the change"
    );
}
#[test]
fn archives_ride_beside_the_state_and_come_back() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _da) = store(true);
    let t = add(&mut a, "done");
    a.dispatch(Action::UpdateTask {
        id: t.id.clone(),
        changes: [("isDone".to_string(), serde_json::json!(true))].into_iter().collect(),
    });
    let done = a.state.task.entities[&t.id].clone();
    a.dispatch(Action::MoveToArchive {
        tasks: vec![done],
        sub_tasks: vec![],
    });
    sync(&c, &mut a).unwrap();
    let (f, _) = download(&c).unwrap().unwrap();
    assert!(f.archive_young.is_some(), "archive is a top-level envelope field");
    assert!(
        f.state.rest.get("archiveYoung").is_none(),
        "and not duplicated inside state"
    );
    let (mut b, _db) = store(false);
    sync(&c, &mut b).unwrap();
    assert_eq!(b.state.rest["archiveYoung"]["task"]["ids"].as_array().unwrap().len(), 1);
}
#[test]
fn wrong_password_and_unknown_versions_are_reported() {
    let dav = MockDav::start();
    let (mut a, _da) = store(true);
    add(&mut a, "x");
    sync(&cfg(&dav, true), &mut a).unwrap();
    let mut wrong = cfg(&dav, true);
    wrong.encrypt_key = Some("nope".into());
    let (mut b, _db) = store(false);
    let error = sync(&wrong, &mut b).unwrap_err();
    assert!(matches!(error, SyncError::WrongEncryptionPassword));
    assert_eq!(error.kind(), SyncFailureKind::EncryptionPasswordWrong);
    let mut none = cfg(&dav, false);
    none.encrypt_key = None;
    assert!(matches!(sync(&none, &mut b), Err(SyncError::Encrypted)));
    assert!(matches!(
        decode("pf_2__{\"version\":3}", None),
        Err(SyncError::Version(3))
    ));
    assert!(matches!(decode("pf_2__{}", None), Err(SyncError::Parse(_))));
    let f = SyncFile {
        schema_version: SCHEMA_VERSION + 1,
        ..decode(
            &encode(
                &SyncFile {
                    version: 2,
                    sync_version: 0,
                    schema_version: SCHEMA_VERSION,
                    vector_clock: VectorClock::new(),
                    last_modified: 0,
                    client_id: "c".into(),
                    state: AppData::fresh(),
                    archive_young: None,
                    archive_old: None,
                    recent_ops: vec![],
                    oldest_op_sync_version: None,
                },
                false,
                None,
            )
            .unwrap(),
            None,
        )
        .unwrap()
    };
    assert!(matches!(
        decode(&encode(&f, false, None).unwrap(), None),
        Err(SyncError::Schema(_))
    ));
}
#[test]
fn recent_ops_are_capped() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut a, _da) = store(true);
    // Queue the ops directly: dispatching two thousand tasks would rewrite the store two
    // thousand times, which is not what this test is about.
    for i in 0..(MAX_RECENT_OPS + 5) {
        let action = Action::AddTask {
            task: Task::new(&format!("t{i}"), INBOX_PROJECT_ID),
            bottom: true,
        };
        momentum_oplog::apply(&mut a.state, &action);
        let op = action.to_op(&a.meta.client_id.clone(), &mut a.meta.vector_clock);
        a.pending.push(momentum_store::Pending { op, action });
    }
    sync(&c, &mut a).unwrap();
    let (f, _) = download(&c).unwrap().unwrap();
    assert_eq!(f.recent_ops.len(), MAX_RECENT_OPS);
    assert_eq!(f.oldest_op_sync_version, Some(1));
}

#[test]
fn exchange_does_not_persist_before_the_owner_commits() {
    let dav = MockDav::start();
    let c = cfg(&dav, false);
    let (mut remote, _remote_dir) = store(true);
    add(&mut remote, "Remote");
    sync(&c, &mut remote).unwrap();
    let (mut local, dir) = store(false);
    add(&mut local, "Local");
    let files = ["state.json", "pending.json", "meta.json"];
    let before: Vec<_> = files
        .iter()
        .map(|f| std::fs::read(dir.path().join(f)).unwrap())
        .collect();
    let report = exchange(&c, &mut local).unwrap();
    assert!(report.downloaded && report.uploaded);
    assert_eq!(titles(&local), ["Local", "Remote"]);
    assert!(local.pending.is_empty());
    for (name, bytes) in files.iter().zip(before) {
        assert_eq!(
            std::fs::read(dir.path().join(name)).unwrap(),
            bytes,
            "exchange changed {name}"
        );
    }
    local.save().unwrap();
    assert_eq!(titles(&Store::load(dir.path().to_path_buf())), ["Local", "Remote"]);
}

#[test]
fn cancelled_exchange_performs_no_requests() {
    let dav = MockDav::start();
    let (mut local, _dir) = store(true);
    add(&mut local, "Keep local");
    assert!(matches!(
        exchange_guarded(&cfg(&dav, false), &mut local, DEFAULT_EXCHANGE_TIMEOUT, || false),
        Err(SyncError::Cancelled)
    ));
    assert_eq!(dav.gets.load(Ordering::SeqCst), 0);
    assert_eq!(dav.puts.load(Ordering::SeqCst), 0);
    assert_eq!(local.pending.len(), 1);
}

#[test]
fn connection_probe_is_read_only_and_accepts_a_missing_collection() {
    let dav = MockDav::start();
    dav.missing_collection.store(true, Ordering::SeqCst);
    probe_guarded(&cfg(&dav, false), Duration::from_secs(1), || true).unwrap();
    assert_eq!(dav.propfinds.load(Ordering::SeqCst), 2);
    assert_eq!(dav.gets.load(Ordering::SeqCst), 0);
    assert_eq!(dav.puts.load(Ordering::SeqCst), 0);
    assert_eq!(dav.collections.load(Ordering::SeqCst), 0);
    assert_eq!(dav.file_count(), 0);
}

#[test]
fn connection_probe_reports_authentication_cancellation_and_deadline() {
    let dav = MockDav::start();
    dav.reject_authentication.store(true, Ordering::SeqCst);
    assert!(matches!(
        probe_guarded(&cfg(&dav, false), Duration::from_secs(1), || true),
        Err(SyncError::Http(ureq::Error::StatusCode(401)))
    ));
    dav.reject_authentication.store(false, Ordering::SeqCst);
    assert!(matches!(
        probe_guarded(&cfg(&dav, false), Duration::from_secs(1), || false),
        Err(SyncError::Cancelled)
    ));
    assert!(matches!(
        probe_guarded(&cfg(&dav, false), Duration::ZERO, || true),
        Err(SyncError::Deadline)
    ));
}

#[test]
fn missing_collection_is_created_before_retrying_upload() {
    let dav = MockDav::start();
    dav.missing_collection.store(true, Ordering::SeqCst);
    let (mut local, _dir) = store(true);
    add(&mut local, "New folder task");
    let report = sync(&cfg(&dav, false), &mut local).unwrap();
    assert!(report.uploaded);
    assert_eq!(report.ops_uploaded, 1);
    assert_eq!(dav.collections.load(Ordering::SeqCst), 1);
    assert_eq!(dav.puts.load(Ordering::SeqCst), 2);
    assert_eq!(dav.file_count(), 1);
    assert!(local.pending.is_empty());
    let (mut peer, _peer_dir) = store(false);
    assert!(sync(&cfg(&dav, false), &mut peer).unwrap().downloaded);
    assert_eq!(titles(&peer), ["New folder task"]);
}

#[test]
fn a_cut_off_upload_is_reported_and_never_replaces_the_previous_copy() {
    let dav = MockDav::start();
    let (mut a, _da) = store(true);
    add(&mut a, "first");
    sync(&cfg(&dav, false), &mut a).unwrap();
    let before = dav.raw("/remote.php/dav/files/u/legacy/sync-data.json").unwrap();
    let headers = dav.last_put_headers.lock().unwrap().clone();
    assert_eq!(
        headers.get("x-expected-entity-length").map(String::as_str),
        Some(before.len().to_string().as_str())
    );
    assert!(headers
        .get("oc-checksum")
        .is_some_and(|c| c.starts_with("SHA1:") && c.len() == 45));

    add(&mut a, "second");
    dav.keep_only_next_put.store(before.len() / 2, Ordering::SeqCst);
    let error = sync(&cfg(&dav, false), &mut a).unwrap_err();
    assert!(matches!(error, SyncError::UploadIncomplete { kept, sent } if kept < sent));
    assert_eq!(error.kind(), SyncFailureKind::UploadIncomplete);
    assert_eq!(a.pending.len(), 1, "the edit stays pending for the next exchange");
    // The mock, like a streaming proxy, kept the partial body; the client reported it
    // instead of clearing its pending edit or trusting the returned ETag.
    assert_ne!(
        dav.raw("/remote.php/dav/files/u/legacy/sync-data.json").unwrap(),
        before
    );
    assert_ne!(a.meta.last_etag.as_deref(), None);
}

#[test]
fn a_damaged_server_copy_is_told_apart_from_a_wrong_password_and_can_be_replaced() {
    let dav = MockDav::start();
    let (mut a, _da) = store(true);
    add(&mut a, "kept on a");
    sync(&cfg(&dav, true), &mut a).unwrap();
    let (mut b, _db) = store(false);
    sync(&cfg(&dav, true), &mut b).unwrap();
    add(&mut b, "pending on b");

    // Truncate the encrypted body to a length no base64 text can have.
    let path = "/remote.php/dav/files/u/legacy/sync-data.json";
    let mut damaged = dav.raw(path).unwrap();
    let body_start = damaged.windows(2).position(|w| w == b"__").unwrap() + 2;
    // A padded base64 body is a multiple of four; drop three bytes so no decoder accepts it.
    let cut = body_start + ((damaged.len() - body_start) / 4) * 4 - 3;
    damaged.truncate(cut);
    dav.set_raw(path, damaged.clone());

    let error = sync(&cfg(&dav, true), &mut a).unwrap_err();
    assert!(matches!(error, SyncError::Decrypt(_)), "{error}");
    assert_eq!(error.kind(), SyncFailureKind::RemoteFileDamaged);
    assert!(matches!(sync(&cfg(&dav, true), &mut b), Err(SyncError::Decrypt(_))));

    add(&mut a, "edited on a while damaged");
    let report = replace_remote(&cfg(&dav, true), &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true).unwrap();
    assert!(report.uploaded && !report.downloaded);
    assert_eq!(dav.copies.load(Ordering::SeqCst), 1);
    assert_eq!(
        dav.raw("/remote.php/dav/files/u/legacy/sync-data.json.damaged")
            .unwrap(),
        damaged
    );
    assert!(a.pending.is_empty());
    assert_eq!(titles(&a), vec!["edited on a while damaged", "kept on a"]);

    // The other device downloads the replacement and re-applies its own pending edit.
    let report = sync(&cfg(&dav, true), &mut b).unwrap();
    assert!(report.downloaded && report.uploaded);
    assert_eq!(
        titles(&b),
        vec!["edited on a while damaged", "kept on a", "pending on b"]
    );
    sync(&cfg(&dav, true), &mut a).unwrap();
    assert_eq!(titles(&a), titles(&b));
}

#[test]
fn replace_remote_refuses_a_fresh_device_and_works_without_a_server_copy() {
    let dav = MockDav::start();
    let (mut fresh, _d) = store(false);
    assert!(matches!(
        replace_remote(&cfg(&dav, false), &mut fresh, DEFAULT_EXCHANGE_TIMEOUT, || true),
        Err(SyncError::FreshState)
    ));
    let (mut a, _da) = store(true);
    add(&mut a, "only here");
    replace_remote(&cfg(&dav, false), &mut a, DEFAULT_EXCHANGE_TIMEOUT, || true).unwrap();
    assert_eq!(
        dav.copies.load(Ordering::SeqCst),
        0,
        "nothing to park when the file is absent"
    );
    let (mut b, _db) = store(false);
    sync(&cfg(&dav, false), &mut b).unwrap();
    assert_eq!(titles(&b), vec!["only here"]);
}
