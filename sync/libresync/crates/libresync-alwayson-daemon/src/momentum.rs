//! Single-space headless AlwaysOn. Administration is local to the data owner.
//! Invitations are minted by the live Session and never printed by serve.
use super::*;
use libresync::{
    companion::{invitation_qr, invitation_terminal, MomentumAdapter},
    BootstrapDecision, DeviceMetadata, Error, Result, Session, SessionConfig, SessionPhase,
};
use std::{
    fs,
    io::{Read, Write},
    net::SocketAddr,
    os::unix::{
        fs::{DirBuilderExt, FileTypeExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::Path,
};
fn invalid(message: &str) -> Error {
    Error::Protocol(message.into())
}
pub fn run(root: &Path, args: &[String], file_keys: bool) -> Result<()> {
    let socket = root.join("admin.sock");
    if args == ["serve"] {
        if !file_keys {
            return Err(invalid("headless service requires explicit --file-keys"));
        }
        let endpoint: SocketAddr = std::env::var("MOMENTUM_ENDPOINT")
            .ok()
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| {
                invalid("set MOMENTUM_ENDPOINT to the reachable host IPv4 address and port")
            })?;
        if !endpoint.is_ipv4()
            || endpoint.ip().is_unspecified()
            || endpoint.ip().is_multicast()
            || endpoint.port() == 0
        {
            return Err(invalid("invalid advertised address"));
        }
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(root)?;
        let meta = fs::symlink_metadata(root)?;
        if !meta.is_dir() || meta.permissions().mode() & 0o077 != 0 {
            return Err(invalid("use a dedicated owner-only data directory (0700)"));
        }
        for name in ["space", "keys"] {
            let child = root.join(name);
            if child.try_exists()? && !fs::symlink_metadata(child)?.is_dir() {
                return Err(invalid("unexpected server data path"));
            }
        }
        let mut config = SessionConfig::new(
            root.join("space"),
            DeviceMetadata {
                display_name: "Momentum Sync".into(),
                device_kind: "desktop".into(),
                role: "companion".into(),
                manifest: momentum_manifest(),
            },
        );
        config.advertise = false;
        config.advertised_endpoint = Some(endpoint);
        config.listen = std::env::var("MOMENTUM_LISTEN")
            .unwrap_or_else(|_| "0.0.0.0:52345".into())
            .parse()
            .map_err(|_| invalid("invalid listener"))?;
        config.incremental = true;
        config.recovery_retention = 5;
        let session = Session::open(
            config.with_adapter(Arc::new(MomentumAdapter))?,
            Arc::new(FileKeyStore::new(root.join("keys"))?),
        )?;
        fs::File::open(root)?.sync_all()?;
        // We hold the exclusive state lease before clearing any stale socket.
        if let Ok(meta) = fs::symlink_metadata(&socket) {
            if !meta.file_type().is_socket() {
                return Err(invalid("admin socket path is occupied"));
            }
            fs::remove_file(&socket)?;
        }
        let local = UnixListener::bind(&socket)?;
        fs::set_permissions(&socket, fs::Permissions::from_mode(0o600))?;
        local.set_nonblocking(true)?;
        let running = Arc::new(AtomicBool::new(true));
        let flag = running.clone();
        ctrlc::set_handler(move || flag.store(false, Ordering::SeqCst))
            .map_err(|_| invalid("signal handler unavailable"))?;
        session.start()?;
        while running.load(Ordering::SeqCst) {
            match local.accept() {
                Ok((mut stream, _)) => {
                    // BSD can inherit O_NONBLOCK. A QR may exceed the socket
                    // buffer, so use a bounded blocking write and framed reply.
                    let _ = respond(&session, &mut stream);
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(50))
                }
                Err(e) => return Err(e.into()),
            }
        }
        session.shutdown()?;
        fs::remove_file(socket)?;
        return Ok(());
    }
    if args.is_empty() {
        return Err(invalid(
            "use serve, status, pair, pair-svg, cancel, review, combine TOKEN or decline TOKEN",
        ));
    }
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(Duration::from_secs(15)))?;
    stream.write_all(args.join(" ").as_bytes())?;
    stream.shutdown(std::net::Shutdown::Write)?;
    let mut header = [0; 4];
    stream.read_exact(&mut header)?;
    let size = u32::from_be_bytes(header) as usize;
    if size > 1024 * 1024 {
        return Err(invalid("oversized response"));
    }
    let mut bytes = vec![0; size];
    stream.read_exact(&mut bytes)?;
    let reply = std::str::from_utf8(&bytes).map_err(|_| invalid("invalid response"))?;
    let output = reply.strip_prefix('+').ok_or_else(|| {
        invalid("request failed; check server status and review current merge requests")
    })?;
    println!("{output}");
    Ok(())
}
fn respond(session: &Session, stream: &mut UnixStream) -> Result<()> {
    stream.set_nonblocking(false)?;
    stream.set_write_timeout(Some(Duration::from_secs(5)))?;
    let body = match request(session, stream) {
        Ok(data) => format!("+{data}"),
        Err(_) => "-".to_string(),
    };
    let len = u32::try_from(body.len()).map_err(|_| invalid("oversized response"))?;
    stream.write_all(&len.to_be_bytes())?;
    stream.write_all(body.as_bytes())?;
    Ok(())
}
fn request(session: &Session, stream: &mut UnixStream) -> Result<String> {
    stream.set_read_timeout(Some(Duration::from_secs(2)))?;
    let mut line = String::new();
    stream.take(257).read_to_string(&mut line)?;
    if line.len() > 256 {
        return Err(invalid("oversized request"));
    }
    let snapshot = session.snapshot()?;
    if snapshot.phase != SessionPhase::Running {
        return Err(invalid("unhealthy session"));
    }
    let active = || snapshot.peers.iter().filter(|p| !p.revoked);
    match line.as_str() {
        "status" => {
            let reviews = active()
                .filter(|p| p.state == libresync::PeerState::NeedsMerge)
                .count();
            Ok(serde_json::json!({
                "running": true, "linked": active().count(), "reviews": reviews
            })
            .to_string())
        }
        "pair" | "pair-svg" => {
            session.close_pairing()?;
            let invitation = session.create_invitation(Duration::from_secs(300))?;
            if line == "pair" {
                invitation_terminal(&invitation)
            } else {
                invitation_qr(&invitation)
            }
        }
        "cancel" => {
            session.close_pairing()?;
            Ok("Pairing closed".into())
        }
        _ => {
            let mut pending = vec![];
            for p in active() {
                let Some(review) = session.bootstrap_preview(&p.identity.device_id)? else {
                    continue;
                };
                if line == "review" {
                    pending.push(serde_json::json!({
                        "from": p.metadata.display_name,
                        "incoming_records": review.batch.records.len(),
                        "token": review.token
                    }));
                } else if let Some((action, token)) = line.split_once(' ') {
                    if token != review.token {
                        continue;
                    }
                    let choice = match action {
                        "combine" => BootstrapDecision::Merge,
                        "decline" => BootstrapDecision::Cancel,
                        _ => return Err(invalid("invalid decision")),
                    };
                    session.resolve_bootstrap(&review, choice)?;
                    return Ok("Review completed".into());
                }
            }
            if line == "review" {
                Ok(serde_json::to_string(&pending)?)
            } else {
                Err(invalid("unknown request or stale review"))
            }
        }
    }
}
