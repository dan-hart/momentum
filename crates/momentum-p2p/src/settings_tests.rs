// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
struct Settings {
    enabled: AtomicBool,
    out: String,
    received: Mutex<Vec<String>>,
    failed: Mutex<Vec<String>>,
}
impl Settings {
    fn new(value: &str) -> Arc<Self> {
        Arc::new(Self {
            enabled: AtomicBool::new(true),
            out: value.into(),
            received: Mutex::new(vec![]),
            failed: Mutex::new(vec![]),
        })
    }
}
impl SettingsHandler for Settings {
    fn enabled(&self) -> bool {
        self.enabled.load(Ordering::SeqCst)
    }
    fn outgoing(&self) -> Result<String> {
        Ok(self.out.clone())
    }
    fn receive(&self, _peer: &str, json: &str) -> Result<()> {
        self.received.lock().unwrap().push(json.into());
        Ok(())
    }
    fn failed(&self, error: String) {
        self.failed.lock().unwrap().push(error);
    }
}
fn node(dir: &Path, id: &str) -> P2p {
    P2p::start(
        dir.join(id),
        id,
        id,
        Box::new(FileKeyStore::new(dir.join(format!("{id}-keys"))).unwrap()),
        0,
    )
    .unwrap()
}
fn trust(a: &P2p, b: &P2p) {
    b.handler.set_app_key(&a.handler.app_key().unwrap()).unwrap();
    a.handler
        .remember(
            &b.identity,
            &b.handler.device_keys().unwrap().fingerprint(),
            Some(([127, 0, 0, 1], b.listen_addr().port()).into()),
        )
        .unwrap();
    b.handler
        .remember(
            &a.identity,
            &a.handler.device_keys().unwrap().fingerprint(),
            Some(([127, 0, 0, 1], a.listen_addr().port()).into()),
        )
        .unwrap();
}
fn tasks(a: &P2p, b: &P2p) {
    let ticket = a
        .sync_with(
            &a.devices()
                .into_iter()
                .find(|p| p.device_id == b.identity.device_id)
                .unwrap(),
        )
        .unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(Event::TaskFinished { ticket: t, result }) = a.events().try_recv().unwrap() {
            if t == ticket.0 {
                assert!(matches!(result, SyncResult::Success), "{result:?}");
                break;
            }
        }
        assert!(Instant::now() < until);
        std::thread::sleep(Duration::from_millis(5));
    }
}
#[test]
fn a_pairing_or_a_failed_route_never_overwrites_the_successful_ip() {
    let dir = tempfile::tempdir().unwrap();
    let a = node(dir.path(), "a");
    let b = node(dir.path(), "b");
    trust(&a, &b);
    let lan = a.devices()[0].address;
    let mut device = DeviceInfo {
        identity: b.identity.clone(),
        address: Some("100.72.1.2:60000".parse().unwrap()),
        fingerprint: Some(b.handler.device_keys().unwrap().fingerprint().into()),
        linked: true,
        last_seen: None,
    };
    a.received_from(&device, &[], false);
    assert_eq!(a.devices()[0].last_sync_ip, None);
    assert!(a.received_from(&device, &[], true));
    assert_eq!(a.devices()[0].address, lan);
    assert_eq!(a.devices()[0].last_sync_ip, device.address.map(|x| x.ip()));
    let observed = a.devices()[0].last_sync_ip;
    device.address = lan;
    device.fingerprint = None;
    assert!(!a.sent_to(&device));
    assert_eq!(a.devices()[0].last_sync_ip, observed);
    a.shutdown();
    drop(a);
    let a = node(dir.path(), "a");
    assert_eq!(a.devices()[0].last_sync_ip, observed);
    device.fingerprint = Some(b.handler.device_keys().unwrap().fingerprint().into());
    assert!(a.sent_to(&device));
    assert_eq!(a.devices()[0].last_sync_ip, lan.map(|x| x.ip()));
    a.unlink("b").unwrap();
    assert!(!a.sent_to(&device));
    a.shutdown();
    b.shutdown();
}

/// Uses only two disposable listeners on this host. No real profile or remote device.
#[test]
#[ignore = "requires a connected Tailscale interface"]
fn local_tunnel_is_used_after_lan_exchange_and_falls_back_when_unavailable() {
    let dir = tempfile::tempdir().unwrap();
    let a = node(dir.path(), "a");
    let b = node(dir.path(), "b");
    trust(&a, &b);
    let settings = Settings::new("fixture");
    settings.enabled.store(false, Ordering::SeqCst);
    for node in [&a, &b] {
        node.set_prefer_tailscale(true).unwrap();
        node.configure_settings(settings.clone()).unwrap();
    }
    tasks(&a, &b);
    let advertised = a.journal().settings_peers["b"].tailscale.expect("no local tunnel");
    let fallback = a.devices()[0].address.unwrap();
    let exchange = |expected| {
        let ticket = a.sync_all().unwrap();
        let until = Instant::now() + Duration::from_secs(12);
        let mut success = false;
        while Instant::now() < until {
            match a.events().try_recv().unwrap() {
                Some(Event::SyncFinished {
                    device,
                    result: SyncResult::Success,
                    ..
                }) => {
                    assert!(device.address == Some(expected), "unexpected destination");
                    a.sent_to(&device);
                    success = true;
                }
                Some(Event::TaskFinished { ticket: t, .. }) if t == ticket.0 => break,
                _ => std::thread::sleep(Duration::from_millis(5)),
            }
        }
        assert!(success);
        assert!(a.devices()[0].last_sync_ip == Some(expected.ip()));
        assert!(a.devices()[0].address == Some(fallback));
    };
    exchange(advertised);
    // A port released by our own temporary socket simulates a stale hint.
    let unused = std::net::TcpListener::bind((advertised.ip(), 0))
        .unwrap()
        .local_addr()
        .unwrap();
    a.journal().settings_peers.get_mut("b").unwrap().tailscale = Some(unused);
    exchange(fallback);
    a.shutdown();
    b.shutdown();
}

#[test]
fn route_hint_is_optional_and_withdrawn_over_the_paired_channel() {
    let dir = tempfile::tempdir().unwrap();
    let a = node(dir.path(), "a");
    let b = node(dir.path(), "b");
    trust(&a, &b);
    let settings = Settings::new("fixture");
    settings.enabled.store(false, Ordering::SeqCst);
    a.configure_settings(settings.clone()).unwrap();
    b.configure_settings(settings.clone()).unwrap();
    let original = serde_json::to_string(&a.journal().settings_own).unwrap();
    assert!(!original.contains("tailscale"));
    let hint = Some("100.72.1.1:52345".parse().unwrap());
    a.journal().settings_own.as_mut().unwrap().tailscale = hint;
    tasks(&a, &b);
    assert_eq!(b.journal().settings_peers["a"].tailscale, hint);
    a.configure_settings(settings).unwrap();
    tasks(&a, &b);
    assert_eq!(b.journal().settings_peers["a"].tailscale, None);
    a.shutdown();
    b.shutdown();
}

#[test]
fn optional_channel_negotiates_and_never_leaks_values_into_task_state() {
    let d = tempfile::tempdir().unwrap();
    let a = node(d.path(), "a");
    let b = node(d.path(), "b");
    trust(&a, &b);
    let ah = Settings::new("settings-a");
    let bh = Settings::new("settings-b");
    a.configure_settings(ah.clone()).unwrap();
    b.configure_settings(bh.clone()).unwrap();
    tasks(&a, &b);
    a.sync_settings_with(&a.devices()[0]).unwrap();
    assert!(ah.received.lock().unwrap().contains(&"settings-b".into()));
    assert!(bh.received.lock().unwrap().contains(&"settings-a".into()));
    let (tx, rx) = std::sync::mpsc::channel();
    a.engine
        .run(move |e| {
            tx.send(e.state().lock().unwrap().snapshot()).unwrap();
            Ok(())
        })
        .unwrap();
    let entries = rx.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(!format!("{entries:?}").contains("settings-a"));
    bh.enabled.store(false, Ordering::SeqCst);
    b.configure_settings(bh.clone()).unwrap();
    tasks(&a, &b);
    let count = bh.received.lock().unwrap().len();
    assert!(a.sync_settings_with(&a.devices()[0]).is_err());
    assert_eq!(bh.received.lock().unwrap().len(), count);
    bh.enabled.store(true, Ordering::SeqCst);
    b.configure_settings(bh).unwrap();
    tasks(&a, &b);
    assert!(a.sync_settings_with(&a.devices()[0]).is_ok());
    a.shutdown();
    b.shutdown();
}
#[test]
fn old_peer_reports_unsupported_without_breaking_task_sync() {
    let d = tempfile::tempdir().unwrap();
    let a = node(d.path(), "a");
    let old = node(d.path(), "old");
    trust(&a, &old);
    a.configure_settings(Settings::new("settings-a")).unwrap();
    tasks(&a, &old);
    let error = a.sync_settings_with(&a.devices()[0]).unwrap_err().to_string();
    assert!(error.contains("unsupported"), "{error}");
    // The former channel used transfer success as a global acknowledgement.
    // Its capability must be rejected before any v2 settings are published.
    old.journal().settings_own = Some(settings::SettingsCapability {
        tailscale: None,
        device_id: old.identity.device_id.clone(),
        version: 1,
        port: old.listen_addr().port(),
    });
    tasks(&a, &old);
    let error = a.sync_settings_with(&a.devices()[0]).unwrap_err().to_string();
    assert!(error.contains("unsupported settings channel version"), "{error}");
    tasks(&a, &old);
    a.shutdown();
    old.shutdown();
}
