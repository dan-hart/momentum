// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Sync with nearby devices, hosted by the engine: starts the LibreSync node, hands every
//! own op to it, applies what peers send, keeps the bootstrap snapshot fresh, and runs the
//! schedule (quiet local edits, batched follow-ups, periodic reconciliation, and on demand). The UI only
//! supplies a secret store (keyring, Keychain) and a delegate that hears about changes.
use crate::engine::Engine;
use crate::types::*;
use momentum_model::{now_ms, AppData};
use momentum_p2p::{DeviceInfo, Event, P2p, SyncResult};
use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::time::{Duration, Instant};

fn direct_address(input: &str) -> Option<SocketAddr> {
    let text = input.trim();
    let addr = text
        .parse::<SocketAddr>()
        .ok()
        .or_else(|| Some(SocketAddr::new(text.parse().ok()?, momentum_p2p::DEFAULT_PORT)))?;
    (addr.port() != 0
        && !addr.ip().is_unspecified()
        && !addr.ip().is_multicast()
        && addr.ip() != std::net::Ipv4Addr::BROADCAST)
        .then_some(addr)
}

#[test]
fn direct_address_accepts_tailnet_and_lan_shortcuts() {
    assert_eq!(direct_address(" 100.80.1.2 ").unwrap().to_string(), "100.80.1.2:52345");
    assert_eq!(direct_address("192.168.1.4:4567").unwrap().port(), 4567);
    assert!(direct_address("192.168.1.4:0").is_none());
}

/// Addresses for the optional manual pairing panel. Never persisted or logged.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn nearby_addresses(port: u32) -> Vec<String> {
    momentum_p2p::local_addresses(port as u16)
}

/// Where the app key and device certificate live: the keyring on Linux, the Keychain on
/// macOS. Values are base64 so any store can hold them as text.
#[cfg_attr(feature = "ffi", uniffi::export(with_foreign))]
pub trait SecretStore: Send + Sync {
    fn get(&self, name: String) -> Option<String>;
    fn set(&self, name: String, value: String) -> bool;
    fn delete(&self, name: String);
}

/// What the UI hears from the nearby-sync runtime. Calls come from a background thread.
#[cfg_attr(feature = "ffi", uniffi::export(with_foreign))]
pub trait P2pDelegate: Send + Sync {
    fn on_event(&self, event: P2pEvent);
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Enum))]
pub enum P2pEvent {
    /// The node listens; the port is what a peer on an overlay network would need.
    Started { port: u32 },
    /// Peers changed the store: rebuild the views.
    StoreChanged,
    /// Only the status caption changed (a sync ran, nothing new).
    StatusChanged,
    /// A full discovery/exchange cycle began, including automatic cycles.
    SyncStarted { cycle_id: u64 },
    /// All routes were unavailable; no changes were acknowledged. This is
    /// normal for linked devices that are not listening right now.
    SyncWaiting { cycle_id: u64 },
    /// The cycle ended after an exchange or a genuine failure.
    SyncCompleted {
        /// Present only for an attributable outbound cycle.
        cycle_id: Option<u64>,
        error: Option<String>,
    },
    /// The linked device list changed.
    DevicesChanged,
    /// A discovery pass finished; `discovered()` has the result.
    DiscoveryUpdated,
    /// Something to tell the user.
    Notice { message: Message },
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct NearbyDevice {
    pub device_id: String,
    pub name: String,
    pub address: Option<String>,
    pub last_seen_ms: Option<u64>,
    pub linked: bool,
    #[cfg_attr(feature = "ffi", uniffi(default = None))]
    pub manual_address: Option<String>,
    #[cfg_attr(feature = "ffi", uniffi(default = None))]
    pub last_sync_ip: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct P2pInfo {
    pub device_name: String,
    pub device_id: String,
    pub port: u32,
}

struct Base64Keys(Arc<dyn SecretStore>);
impl momentum_p2p::KeyStore for Base64Keys {
    fn get(&self, name: &str) -> momentum_p2p::Result<Option<Vec<u8>>> {
        use base64_impl::decode;
        Ok(self.0.get(name.to_string()).and_then(|s| decode(&s)))
    }
    fn set(&self, name: &str, value: &[u8]) -> momentum_p2p::Result<()> {
        if self.0.set(name.to_string(), base64_impl::encode(value)) {
            Ok(())
        } else {
            Err(momentum_p2p::Error::Protocol("secret store refused the key".into()))
        }
    }
    fn delete(&self, name: &str) -> momentum_p2p::Result<()> {
        self.0.delete(name.to_string());
        Ok(())
    }
}

/// A dependency-free base64 (standard alphabet, padded), enough for key material.
mod base64_impl {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    pub fn encode(bytes: &[u8]) -> String {
        let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
        for chunk in bytes.chunks(3) {
            let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
            let n = (b[0] as u32) << 16 | (b[1] as u32) << 8 | b[2] as u32;
            out.push(ALPHABET[(n >> 18) as usize & 63] as char);
            out.push(ALPHABET[(n >> 12) as usize & 63] as char);
            out.push(if chunk.len() > 1 {
                ALPHABET[(n >> 6) as usize & 63] as char
            } else {
                '='
            });
            out.push(if chunk.len() > 2 {
                ALPHABET[n as usize & 63] as char
            } else {
                '='
            });
        }
        out
    }
    pub fn decode(s: &str) -> Option<Vec<u8>> {
        let val = |c: u8| ALPHABET.iter().position(|&a| a == c).map(|p| p as u32);
        let clean: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
        let mut out = Vec::with_capacity(clean.len() / 4 * 3);
        for chunk in clean.chunks(4) {
            let mut n = 0u32;
            let mut pad = 0;
            for (i, &c) in chunk.iter().enumerate() {
                n <<= 6;
                if c == b'=' {
                    pad += 1;
                } else {
                    n |= val(c)?;
                }
                if i == 3 && pad > 2 {
                    return None;
                }
            }
            n <<= 6 * (4 - chunk.len());
            let pad = pad + (4 - chunk.len());
            out.push((n >> 16) as u8);
            if pad < 2 {
                out.push((n >> 8) as u8);
            }
            if pad < 1 {
                out.push(n as u8);
            }
        }
        Some(out)
    }
}

#[derive(Default)]
struct Deadlines {
    sync: Option<Instant>,
    task_sync: Option<Instant>,
    last_exchange: Option<Instant>,
    exchange_active: bool,
    snapshot: Option<Instant>,
    periodic: Option<Instant>,
    /// While the devices dialog is open: discover every four seconds.
    discover_every: Option<Duration>,
    discover: Option<Instant>,
    publish: bool,
    stop: bool,
}

impl Deadlines {
    fn tasks_published(&mut self, now: Instant) {
        self.task_sync.get_or_insert_with(|| {
            self.last_exchange
                .map_or(now, |start| now.max(start + Duration::from_millis(32)))
        });
    }

    fn task_deadline(&self) -> Option<Instant> {
        if self.exchange_active {
            None
        } else {
            self.task_sync
        }
    }

    fn start_exchange(&mut self, now: Instant) {
        self.task_sync = None;
        self.last_exchange = Some(now);
        self.exchange_active = true;
    }
}

struct Scheduler {
    state: Mutex<Deadlines>,
    wake: Condvar,
}

impl Scheduler {
    fn update(&self, f: impl FnOnce(&mut Deadlines)) {
        let mut d = self.state.lock().unwrap_or_else(|e| e.into_inner());
        f(&mut d);
        self.wake.notify_all();
    }
}

#[cfg(test)]
#[test]
fn nearby_edits_use_the_first_idle_deadline_and_hold_followups_during_exchange() {
    let start = Instant::now();
    let mut deadlines = Deadlines::default();
    deadlines.tasks_published(start);
    assert_eq!(deadlines.task_deadline(), Some(start));

    deadlines.start_exchange(start);
    deadlines.tasks_published(start + Duration::from_millis(1));
    deadlines.tasks_published(start + Duration::from_millis(4));
    assert_eq!(deadlines.task_deadline(), None);

    deadlines.exchange_active = false;
    assert!(deadlines.task_deadline().unwrap() <= start + Duration::from_millis(50));
}

fn hash_bytes(b: &[u8]) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    b.hash(&mut h);
    h.finish()
}

struct SyncCycle {
    id: u64,
    succeeded: bool,
    errors: std::collections::BTreeMap<String, String>,
    authenticated: std::collections::BTreeSet<String>,
    transport_failures: momentum_p2p::SyncFailures,
}

/// The running node plus its threads. Owned by the engine while nearby sync is on.
pub struct Runtime {
    p2p: P2p,
    engine: Weak<Engine>,
    delegate: Arc<dyn P2pDelegate>,
    discovered: Mutex<Vec<DeviceInfo>>,
    browsing: AtomicBool,
    sched: Scheduler,
    snapshot_hash: Mutex<u64>,
    settings_revision: std::sync::atomic::AtomicU64,
    settings_publication_hash: Mutex<Option<u64>>,
    stopped: Arc<AtomicBool>,
    /// Stop/restore wait for the complete store-commit/journal-acknowledgement pair.
    receive: Mutex<()>,
    cycle: Mutex<Option<SyncCycle>>,
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    automatic_backup: bool,
    /// Save commands also emit TaskFinished; their completion must not enqueue another save.
    state_saves: Mutex<std::collections::BTreeSet<u64>>,
    #[cfg(test)]
    before_ack: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
    #[cfg(test)]
    finished_tickets: Mutex<std::collections::BTreeMap<u64, SyncResult>>,
}

impl Runtime {
    fn save_transport_state(&self) {
        // Register the ticket while holding the same lock used by the event pump:
        // a fast worker may finish before submit returns.
        let mut saves = self.state_saves.lock().unwrap_or_else(|e| e.into_inner());
        match self.p2p.save_state() {
            Ok(ticket) => {
                saves.insert(ticket.0);
            }
            Err(error) => log::warn!("p2p: could not queue state save: {error}"),
        }
    }
    pub(crate) fn linked_count(&self) -> u32 {
        self.p2p.devices().len() as u32
    }
    fn engine(&self) -> Option<Arc<Engine>> {
        self.engine.upgrade()
    }
    fn emit(&self, e: P2pEvent) {
        if !self.stopped.load(Ordering::SeqCst) {
            self.delegate.on_event(e);
        }
    }
    fn browse(self: &Arc<Self>) {
        if self.browsing.swap(true, Ordering::AcqRel) {
            return;
        }
        let rt = self.clone();
        if std::thread::Builder::new()
            .name("momentum-discovery".into())
            .spawn(move || {
                let devices = rt.p2p.browse();
                rt.browsing.store(false, Ordering::Release);
                if !rt.stopped.load(Ordering::Acquire) {
                    rt.handle(Event::DiscoveryFinished { devices });
                }
            })
            .is_err()
        {
            self.browsing.store(false, Ordering::Release);
        }
    }
    fn schedule_sync(&self, secs: u64) {
        self.sched
            .update(|d| d.sync = Some(Instant::now() + Duration::from_secs(secs)));
    }
    fn schedule_snapshot(&self) {
        self.sched.update(|d| {
            if d.snapshot.is_none() {
                d.snapshot = Some(Instant::now() + Duration::from_secs(60));
            }
        });
    }
    pub(crate) fn refresh_settings_channel(&self) -> Result<(), CoreError> {
        let Some(engine) = self.engine() else { return Ok(()) };
        let capability_changed = self
            .p2p
            .configure_settings(Arc::new(crate::portable::NearbySettings {
                engine: Arc::downgrade(&engine),
                stopped: self.stopped.clone(),
            }))
            .map_err(|e| CoreError::Nearby { message: e.to_string() })?;
        let (enabled, hash) = {
            let g = engine.lock();
            let bytes = serde_json::to_vec(&serde_json::json!([
                g.portable.enabled,
                g.portable.payload,
                g.portable.review,
                g.portable.initialized,
                g.portable.nearby_adopted
            ]))
            .map_err(|e| CoreError::Invalid { message: e.to_string() })?;
            (g.portable.enabled, hash_bytes(&bytes))
        };
        let changed = {
            let mut previous = self.settings_publication_hash.lock().unwrap_or_else(|e| e.into_inner());
            let changed = *previous != Some(hash);
            *previous = Some(hash);
            changed
        };
        if capability_changed || (enabled && changed) {
            self.schedule_sync(5);
        }
        Ok(())
    }
    /// Hands every own pending op to the transport.
    fn publish_pending(&self) -> Result<bool, CoreError> {
        let Some(engine) = self.engine() else { return Ok(false) };
        if let Err(error) = self.refresh_settings_channel() {
            engine.settings_failed(error.to_string());
        }
        let added = {
            let g = engine.lock();
            if self.stopped.load(Ordering::SeqCst) {
                return Ok(false);
            }
            self.p2p
                .publish_batch(
                    g.store
                        .pending
                        .iter()
                        .filter(|pd| pd.op.c == g.store.meta.client_id)
                        .map(|pd| (&pd.op, &pd.action)),
                )
                .map_err(|e| CoreError::Nearby { message: e.to_string() })?
        };
        self.schedule_snapshot();
        // Settings callbacks run under LibreSync locks. Native delegates run here,
        // after those callbacks return, so a delegate may safely stop the provider.
        let revision = engine.settings_sync_status().revision;
        let changed = self.settings_revision.swap(revision, Ordering::SeqCst) != revision;
        self.emit(if changed {
            P2pEvent::StoreChanged
        } else {
            P2pEvent::StatusChanged
        });
        Ok(added > 0)
    }
    /// Republishes the bootstrap snapshot when the state changed.
    fn publish_snapshot(&self) {
        let Some(engine) = self.engine() else { return };
        let g = engine.lock();
        if self.stopped.load(Ordering::SeqCst) {
            return;
        }
        let json = match serde_json::to_vec(&g.store.state) {
            Ok(j) => j,
            Err(_) => return,
        };
        let h = hash_bytes(&json);
        {
            let last = self.snapshot_hash.lock().unwrap_or_else(|e| e.into_inner());
            if *last == h {
                return;
            }
        }
        let result = self.p2p.publish_snapshot_checked(&json);
        drop(g);
        if let Err(error) = result {
            self.emit(P2pEvent::SyncCompleted {
                cycle_id: None,
                error: Some(error.to_string()),
            });
            self.schedule_snapshot();
            return;
        }
        *self.snapshot_hash.lock().unwrap_or_else(|e| e.into_inner()) = h;
        self.schedule_sync(5);
    }
    fn sync_now(&self) -> Result<u64, CoreError> {
        if self.stopped.load(Ordering::SeqCst) {
            return Err(CoreError::NotConfigured);
        }
        let mut cycle = self.cycle.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(cycle) = cycle.as_ref() {
            return Ok(cycle.id);
        }
        self.sched.update(|d| d.start_exchange(Instant::now()));
        if self.linked_count() == 0 {
            self.sched.update(|d| d.exchange_active = false);
            let message = "No linked devices. Link a device to test the connection.".to_string();
            self.emit(P2pEvent::SyncCompleted {
                cycle_id: None,
                error: Some(message.clone()),
            });
            return Err(CoreError::Actionable {
                kind: crate::SyncFailureKind::Other,
                message,
            });
        }
        if let Err(error) = self.publish_pending() {
            self.sched.update(|d| d.exchange_active = false);
            self.emit(P2pEvent::SyncCompleted {
                cycle_id: None,
                error: Some(error.to_string()),
            });
            self.schedule_sync(5);
            return Err(error);
        }
        let transport_failures = momentum_p2p::SyncFailures::default();
        match self.p2p.sync_all_with_failures(transport_failures.clone()) {
            Ok(ticket) => {
                let id = ticket.0;
                *cycle = Some(SyncCycle {
                    id,
                    succeeded: false,
                    errors: Default::default(),
                    authenticated: Default::default(),
                    transport_failures,
                });
                self.emit(P2pEvent::SyncStarted { cycle_id: id });
                Ok(id)
            }
            Err(error) => {
                self.sched.update(|d| d.exchange_active = false);
                let message = error.to_string();
                self.emit(P2pEvent::SyncCompleted {
                    cycle_id: None,
                    error: Some(message.clone()),
                });
                Err(CoreError::Transient {
                    kind: crate::SyncFailureKind::Other,
                    message,
                })
            }
        }
    }
    /// Applies received ops (and a bootstrap snapshot on first contact) to the store.
    fn apply_inbox(&self) -> Result<(), CoreError> {
        let _receive = self.receive.lock().unwrap_or_else(|e| e.into_inner());
        let Some(engine) = self.engine() else { return Ok(()) };
        let (ops, snap) = self.p2p.inbox();
        let changed = apply_received(&engine, ops.clone(), snap.clone(), &self.stopped)?;
        // A failed commit leaves the transport journal intact for the next cycle.
        #[cfg(test)]
        if let Some(pause) = self.before_ack.lock().unwrap().clone() {
            pause();
        }
        self.p2p.acknowledge_inbox(&ops, snap.as_ref())?;
        drop(_receive); // Delegates may synchronously request stop; never call them under the barrier.
        self.emit(if changed {
            P2pEvent::StoreChanged
        } else {
            P2pEvent::StatusChanged
        });
        Ok(())
    }
    fn handle(&self, e: Event) {
        log::debug!("p2p: event {:?}", std::mem::discriminant(&e));
        match e {
            Event::ListenerStarted { address } => {
                log::info!("p2p: listening on {address}");
                self.emit(P2pEvent::Started {
                    port: address.port() as u32,
                });
            }
            Event::LinkFinished { device, error, .. } => {
                if self.p2p.link_finished(device.as_ref()).is_err() {
                    self.emit(P2pEvent::Notice {
                        message: Message::LinkFailed,
                    });
                    return;
                }
                match (device, error) {
                    (Some(d), _) => {
                        self.emit(P2pEvent::Notice {
                            message: Message::LinkedWith {
                                name: d.identity.user_id,
                            },
                        });
                        self.schedule_sync(0);
                    }
                    (None, Some(e)) => {
                        log::warn!("p2p: link failed: {e}");
                        self.emit(P2pEvent::Notice {
                            message: Message::LinkFailed,
                        });
                    }
                    _ => self.emit(P2pEvent::Notice {
                        message: Message::LinkDeclined,
                    }),
                }
                self.emit(P2pEvent::DevicesChanged);
            }
            Event::LinkingRequested { request } => {
                // The handler approved it while our pairing window was open.
                if self
                    .p2p
                    .devices()
                    .iter()
                    .any(|d| d.device_id == request.device.identity.device_id)
                {
                    self.p2p.received_from(
                        &request.device,
                        &self.discovered.lock().unwrap_or_else(|e| e.into_inner()),
                        false,
                    );
                    self.emit(P2pEvent::Notice {
                        message: Message::LinkedWith {
                            name: request.device.identity.user_id,
                        },
                    });
                    self.emit(P2pEvent::DevicesChanged);
                    // Only the initiator starts the first exchange. Simultaneous
                    // pulls can race the first snapshot and duplicate work.
                }
            }
            Event::DiscoveryFinished { devices } => {
                *self.discovered.lock().unwrap_or_else(|e| e.into_inner()) = devices;
                self.emit(P2pEvent::DiscoveryUpdated);
            }
            Event::SyncStarted { device, .. } => {
                if let Some(cycle) = self.cycle.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                    cycle.authenticated.insert(device.identity.device_id);
                }
            }
            Event::SyncFinished { device, result, .. } => match result {
                SyncResult::Success => {
                    let applied = self.apply_inbox();
                    if applied.is_ok() && self.p2p.sent_to(&device) {
                        self.emit(P2pEvent::DevicesChanged);
                    }
                    if let Some(cycle) = self.cycle.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                        cycle.authenticated.remove(&device.identity.device_id);
                        match applied {
                            Ok(()) => {
                                cycle.succeeded = true;
                                cycle.errors.remove(&device.identity.device_id);
                            }
                            Err(e) => {
                                cycle.errors.insert(device.identity.device_id, e.to_string());
                            }
                        }
                    }
                }
                SyncResult::Failed(msg) => {
                    if let Some(cycle) = self.cycle.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
                        // An authenticated exchange that fails (including a timeout)
                        // remains an error. Pre-handshake route failures are classified
                        // from the original typed transport error by sync_all.
                        if cycle.authenticated.remove(&device.identity.device_id) {
                            cycle.errors.insert(device.identity.device_id, msg);
                        }
                    }
                }
            },
            Event::InboundSync { device, applied } => {
                log::debug!("p2p: peer pushed {applied} entries");
                self.save_transport_state();
                if let Err(error) = self.apply_inbox() {
                    self.emit(P2pEvent::SyncCompleted {
                        cycle_id: None,
                        error: Some(error.to_string()),
                    });
                } else if self.p2p.received_from(&device, &[], true) {
                    self.emit(P2pEvent::DevicesChanged);
                }
            }
            Event::TaskFinished { ticket, result } => {
                #[cfg(test)]
                self.finished_tickets.lock().unwrap().insert(ticket, result.clone());
                let saved = self
                    .state_saves
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&ticket);
                if saved {
                    if let SyncResult::Failed(message) = result {
                        self.emit(P2pEvent::SyncCompleted {
                            cycle_id: None,
                            error: Some(message),
                        });
                    }
                    return;
                }
                let mut cycle = self.cycle.lock().unwrap_or_else(|e| e.into_inner());
                if cycle.as_ref().is_some_and(|c| c.id == ticket) {
                    let completed = cycle.take().unwrap();
                    drop(cycle);
                    self.save_transport_state();
                    self.sched.update(|d| d.exchange_active = false);
                    let mut error = completed.errors.into_values().next().or_else(|| {
                        completed
                            .transport_failures
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .values()
                            .next()
                            .cloned()
                    });
                    if let SyncResult::Failed(message) = result {
                        error = Some(message);
                    }
                    if !completed.succeeded && error.is_none() && self.linked_count() != 0 {
                        self.emit(P2pEvent::SyncWaiting { cycle_id: ticket });
                    } else {
                        if !completed.succeeded && error.is_none() {
                            error = Some("No linked devices. Link a device to start syncing.".into());
                        }
                        self.emit(P2pEvent::SyncCompleted {
                            cycle_id: Some(ticket),
                            error,
                        });
                    }
                }
                self.emit(P2pEvent::StatusChanged);
            }
            Event::FingerprintChanged { device, .. } => {
                log::warn!("p2p: fingerprint changed for {}", device.identity.device_id);
                self.emit(P2pEvent::Notice {
                    message: Message::IdentityChanged {
                        name: device.identity.user_id,
                    },
                });
            }
            Event::Error { message } => log::warn!("p2p: {message}"),
            _ => {}
        }
    }
    fn drain(&self) {
        let events = self.p2p.events();
        loop {
            match events.try_recv() {
                Ok(Some(e)) => self.handle(e),
                Ok(None) => break,
                Err(err) => {
                    log::warn!("p2p: event stream: {err}");
                    break;
                }
            }
        }
    }
    /// The scheduler thread: waits for the earliest deadline, runs it, repeats.
    fn run_scheduler(self: Arc<Self>) {
        loop {
            let action: Box<dyn FnOnce(&Runtime)> = {
                let mut d = self.sched.state.lock().unwrap_or_else(|e| e.into_inner());
                loop {
                    if d.stop {
                        return;
                    }
                    let now = Instant::now();
                    let task_deadline = d.task_deadline();
                    if task_deadline.is_some_and(|t| t <= now) {
                        d.task_sync = None;
                        d.publish = false;
                        break Box::new(|r: &Runtime| {
                            if r.linked_count() != 0 {
                                let _ = r.sync_now();
                            }
                        });
                    }
                    if d.publish {
                        d.publish = false;
                        break Box::new(|r: &Runtime| match r.publish_pending() {
                            Ok(true) => r.sched.update(|d| d.tasks_published(Instant::now())),
                            Ok(false) => {}
                            Err(error) => {
                                r.emit(P2pEvent::SyncCompleted {
                                    cycle_id: None,
                                    error: Some(error.to_string()),
                                });
                                r.schedule_sync(5);
                            }
                        });
                    }
                    let mut next: Option<Instant> = None;
                    for t in [task_deadline, d.sync, d.snapshot, d.periodic, d.discover]
                        .into_iter()
                        .flatten()
                    {
                        next = Some(next.map_or(t, |n: Instant| n.min(t)));
                    }
                    if d.sync.is_some_and(|t| t <= now) {
                        d.sync = None;
                        break Box::new(|r: &Runtime| {
                            if r.linked_count() != 0 {
                                let _ = r.sync_now();
                            }
                        });
                    }
                    if d.snapshot.is_some_and(|t| t <= now) {
                        d.snapshot = None;
                        break Box::new(|r: &Runtime| r.publish_snapshot());
                    }
                    if d.periodic.is_some_and(|t| t <= now) {
                        d.periodic = Some(now + Duration::from_secs(300));
                        break Box::new(|r: &Runtime| {
                            #[cfg(any(target_os = "linux", target_os = "macos"))]
                            if r.automatic_backup {
                                if let Some(engine) = r.engine() {
                                    let result =
                                        crate::backup::daily_backup(&engine.lock().store, &momentum_model::today_str());
                                    if let Err(error) = result {
                                        r.emit(P2pEvent::SyncCompleted {
                                            cycle_id: None,
                                            error: Some(error.to_string()),
                                        });
                                        return;
                                    }
                                }
                            }
                            if r.linked_count() != 0 {
                                let _ = r.sync_now();
                            }
                        });
                    }
                    if d.discover.is_some_and(|t| t <= now) {
                        d.discover = d.discover_every.map(|every| now + every);
                        let rt = self.clone();
                        break Box::new(move |_| rt.browse());
                    }
                    d = match next {
                        Some(t) => {
                            let (guard, _) = self
                                .sched
                                .wake
                                .wait_timeout(d, t.saturating_duration_since(now))
                                .unwrap_or_else(|e| e.into_inner());
                            guard
                        }
                        None => self.sched.wake.wait(d).unwrap_or_else(|e| e.into_inner()),
                    };
                }
            };
            action(&self);
        }
    }
}

/// Store application is separate from transport so late bootstrap and empty exchanges
/// can be checked without opening network sockets.
fn apply_received(
    engine: &Engine,
    ops: Vec<momentum_p2p::OpRecord>,
    snap: Option<momentum_p2p::Snapshot>,
    stopped: &AtomicBool,
) -> Result<bool, CoreError> {
    if ops.is_empty() {
        let mut g = engine.lock();
        if !stopped.load(Ordering::SeqCst) && (snap.is_none() || g.store.meta.p2p_bootstrapped) {
            g.store.record_nearby_success(now_ms())?;
            return Ok(false);
        }
    }
    engine.try_edit_checked(|g| {
        // p2p_stop sets this flag under the same owner lock. A queued callback
        // cannot commit after stop returns or after a restore starts replacing data.
        if stopped.load(Ordering::SeqCst) {
            return Err(CoreError::Transient {
                kind: crate::SyncFailureKind::Other,
                message: "Nearby sync was stopped".into(),
            });
        }
        let mut changed = false;
        let mut skip_before = 0;
        if let Some(s) = snap.filter(|_| !g.store.meta.p2p_bootstrapped) {
            if let Some(data) = s.json().and_then(|j| serde_json::from_slice::<AppData>(&j).ok()) {
                let added = g.store.stage_snapshot(data);
                if added == usize::MAX {
                    skip_before = s.t; // whole snapshot adopted: ops it already contains are older
                    log::info!("p2p: adopted snapshot from {}", s.origin);
                } else {
                    log::info!("p2p: merged {added} entities from {}'s snapshot", s.origin);
                }
                changed = true;
                // A sync with only ops must not suppress the first real snapshot.
                g.store.meta.p2p_bootstrapped = true;
            }
        }
        // Upload queues may be cleared by another provider after our durable commit
        // but before transport acknowledgement. Exact receipts survive that boundary.
        let inbox_ids: std::collections::BTreeSet<_> = ops.iter().map(|r| r.id.clone()).collect();
        g.store.meta.p2p_applied_ops.retain(|id| inbox_ids.contains(id));
        let mut n = 0;
        for r in ops {
            if let Some((op, action)) = r.decode() {
                if !g.store.meta.p2p_applied_ops.contains(&r.id) {
                    if r.t > skip_before {
                        n += g.store.apply_remote(op, action) as usize;
                    }
                    // Operations covered by an adopted snapshot need receipts too:
                    // a retry no longer has that snapshot's skip-before boundary.
                    g.store.meta.p2p_applied_ops.insert(r.id);
                }
            }
        }
        if n > 0 {
            log::info!("p2p: applied {n} ops from peers");
            changed = true;
        }
        g.store.meta.last_nearby_ms = now_ms();
        g.dirty = true;
        if changed {
            g.spawn_repeats();
        }
        Ok(changed)
    })
}

impl Drop for Runtime {
    fn drop(&mut self) {
        if !self.stopped.swap(true, Ordering::SeqCst) {
            self.p2p.shutdown();
        }
    }
}

#[cfg(test)]
std::thread_local! {
    // Each parallel loopback fixture uses an OS-allocated listener by default.
    // An explicitly routed two-host fixture may still request the real default.
    static FIXTURE_LISTEN_PORT: std::cell::Cell<u16> = const { std::cell::Cell::new(0) };
}

#[cfg_attr(feature = "ffi", uniffi::export)]
impl Engine {
    /// Starts the nearby-sync node. `demo_key_dir` uses file-backed keys instead of the
    /// secret store (screenshots and tests). Idempotent while running.
    pub fn p2p_start(
        self: Arc<Self>,
        delegate: Arc<dyn P2pDelegate>,
        secrets: Arc<dyn SecretStore>,
        device_name: String,
        demo_key_dir: Option<String>,
    ) -> Result<P2pInfo, CoreError> {
        let mut runtime = self.p2p.lock().unwrap_or_else(|e| e.into_inner());
        if self.syncing.load(Ordering::SeqCst) {
            return Err(CoreError::Busy);
        }
        if let Some(r) = runtime.as_ref() {
            return Ok(P2pInfo {
                device_name: r.p2p.identity().user_id.clone(),
                device_id: r.p2p.identity().device_id.clone(),
                port: r.p2p.listen_addr().port() as u32,
            });
        }
        let (dir, id, epoch, state) = {
            let g = self.lock();
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            if demo_key_dir.is_none() {
                crate::backup::daily_backup(&g.store, &momentum_model::today_str())?;
            }
            (
                g.store.dir().join("p2p"),
                g.store.meta.client_id.clone(),
                g.store.meta.p2p_restore_epoch,
                serde_json::to_vec(&g.store.state).map_err(|e| CoreError::Invalid { message: e.to_string() })?,
            )
        };
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        let automatic_backup = demo_key_dir.is_none();
        let keys: Box<dyn momentum_p2p::KeyStore> = match demo_key_dir {
            Some(d) => Box::new(
                momentum_p2p::FileKeyStore::new(std::path::PathBuf::from(d))
                    .map_err(|e| CoreError::Nearby { message: e.to_string() })?,
            ),
            None => Box::new(Base64Keys(secrets)),
        };
        // Real loopback test engines share a host. Do not recycle the well-known
        // production port among unrelated fixtures when a peer is stopped.
        #[cfg(test)]
        let port = FIXTURE_LISTEN_PORT.with(std::cell::Cell::get);
        #[cfg(not(test))]
        let port = momentum_p2p::DEFAULT_PORT;
        let p2p = P2p::start_with_store(dir, &id, &device_name, keys, port, epoch, &state)
            .map_err(|e| CoreError::Nearby { message: e.to_string() })?;
        let stopped = Arc::new(AtomicBool::new(false));
        if let Err(error) = p2p.configure_settings(Arc::new(crate::portable::NearbySettings {
            engine: Arc::downgrade(&self),
            stopped: stopped.clone(),
        })) {
            self.settings_failed(error.to_string());
        }
        let info = P2pInfo {
            device_name: p2p.identity().user_id.clone(),
            device_id: p2p.identity().device_id.clone(),
            port: p2p.listen_addr().port() as u32,
        };
        log::info!(
            "p2p: started as {} ({device_name}), listening on {}",
            info.device_id,
            info.port
        );
        // Pairing initiates its own exchange. An unlinked listener must still
        // publish queued edits so a new peer can pull them immediately.
        let initial_exchange = (!p2p.devices().is_empty()).then(Instant::now);
        let rt = Arc::new(Runtime {
            p2p,
            engine: Arc::downgrade(&self),
            delegate,
            discovered: Mutex::new(vec![]),
            browsing: AtomicBool::new(false),
            sched: Scheduler {
                state: Mutex::new(Deadlines {
                    periodic: Some(Instant::now() + Duration::from_secs(300)),
                    task_sync: initial_exchange,
                    publish: true,
                    ..Default::default()
                }),
                wake: Condvar::new(),
            },
            snapshot_hash: Mutex::new(0),
            settings_revision: std::sync::atomic::AtomicU64::new(self.settings_sync_status().revision),
            settings_publication_hash: Mutex::new(None),
            stopped,
            receive: Mutex::new(()),
            cycle: Mutex::new(None),
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            automatic_backup,
            state_saves: Mutex::new(Default::default()),
            #[cfg(test)]
            before_ack: Mutex::new(None),
            #[cfg(test)]
            finished_tickets: Mutex::new(Default::default()),
        });
        // Every event wakes the pump thread, which drains the stream and handles each event.
        let pump = Arc::downgrade(&rt);
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let initial_wake = tx.clone();
        rt.p2p.events().set_waker(move || {
            let _ = tx.send(());
        });
        std::thread::Builder::new()
            .name("momentum-p2p-events".into())
            .spawn(move || {
                while rx.recv().is_ok() {
                    let Some(rt) = pump.upgrade() else { break };
                    if rt.stopped.load(Ordering::SeqCst) {
                        break;
                    }
                    rt.drain();
                }
            })
            .ok();
        // Local changes wake the scheduler so pending ops are handed over right away.
        let signal = Arc::downgrade(&rt);
        self.lock().change_signal = Some(Arc::new(move || {
            if let Some(rt) = signal.upgrade() {
                rt.sched.update(|d| d.publish = true);
            }
        }));
        *runtime = Some(rt.clone());
        // Listener startup completed before the waker was registered. Drain those
        // queued events too, after publishing the runtime to callback consumers.
        drop(runtime);
        rt.publish_snapshot();
        // Start only after the runtime and initial snapshot are available.
        std::thread::Builder::new()
            .name("momentum-p2p-schedule".into())
            .spawn(move || rt.run_scheduler())
            .ok();
        initial_wake.send(()).ok();
        Ok(info)
    }
    pub fn p2p_stop(&self) {
        let mut runtime = self.p2p.lock().unwrap_or_else(|e| e.into_inner());
        self.stop_p2p_locked(&mut runtime);
    }
    pub fn p2p_running(&self) -> bool {
        self.p2p.lock().unwrap_or_else(|e| e.into_inner()).is_some()
    }
    pub fn p2p_info(&self) -> Option<P2pInfo> {
        let g = self.p2p.lock().unwrap_or_else(|e| e.into_inner());
        g.as_ref().map(|r| P2pInfo {
            device_name: r.p2p.identity().user_id.clone(),
            device_id: r.p2p.identity().device_id.clone(),
            port: r.p2p.listen_addr().port() as u32,
        })
    }
    /// Wake the worker on app activation without blocking the UI or losing a
    /// foreground request behind an exchange already in flight.
    pub fn p2p_foreground(&self) {
        if let Some(rt) = self.runtime().filter(|r| r.linked_count() > 0) {
            rt.sched.update(|d| d.task_sync = Some(Instant::now()));
        }
    }
    /// Discover linked devices and exchange ops with each; results arrive as events.
    pub fn p2p_sync_now(&self) -> Result<u64, CoreError> {
        self.runtime().ok_or(CoreError::NotConfigured)?.sync_now()
    }
    /// Linked devices, newest first as stored.
    pub fn p2p_devices(&self) -> Vec<NearbyDevice> {
        let Some(rt) = self.runtime() else { return vec![] };
        rt.p2p
            .devices()
            .into_iter()
            .map(|d| {
                let options = rt.p2p.peer_options(&d.device_id);
                NearbyDevice {
                    manual_address: options.address.map(|a| a.to_string()),
                    device_id: d.device_id,
                    name: if options.alias.is_empty() {
                        d.name
                    } else {
                        options.alias
                    },
                    address: d.address.map(|a| a.to_string()),
                    // Older timestamps also included pairing and discovery.
                    last_seen_ms: d.last_sync_ip.and(d.last_seen),
                    last_sync_ip: d.last_sync_ip.map(|ip| ip.to_string()),
                    linked: true,
                }
            })
            .collect()
    }
    /// Devices seen by the last discovery pass that are not linked yet.
    pub fn p2p_discovered(&self) -> Vec<NearbyDevice> {
        let Some(rt) = self.runtime() else { return vec![] };
        let linked = rt.p2p.devices();
        let discovered = rt.discovered.lock().unwrap_or_else(|e| e.into_inner()).clone();
        discovered
            .iter()
            .filter(|d| !linked.iter().any(|l| l.device_id == d.identity.device_id))
            .map(|d| NearbyDevice {
                device_id: d.identity.device_id.clone(),
                name: d.identity.user_id.clone(),
                address: d.address.map(|a| a.to_string()),
                last_seen_ms: None,
                linked: false,
                manual_address: None,
                last_sync_ip: None,
            })
            .collect()
    }
    /// Opens the pairing window (five minutes) and returns our six-digit code; discovery
    /// runs every four seconds until `p2p_end_pairing`.
    pub fn p2p_begin_pairing(&self) -> Option<String> {
        let rt = self.runtime()?;
        let code = rt.p2p.begin_pairing().ok()?;
        rt.browse();
        rt.sched.update(|d| {
            d.discover_every = Some(Duration::from_secs(4));
            d.discover = Some(Instant::now() + Duration::from_secs(4));
        });
        Some(code)
    }
    /// Devel builds: a fixed code for scripted pairing.
    pub fn p2p_begin_pairing_with(&self, code: String) {
        if let Some(rt) = self.runtime() {
            rt.p2p.begin_pairing_with(&code);
        }
    }
    pub fn p2p_end_pairing(&self) {
        if let Some(rt) = self.runtime() {
            rt.p2p.end_pairing();
            rt.sched.update(|d| {
                d.discover_every = None;
                d.discover = None;
            });
        }
    }
    /// Link with a discovered device using the code shown on it.
    pub fn p2p_link(&self, address: String, code: String) -> Result<(), CoreError> {
        let rt = self.runtime().ok_or(CoreError::Nearby {
            message: "nearby sync is off".into(),
        })?;
        let addr = direct_address(&address).ok_or_else(|| CoreError::Invalid {
            message: "Enter the other device’s IP address and optional port.".into(),
        })?;
        let code: String = code.split_whitespace().collect();
        if code.len() != 6 || !code.bytes().all(|b| b.is_ascii_digit()) {
            return Err(CoreError::Invalid {
                message: "Enter the six-digit pairing code.".into(),
            });
        }
        rt.p2p
            .link(addr, code.trim())
            .map(|_| ())
            .map_err(|e| CoreError::Nearby { message: e.to_string() })
    }
    pub fn p2p_prefer_tailscale(&self) -> bool {
        self.runtime().is_some_and(|rt| rt.p2p.prefer_tailscale())
    }
    pub fn p2p_set_prefer_tailscale(&self, enabled: bool) -> Result<(), CoreError> {
        let rt = self.runtime().ok_or(CoreError::NotConfigured)?;
        rt.p2p
            .set_prefer_tailscale(enabled)
            .map_err(|e| CoreError::Nearby { message: e.to_string() })?;
        rt.refresh_settings_channel()?;
        self.p2p_foreground();
        Ok(())
    }
    pub fn p2p_edit_device(&self, device_id: String, name: String, address: String) -> Result<(), CoreError> {
        let rt = self.runtime().ok_or(CoreError::NotConfigured)?;
        let alias = name.trim().to_string();
        if alias.chars().any(char::is_control) || alias.chars().count() > 128 {
            return Err(CoreError::Invalid {
                message: "Invalid device name".into(),
            });
        }
        let address = if address.trim().is_empty() {
            None
        } else {
            Some(direct_address(&address).ok_or_else(|| CoreError::Invalid {
                message: "Invalid device address".into(),
            })?)
        };
        rt.p2p
            .edit_device(&device_id, momentum_p2p::PeerOptions { alias, address })
            .map_err(|e| CoreError::Nearby { message: e.to_string() })?;
        rt.emit(P2pEvent::DevicesChanged);
        self.p2p_foreground();
        Ok(())
    }
    pub fn p2p_unlink(&self, device_id: String) {
        if let Some(rt) = self.runtime() {
            if let Err(error) = rt.p2p.unlink(&device_id) {
                rt.emit(P2pEvent::SyncCompleted {
                    cycle_id: None,
                    error: Some(error.to_string()),
                });
                return;
            }
            rt.emit(P2pEvent::DevicesChanged);
        }
    }
}

impl Engine {
    pub(crate) fn stop_p2p_locked(&self, runtime: &mut Option<Arc<Runtime>>) {
        if let Some(rt) = runtime.take() {
            let _receive = rt.receive.lock().unwrap_or_else(|e| e.into_inner());
            {
                let mut g = self.lock();
                rt.stopped.store(true, Ordering::SeqCst);
                g.change_signal = None;
            }
            rt.sched.update(|d| d.stop = true);
            rt.p2p.shutdown();
            log::info!("p2p: stopped");
        }
    }
    fn runtime(&self) -> Option<Arc<Runtime>> {
        self.p2p.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::base64_impl::{decode, encode};
    #[test]
    fn snapshot_save_failure_releases_locks_before_delegate_and_retries() {
        struct Probe(std::sync::Weak<super::Engine>, std::sync::mpsc::Sender<()>);
        impl super::P2pDelegate for Probe {
            fn on_event(&self, event: super::P2pEvent) {
                if matches!(event, super::P2pEvent::SyncCompleted { error: Some(_), .. }) {
                    let engine = self.0.upgrade().unwrap();
                    // Reproduce the failing try_lock probe under benign contention.
                    // Another worker can take the store lock after publication
                    // releases it. The old probe saw this as a held publisher lock.
                    let (locked, held) = std::sync::mpsc::channel();
                    let (release, released) = std::sync::mpsc::channel();
                    let contender = engine.clone();
                    let worker = std::thread::spawn(move || {
                        let _store = contender.lock();
                        locked.send(()).unwrap();
                        released.recv().unwrap();
                    });
                    held.recv_timeout(std::time::Duration::from_secs(2))
                        .expect("snapshot publisher still owns the store lock");
                    assert!(
                        matches!(engine.inner.try_lock(), Err(std::sync::TryLockError::WouldBlock)),
                        "the prior nonblocking probe must observe contention"
                    );
                    release.send(()).unwrap();
                    // sync_status takes the runtime and store locks synchronously.
                    // A publisher-held lock would deadlock this callback; an
                    // independent worker releasing its lock does not.
                    let _ = engine.sync_status();
                    worker.join().unwrap();
                    let _ = self.1.send(());
                }
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        let (sender, received) = std::sync::mpsc::channel();
        engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(Probe(std::sync::Arc::downgrade(&engine), sender)),
                std::sync::Arc::new(NoSecrets),
                "Failure fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let runtime = engine.runtime().unwrap();
        *runtime.snapshot_hash.lock().unwrap() = 0;
        let scratch = dir.path().join("store/p2p/journal.tmp");
        std::fs::create_dir(&scratch).unwrap();
        let publisher = runtime.clone();
        let worker = std::thread::spawn(move || publisher.publish_snapshot());
        received
            .recv_timeout(std::time::Duration::from_secs(2))
            .expect("snapshot failure delegate could not reenter sync_status");
        worker.join().unwrap();
        assert_eq!(*runtime.snapshot_hash.lock().unwrap(), 0);
        std::fs::remove_dir(scratch).unwrap();
        runtime.publish_snapshot();
        assert_ne!(*runtime.snapshot_hash.lock().unwrap(), 0);
        engine.p2p_stop();
    }
    #[test]
    fn empty_exchange_does_not_consume_bootstrap_and_success_updates_timestamp() {
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().join("target").to_string_lossy().into_owned());
        assert!(!super::apply_received(&engine, vec![], None, &super::AtomicBool::new(false)).unwrap());
        assert!(!engine.lock().store.meta.p2p_bootstrapped);
        assert!(engine.lock().store.meta.last_nearby_ms > 0);
        let source = super::Engine::demo(dir.path().join("source").to_string_lossy().into_owned());
        source.spawn_repeats();
        let json = serde_json::to_vec(&source.lock().store.state).unwrap();
        let snapshot = momentum_p2p::Snapshot::new("peer", &json);
        let invalid = momentum_p2p::Snapshot {
            gz_b64: "invalid".into(),
            ..snapshot.clone()
        };
        assert!(!super::apply_received(&engine, vec![], Some(invalid), &super::AtomicBool::new(false)).unwrap());
        assert!(!engine.lock().store.meta.p2p_bootstrapped);
        assert!(
            super::apply_received(&engine, vec![], Some(snapshot.clone()), &super::AtomicBool::new(false)).unwrap()
        );
        assert!(engine.lock().store.meta.p2p_bootstrapped);
        assert_eq!(engine.all_tasks().len(), source.all_tasks().len());
        // Later snapshots cannot resurrect deleted tasks.
        engine.lock().store.state.task = Default::default();
        assert!(!super::apply_received(&engine, vec![], Some(snapshot), &super::AtomicBool::new(false)).unwrap());
        assert!(engine.all_tasks().is_empty());
    }

    struct NoSecrets;
    impl super::SecretStore for NoSecrets {
        fn get(&self, _: String) -> Option<String> {
            None
        }
        fn set(&self, _: String, _: String) -> bool {
            false
        }
        fn delete(&self, _: String) {}
    }
    struct Events(std::sync::Mutex<Vec<super::P2pEvent>>);
    impl super::P2pDelegate for Events {
        fn on_event(&self, event: super::P2pEvent) {
            self.0.lock().unwrap().push(event);
        }
    }
    fn running() -> (std::sync::Arc<super::Engine>, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(Events(Default::default())),
                std::sync::Arc::new(NoSecrets),
                "Isolated fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        (engine, dir)
    }

    fn running_on_port(port: u16) -> (std::sync::Arc<super::Engine>, tempfile::TempDir) {
        super::FIXTURE_LISTEN_PORT.with(|configured| {
            let previous = configured.replace(port);
            let fixture = running();
            configured.set(previous);
            fixture
        })
    }

    #[test]
    fn nearby_reports_started_without_waiting_for_a_sync_command() {
        struct Started(std::sync::mpsc::Sender<u32>);
        impl super::P2pDelegate for Started {
            fn on_event(&self, event: super::P2pEvent) {
                if let super::P2pEvent::Started { port } = event {
                    self.0.send(port).ok();
                }
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        let (sender, receiver) = std::sync::mpsc::channel();
        let info = engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(Started(sender)),
                std::sync::Arc::new(NoSecrets),
                "Startup fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let started = receiver.recv_timeout(std::time::Duration::from_secs(1));
        engine.p2p_stop();
        assert_eq!(started.unwrap(), info.port);
    }
    #[test]
    fn settings_only_reopens_keep_the_same_nearby_device_identity() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store").to_string_lossy().into_owned();
        let first = super::Engine::open_checked(path.clone()).unwrap();
        let identity = first.client_id();
        first
            .stage_portable_settings(serde_json::json!({"version":1,"values":{"sort":"title"}}).to_string())
            .unwrap();
        first.set_settings_sync_enabled(true).unwrap();
        drop(first);
        for _ in 0..2 {
            let engine = super::Engine::open_checked(path.clone()).unwrap();
            let info = engine
                .clone()
                .p2p_start(
                    std::sync::Arc::new(Events(Default::default())),
                    std::sync::Arc::new(NoSecrets),
                    "Identity fixture".into(),
                    Some(dir.path().join("keys").to_string_lossy().into_owned()),
                )
                .unwrap();
            assert_eq!(info.device_id, identity);
            assert_eq!(engine.client_id(), identity);
            engine.p2p_stop();
        }
    }

    #[test]
    fn manual_nearby_sync_reports_typed_admission_failures() {
        let dir = tempfile::tempdir().unwrap();
        let stopped = super::Engine::open(dir.path().join("stopped").to_string_lossy().into_owned());
        assert!(matches!(stopped.p2p_sync_now(), Err(super::CoreError::NotConfigured)));

        let (running, _dir) = running();
        assert!(matches!(
            running.p2p_sync_now(),
            Err(super::CoreError::Actionable { .. })
        ));
        running.p2p_stop();
    }

    #[test]
    fn nearby_transport_saves_settle_without_an_idle_event_loop() {
        struct Notifications(std::sync::mpsc::Sender<()>);
        impl super::P2pDelegate for Notifications {
            fn on_event(&self, _: super::P2pEvent) {
                self.0.send(()).ok();
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        let (sender, receiver) = std::sync::mpsc::channel();
        engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(Notifications(sender)),
                std::sync::Arc::new(NoSecrets),
                "Idle fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        engine.runtime().unwrap().p2p.save_state().unwrap();
        let first = receiver.recv_timeout(std::time::Duration::from_secs(2));
        let mut settled = false;
        for _ in 0..32 {
            if receiver.recv_timeout(std::time::Duration::from_millis(150)).is_err() {
                settled = true;
                break;
            }
        }
        engine.p2p_stop();
        assert!(first.is_ok(), "the real event pump must have started");
        assert!(
            dir.path().join("store/p2p/state.bin").is_file(),
            "transport state must still persist"
        );
        assert!(
            settled,
            "saving transport state must not queue another save indefinitely"
        );
    }

    #[test]
    fn empty_peer_exchange_only_writes_metadata() {
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().to_string_lossy().into_owned());
        assert!(engine.add_task("Existing task".into(), crate::View::Today).changed);
        let state = dir.path().join("state.json");
        let pending = dir.path().join("pending.json");
        let stamp = |path: &std::path::Path| std::fs::metadata(path).unwrap().modified().unwrap();
        let before = (stamp(&state), stamp(&pending));
        std::thread::sleep(std::time::Duration::from_millis(10));
        assert!(!super::apply_received(&engine, vec![], None, &super::AtomicBool::new(false)).unwrap());
        assert_eq!(before, (stamp(&state), stamp(&pending)));
        let reopened = super::Engine::open_checked(dir.path().to_string_lossy().into_owned()).unwrap();
        assert!(reopened.sync_status().last_nearby_ms > 0);
        assert_eq!(reopened.pending_count(), 1);
    }

    #[test]
    fn failed_peer_save_preserves_state_timestamp_and_bootstrap_for_retry() {
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().join("target").to_string_lossy().into_owned());
        let before = engine.with_store(|s| serde_json::json!([s.state, s.pending, s.meta]));
        let mut state = momentum_model::AppData::fresh();
        let task = momentum_model::Task::new("Peer task", momentum_model::INBOX_PROJECT_ID);
        state.task.insert(&task.id.clone(), task);
        let snapshot = momentum_p2p::Snapshot::new("peer", &serde_json::to_vec(&state).unwrap());
        std::fs::create_dir(dir.path().join("target/pending.json.tmp")).unwrap();
        assert!(
            super::apply_received(&engine, vec![], Some(snapshot.clone()), &super::AtomicBool::new(false)).is_err()
        );
        assert_eq!(
            engine.with_store(|s| serde_json::json!([s.state, s.pending, s.meta])),
            before
        );
        std::fs::remove_dir(dir.path().join("target/pending.json.tmp")).unwrap();
        assert!(super::apply_received(&engine, vec![], Some(snapshot), &super::AtomicBool::new(false)).unwrap());
        assert_eq!(engine.all_tasks().len(), 1);
        let reopened = super::Engine::open(dir.path().join("target").to_string_lossy().into_owned());
        assert_eq!(reopened.all_tasks().len(), 1);
        assert!(reopened.sync_status().last_nearby_ms > 0);
    }

    #[test]
    fn import_stops_nearby_runtime_before_replacement() {
        let (engine, dir) = running();
        let old_runtime = engine.runtime().unwrap();
        let backup = dir.path().join("backup.json");
        std::fs::write(
            &backup,
            serde_json::to_vec(&serde_json::json!({"data": momentum_model::AppData::fresh()})).unwrap(),
        )
        .unwrap();
        let result = engine.import_backup(backup.to_string_lossy().into_owned());
        let stopped = !engine.p2p_running();
        engine.p2p_stop();
        assert!(result.is_ok());
        assert!(stopped, "restore must stop the old runtime before changing its store");
        assert!(old_runtime.stopped.load(super::Ordering::SeqCst));
        assert!(super::apply_received(&engine, vec![], None, &old_runtime.stopped).is_err());
        assert_eq!(engine.sync_status().last_nearby_ms, 0);
    }

    #[test]
    fn restarting_after_restore_does_not_replay_the_old_transport_inbox() {
        let (engine, dir) = running();
        engine.p2p_stop();
        let journal_path = dir.path().join("store/p2p/journal.json");
        let mut journal: serde_json::Value = serde_json::from_slice(&std::fs::read(&journal_path).unwrap()).unwrap();
        let action = momentum_oplog::Action::AddTask {
            task: momentum_model::Task::new("Stale peer task", momentum_model::INBOX_PROJECT_ID),
            bottom: true,
        };
        let op = action.to_op("peer", &mut Default::default());
        let record = momentum_p2p::OpRecord {
            id: op.id.clone(),
            t: op.t,
            origin: "peer".into(),
            op: serde_json::to_value(&op).unwrap(),
            action: serde_json::to_value(action).unwrap(),
        };
        journal["inbox"] = serde_json::json!([record]);
        journal["seen"] = serde_json::json!([op.id]);
        std::fs::write(&journal_path, serde_json::to_vec(&journal).unwrap()).unwrap();
        let backup = dir.path().join("backup.json");
        std::fs::write(
            &backup,
            serde_json::to_vec(&serde_json::json!({"data": momentum_model::AppData::fresh()})).unwrap(),
        )
        .unwrap();
        engine.import_backup(backup.to_string_lossy().into_owned()).unwrap();
        let engine = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(Events(Default::default())),
                std::sync::Arc::new(NoSecrets),
                "Fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let result = engine.runtime().unwrap().apply_inbox();
        engine.p2p_stop();
        assert!(result.is_ok());
        assert!(
            engine.all_tasks().is_empty(),
            "restored data must survive a transport restart"
        );
    }

    #[test]
    fn providers_cannot_run_simultaneously() {
        let (engine, dir) = running();
        let result = engine.sync_nextcloud(crate::NextcloudSettings {
            optimized: false,
            server_url: "http://127.0.0.1:0".into(),
            user_name: "fixture".into(),
            password: "fixture".into(),
            folder: "fixture".into(),
            compress: false,
            encryption_password: None,
        });
        engine.p2p_stop();
        assert!(matches!(result, Err(crate::CoreError::Busy)));
        engine.syncing.store(true, super::Ordering::SeqCst);
        let result = engine.clone().p2p_start(
            std::sync::Arc::new(Events(Default::default())),
            std::sync::Arc::new(NoSecrets),
            "Fixture".into(),
            Some(dir.path().join("keys").to_string_lossy().into_owned()),
        );
        engine.syncing.store(false, super::Ordering::SeqCst);
        assert!(matches!(result, Err(crate::CoreError::Busy)));
        assert!(!engine.p2p_running());
    }

    #[test]
    fn concurrent_starts_share_one_runtime() {
        let (engine, dir) = running();
        engine.p2p_stop();
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(3));
        let threads: Vec<_> = (0..2)
            .map(|_| {
                let engine = engine.clone();
                let barrier = barrier.clone();
                let keys = dir.path().join("keys").to_string_lossy().into_owned();
                std::thread::spawn(move || {
                    barrier.wait();
                    engine
                        .p2p_start(
                            std::sync::Arc::new(Events(Default::default())),
                            std::sync::Arc::new(NoSecrets),
                            "Fixture".into(),
                            Some(keys),
                        )
                        .unwrap()
                })
            })
            .collect();
        barrier.wait();
        let infos: Vec<_> = threads.into_iter().map(|t| t.join().unwrap()).collect();
        engine.p2p_stop();
        assert_eq!(infos[0], infos[1]);
    }

    #[test]
    fn corrupt_transport_journal_is_preserved_and_startup_fails() {
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        let journal = dir.path().join("store/p2p/journal.json");
        std::fs::create_dir_all(journal.parent().unwrap()).unwrap();
        std::fs::write(&journal, b"{broken").unwrap();
        let result = engine.clone().p2p_start(
            std::sync::Arc::new(Events(Default::default())),
            std::sync::Arc::new(NoSecrets),
            "Fixture".into(),
            Some(dir.path().join("keys").to_string_lossy().into_owned()),
        );
        engine.p2p_stop();
        assert!(result.is_err(), "unknown receipts must not become an empty journal");
        assert_eq!(std::fs::read(journal).unwrap(), b"{broken");
    }

    #[test]
    fn runtime_acknowledges_received_ops_only_after_the_store_commits() {
        let (engine, dir) = running();
        engine.p2p_stop();
        let path = dir.path().join("store/p2p/journal.json");
        let mut journal: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let action = momentum_oplog::Action::AddTask {
            task: momentum_model::Task::new("Received once", momentum_model::INBOX_PROJECT_ID),
            bottom: true,
        };
        let op = action.to_op("peer", &mut Default::default());
        journal["inbox"] = serde_json::json!([momentum_p2p::OpRecord {
            id: op.id.clone(),
            t: op.t,
            origin: "peer".into(),
            op: serde_json::to_value(&op).unwrap(),
            action: serde_json::to_value(action).unwrap()
        }]);
        journal["seen"] = serde_json::json!([op.id]);
        std::fs::write(&path, serde_json::to_vec(&journal).unwrap()).unwrap();
        engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(Events(Default::default())),
                std::sync::Arc::new(NoSecrets),
                "Fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let runtime = engine.runtime().unwrap();
        let blocked = dir.path().join("store/pending.json.tmp");
        std::fs::create_dir(&blocked).unwrap();
        let failed = runtime.apply_inbox();
        let retained = runtime.p2p.inbox().0.len();
        let unsaved = engine.all_tasks().is_empty();
        std::fs::remove_dir(blocked).unwrap();
        let saved = runtime.apply_inbox();
        let acknowledged = runtime.p2p.inbox().0.is_empty();
        engine.p2p_stop();
        assert!(failed.is_err());
        assert!(unsaved);
        assert_eq!(retained, 1);
        assert!(saved.is_ok());
        assert!(acknowledged);
        let reopened = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        assert_eq!(reopened.all_tasks().len(), 1);
        let journal: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(journal["inbox"], serde_json::json!([]));
    }

    #[test]
    fn restore_waits_for_the_old_runtime_journal_acknowledgement() {
        let (engine, dir) = running();
        let runtime = engine.runtime().unwrap();
        let (entered_tx, entered) = std::sync::mpsc::channel();
        let (release, released) = std::sync::mpsc::channel();
        let released = std::sync::Mutex::new(released);
        *runtime.before_ack.lock().unwrap() = Some(std::sync::Arc::new(move || {
            entered_tx.send(()).unwrap();
            released
                .lock()
                .unwrap()
                .recv_timeout(std::time::Duration::from_secs(5))
                .unwrap();
        }));
        let apply = std::thread::spawn(move || runtime.apply_inbox());
        entered.recv_timeout(std::time::Duration::from_secs(2)).unwrap();
        let backup = dir.path().join("backup.json");
        std::fs::write(
            &backup,
            serde_json::to_vec(&serde_json::json!({"data": momentum_model::AppData::fresh()})).unwrap(),
        )
        .unwrap();
        let (done_tx, done) = std::sync::mpsc::channel();
        let importer = engine.clone();
        let import = std::thread::spawn(move || {
            let result = importer.import_backup(backup.to_string_lossy().into_owned());
            done_tx.send(()).unwrap();
            result
        });
        let waited = done.recv_timeout(std::time::Duration::from_millis(150)).is_err();
        release.send(()).unwrap();
        assert!(apply.join().unwrap().is_ok());
        assert!(import.join().unwrap().is_ok());
        assert!(
            waited,
            "restore returned while the old runtime could still overwrite its journal"
        );
        assert!(!engine.p2p_running());
    }

    #[test]
    fn receive_delegate_can_synchronously_stop_without_holding_the_ack_barrier() {
        // The startup sync cycle also reports StatusChanged from the node thread; only
        // the event this test drives may stop the runtime, or the handle below is gone.
        struct StopOnStatus(std::sync::Weak<super::Engine>, std::thread::ThreadId);
        impl super::P2pDelegate for StopOnStatus {
            fn on_event(&self, event: super::P2pEvent) {
                if matches!(event, super::P2pEvent::StatusChanged) && std::thread::current().id() == self.1 {
                    if let Some(engine) = self.0.upgrade() {
                        engine.p2p_stop();
                    }
                }
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(StopOnStatus(
                    std::sync::Arc::downgrade(&engine),
                    std::thread::current().id(),
                )),
                std::sync::Arc::new(NoSecrets),
                "Fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let runtime = engine.runtime().unwrap();
        assert!(runtime.apply_inbox().is_ok());
        assert!(!engine.p2p_running());
    }

    #[test]
    fn failed_acknowledgement_cannot_replay_an_old_edit_after_nextcloud_clears_pending() {
        let (engine, dir) = running();
        engine.p2p_stop();
        let path = dir.path().join("store/p2p/journal.json");
        let mut journal: serde_json::Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        let task = momentum_model::Task::new("Keep completed", momentum_model::INBOX_PROJECT_ID);
        let id = task.id.clone();
        let action = momentum_oplog::Action::AddTask { task, bottom: true };
        let op = action.to_op("peer", &mut Default::default());
        journal["inbox"] = serde_json::json!([momentum_p2p::OpRecord {
            id: op.id.clone(),
            t: op.t,
            origin: "peer".into(),
            op: serde_json::to_value(&op).unwrap(),
            action: serde_json::to_value(action).unwrap()
        }]);
        journal["seen"] = serde_json::json!([op.id]);
        std::fs::write(&path, serde_json::to_vec(&journal).unwrap()).unwrap();
        engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(Events(Default::default())),
                std::sync::Arc::new(NoSecrets),
                "Fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let runtime = engine.runtime().unwrap();
        std::fs::create_dir(path.with_extension("tmp")).unwrap();
        let result = runtime.apply_inbox();
        engine.p2p_stop();
        assert!(result.is_err(), "journal acknowledgement was blocked");
        assert_eq!(engine.all_tasks().len(), 1, "the task-store commit happened first");
        std::fs::remove_dir(path.with_extension("tmp")).unwrap();
        assert!(engine.set_done(id.clone(), true).changed);
        let mut server = crate::transport_tests::PausedDav::new();
        let settings = server.settings.clone();
        let syncing = engine.clone();
        let exchange = std::thread::spawn(move || syncing.sync_nextcloud(settings));
        server.arrived.recv_timeout(std::time::Duration::from_secs(5)).unwrap();
        server.release();
        exchange.join().unwrap().unwrap();
        assert_eq!(
            engine.pending_count(),
            0,
            "a real Nextcloud cycle consumed the upload queue"
        );
        let engine = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        engine
            .clone()
            .p2p_start(
                std::sync::Arc::new(Events(Default::default())),
                std::sync::Arc::new(NoSecrets),
                "Fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let result = engine.runtime().unwrap().apply_inbox();
        engine.p2p_stop();
        assert!(result.is_ok());
        assert!(
            engine.task_detail(id).unwrap().is_done,
            "retry must not reapply the old AddTask over a newer completion"
        );
    }

    #[test]
    fn bootstrap_covered_ops_cannot_replay_when_acknowledgement_is_retried() {
        let dir = tempfile::tempdir().unwrap();
        let engine = super::Engine::open(dir.path().to_string_lossy().into_owned());
        let task = momentum_model::Task::new("Snapshot task", momentum_model::INBOX_PROJECT_ID);
        let id = task.id.clone();
        let action = momentum_oplog::Action::AddTask {
            task: task.clone(),
            bottom: true,
        };
        let op = action.to_op("peer", &mut Default::default());
        let record = momentum_p2p::OpRecord {
            id: op.id.clone(),
            t: 1,
            origin: "peer".into(),
            op: serde_json::to_value(op).unwrap(),
            action: serde_json::to_value(action).unwrap(),
        };
        let mut data = momentum_model::AppData::fresh();
        data.task.insert(&id, task);
        let snapshot = momentum_p2p::Snapshot::new("peer", &serde_json::to_vec(&data).unwrap());
        let active = super::AtomicBool::new(false);
        super::apply_received(&engine, vec![record.clone()], Some(snapshot), &active).unwrap();
        assert!(engine.set_done(id.clone(), true).changed);
        super::apply_received(&engine, vec![record], None, &active).unwrap();
        assert!(engine.task_detail(id).unwrap().is_done);
        assert_eq!(engine.with_store(|s| s.meta.p2p_applied_ops.len()), 1);
        // Once the transport no longer includes the acknowledged batch, its receipts
        // are pruned in the next durable receive instead of accumulating forever.
        super::apply_received(&engine, vec![], None, &active).unwrap();
        let reopened = super::Engine::open(dir.path().to_string_lossy().into_owned());
        assert!(reopened.with_store(|s| s.meta.p2p_applied_ops.is_empty()));
    }

    #[test]
    fn base64_round_trips() {
        for n in 0..40 {
            let bytes: Vec<u8> = (0..n).map(|i| (i * 37 % 256) as u8).collect();
            assert_eq!(decode(&encode(&bytes)).unwrap(), bytes, "{n} bytes");
        }
        assert_eq!(encode(b"hello"), "aGVsbG8=");
        assert_eq!(decode("aGVsbG8=").unwrap(), b"hello");
        assert!(decode("###").is_none());
    }
    #[track_caller]
    fn wait_until(check: impl Fn() -> bool) {
        wait_until_timeout(std::time::Duration::from_secs(5), check);
    }
    #[track_caller]
    fn wait_until_timeout(timeout: std::time::Duration, check: impl Fn() -> bool) {
        let until = std::time::Instant::now() + timeout;
        while !check() {
            assert!(
                std::time::Instant::now() < until,
                "real-loopback operation did not finish"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    #[track_caller]
    fn wait_phase(phase: &str, timeout_secs: u64, events: &Events, check: impl Fn() -> bool) {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(timeout_secs);
        while !check() {
            assert!(
                std::time::Instant::now() < until,
                "{phase} did not finish; events: {:?}",
                *events.0.lock().unwrap()
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }
    fn stop_peer_while_idle(
        writer: &std::sync::Arc<super::Engine>,
        peer: &std::sync::Arc<super::Engine>,
        events: &Events,
    ) {
        let rt = writer.runtime().unwrap();
        wait_phase("writer idle before peer shutdown", 5, events, || {
            let cycle = rt.cycle.lock().unwrap();
            if cycle.is_some() || rt.sched.state.lock().unwrap().exchange_active {
                return false;
            }
            // Keep a newly scheduled exchange from starting between our idle
            // observation and the actual listener shutdown.
            peer.p2p_stop();
            events.0.lock().unwrap().clear();
            drop(cycle);
            true
        });
    }
    fn pin_pair(a: &std::sync::Arc<super::Engine>, b: &std::sync::Arc<super::Engine>) {
        // On one host an inbound pairing source port is not the peer's listener.
        // Explicitly pin both actual loopback listeners; do not depend on multicast
        // or assume another engine is listening on the production default port.
        for (local, remote) in [(a, b), (b, a)] {
            let peer = remote.p2p_info().unwrap();
            local
                .runtime()
                .unwrap()
                .p2p
                .edit_device(
                    &peer.device_id,
                    momentum_p2p::PeerOptions {
                        alias: String::new(),
                        address: Some(([127, 0, 0, 1], peer.port as u16).into()),
                    },
                )
                .unwrap();
        }
    }
    fn pair(a: &std::sync::Arc<super::Engine>, b: &std::sync::Arc<super::Engine>) {
        a.p2p_begin_pairing_with("246810".into());
        b.p2p_link(format!("127.0.0.1:{}", a.p2p_info().unwrap().port), "246810".into())
            .unwrap();
        wait_until(|| a.p2p_devices().len() == 1 && b.p2p_devices().len() == 1);
        a.p2p_end_pairing();
        pin_pair(a, b);
    }

    #[test]
    fn linked_peer_offline_is_waiting_and_local_edits_recover() {
        let (receiver, receiver_dir) = running();
        let dir = tempfile::tempdir().unwrap();
        let writer = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        let events = std::sync::Arc::new(Events(Default::default()));
        writer
            .clone()
            .p2p_start(
                events.clone(),
                std::sync::Arc::new(NoSecrets),
                "Offline fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        pair(&receiver, &writer);
        wait_phase("initial exchange", 5, &events, || {
            writer.sync_status().last_nearby_ms > 0
        });
        stop_peer_while_idle(&writer, &receiver, &events);
        let last = writer.sync_status().last_nearby_ms;
        assert!(writer.add_task("Offline edit".into(), crate::View::Today).changed);
        wait_phase("offline waiting event", 15, &events, || {
            events
                .0
                .lock()
                .unwrap()
                .iter()
                .any(|e| matches!(e, super::P2pEvent::SyncWaiting { .. }))
        });
        assert_eq!(writer.sync_status().last_nearby_ms, last);
        assert!(!events
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, super::P2pEvent::SyncCompleted { error: Some(_), .. })));
        assert!(writer.all_tasks().iter().any(|t| t.title == "Offline edit"));
        // Retain the receiver's identity and port so the existing link can reconnect.
        receiver
            .clone()
            .p2p_start(
                std::sync::Arc::new(Events(Default::default())),
                std::sync::Arc::new(NoSecrets),
                "Offline fixture".into(),
                Some(receiver_dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let peer = writer.p2p_devices().remove(0);
        writer
            .p2p_edit_device(
                peer.device_id,
                "".into(),
                format!("127.0.0.1:{}", receiver.p2p_info().unwrap().port),
            )
            .unwrap();
        wait_phase("replay after reconnect", 15, &events, || {
            receiver.all_tasks().iter().any(|t| t.title == "Offline edit") && writer.sync_status().last_nearby_ms > last
        });
        assert!(writer.sync_status().last_nearby_ms > last);
        writer.p2p_stop();
        receiver.p2p_stop();
    }

    #[test]
    fn reachable_peer_succeeds_while_another_linked_peer_is_offline() {
        let (offline, _offline_dir) = running();
        let (online, _online_dir) = running();
        let dir = tempfile::tempdir().unwrap();
        let writer = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        let events = std::sync::Arc::new(Events(Default::default()));
        writer
            .clone()
            .p2p_start(
                events.clone(),
                std::sync::Arc::new(NoSecrets),
                "Two-peer fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        pair(&offline, &writer);
        wait_phase("initial exchange", 5, &events, || {
            writer.sync_status().last_nearby_ms > 0
        });
        // A new device joins with the already established app key.
        writer.p2p_begin_pairing_with("246810".into());
        online
            .p2p_link(
                format!("127.0.0.1:{}", writer.p2p_info().unwrap().port),
                "246810".into(),
            )
            .unwrap();
        wait_until(|| writer.p2p_devices().len() == 2 && online.p2p_devices().len() == 1);
        writer.p2p_end_pairing();
        pin_pair(&writer, &online);
        wait_phase("second peer initial exchange", 5, &events, || {
            online.sync_status().last_nearby_ms > 0
        });
        stop_peer_while_idle(&writer, &offline, &events);
        let last = writer.sync_status().last_nearby_ms;
        assert!(
            writer
                .add_task("Reachable peer edit".into(), crate::View::Today)
                .changed
        );
        wait_phase("reachable peer receive and successful cycle", 15, &events, || {
            online.all_tasks().iter().any(|t| t.title == "Reachable peer edit")
                && events.0.lock().unwrap().iter().any(|e| {
                    matches!(
                        e,
                        super::P2pEvent::SyncCompleted {
                            cycle_id: Some(_),
                            error: None
                        }
                    )
                })
        });
        assert!(writer.sync_status().last_nearby_ms >= last);
        assert!(!events
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, super::P2pEvent::SyncCompleted { error: Some(_), .. })));
        writer.p2p_stop();
        online.p2p_stop();
    }

    #[test]
    fn recycled_peer_listener_port_is_a_genuine_identity_error() {
        let (receiver, _receiver_dir) = running();
        let port = receiver.p2p_info().unwrap().port as u16;
        let dir = tempfile::tempdir().unwrap();
        let writer = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        let events = std::sync::Arc::new(Events(Default::default()));
        writer
            .clone()
            .p2p_start(
                events.clone(),
                std::sync::Arc::new(NoSecrets),
                "Recycled route fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        pair(&receiver, &writer);
        wait_phase("initial exchange", 5, &events, || {
            writer.sync_status().last_nearby_ms > 0
        });
        stop_peer_while_idle(&writer, &receiver, &events);
        // Simulate parallel fixtures reclaiming the well-known listener port.
        // Here we deliberately reclaim an isolated ephemeral port, never the
        // production listener. A different identity at a known route is a
        // genuine error and must not be silently reclassified as offline.
        let (unrelated, _unrelated_dir) = running_on_port(port);
        assert_eq!(unrelated.p2p_info().unwrap().port, port as u32);
        assert!(
            writer
                .add_task("Unacknowledged edit".into(), crate::View::Today)
                .changed
        );
        let last = writer.sync_status().last_nearby_ms;
        wait_phase("recycled endpoint identity failure", 15, &events, || {
            events.0.lock().unwrap().iter().any(|e| {
                matches!(
                    e,
                    super::P2pEvent::SyncCompleted {
                        cycle_id: Some(_),
                        error: Some(_)
                    }
                )
            })
        });
        assert_eq!(writer.sync_status().last_nearby_ms, last);
        assert!(!events
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, super::P2pEvent::SyncWaiting { .. })));
        assert!(writer.all_tasks().iter().any(|t| t.title == "Unacknowledged edit"));
        assert!(!unrelated.all_tasks().iter().any(|t| t.title == "Unacknowledged edit"));
        writer.p2p_stop();
        unrelated.p2p_stop();
    }

    #[test]
    fn changed_peer_certificate_remains_a_genuine_sync_error() {
        let (peer, peer_dir) = running();
        let dir = tempfile::tempdir().unwrap();
        let writer = super::Engine::open(dir.path().join("store").to_string_lossy().into_owned());
        let events = std::sync::Arc::new(Events(Default::default()));
        writer
            .clone()
            .p2p_start(
                events.clone(),
                std::sync::Arc::new(NoSecrets),
                "Pinned fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        pair(&peer, &writer);
        wait_until(|| writer.sync_status().last_nearby_ms > 0);
        wait_until(|| writer.runtime().unwrap().cycle.lock().unwrap().is_none());
        peer.p2p_stop();
        // Replace only the disposable credential directory, retaining device id.
        peer.clone()
            .p2p_start(
                std::sync::Arc::new(Events(Default::default())),
                std::sync::Arc::new(NoSecrets),
                "Pinned fixture".into(),
                Some(peer_dir.path().join("new-keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        let last = writer.sync_status().last_nearby_ms;
        events.0.lock().unwrap().clear();
        let linked = writer.p2p_devices().remove(0);
        writer
            .p2p_edit_device(
                linked.device_id,
                "".into(),
                format!("127.0.0.1:{}", peer.p2p_info().unwrap().port),
            )
            .unwrap();
        wait_until_timeout(std::time::Duration::from_secs(15), || {
            events.0.lock().unwrap().iter().any(|e| {
                matches!(
                    e,
                    super::P2pEvent::SyncCompleted {
                        cycle_id: Some(_),
                        error: Some(_)
                    }
                )
            })
        });
        assert_eq!(writer.sync_status().last_nearby_ms, last);
        assert!(!events
            .0
            .lock()
            .unwrap()
            .iter()
            .any(|e| matches!(e, super::P2pEvent::SyncWaiting { .. })));
        writer.p2p_stop();
        peer.p2p_stop();
    }

    #[test]
    fn relaunch_and_activation_pull_without_waiting_for_the_periodic_poll() {
        use std::time::Duration;
        let (source, _source_dir) = running();
        let (reader, dir) = running();
        pair(&source, &reader);
        wait_until(|| reader.sync_status().last_nearby_ms > 0);
        wait_until(|| {
            reader.p2p_devices()[0].last_sync_ip.as_deref() == Some("127.0.0.1")
                && source.p2p_devices()[0].last_sync_ip.as_deref() == Some("127.0.0.1")
        });
        let peer = reader.p2p_devices().remove(0);
        let route = format!("127.0.0.1:{}", source.p2p_info().unwrap().port);
        reader
            .p2p_edit_device(peer.device_id.clone(), " Desk ".into(), route.clone())
            .unwrap();
        assert!(reader
            .p2p_edit_device(peer.device_id.clone(), "Other".into(), "bad".into())
            .is_err());
        reader.p2p_set_prefer_tailscale(true).unwrap();
        reader.p2p_stop();
        drop(reader);

        // Publish locally, but never let the source initiate another exchange.
        let rt = source.runtime().unwrap();
        rt.sched.update(|d| d.stop = true);
        source.add_task_for_today("While closed".into());
        rt.publish_pending().unwrap();
        let reader = super::Engine::open_checked(dir.path().join("store").to_string_lossy().into_owned()).unwrap();
        reader
            .clone()
            .p2p_start(
                std::sync::Arc::new(Events(Default::default())),
                std::sync::Arc::new(NoSecrets),
                "Isolated fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        wait_until_timeout(Duration::from_secs(2), || {
            reader.all_tasks().iter().any(|t| t.title == "While closed")
        });
        assert!(reader.p2p_prefer_tailscale());
        let saved = reader.p2p_devices().remove(0);
        assert_eq!(saved.name, "Desk");
        assert_eq!(saved.last_sync_ip.as_deref(), Some("127.0.0.1"));
        assert_eq!(saved.manual_address, Some(route));
        source.add_task_for_today("While inactive".into());
        rt.publish_pending().unwrap();
        reader.p2p_foreground();
        wait_until_timeout(Duration::from_secs(2), || {
            reader.all_tasks().iter().any(|t| t.title == "While inactive")
        });
        reader
            .p2p_edit_device(peer.device_id, String::new(), String::new())
            .unwrap();
        assert_eq!(reader.p2p_devices()[0].name, peer.name);
        assert_eq!(reader.p2p_devices()[0].manual_address, None);
        reader.p2p_stop();
        source.p2p_stop();
    }

    #[test]
    fn direct_pairing_validates_input_before_submitting_a_link() {
        let (peer, _dir) = running();
        for (address, code) in [
            ("127.0.0.1:0", "123456"),
            ("0.0.0.0:52345", "123456"),
            ("127.0.0.1:52345", "12345"),
            ("127.0.0.1:52345", "12x456"),
        ] {
            assert!(matches!(
                peer.p2p_link(address.into(), code.into()),
                Err(super::CoreError::Invalid { .. })
            ));
        }
        peer.p2p_stop();
    }

    #[test]
    fn direct_pairing_automatically_returns_edits_without_a_reader_poll() {
        use std::time::Duration;
        let (b, db) = running();
        let (a, _da) = running();
        let code = a.p2p_begin_pairing().unwrap();
        // Other test listeners can hold 52345. Model the LAN advertisement
        // for a nonstandard port, without relying on multicast in unit tests.
        // The two-host test separately checks the no-discovery route.
        let listener = b.runtime().unwrap();
        a.runtime().unwrap().handle(super::Event::DiscoveryFinished {
            devices: vec![super::DeviceInfo {
                identity: listener.p2p.identity().clone(),
                address: Some(([127, 0, 0, 1], listener.p2p.listen_addr().port()).into()),
                linked: false,
                last_seen: None,
                fingerprint: None,
            }],
        });
        b.p2p_link(
            format!(" 127.0.0.1:{} ", a.p2p_info().unwrap().port),
            format!("{} {}", &code[..3], &code[3..]),
        )
        .unwrap();
        wait_until(|| a.sync_status().last_nearby_ms > 0 && b.sync_status().last_nearby_ms > 0);
        a.p2p_end_pairing();
        // The original initiator can only listen. No periodic pull or
        // manual sync may mask a missing return path on the code provider.
        b.runtime().unwrap().sched.update(|d| d.stop = true);
        assert_eq!(
            a.p2p_devices()[0].address,
            Some(format!("127.0.0.1:{}", b.p2p_info().unwrap().port))
        );
        for title in ["First return edit", "Immediate follow-up"] {
            assert!(a.add_task(title.into(), crate::View::Today).changed);
            wait_until_timeout(Duration::from_secs(1), || {
                b.all_tasks().iter().any(|t| t.title == title)
            });
        }
        a.p2p_stop();
        b.p2p_stop();
        let reopened = super::Engine::open_checked(db.path().join("store").to_string_lossy().into_owned()).unwrap();
        assert_eq!(reopened.all_tasks().len(), 2);
    }

    /// Two separate test processes (e.g. Linux guest and Mac host). Pass
    /// the disposable listener's code via stdin, never a real account or store.
    #[test]
    #[ignore = "run on two hosts; see docs/P2P.md"]
    fn routed_two_host_exchange() {
        use std::time::Duration;
        let (engine, dir) = running_on_port(momentum_p2p::DEFAULT_PORT);
        let wait_for_title = |title: &str| {
            wait_until_timeout(Duration::from_secs(30), || {
                engine.all_tasks().iter().any(|t| t.title == title)
            });
        };
        if let Ok(addr) = std::env::var("MOMENTUM_TEST_PEER") {
            let mut code = String::new();
            std::io::stdin().read_line(&mut code).unwrap();
            let target = if addr == "discover" {
                engine.p2p_begin_pairing().unwrap();
                wait_until_timeout(Duration::from_secs(12), || {
                    engine.p2p_discovered().iter().any(|d| d.name == "Isolated fixture")
                });
                let found: Vec<_> = engine
                    .p2p_discovered()
                    .into_iter()
                    .filter(|d| d.name == "Isolated fixture")
                    .collect();
                assert_eq!(found.len(), 1);
                found[0].address.clone().unwrap()
            } else {
                addr
            };
            engine.p2p_link(target, code).unwrap();
            wait_until_timeout(Duration::from_secs(10), || engine.sync_status().last_nearby_ms > 0);
            assert!(engine.add_task("From joiner".into(), crate::View::Today).changed);
            wait_for_title("From listener");
            assert!(engine.add_task("Return receipt".into(), crate::View::Today).changed);
            wait_for_title("Final receipt");
        } else {
            let code = engine.p2p_begin_pairing().unwrap();
            eprintln!("Disposable peer {} {code}", engine.p2p_info().unwrap().port);
            wait_for_title("From joiner");
            engine.p2p_end_pairing();
            assert!(engine.add_task("From listener".into(), crate::View::Today).changed);
            wait_for_title("Return receipt");
            assert!(engine.add_task("Final receipt".into(), crate::View::Today).changed);
            let rt = engine.runtime().unwrap();
            let id = engine.lock().store.pending.last().unwrap().op.id.clone();
            wait_until(|| rt.p2p.has_seen(&id));
            wait_until(|| {
                let d = rt.sched.state.lock().unwrap();
                !d.exchange_active && d.task_sync.is_none() && !d.publish
            });
        }
        engine.p2p_stop();
        let reopened = super::Engine::open_checked(dir.path().join("store").to_string_lossy().into_owned()).unwrap();
        assert_eq!(reopened.all_tasks().len(), 4);
    }

    #[test]
    #[ignore = "release edit-to-visibility comparison with local Nextcloud WebDAV fixture"]
    fn benchmark_peer_visibility() {
        use crate::portable_tests::{mock_dav::MockDav, nextcloud};
        use std::time::{Duration, Instant};
        let mut password = String::new();
        let real = std::env::var("MOMENTUM_DISPOSABLE_NEXTCLOUD").as_deref() == Ok("1");
        if real {
            std::io::stdin().read_line(&mut password).unwrap();
            assert!(!password.trim().is_empty());
        }
        for quiet in [false, true] {
            for direct in [true, false] {
                let dav = MockDav::start();
                let mut settings = nextcloud(&dav);
                if real {
                    settings.server_url = "http://127.0.0.1:18354".into();
                    settings.user_name = "fixture".into();
                    settings.password = password.trim().into();
                    settings.folder = format!("Momentum-{}", momentum_model::new_id());
                }
                let (writer, _wd) = running();
                let (reader, rd) = running();
                if direct {
                    pair(&reader, &writer);
                    wait_until(|| writer.sync_status().last_nearby_ms > 0 && reader.sync_status().last_nearby_ms > 0);
                } else {
                    writer.p2p_stop();
                    reader.p2p_stop();
                }
                let mut last = Instant::now();
                let mut samples = Vec::new();
                for n in 0..12 {
                    if quiet && n > 0 {
                        std::thread::sleep(Duration::from_millis(crate::sync_edit_delay_ms()));
                    }
                    let title = format!("Fixture {n}");
                    let start = Instant::now();
                    assert!(writer.add_task(title.clone(), crate::View::Today).changed);
                    if direct {
                        let until = Instant::now() + Duration::from_secs(10);
                        while !reader.all_tasks().iter().any(|t| t.title == title) {
                            assert!(Instant::now() < until);
                            std::thread::sleep(Duration::from_millis(1));
                        }
                    } else {
                        let delay = crate::sync_first_edit_delay_ms(last.elapsed().as_millis() as u64);
                        std::thread::sleep(Duration::from_millis(delay));
                        last = Instant::now();
                        assert!(writer.sync_nextcloud(settings.clone()).unwrap().uploaded);
                        assert!(reader.sync_nextcloud(settings.clone()).unwrap().downloaded);
                        assert!(reader.all_tasks().iter().any(|t| t.title == title));
                    }
                    if n > 0 {
                        samples.push(start.elapsed().as_micros());
                    }
                }
                samples.sort_unstable();
                eprintln!(
                    "real={real} quiet={quiet} direct={direct} median_us={} samples_us={samples:?}",
                    samples[5]
                );
                writer.p2p_stop();
                reader.p2p_stop();
                let reopened =
                    super::Engine::open_checked(rd.path().join("store").to_string_lossy().into_owned()).unwrap();
                assert_eq!(reopened.all_tasks().len(), 12);
            }
        }
    }

    #[test]
    #[ignore = "release timing from durable edit through automatic LibreSync and reader commit"]
    fn benchmark_automatic_nearby_edit() {
        use std::time::{Duration, Instant};

        let (reader, reader_dir) = running();
        let (writer, _writer_dir) = running();
        pair(&reader, &writer);
        // Keep the reader's listener running while preventing any pull from
        // hiding the time taken by the writer's automatic exchange.
        reader.runtime().unwrap().sched.update(|d| d.stop = true);
        let runtime = writer.runtime().unwrap();
        let previous = writer.sync_status().last_nearby_ms;
        writer.p2p_sync_now().unwrap();
        wait_until_timeout(Duration::from_secs(15), || {
            writer.sync_status().last_nearby_ms > previous && runtime.cycle.lock().unwrap().is_none()
        });
        let mut samples = Vec::new();
        for n in 0..5 {
            runtime.sched.update(|d| {
                d.sync = None;
                d.snapshot = None;
                d.periodic = None;
            });
            // Model distinct, quiet edits. The live core schedules the exchange
            // itself, with no manual sync or modeled delay inside the timer.
            std::thread::sleep(Duration::from_millis(5_100));
            let title = format!("Automatic nearby fixture {n}");
            let start = Instant::now();
            assert!(writer.add_task(title.clone(), crate::View::Today).changed);
            wait_until_timeout(Duration::from_secs(20), || {
                reader.all_tasks().iter().any(|task| task.title == title)
            });
            samples.push(start.elapsed().as_micros());
            let reopened =
                super::Engine::open_checked(reader_dir.path().join("store").to_string_lossy().into_owned()).unwrap();
            assert!(reopened.all_tasks().iter().any(|task| task.title == title));
            wait_until_timeout(Duration::from_secs(15), || runtime.cycle.lock().unwrap().is_none());
        }
        samples.sort_unstable();
        eprintln!("Automatic nearby edit: median_us={} samples_us={samples:?}", samples[2]);
        writer.p2p_stop();
        reader.p2p_stop();
    }

    fn portable(e: &super::Engine) -> serde_json::Value {
        serde_json::from_str::<serde_json::Value>(&e.portable_settings_json().unwrap()).unwrap()["values"].clone()
    }
    fn exchange_task(a: &std::sync::Arc<super::Engine>, b: &std::sync::Arc<super::Engine>) {
        let previous = a.sync_status().last_nearby_ms;
        std::thread::sleep(std::time::Duration::from_millis(2));
        let rt = a.runtime().unwrap();
        let peer = momentum_p2p::LinkedDevice {
            address: Some(([127, 0, 0, 1], b.p2p_info().unwrap().port as u16).into()),
            ..rt.p2p.devices()[0].clone()
        };
        let ticket = rt.p2p.sync_with(&peer).unwrap();
        wait_until(|| rt.finished_tickets.lock().unwrap().contains_key(&ticket.0));
        assert!(
            matches!(
                rt.finished_tickets.lock().unwrap().remove(&ticket.0),
                Some(super::SyncResult::Success)
            ),
            "the exact settings capability exchange failed"
        );
        assert!(a.sync_status().last_nearby_ms > previous);
    }
    fn exchange_settings(
        a: &std::sync::Arc<super::Engine>,
        b: &std::sync::Arc<super::Engine>,
    ) -> momentum_p2p::Result<()> {
        let rt = a.runtime().unwrap();
        let peer = momentum_p2p::LinkedDevice {
            address: Some(([127, 0, 0, 1], b.p2p_info().unwrap().port as u16).into()),
            ..rt.p2p.devices()[0].clone()
        };
        rt.p2p.sync_settings_with(&peer)
    }
    #[test]
    fn real_two_engines_nearby_settings_bootstrap_concurrent_edits_off_and_reenable() {
        use serde_json::json;
        let (a, _ad) = running();
        let (b, _bd) = running();
        pair(&a, &b);
        a.stage_portable_settings(json!({"version":1,"values":{"sort":"title"}}).to_string())
            .unwrap();
        b.stage_portable_settings(json!({"version":1,"values":{"sort":"due","rowDensity":"compact"}}).to_string())
            .unwrap();
        a.set_settings_sync_enabled(true).unwrap();
        b.set_settings_sync_enabled(true).unwrap();
        exchange_task(&b, &a);
        exchange_settings(&b, &a).unwrap();
        assert!(b.settings_sync_status().bootstrap_required);
        assert_eq!(portable(&b)["sort"], "due");
        a.set_settings_bootstrap_choice(
            crate::SettingsBootstrapChoice::UseLocal,
            a.settings_sync_status().review_id.unwrap(),
        )
        .unwrap();
        b.set_settings_bootstrap_choice(
            crate::SettingsBootstrapChoice::UseRemote,
            b.settings_sync_status().review_id.unwrap(),
        )
        .unwrap();
        for _ in 0..3 {
            exchange_settings(&b, &a).unwrap();
            exchange_settings(&a, &b).unwrap();
        }
        assert_eq!(portable(&a), portable(&b));
        assert_eq!(portable(&a)["sort"], "title");
        a.stage_portable_settings(json!({"version":1,"values":{"colorfulLabels":false,"sort":"manual"}}).to_string())
            .unwrap();
        b.stage_portable_settings(
            json!({"version":1,"values":{"completionSoundEnabled":true,"sort":"created"}}).to_string(),
        )
        .unwrap();
        for _ in 0..2 {
            exchange_settings(&b, &a).unwrap();
            exchange_settings(&a, &b).unwrap();
        }
        assert_eq!(portable(&a), portable(&b));
        assert_eq!(a.settings_sync_status().pending_keys, 0);
        assert_eq!(b.settings_sync_status().pending_keys, 0);
        b.set_settings_sync_enabled(false).unwrap();
        a.stage_portable_settings(json!({"version":1,"values":{"rowDensity":"regular"}}).to_string())
            .unwrap();
        exchange_task(&b, &a);
        assert!(exchange_settings(&a, &b).is_err());
        assert_eq!(portable(&b)["rowDensity"], "compact");
        assert!(a.settings_sync_status().pending_keys > 0);
        b.set_settings_sync_enabled(true).unwrap();
        exchange_task(&b, &a);
        for _ in 0..2 {
            exchange_settings(&b, &a).unwrap();
            exchange_settings(&a, &b).unwrap();
        }
        assert_eq!(portable(&b)["rowDensity"], "regular");
        a.p2p_stop();
        b.p2p_stop();
    }
    #[test]
    fn settings_delegate_can_stop_nearby_after_a_real_remote_commit() {
        struct Stop {
            engine: std::sync::Weak<super::Engine>,
            stopped: std::sync::Arc<super::AtomicBool>,
        }
        impl super::P2pDelegate for Stop {
            fn on_event(&self, _event: super::P2pEvent) {
                if let Some(e) = self.engine.upgrade() {
                    if e.settings_sync_status().revision > 0 && !self.stopped.swap(true, super::Ordering::SeqCst) {
                        e.p2p_stop();
                    }
                }
            }
        }
        let (a, _ad) = running();
        a.stage_portable_settings(serde_json::json!({"version":1,"values":{"rowDensity":"compact"}}).to_string())
            .unwrap();
        a.set_settings_sync_enabled(true).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let b = super::Engine::open_checked(dir.path().join("store").to_string_lossy().into_owned()).unwrap();
        let stopped = std::sync::Arc::new(super::AtomicBool::new(false));
        b.clone()
            .p2p_start(
                std::sync::Arc::new(Stop {
                    engine: std::sync::Arc::downgrade(&b),
                    stopped: stopped.clone(),
                }),
                std::sync::Arc::new(NoSecrets),
                "Stop fixture".into(),
                Some(dir.path().join("keys").to_string_lossy().into_owned()),
            )
            .unwrap();
        b.set_settings_sync_enabled(true).unwrap();
        // The initiator now exchanges immediately. A second manual command
        // would race the delegate shutting down the first successful cycle.
        a.p2p_begin_pairing_with("246810".into());
        b.p2p_link(format!("127.0.0.1:{}", a.p2p_info().unwrap().port), "246810".into())
            .unwrap();
        wait_until(|| stopped.load(super::Ordering::SeqCst));
        wait_until(|| !b.p2p_running());
        assert!(b.settings_sync_status().revision > 0);
        a.p2p_end_pairing();
        a.p2p_stop();
    }
    #[test]
    fn nearby_pending_requires_the_current_peer_to_acknowledge_the_adopted_image() {
        use serde_json::json;
        let (a, _ad) = running();
        let (b, _bd) = running();
        a.stage_portable_settings(json!({"version":1,"values":{"sort":"title"}}).to_string())
            .unwrap();
        a.set_settings_sync_enabled(true).unwrap();
        b.set_settings_sync_enabled(true).unwrap();
        pair(&a, &b);
        exchange_task(&b, &a);
        for _ in 0..3 {
            exchange_settings(&a, &b).unwrap();
            exchange_settings(&b, &a).unwrap();
        }
        assert_eq!(a.settings_sync_status().pending_keys, 0);
        a.p2p_unlink(b.p2p_info().unwrap().device_id);
        b.p2p_stop();

        let (c, _cd) = running();
        c.stage_portable_settings(json!({"version":1,"values":{"sort":"created"}}).to_string())
            .unwrap();
        c.set_settings_sync_enabled(true).unwrap();
        pair(&a, &c);
        a.stage_portable_settings(json!({"version":1,"values":{"sort":"due"}}).to_string())
            .unwrap();
        let before = a.settings_sync_status();
        exchange_task(&c, &a);
        for _ in 0..3 {
            exchange_settings(&a, &c).unwrap();
            exchange_settings(&c, &a).unwrap();
        }
        let after = a.settings_sync_status();
        assert!(after.bootstrap_required && c.settings_sync_status().bootstrap_required);
        assert_eq!(portable(&c)["sort"], "created");
        assert!(
            after.pending_keys > 0,
            "a different peer's unaccepted image was acknowledged"
        );
        assert_eq!(after.last_success_ms, before.last_success_ms);

        a.set_settings_bootstrap_choice(crate::SettingsBootstrapChoice::UseLocal, after.review_id.unwrap())
            .unwrap();
        c.set_settings_bootstrap_choice(
            crate::SettingsBootstrapChoice::UseRemote,
            c.settings_sync_status().review_id.unwrap(),
        )
        .unwrap();
        for _ in 0..4 {
            exchange_settings(&a, &c).unwrap();
            exchange_settings(&c, &a).unwrap();
        }
        assert_eq!(portable(&a), portable(&c));
        assert_eq!(portable(&a)["sort"], "due");
        assert_eq!(a.settings_sync_status().pending_keys, 0);
        assert!(a.settings_sync_status().last_success_ms > before.last_success_ms);
        a.p2p_stop();
        c.p2p_stop();
    }
    #[test]
    fn idle_settings_publication_does_not_rearm_five_second_sync_but_new_edits_do() {
        let (e, _d) = running();
        e.set_settings_sync_enabled(true).unwrap();
        let rt = e.runtime().unwrap();
        rt.publish_pending().unwrap();
        rt.sched.update(|d| d.sync = None);
        rt.publish_pending().unwrap();
        assert!(
            rt.sched.state.lock().unwrap().sync.is_none(),
            "unchanged settings publication rearmed a five-second sync"
        );
        e.stage_portable_settings(serde_json::json!({"version":1,"values":{"sort":"title"}}).to_string())
            .unwrap();
        rt.publish_pending().unwrap();
        assert!(
            rt.sched
                .state
                .lock()
                .unwrap()
                .sync
                .is_some_and(|at| at <= std::time::Instant::now() + std::time::Duration::from_secs(5)),
            "new settings did not wake sync promptly"
        );
        rt.sched.update(|d| d.sync = None);
        rt.publish_pending().unwrap();
        assert!(rt.sched.state.lock().unwrap().sync.is_none());
        e.p2p_stop();
    }

    #[test]
    fn a_real_idle_settings_exchange_preserves_periodic_cadence() {
        let (a, _ad) = running();
        let (b, _bd) = running();
        pair(&a, &b);
        // Inspect the deadlines without the scheduler consuming them or starting
        // another cycle. Network workers and event pumps keep running normally.
        for engine in [&a, &b] {
            engine.runtime().unwrap().sched.update(|d| d.stop = true);
        }
        a.set_settings_sync_enabled(true).unwrap();
        b.set_settings_sync_enabled(true).unwrap();
        let rt = b.runtime().unwrap();
        for _ in 0..2 {
            rt.sync_now().unwrap();
            // sync_all includes two seconds of discovery and may queue behind
            // startup work when the entire workspace suite runs in parallel.
            wait_until_timeout(std::time::Duration::from_secs(20), || {
                rt.cycle.lock().unwrap().is_none()
            });
        }
        rt.publish_pending().unwrap();
        rt.sched.update(|d| d.sync = None);
        rt.sync_now().unwrap();
        wait_until_timeout(std::time::Duration::from_secs(20), || {
            rt.cycle.lock().unwrap().is_none()
        });
        assert!(
            rt.sched.state.lock().unwrap().sync.is_none(),
            "idle exchange scheduled another five-second exchange"
        );
        assert!(rt.sched.state.lock().unwrap().periodic.is_some());
        b.stage_portable_settings(serde_json::json!({"version":1,"values":{"sort":"title"}}).to_string())
            .unwrap();
        rt.publish_pending().unwrap();
        assert!(rt.sched.state.lock().unwrap().sync.is_some());
        a.p2p_stop();
        b.p2p_stop();
    }
}
