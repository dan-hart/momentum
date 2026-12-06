// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
fn capability(url: &str) -> String {
    serde_json::json!({"ocs":{"meta":{"status":"ok","statuscode":200},"data":{"capabilities":{"notify_push":{"endpoints":{"websocket":url}}}}}}).to_string()
}
#[test]
fn discovers_only_authenticated_same_origin_secure_push_endpoints() {
    assert!(endpoint(
        "https://cloud.example/nextcloud",
        &capability("wss://cloud.example/push/ws")
    )
    .is_some());
    for url in [
        "ws://cloud.example/push/ws",
        "wss://other.example/push/ws",
        "wss://cloud.example:444/push/ws",
        "wss://user:password@cloud.example/push/ws",
        "wss://cloud.example/push/ws#fragment",
    ] {
        assert!(endpoint("https://cloud.example", &capability(url)).is_none(), "{url}");
    }
    assert!(endpoint("http://cloud.example", &capability("wss://cloud.example/push/ws")).is_none());
    assert!(endpoint("https://cloud.example", r#"{"ocs":{"data":{"capabilities":{}}}}"#).is_none());
    assert!(endpoint(
        "https://cloud.example",
        &capability("wss://cloud.example/push/ws").replace("\"statuscode\":200", "\"statuscode\":401")
    )
    .is_none());
}

struct Fixture {
    cfg: NextcloudCfg,
    transport: Transport,
    authentications: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    capability_requests: std::sync::Arc<std::sync::atomic::AtomicUsize>,
    capability_reply: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    file_hint_sent_at: Arc<Mutex<Option<Instant>>>,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}
fn tls_fixture(messages: Vec<String>) -> Fixture {
    tls_fixture_with_gate(messages, None)
}

struct FileHintGate {
    ready: std::sync::mpsc::Sender<()>,
    published: Mutex<std::sync::mpsc::Receiver<()>>,
}

fn tls_fixture_with_gate(messages: Vec<String>, gate: Option<Arc<FileHintGate>>) -> Fixture {
    use std::{
        net::TcpListener,
        sync::{
            atomic::{AtomicBool, AtomicUsize, Ordering},
            Arc,
        },
    };
    let certified = rcgen::generate_simple_self_signed(vec!["127.0.0.1".into()]).unwrap();
    let certificate = certified.cert.der().clone();
    let private = rustls::pki_types::PrivatePkcs8KeyDer::from(certified.signing_key.serialize_der());
    let server = Arc::new(
        rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![certificate.clone()], private.into())
            .unwrap(),
    );
    let mut roots = rustls::RootCertStore::empty();
    roots.add(certificate.clone()).unwrap();
    let client = Arc::new(
        rustls::ClientConfig::builder()
            .with_root_certificates(roots)
            .with_no_client_auth(),
    );
    let agent = ureq::Agent::config_builder()
        .tls_config(
            ureq::tls::TlsConfig::builder()
                .root_certs(vec![ureq::tls::Certificate::from_der(certificate.as_ref()).to_owned()].into())
                .build(),
        )
        .build()
        .into();
    let transport = Transport {
        http: agent,
        websocket: Arc::new(move || Some(tungstenite::Connector::Rustls(client.clone()))),
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let address = listener.local_addr().unwrap();
    let websocket = format!("wss://127.0.0.1:{}/push/ws", address.port());
    let server_capability = capability(&websocket);
    let authentications = Arc::new(AtomicUsize::new(0));
    let auth = authentications.clone();
    let capability_requests = Arc::new(AtomicUsize::new(0));
    let requests = capability_requests.clone();
    let capability_reply = Arc::new(std::sync::Mutex::new(None::<String>));
    let reply = capability_reply.clone();
    let file_hint_sent_at = Arc::new(Mutex::new(None));
    let sent_at = file_hint_sent_at.clone();
    let stop = Arc::new(AtomicBool::new(false));
    let stopping = stop.clone();
    let server_nodelay = gate.is_some() && std::env::var_os("MOMENTUM_PUSH_FLOW_SERVER_NODELAY").is_some();
    std::thread::spawn(move || {
        while !stopping.load(Ordering::SeqCst) {
            let Ok((socket, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            let (server, capabilities, messages, auth) = (
                server.clone(),
                server_capability.clone(),
                messages.clone(),
                auth.clone(),
            );
            let (requests, reply) = (requests.clone(), reply.clone());
            let sent_at = sent_at.clone();
            let gate = gate.clone();
            std::thread::spawn(move || {
                socket.set_nonblocking(false).unwrap();
                if server_nodelay {
                    socket.set_nodelay(true).unwrap();
                }
                socket.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
                socket.set_write_timeout(Some(Duration::from_secs(2))).unwrap();
                let connection = rustls::ServerConnection::new(server).unwrap();
                let mut stream = rustls::StreamOwned::new(connection, socket);
                let mut head = Vec::new();
                let mut byte = [0];
                while !head.ends_with(b"\r\n\r\n") {
                    if stream.read(&mut byte).unwrap_or(0) == 0 || head.len() > 16_384 {
                        return;
                    }
                    head.push(byte[0]);
                }
                let head = String::from_utf8(head).unwrap();
                if head.starts_with("GET /ocs/") {
                    requests.fetch_add(1, Ordering::SeqCst);
                    if let Some(response) = reply.lock().unwrap().as_ref() {
                        let _ = stream.write_all(response.as_bytes());
                        return;
                    }
                    assert!(head
                        .to_lowercase()
                        .contains("authorization: basic dTpw".to_lowercase().as_str()));
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{capabilities}",
                        capabilities.len()
                    );
                    let _ = stream.write_all(response.as_bytes());
                    return;
                }
                let key = head
                    .lines()
                    .find_map(|line| {
                        let (key, value) = line.split_once(':')?;
                        key.eq_ignore_ascii_case("sec-websocket-key").then(|| value.trim())
                    })
                    .unwrap();
                let accept = tungstenite::handshake::derive_accept_key(key.as_bytes());
                if stream.write_all(format!("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n").as_bytes()).is_err() { return; }
                let mut socket =
                    tungstenite::WebSocket::from_raw_socket(stream, tungstenite::protocol::Role::Server, None);
                let user = socket.read().unwrap();
                let password = socket.read().unwrap();
                if user.to_text().unwrap() != "u" || password.to_text().unwrap() != "p" {
                    let _ = socket.send(tungstenite::Message::Text("err: invalid credentials".into()));
                    return;
                }
                auth.fetch_add(1, Ordering::SeqCst);
                for message in messages {
                    if message == "_slow_fragment" {
                        // A valid unmasked text frame that never finishes within
                        // the test, but delivers data often enough to evade a
                        // per-read socket timeout.
                        let _ = socket.get_mut().write_all(&[0x81, 100, b'x']);
                        for _ in 0..40 {
                            std::thread::sleep(Duration::from_millis(40));
                            if socket.get_mut().write_all(b"x").is_err() {
                                return;
                            }
                        }
                        return;
                    }
                    let is_file_hint = message == "notify_file";
                    if is_file_hint {
                        if let Some(gate) = &gate {
                            if gate.ready.send(()).is_err()
                                || gate
                                    .published
                                    .lock()
                                    .unwrap()
                                    .recv_timeout(Duration::from_secs(5))
                                    .is_err()
                            {
                                return;
                            }
                        }
                        *sent_at.lock().unwrap() = Some(Instant::now());
                    }
                    if socket.send(tungstenite::Message::Text(message.into())).is_err() {
                        return;
                    }
                    if is_file_hint {
                        if let Some(gate) = &gate {
                            let _ = gate.ready.send(());
                        }
                    }
                }
                while socket.read().is_ok() {}
            });
        }
    });
    Fixture {
        cfg: NextcloudCfg {
            server_url: format!("https://127.0.0.1:{}", address.port()),
            user_name: "u".into(),
            password: "p".into(),
            folder: "legacy".into(),
            ..Default::default()
        },
        transport,
        authentications,
        capability_requests,
        capability_reply,
        file_hint_sent_at,
        stop,
    }
}
#[test]
fn a_push_burst_stays_latched_without_repeated_native_wakes() {
    let (wake, notified) = std::sync::mpsc::channel();
    let slot: WakeSlot = Arc::new(Mutex::new(Some(Arc::new(move || wake.send(()).unwrap()))));
    let control = Control::new(slot);
    control.notify_file();
    assert!(notified.try_recv().is_ok());
    assert!(control.hint.swap(false, Ordering::AcqRel));

    control.notify_file();
    assert!(notified.try_recv().is_err());
    assert!(control.hint.swap(false, Ordering::AcqRel));

    control.cancel();
    control.notify_file();
    assert!(!control.hint.load(Ordering::Acquire));
}

#[test]
fn an_authenticated_file_hint_wakes_the_owner_before_its_next_poll() {
    let fixture = tls_fixture(vec![
        "notify_file".into(),
        "authenticated".into(),
        "notify_activity".into(),
        "notify_file".into(),
        "notify_file".into(),
    ]);
    let (wake, notified) = std::sync::mpsc::channel();
    let mut session = PushSession::with_transport(fixture.transport.clone());
    session.set_waker(move || {
        let _ = wake.send(());
    });
    assert!(!session.poll_hint(&fixture.cfg));
    notified.recv_timeout(Duration::from_secs(2)).unwrap();
    // The worker has read both notifications before we drain the latch.
    assert!(notified.recv_timeout(Duration::from_millis(100)).is_err());
    assert!(session.poll_hint(&fixture.cfg));
    assert!(!session.poll_hint(&fixture.cfg));
}

#[test]
fn a_settled_listener_delivers_a_hint_and_can_be_cancelled_while_idle() {
    let (ready, listening) = std::sync::mpsc::channel();
    let (published, wait_for_edit) = std::sync::mpsc::channel();
    let fixture = tls_fixture_with_gate(
        vec!["authenticated".into(), "notify_file".into()],
        Some(Arc::new(FileHintGate {
            ready,
            published: Mutex::new(wait_for_edit),
        })),
    );
    let (signal, wake) = std::sync::mpsc::channel();
    let mut session = PushSession::with_transport(fixture.transport.clone());
    session.set_waker(move || {
        let _ = signal.send(());
    });
    assert!(!session.poll_hint(&fixture.cfg));
    listening.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(wake.recv_timeout(IDLE_IO_TIMEOUT * 2).is_err());
    published.send(()).unwrap();
    wake.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(session.poll_hint(&fixture.cfg));
    session.invalidate();
    let worker = session.worker.as_ref().unwrap();
    let until = Instant::now() + Duration::from_secs(1);
    while !worker.thread.is_finished() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(worker.thread.is_finished());
}

#[test]
#[ignore = "release timing for an authenticated WebSocket hint on an isolated server"]
fn benchmark_nextcloud_push_wake() {
    for signal in [false, true] {
        let mut samples = Vec::new();
        for _ in 0..7 {
            let fixture = tls_fixture(vec!["authenticated".into(), "notify_file".into()]);
            let mut session = PushSession::with_transport(fixture.transport.clone());
            let (wake, notified) = std::sync::mpsc::channel();
            if signal {
                session.set_waker(move || {
                    let _ = wake.send(());
                });
            }
            assert!(!session.poll_hint(&fixture.cfg));
            if signal {
                notified.recv_timeout(Duration::from_secs(3)).unwrap();
                assert!(session.poll_hint(&fixture.cfg));
            } else {
                let start = Instant::now();
                loop {
                    std::thread::sleep(Duration::from_secs(1));
                    if session.poll_hint(&fixture.cfg) {
                        break;
                    }
                    assert!(start.elapsed() < Duration::from_secs(3));
                }
            }
            samples.push(fixture.file_hint_sent_at.lock().unwrap().unwrap().elapsed().as_micros());
        }
        samples.sort_unstable();
        eprintln!(
            "Nextcloud push wake: signal={signal} median_us={} samples_us={samples:?}",
            samples[3]
        );
    }
}

#[test]
#[ignore = "release timing through a durable edit, authenticated hint, and verified peer state"]
fn benchmark_nextcloud_edit_through_push() {
    use crate::mock_dav::MockDav;
    use crate::{SyncSession, DEFAULT_EXCHANGE_TIMEOUT};
    use momentum_model::{Task, INBOX_PROJECT_ID};
    use momentum_oplog::Action;
    use momentum_store::Store;
    use std::sync::mpsc;

    let reference = std::env::var_os("MOMENTUM_PUSH_FLOW_REFERENCE").is_some();
    let overlap = std::env::var_os("MOMENTUM_PUSH_FLOW_OVERLAP").is_some();
    let settled = std::env::var_os("MOMENTUM_PUSH_FLOW_SETTLED").is_some();
    let server_nodelay = std::env::var_os("MOMENTUM_PUSH_FLOW_SERVER_NODELAY").is_some();
    let edit_ms = if reference { 750 } else { 0 };
    let reader_ms = if reference && !cfg!(target_os = "ios") { 750 } else { 0 };
    let dav = MockDav::start();
    let cfg = NextcloudCfg {
        server_url: dav.url.clone(),
        user_name: "u".into(),
        password: "p".into(),
        folder: "legacy".into(),
        ..Default::default()
    };
    let writer_dir = tempfile::tempdir().unwrap();
    let reader_dir = tempfile::tempdir().unwrap();
    let mut writer = Store::load(writer_dir.path().to_path_buf());
    let mut reader = Store::load(reader_dir.path().to_path_buf());
    writer.state.rest.insert("globalConfig".into(), serde_json::json!({}));
    let mut writer_session = SyncSession::default();
    let mut reader_session = SyncSession::default();
    writer.stage(Action::AddTask {
        task: Task::new("Seed task", INBOX_PROJECT_ID),
        bottom: true,
    });
    writer.save().unwrap();
    assert!(
        writer_session
            .exchange_guarded(&cfg, &mut writer, DEFAULT_EXCHANGE_TIMEOUT, || true)
            .unwrap()
            .uploaded
    );
    writer.save().unwrap();
    assert!(
        reader_session
            .exchange_guarded(&cfg, &mut reader, DEFAULT_EXCHANGE_TIMEOUT, || true)
            .unwrap()
            .downloaded
    );
    reader.save().unwrap();
    dav.get_delay_ms.store(60, Ordering::SeqCst);
    let gets = dav.gets.load(Ordering::SeqCst);
    let puts = dav.puts.load(Ordering::SeqCst);
    let mut samples = Vec::new();
    let mut phases = Vec::new();

    // Cover residual waits across the old one-second timer. Every receiver
    // starts quiet and connected, without a queued edit or in-flight exchange.
    for residual_ms in [100, 225, 350, 475, 600, 725, 850] {
        let (ready, listening) = mpsc::channel();
        let (published, wait_for_edit) = mpsc::channel();
        let fixture = tls_fixture_with_gate(
            vec!["authenticated".into(), "notify_file".into()],
            Some(Arc::new(FileHintGate {
                ready,
                published: Mutex::new(wait_for_edit),
            })),
        );
        let mut push = PushSession::with_transport(fixture.transport.clone());
        let (signal, wake) = mpsc::channel();
        if !reference {
            push.set_waker(move || {
                let _ = signal.send(());
            });
        }
        assert!(!push.poll_hint(&fixture.cfg));
        listening.recv_timeout(Duration::from_secs(3)).unwrap();
        if settled {
            std::thread::sleep(Duration::from_millis(150));
        }

        let title = format!("Push edit fixture {residual_ms}");
        let start = Instant::now();
        let mut write = || {
            writer.stage(Action::AddTask {
                task: Task::new(&title, INBOX_PROJECT_ID),
                bottom: true,
            });
            writer.save().unwrap();
            std::thread::sleep(Duration::from_millis(edit_ms));
            assert!(
                writer_session
                    .exchange_guarded(&cfg, &mut writer, DEFAULT_EXCHANGE_TIMEOUT, || true)
                    .unwrap()
                    .uploaded
            );
            writer.save().unwrap();
        };
        let (cfg_ref, title_ref, reader, read_session) = (&cfg, &title, &mut reader, &mut reader_session);
        let mut read = move || {
            listening.recv_timeout(Duration::from_secs(3)).unwrap();
            let sent = fixture.file_hint_sent_at.lock().unwrap().unwrap();
            if reference {
                let limit = Instant::now() + Duration::from_secs(3);
                std::thread::sleep(Duration::from_millis(residual_ms).saturating_sub(sent.elapsed()));
                while !push.poll_hint(&fixture.cfg) {
                    assert!(Instant::now() < limit, "the timer did not see the file hint");
                    std::thread::sleep(Duration::from_secs(1));
                }
            } else {
                wake.recv_timeout(Duration::from_secs(3)).unwrap();
                assert!(push.poll_hint(&fixture.cfg));
            }
            let detected = Instant::now();
            std::thread::sleep(Duration::from_millis(reader_ms));
            assert!(
                read_session
                    .exchange_guarded(cfg_ref, reader, DEFAULT_EXCHANGE_TIMEOUT, || true)
                    .unwrap()
                    .downloaded
            );
            reader.save().unwrap();
            assert!(reader.state.task.iter().any(|task| &task.title == title_ref));
            let visible = Instant::now();
            (
                visible.duration_since(start).as_micros(),
                [
                    sent.duration_since(start).as_micros(),
                    detected.duration_since(sent).as_micros(),
                    visible.duration_since(detected).as_micros(),
                ],
            )
        };
        let (visible, phase) = if overlap {
            dav.notify_after_put(published);
            std::thread::scope(|scope| {
                let reading = scope.spawn(read);
                write();
                reading.join().unwrap()
            })
        } else {
            write();
            published.send(()).unwrap();
            read()
        };
        samples.push(visible);
        phases.push(phase);
        assert!(Store::try_load(reader_dir.path().to_path_buf())
            .unwrap()
            .state
            .task
            .iter()
            .any(|task| task.title == title));
    }

    assert!(writer.pending.is_empty() && reader.pending.is_empty());
    samples.sort_unstable();
    eprintln!("Nextcloud edit through push: reference={reference} overlap={overlap} settled={settled} server_nodelay={server_nodelay} edit_ms={edit_ms} reader_ms={reader_ms} median_us={} samples_us={samples:?} gets={} puts={} phases_us={phases:?}",
        samples[3], dav.gets.load(Ordering::SeqCst) - gets, dav.puts.load(Ordering::SeqCst) - puts);
}

#[test]
fn tls_websocket_authenticates_and_delivers_only_file_invalidation_hints() {
    let fixture = tls_fixture(vec![
        "notify_file".into(),
        "authenticated".into(),
        "notify_activity".into(),
        "notify_file".into(),
    ]);
    let mut session = PushSession::with_transport(fixture.transport.clone());
    let until = Instant::now() + Duration::from_secs(3);
    let mut received = false;
    while Instant::now() < until {
        if session.poll_hint(&fixture.cfg) {
            received = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        received,
        "authentications={}",
        fixture.authentications.load(std::sync::atomic::Ordering::SeqCst)
    );
    assert_eq!(fixture.authentications.load(std::sync::atomic::Ordering::SeqCst), 1);
    session.invalidate();
    assert!(!session.poll_hint(&fixture.cfg));
}
#[test]
fn unauthenticated_notifications_and_wrong_tls_roots_never_become_hints() {
    for untrusted in 0..3 {
        let fixture = tls_fixture(vec!["notify_file".into(), "err: invalid credentials".into()]);
        let transport = match untrusted {
            0 => fixture.transport.clone(),
            1 => Transport::default(),
            _ => Transport {
                http: fixture.transport.http.clone(),
                websocket: Arc::new(|| None),
            },
        };
        let mut session = PushSession::with_transport(transport);
        let until = Instant::now() + Duration::from_millis(300);
        while Instant::now() < until {
            assert!(!session.poll_hint(&fixture.cfg));
            std::thread::sleep(Duration::from_millis(10));
        }
        if untrusted != 0 {
            assert_eq!(fixture.authentications.load(std::sync::atomic::Ordering::SeqCst), 0);
        }
        session.invalidate();
    }
}
#[test]
fn insecure_provider_never_starts_a_push_worker() {
    let mut session = PushSession::default();
    let cfg = NextcloudCfg {
        server_url: "http://localhost".into(),
        user_name: "u".into(),
        password: "p".into(),
        ..Default::default()
    };
    assert!(!session.poll_hint(&cfg));
    assert!(session.worker.is_none());
}

#[test]
fn discovery_refuses_redirects_and_missing_capabilities_without_retry_storms() {
    for redirect in [true, false] {
        let fixture = tls_fixture(vec![]);
        let body = r#"{"ocs":{"meta":{"statuscode":200},"data":{"capabilities":{}}}}"#;
        *fixture.capability_reply.lock().unwrap() = Some(if redirect {
            "HTTP/1.1 302 Found\r\nLocation: https://127.0.0.1:1/steal\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".into()
        } else {
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
        });
        let mut session = PushSession::with_transport(fixture.transport.clone());
        let until = Instant::now() + Duration::from_millis(200);
        while Instant::now() < until {
            assert!(!session.poll_hint(&fixture.cfg));
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(fixture.capability_requests.load(Ordering::SeqCst), 1);
        assert_eq!(fixture.authentications.load(Ordering::SeqCst), 0);
    }
}
#[test]
fn oversized_frames_disconnect_without_hint_and_failed_authentication_backs_off() {
    for messages in [
        vec!["authenticated".into(), "x".repeat(MAX_MESSAGE + 1)],
        vec!["err: invalid credentials".into()],
    ] {
        let fixture = tls_fixture(messages);
        let mut session = PushSession::with_transport(fixture.transport.clone());
        let until = Instant::now() + Duration::from_millis(250);
        while Instant::now() < until {
            assert!(!session.poll_hint(&fixture.cfg));
            std::thread::sleep(Duration::from_millis(10));
        }
        assert_eq!(fixture.authentications.load(Ordering::SeqCst), 1);
        assert_eq!(fixture.capability_requests.load(Ordering::SeqCst), 1);
    }
}
#[test]
fn invalidation_closes_worker_and_configuration_changes_cannot_reuse_old_hints() {
    let fixture = tls_fixture(vec!["authenticated".into()]);
    let mut session = PushSession::with_transport(fixture.transport.clone());
    session.poll_hint(&fixture.cfg);
    let old = session.worker.as_ref().unwrap().control.clone();
    old.hint.store(true, Ordering::SeqCst);
    let changed = NextcloudCfg {
        password: "changed".into(),
        ..fixture.cfg.clone()
    };
    assert!(!session.poll_hint(&changed));
    assert!(old.stop.load(Ordering::SeqCst));
    assert!(!old.hint.load(Ordering::SeqCst));
    session.invalidate();
    let until = Instant::now() + Duration::from_secs(2);
    while session
        .worker
        .as_ref()
        .is_some_and(|worker| !worker.thread.is_finished())
        && Instant::now() < until
    {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(session.worker.as_ref().is_none_or(|worker| worker.thread.is_finished()));
}
#[test]
fn activity_lease_stops_an_abandoned_native_listener() {
    let fixture = tls_fixture(vec!["authenticated".into()]);
    let mut session = PushSession::with_transport(fixture.transport.clone());
    session.poll_hint(&fixture.cfg);
    let worker = session.worker.as_ref().unwrap();
    *worker.control.last_poll.lock().unwrap() = Instant::now() - LEASE - Duration::from_secs(1);
    let until = Instant::now() + Duration::from_secs(1);
    while !worker.thread.is_finished() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(worker.thread.is_finished());
    assert!(worker.control.stop.load(Ordering::SeqCst));
}

#[test]
fn an_incomplete_trickling_frame_cannot_extend_the_native_activity_lease() {
    let fixture = tls_fixture(vec!["authenticated".into(), "_slow_fragment".into()]);
    let mut session = PushSession::with_transport(fixture.transport.clone());
    session.poll_hint(&fixture.cfg);
    let until = Instant::now() + Duration::from_secs(2);
    while fixture.authentications.load(Ordering::SeqCst) == 0 && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(fixture.authentications.load(Ordering::SeqCst), 1);
    std::thread::sleep(Duration::from_millis(80));
    let worker = session.worker.as_ref().unwrap();
    *worker.control.last_poll.lock().unwrap() = Instant::now() - LEASE - Duration::from_secs(1);
    let until = Instant::now() + Duration::from_millis(400);
    while !worker.thread.is_finished() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(worker.thread.is_finished());
}

#[test]
fn invalidation_drops_owner_configuration_but_retains_the_worker_handle() {
    let fixture = tls_fixture(vec!["authenticated".into()]);
    let mut session = PushSession::with_transport(fixture.transport.clone());
    session.poll_hint(&fixture.cfg);
    assert!(session.worker.as_ref().unwrap().cfg.is_some());
    session.invalidate();
    assert!(session.worker.is_some());
    assert!(session.worker.as_ref().unwrap().cfg.is_none());
    assert!(session.worker.as_ref().unwrap().control.stop.load(Ordering::SeqCst));
}

#[test]
fn dependency_logging_cannot_emit_credential_frames_even_with_verbose_runtime_filters() {
    // Tungstenite formats authentication frames at trace and peer close text at
    // debug. A compile-time ceiling protects every frontend and logger backend.
    assert!(log::STATIC_MAX_LEVEL <= log::LevelFilter::Info);
}
