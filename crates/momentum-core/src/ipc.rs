// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! The channel `mo` uses to hand actions to a running app where there is no session bus
//! (macOS): a Unix socket in the data directory. One JSON line per connection: an
//! `momentum_oplog::Action`, the strings `"sync"` / `"config"`, or a versioned notes or CRUD request.
//! Versioned requests return structured results. Legacy requests return `ok` or `error: …`.
//!
//! On Linux the GTK app keeps `org.gtk.Actions.Activate("cli")` over D-Bus; the socket is
//! offered there too, so `mo` works the same on both when it finds the socket first.
use crate::engine::Engine;
use crate::types::CoreError;
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub const SOCKET_NAME: &str = "momentum.sock";

// Allow an editor's prior and replacement text even if JSON escapes every byte.
const MAX_LINE: u64 = 16 * 1024 * 1024;
pub const MAX_NOTE_BYTES: usize = 1024 * 1024;

#[derive(Debug, Serialize, Deserialize)]
pub struct NotesRequest {
    pub selector: String,
    pub change: NotesChange,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "operation")]
pub enum NotesChange {
    Show,
    Set {
        notes: String,
    },
    Clear,
    Edit {
        previous: Option<String>,
        notes: Option<String>,
    },
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "status")]
pub enum NotesResponse {
    Shown {
        task_id: String,
        notes: Option<String>,
        archived: bool,
    },
    Changed {
        task_id: String,
    },
    Unchanged {
        task_id: String,
    },
}

#[derive(Deserialize)]
struct NotesEnvelope {
    notes_v1: NotesRequest,
}

#[derive(Deserialize)]
struct CrudEnvelope {
    crud_v1: crate::crud::Request,
}

fn read_frame(reader: impl Read, line: &mut String) -> std::io::Result<()> {
    BufReader::new(reader.take(MAX_LINE + 1)).read_line(line)?;
    if line.len() as u64 > MAX_LINE {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "CLI message is too large",
        ));
    }
    Ok(())
}

// Darwin may allow a connection even when the socket's filesystem mode is
// owner-only. Check the kernel-reported UID before accepting app commands.
#[cfg(target_os = "macos")]
fn same_user(stream: &std::os::unix::net::UnixStream) -> bool {
    use std::os::fd::AsRawFd;
    extern "C" {
        fn getpeereid(socket: std::os::raw::c_int, uid: *mut u32, gid: *mut u32) -> std::os::raw::c_int;
        fn geteuid() -> u32;
    }
    let (mut uid, mut gid) = (0, 0);
    // SAFETY: the descriptor is open, and the credential output pointers are valid.
    unsafe { getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) == 0 && uid == geteuid() }
}

/// What the app does when `mo` sent something: rebuild views, or run a sync.
#[cfg_attr(feature = "ffi", uniffi::export(with_foreign))]
pub trait CliDelegate: Send + Sync {
    fn store_changed(&self);
    fn sync_requested(&self);
}

pub struct Server {
    stop: Arc<AtomicBool>,
    path: PathBuf,
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _ = std::fs::remove_file(&self.path);
    }
}

pub fn socket_path(dir: &Path) -> PathBuf {
    dir.join(SOCKET_NAME)
}

#[cfg(unix)]
fn handle(engine: &Engine, delegate: &dyn CliDelegate, line: &str) -> Result<String, String> {
    let line = line.trim();
    if line == "\"sync\"" || line == "sync" {
        delegate.sync_requested();
        return Ok("ok".into());
    }
    if line == "\"config\"" {
        delegate.store_changed();
        return Ok("ok".into());
    }
    if let Ok(envelope) = serde_json::from_str::<NotesEnvelope>(line) {
        let reply = engine.cli_notes(envelope.notes_v1).map_err(|error| error.to_string())?;
        if matches!(reply, NotesResponse::Changed { .. }) {
            delegate.store_changed();
        }
        return serde_json::to_string(&reply).map_err(|_| "could not encode notes reply".into());
    }
    if let Ok(envelope) = serde_json::from_str::<CrudEnvelope>(line) {
        let reply = engine.cli_crud(envelope.crud_v1).map_err(|error| error.to_string())?;
        if reply.changed() {
            delegate.store_changed();
        }
        return serde_json::to_string(&reply).map_err(|_| "could not encode task or organization reply".into());
    }
    engine.dispatch_json(line.to_string()).map_err(|e| e.to_string())?;
    delegate.store_changed();
    Ok("ok".into())
}

#[cfg_attr(feature = "ffi", uniffi::export)]
impl Engine {
    /// Listens for `mo` on the data directory's socket until the engine is dropped or
    /// `stop_cli_server` is called.
    pub fn serve_cli(self: Arc<Self>, delegate: Arc<dyn CliDelegate>) -> Result<(), CoreError> {
        #[cfg(not(unix))]
        {
            let _ = delegate;
            return Err(CoreError::Io {
                message: "no Unix sockets on this platform".into(),
            });
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::{FileTypeExt, PermissionsExt};
            use std::os::unix::net::{UnixListener, UnixStream};
            let mut slot = self.ipc.lock().unwrap_or_else(|e| e.into_inner());
            if slot.is_some() {
                return Ok(());
            }
            let path = socket_path(&PathBuf::from(self.data_dir()));
            let listener = match UnixListener::bind(&path) {
                Err(error) if error.kind() == std::io::ErrorKind::AddrInUse => {
                    let stale = std::fs::symlink_metadata(&path)?.file_type().is_socket()
                        && UnixStream::connect(&path)
                            .is_err_and(|error| error.kind() == std::io::ErrorKind::ConnectionRefused);
                    if !stale {
                        return Err(error.into());
                    }
                    std::fs::remove_file(&path)?;
                    UnixListener::bind(&path)?
                }
                result => result?,
            };
            let server = Server {
                stop: Arc::new(AtomicBool::new(false)),
                path,
            };
            std::fs::set_permissions(&server.path, std::fs::Permissions::from_mode(0o600))?;
            listener.set_nonblocking(true)?;
            // A CLI write can land after the desktop opens the engine and
            // before its file watcher is installed. Reconcile before serving.
            let refreshed = self.reload_from_disk();
            let weak = Arc::downgrade(&self);
            let flag = server.stop.clone();
            std::thread::Builder::new().name("momentum-cli".into()).spawn(move || {
                if refreshed {
                    delegate.store_changed();
                }
                while !flag.load(Ordering::SeqCst) {
                    match listener.accept() {
                        Ok((stream, _)) => {
                            #[cfg(target_os = "macos")]
                            if !same_user(&stream) {
                                continue;
                            }
                            let Some(engine) = weak.upgrade() else { break };
                            // BSD and macOS hand back an accepted socket that inherited
                            // the listener's O_NONBLOCK, so reading it would fail with
                            // WouldBlock whenever the client's line has not landed yet.
                            // Read this connection blocking, with a timeout so that one
                            // silent client cannot stall the accept loop.
                            let _ = stream.set_nonblocking(false);
                            let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                            let _ = stream.set_write_timeout(Some(std::time::Duration::from_secs(5)));
                            let mut line = String::new();
                            let reply = match read_frame(&stream, &mut line) {
                                Ok(()) => match handle(&engine, delegate.as_ref(), &line) {
                                    Ok(payload) => format!("{payload}\n"),
                                    Err(e) => format!("error: {}\n", e.replace(['\r', '\n'], " ")),
                                },
                                Err(e) => format!("error: {e}\n"),
                            };
                            let _ = (&stream).write_all(reply.as_bytes());
                        }
                        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                            std::thread::sleep(std::time::Duration::from_millis(100));
                        }
                        Err(e) => {
                            log::warn!("cli socket: {e}");
                            break;
                        }
                    }
                }
            })?;
            *slot = Some(server);
            Ok(())
        }
    }
    pub fn stop_cli_server(&self) {
        self.ipc.lock().unwrap_or_else(|e| e.into_inner()).take();
    }
}

/// Client side, for `mo`: hands one payload to a running app. `Ok(false)` when no app
/// listens (missing or stale socket). A connected app's timeout or rejection is an error;
/// the caller must not write behind that app's back.
#[cfg(unix)]
fn request(dir: &Path, payload: &str) -> Result<Option<String>, String> {
    use std::os::unix::net::UnixStream;
    let path = socket_path(dir);
    use std::os::unix::fs::FileTypeExt;
    match std::fs::metadata(&path) {
        Ok(meta) if meta.file_type().is_socket() => {}
        Ok(_) => return Err(format!("{} is not a Unix socket", path.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.to_string()),
    }
    if payload.len() as u64 >= MAX_LINE {
        return Err("CLI message is too large".into());
    }
    let mut stream = match UnixStream::connect(&path) {
        Ok(s) => s,
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
            ) =>
        {
            return Ok(None); // stale socket file: the app is gone
        }
        Err(e) => return Err(e.to_string()),
    };
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    stream
        .set_write_timeout(Some(std::time::Duration::from_secs(5)))
        .map_err(|e| e.to_string())?;
    stream
        .write_all(format!("{}\n", payload.trim()).as_bytes())
        .map_err(|e| e.to_string())?;
    let mut reply = String::new();
    read_frame(&stream, &mut reply).map_err(|e| e.to_string())?;
    let reply = reply.trim();
    if reply.is_empty() {
        Err("running app disconnected without acknowledging the request".into())
    } else if let Some(message) = reply.strip_prefix("error: ") {
        Err(message.into())
    } else {
        Ok(Some(reply.into()))
    }
}
#[cfg(not(unix))]
fn request(_dir: &Path, _payload: &str) -> Result<Option<String>, String> {
    Ok(None)
}

pub fn forward(dir: &Path, payload: &str) -> Result<bool, String> {
    match request(dir, payload)?.as_deref() {
        Some("ok") => Ok(true),
        Some(reply) => Err(reply.into()),
        None => Ok(false),
    }
}

pub fn forward_notes(dir: &Path, notes: &NotesRequest) -> Result<Option<NotesResponse>, String> {
    #[derive(Serialize)]
    struct Envelope<'a> {
        notes_v1: &'a NotesRequest,
    }
    let payload = serde_json::to_string(&Envelope { notes_v1: notes }).map_err(|e| e.to_string())?;
    request(dir, &payload)?
        .map(|reply| {
            serde_json::from_str(&reply).map_err(|_| "running Momentum returned an invalid notes reply".into())
        })
        .transpose()
}

pub fn forward_crud(dir: &Path, command: &crate::crud::Request) -> Result<Option<crate::crud::Response>, String> {
    #[derive(Serialize)]
    struct Envelope<'a> {
        crud_v1: &'a crate::crud::Request,
    }
    let payload = serde_json::to_string(&Envelope { crud_v1: command }).map_err(|error| error.to_string())?;
    request(dir, &payload)?
        .map(|reply| {
            serde_json::from_str(&reply).map_err(|_| "running Momentum returned an invalid command reply".into())
        })
        .transpose()
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn inaccessible_socket_is_an_error_not_an_offline_fallback() {
        let dir = tempfile::tempdir().unwrap();
        // A non-socket path produces a connect error other than stale/refused.
        std::fs::create_dir(socket_path(dir.path())).unwrap();
        assert!(forward(dir.path(), "\"sync\"").is_err());
    }

    #[test]
    fn disconnected_peer_reports_a_clear_error() {
        use std::os::unix::net::UnixListener;
        let dir = tempfile::tempdir().unwrap();
        let listener = UnixListener::bind(socket_path(dir.path())).unwrap();
        let server = std::thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(&stream).read_line(&mut line).unwrap();
        });
        let result = forward(dir.path(), "\"sync\"");
        server.join().unwrap();
        assert!(result.is_err_and(|message| !message.is_empty()));
    }
}
