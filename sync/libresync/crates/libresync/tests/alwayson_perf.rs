//! Release benchmark with disposable state. Measures import through durable reception.
use libresync::{
    companion::{invitation_qr, momentum_manifest, MomentumAdapter},
    DeviceMetadata, ManagedRecord, MemoryKeyStore, Session, SessionConfig, SessionInvitation,
    SyncRecord,
};
use std::{
    sync::Arc,
    thread::sleep,
    time::{Duration, Instant},
};
fn start(dir: &std::path::Path, name: &str) -> Session {
    let hub = name == "hub";
    let mut cfg = SessionConfig::new(
        dir.join(name),
        DeviceMetadata {
            display_name: name.into(),
            device_kind: if hub { "desktop" } else { "phone" }.into(),
            role: if hub { "companion" } else { "application" }.into(),
            manifest: momentum_manifest(),
        },
    );
    cfg.advertise = false;
    #[cfg(feature = "incremental")]
    {
        cfg.incremental = true;
    }
    cfg.listen = "127.0.0.1:0".parse().unwrap();
    if hub {
        cfg.recovery_retention = 5;
    }

    let s = Session::open(
        cfg.with_adapter(Arc::new(MomentumAdapter)).unwrap(),
        Arc::new(MemoryKeyStore::new()),
    )
    .unwrap();
    s.start().unwrap();
    s
}
fn join(s: &Session, hub: &Session) {
    let inv = hub.create_invitation(Duration::from_secs(120)).unwrap();
    let qr = invitation_qr(&inv).unwrap();
    assert!(qr.contains("<svg"));
    let data = inv.encode().unwrap();
    println!(
        "invitation bytes={} qr width with border={}",
        data.len(),
        qr.split("viewBox=\"0 0 ")
            .nth(1)
            .unwrap()
            .split(' ')
            .next()
            .unwrap()
    );
    s.connect(&SessionInvitation::decode(&data).unwrap())
        .unwrap();
    let begin = Instant::now();
    while s.snapshot().unwrap().peers[0].received.epoch.is_empty()
        || hub
            .snapshot()
            .unwrap()
            .peers
            .iter()
            .any(|p| p.received.epoch.is_empty())
    {
        assert!(begin.elapsed().as_secs() < 10);
        sleep(Duration::from_millis(10));
    }
}
fn make(n: usize) -> ManagedRecord {
    let input = include_str!("fixtures/momentum-766064b.json")
        .replace(
            "01a0f9a4-a257-7e22-a50c-bf8325ea6dad",
            &format!("01a0f9a4-a257-7e22-a50c-{:012x}", n),
        )
        .replace(
            "01a0f9a4-a256-76a0-8ee6-20757212d5c9",
            &format!("01a0f9a4-a256-76a0-8ee6-{:012x}", n),
        );
    let mut op: SyncRecord = serde_json::from_value(
        serde_json::from_str::<serde_json::Value>(&input).unwrap()["records"][0].clone(),
    )
    .unwrap();
    op.clock.counter = n as u64 + 1;
    for c in op.field_clocks.values_mut() {
        c.counter = n as u64 + 1;
    }
    MomentumAdapter::encode(&op).unwrap()
}
fn wait_for(s: &Session, r: &ManagedRecord, since: Instant) {
    while s.get("ops", &r.id).unwrap().is_none() {
        assert!(
            since.elapsed() < Duration::from_secs(120),
            "delivery timeout"
        );
        sleep(Duration::from_micros(350));
    }
}
fn arg(k: &str, d: usize) -> usize {
    std::env::var(k)
        .ok()
        .map(|x| x.parse().unwrap())
        .unwrap_or(d)
}
#[test]
#[ignore = "release performance study"]
fn measure_hub() {
    let d = tempfile::tempdir().unwrap();

    let n = arg("SAMPLES", 11);
    let preload = arg("PRELOAD", 10_000);
    let hub = start(d.path(), "hub");
    let a = start(d.path(), "writer");
    let b = start(d.path(), "reader");
    join(&a, &hub);
    join(&b, &hub);
    assert_eq!(hub.snapshot().unwrap().peers.len(), 2);
    assert_eq!(a.snapshot().unwrap().peers.len(), 1);
    assert_eq!(b.snapshot().unwrap().peers.len(), 1);
    let warm = (0..=preload).map(make).collect::<Vec<_>>();
    let begin = Instant::now();
    a.import_records(&warm).unwrap();
    wait_for(&hub, &warm[0], begin);

    wait_for(&b, &warm[0], begin);
    println!(
        "warm {} ops in {:?}, store {} KB",
        preload + 1,
        begin.elapsed(),
        std::fs::read_dir(d.path().join("hub"))
            .unwrap()
            .map(|f| f.unwrap().metadata().unwrap().len())
            .sum::<u64>()
            / 1000
    );
    sleep(Duration::from_millis(320));
    for j in 1..=n {
        let record = make(preload + j);
        sleep(Duration::from_millis(105 + ((j * 73) % 291) as u64));
        let t = Instant::now();
        a.import_records(std::slice::from_ref(&record)).unwrap();
        let local = t.elapsed();
        wait_for(&hub, &record, t);
        let stored = t.elapsed();

        wait_for(&b, &record, t);
        let arrived = t.elapsed();
        assert_eq!(b.get("ops", &record.id).unwrap().unwrap(), record.value);
        println!(
            "sample {} {:.2} {:.2} {:.2}",
            j,
            local.as_secs_f64() * 1e3,
            stored.as_secs_f64() * 1e3,
            arrived.as_secs_f64() * 1e3
        );
    }
    assert_eq!(b.records("ops").unwrap().len(), n + preload + 1);
    for s in [&a, &b, &hub] {
        for k in 0..=n + preload {
            let row = make(k);
            assert_eq!(s.get("ops", &row.id).unwrap().as_ref(), Some(&row.value));
        }
        s.shutdown().unwrap();
    }
}

#[cfg(feature = "incremental")]
#[test]
fn incremental_retains_exact_history_on_restart_without_rewriting_old_rows() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(MemoryKeyStore::new());
    let open = || {
        let mut cfg = SessionConfig::new(
            root.path(),
            DeviceMetadata {
                display_name: "hub".into(),
                device_kind: "desktop".into(),
                role: "companion".into(),
                manifest: momentum_manifest(),
            },
        );
        cfg.advertise = false;
        cfg.listen = "127.0.0.1:0".parse().unwrap();
        cfg.incremental = true;
        Session::open(
            cfg.with_adapter(Arc::new(MomentumAdapter)).unwrap(),
            keys.clone(),
        )
        .unwrap()
    };
    let s = open();
    let mut expected = (0..1024).map(make).collect::<Vec<_>>();
    s.import_records(&expected).unwrap();
    assert!(
        std::fs::metadata(root.path().join("session.enc"))
            .unwrap()
            .len()
            < 1024,
        "full history rewritten to the monolithic journal"
    );
    let mut conflict = make(33);
    let mut decoded = MomentumAdapter::decode(&conflict).unwrap();
    decoded
        .fields
        .insert("action".into(), libresync::FieldValue::String("{}".into()));
    conflict = MomentumAdapter::encode(&decoded).unwrap();
    assert!(s.import_records(&[make(1024), conflict]).is_err());
    assert!(s.get("ops", &make(1024).id).unwrap().is_none());
    let mut tombstone = MomentumAdapter::decode(&expected[25]).unwrap();
    tombstone.tombstone = true;
    tombstone.clock.counter += 1;
    tombstone.fields.clear();
    tombstone.field_clocks.clear();
    expected[25] = MomentumAdapter::encode(&tombstone).unwrap();
    s.import_records(&[expected[25].clone()]).unwrap();
    drop(s);
    let reopened = open();
    reopened.import_records(&[make(25)]).unwrap();
    assert!(reopened.get("ops", &expected[25].id).unwrap().is_none());
    expected.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(reopened.records("ops").unwrap(), expected);
}

#[cfg(feature = "incremental")]
mod safety {
    use super::*;
    use libresync::{FileKeyStore, SessionPhase};
    use std::path::Path;
    fn open(root: &Path, incremental: bool) -> libresync::Result<Session> {
        let mut cfg = SessionConfig::new(
            root.join("data"),
            DeviceMetadata {
                display_name: "temporary".into(),
                device_kind: "desktop".into(),
                role: "companion".into(),
                manifest: momentum_manifest(),
            },
        );
        cfg.listen = "127.0.0.1:0".parse().unwrap();
        cfg.advertise = false;
        cfg.incremental = incremental;
        Session::open(
            cfg.with_adapter(Arc::new(MomentumAdapter))?,
            Arc::new(FileKeyStore::new(root.join("test-keys"))?),
        )
    }
    fn db(root: &Path) -> rusqlite::Connection {
        rusqlite::Connection::open(root.join("data/session.db")).unwrap()
    }
    #[test]
    fn disk_error_fences_writes_and_rolls_back_both_head_and_data() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let s = open(root, true).unwrap();
        s.import_records(&[make(0)]).unwrap();
        db(root).execute_batch("CREATE TRIGGER simulate_disk_error BEFORE INSERT ON state WHEN new.seq=0 BEGIN SELECT RAISE(ABORT, 'write failure'); END;").unwrap();
        assert!(s.import_records(&[make(1), make(2)]).is_err());
        assert_eq!(s.snapshot().unwrap().phase, SessionPhase::Failed);
        assert_eq!(s.records("ops").unwrap(), [make(0)]);
        assert!(s.import_records(&[make(2)]).is_err());
        drop(s);
        db(root)
            .execute_batch("DROP TRIGGER simulate_disk_error")
            .unwrap();
        let s = open(root, true).unwrap();
        assert_eq!(s.records("ops").unwrap(), [make(0)]);
        s.import_records(&[make(1), make(2)]).unwrap();
        assert_eq!(s.records("ops").unwrap().len(), 3);
    }
    #[test]
    fn missing_corrupted_or_foreign_state_never_bootstraps_an_empty_session() {
        let lost = tempfile::tempdir().unwrap();
        drop(open(lost.path(), true).unwrap());
        std::fs::remove_file(lost.path().join("data/session.db")).unwrap();
        std::fs::remove_file(lost.path().join("data/session.enc")).unwrap();
        assert!(open(lost.path(), true).is_err());
        for damage in [
            "DELETE FROM state WHERE seq=1",
            "UPDATE state SET body=zeroblob(70) WHERE seq=1",
            "UPDATE state SET body=(SELECT body FROM state WHERE seq=2) WHERE seq=1",
            "DELETE FROM state WHERE seq=0",
        ] {
            let root = tempfile::tempdir().unwrap();
            let root = root.path();
            let s = open(root, true).unwrap();
            s.import_records(&[make(0), make(1)]).unwrap();
            drop(s);
            assert!(open(root, false).is_err());
            db(root).execute_batch(damage).unwrap();
            assert!(open(root, true).is_err());
        }
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let s = open(root, false).unwrap();
        s.import_records(&[make(0)]).unwrap();
        drop(s);
        assert!(open(root, true).is_err());
        assert_eq!(
            open(root, false).unwrap().records("ops").unwrap(),
            [make(0)]
        );
    }
    #[test]
    fn killed_after_commit_retains_all_records_and_rejects_replay_collisions() {
        if let Some(dir) = std::env::var_os("LIBRESYNC_TEST_CRASH_ROOT") {
            let s = open(Path::new(&dir), true).unwrap();
            s.import_records(&(0..10001).map(make).collect::<Vec<_>>())
                .unwrap();
            std::process::exit(77);
        }
        let temp = tempfile::tempdir().unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .env("LIBRESYNC_TEST_CRASH_ROOT", temp.path())
            .args([
                "--exact",
                "safety::killed_after_commit_retains_all_records_and_rejects_replay_collisions",
            ])
            .status()
            .unwrap();
        assert_eq!(result.code(), Some(77));
        let s = open(temp.path(), true).unwrap();
        for k in 0..10001 {
            let r = make(k);
            assert_eq!(s.get("ops", &r.id).unwrap(), Some(r.value));
        }
        s.import_records(&[make(3), make(9999)]).unwrap();
        assert_eq!(s.records("ops").unwrap().len(), 10001);
        let file = std::fs::read(temp.path().join("data/session.db")).unwrap();
        assert!(!file.windows(22).any(|w| w == b"momentum-fixture-phone"));
    }
    #[test]
    fn incremental_hub_offline_forwarding_reopen_with_tombstone_and_exact_receipt() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let hub = open(root, true).unwrap();
        hub.start().unwrap();
        let a = start(root, "a");
        join(&a, &hub);
        let rows = (0..10001).map(make).collect::<Vec<_>>();
        a.import_records(&rows).unwrap();
        wait_for(&hub, &rows[10000], Instant::now());
        let mut deletion = MomentumAdapter::decode(&rows[3]).unwrap();
        deletion.clock.counter += 20000;
        deletion.tombstone = true;
        deletion.fields.clear();
        deletion.field_clocks.clear();
        let deletion = MomentumAdapter::encode(&deletion).unwrap();
        a.import_records(std::slice::from_ref(&deletion)).unwrap();
        let begin = Instant::now();
        while a.snapshot().unwrap().peers[0].stored.sequence < 10002 {
            assert!(begin.elapsed() < Duration::from_secs(60));
            sleep(Duration::from_millis(10));
        }
        assert_eq!(a.snapshot().unwrap().peers[0].applied.sequence, 0);
        let identity = hub.snapshot().unwrap().identity;
        a.shutdown().unwrap();
        hub.shutdown().unwrap();
        drop(hub);
        let hub = open(root, true).unwrap();
        assert_eq!(hub.snapshot().unwrap().identity, identity);
        hub.start().unwrap();
        let b = start(root, "b");
        join(&b, &hub);
        wait_for(&b, &rows[10000], Instant::now());
        let inbox = b.application_inbox().unwrap();
        assert_eq!(inbox.records.len(), 10001);
        assert!(inbox.records.contains(&deletion));
        for (k, r) in rows.iter().enumerate() {
            if k != 3 {
                assert_eq!(b.get("ops", &r.id).unwrap().as_ref(), Some(&r.value));
            }
        }
        b.import_records(&[make(3)]).unwrap();
        assert!(b.get("ops", &deletion.id).unwrap().is_none());
        b.shutdown().unwrap();
        hub.shutdown().unwrap();
    }
}

#[cfg(feature = "incremental")]
#[test]
fn approved_merge_keeps_a_separate_recoverable_snapshot_and_a_small_head() {
    let root = tempfile::tempdir().unwrap();
    let keys = Arc::new(MemoryKeyStore::new());
    let open = || {
        let mut cfg = SessionConfig::new(
            root.path().join("server"),
            DeviceMetadata {
                display_name: "test".into(),
                device_kind: "desktop".into(),
                role: "companion".into(),
                manifest: momentum_manifest(),
            },
        );
        cfg.advertise = false;
        cfg.listen = "127.0.0.1:0".parse().unwrap();
        cfg.incremental = true;
        Session::open(
            cfg.with_adapter(Arc::new(MomentumAdapter)).unwrap(),
            keys.clone(),
        )
        .unwrap()
    };
    let hub = open();
    hub.start().unwrap();
    let peer = start(root.path(), "new");
    let peer_id = peer.snapshot().unwrap().identity.device_id;
    let old = (0..1024).map(make).collect::<Vec<_>>();
    hub.import_records(&old).unwrap();
    peer.import_records(&[make(1024)]).unwrap();
    peer.connect(&hub.create_invitation(Duration::from_secs(60)).unwrap())
        .unwrap();
    let started = Instant::now();
    let preview = loop {
        if let Some(p) = hub.bootstrap_preview(&peer_id).unwrap() {
            break p;
        }
        assert!(started.elapsed() < Duration::from_secs(10));
        sleep(Duration::from_millis(10));
    };
    hub.resolve_bootstrap(&preview, libresync::BootstrapDecision::Merge)
        .unwrap();
    peer.shutdown().unwrap();
    hub.shutdown().unwrap();
    drop(hub);
    let hub = open();
    assert_eq!(hub.records("ops").unwrap().len(), 1025);
    assert_eq!(hub.recovery_snapshots().unwrap()[0].records, old);
    hub.import_records(&[make(1025)]).unwrap();
    let db = rusqlite::Connection::open(root.path().join("server/session.db")).unwrap();
    let bytes: i64 = db
        .query_row("SELECT length(body) FROM state WHERE seq=0", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(
        bytes < 32768,
        "a previous backup was rewritten with every edit, {bytes} bytes"
    );
    hub.prune_recovery_snapshots(0).unwrap();
    drop(hub);
    let hub = open();
    assert!(hub.recovery_snapshots().unwrap().is_empty());
    assert_eq!(hub.records("ops").unwrap().len(), 1026);
}
