// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Peer-to-peer sync for Momentum on top of LibreSync.
//!
//! LibreSync is only the transport: every Momentum operation becomes one immutable
//! record (`Op/<op id>`), so plain last-writer-wins on distinct ids loses nothing, and
//! the receiving side applies the typed action through `momentum_oplog::apply`, the same code
//! path the Nextcloud sync uses. A device also publishes a compressed snapshot of its
//! whole state (`Snapshot/latest`) so a freshly linked device can bootstrap, after which
//! only ops travel. Ops older than [`KEEP_DAYS`] are tombstoned by their origin, which
//! keeps the shared state bounded.
//!
//! The engine runs on its own thread ([`libresync::BackgroundEngine`]); results arrive
//! as [`Event`]s that the app drains on its main loop.
use base64::Engine as _;
use libresync::{
    AppKey, BackgroundEngine, DeviceHandler, DeviceKeys, Engine, EngineConfig, FieldValue, Identity, KeyStoreExt,
    LogicalAdapter, RecordState, RecordView, State, SyncRecord, SyncRequest,
};
pub use libresync::{DeviceInfo, Error, Event, EventStream, FileKeyStore, KeyStore, Result, SyncResult, Ticket};
use momentum_oplog::{Action, Op};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeSet;
use std::io::{Read, Write};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const ADAPTER_ID: &str = "ops";
mod settings;
use settings::{SettingsCapability, SettingsChannel};
/// Shared by Devel and release builds so they can link with each other.
pub const APP_ID: &str = "io.github.dan_hart.Momentum";
pub const DEFAULT_PORT: u16 = 52345;

/// Only list usable private IPv4 interfaces for our IPv4 listener.
pub fn local_addresses(port: u16) -> Vec<String> {
    let mut addresses: Vec<_> = libresync::local_ips(std::net::Ipv4Addr::UNSPECIFIED.into())
        .unwrap_or_default()
        .into_iter()
        .filter_map(|ip| {
            let std::net::IpAddr::V4(v4) = ip else { return None };
            let [a, b, ..] = v4.octets();
            (v4.is_private() || (a == 100 && (64..128).contains(&b))).then(|| SocketAddr::new(ip, port).to_string())
        })
        .collect();
    addresses.sort();
    addresses.dedup();
    addresses
}
const SCHEMA: &str = "momentum";
const OP_ENTITY: &str = "Op";
const SNAPSHOT_ENTITY: &str = "Snapshot";
const SNAPSHOT_ID: &str = "latest";
/// Ops older than this are tombstoned by their origin; a new device relies on the snapshot.
pub const KEEP_DAYS: u64 = 30;
const PAIRING_WINDOW: Duration = Duration::from_secs(300);

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let tmp = path.with_extension("tmp");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    std::fs::rename(tmp, path)?;
    if let Some(parent) = path.parent() {
        std::fs::File::open(parent)?.sync_all()?;
    }
    Ok(())
}
fn io(e: std::io::Error) -> Error {
    Error::Io(e)
}

/// One operation as it travels between devices.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OpRecord {
    pub id: String,
    /// Wall-clock time of the op in ms; inbound ops are applied in this order.
    pub t: u64,
    pub origin: String,
    pub op: Value,
    pub action: Value,
}
impl OpRecord {
    pub fn decode(&self) -> Option<(Op, Action)> {
        Some((
            serde_json::from_value(self.op.clone()).ok()?,
            serde_json::from_value(self.action.clone()).ok()?,
        ))
    }
}

/// A gzip-compressed JSON snapshot of the whole app state, for bootstrapping.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Snapshot {
    pub t: u64,
    pub origin: String,
    pub gz_b64: String,
}
impl Snapshot {
    pub fn new(origin: &str, json: &[u8]) -> Self {
        let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(json).ok();
        let gz = enc.finish().unwrap_or_default();
        Self {
            t: now_ms(),
            origin: origin.into(),
            gz_b64: base64::engine::general_purpose::STANDARD.encode(gz),
        }
    }
    pub fn json(&self) -> Option<Vec<u8>> {
        let gz = base64::engine::general_purpose::STANDARD.decode(&self.gz_b64).ok()?;
        let mut out = Vec::new();
        flate2::read::GzDecoder::new(&gz[..]).read_to_end(&mut out).ok()?;
        Some(out)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Journal {
    #[serde(default)]
    restore_epoch: u64,
    #[serde(default)]
    settings_own: Option<SettingsCapability>,
    #[serde(default)]
    settings_peers: std::collections::BTreeMap<String, SettingsCapability>,
    /// Ops produced here, still to be published or tombstoned.
    own: Vec<OpRecord>,
    /// Ids already handed to the engine (own) or received (inbound).
    #[serde(default)]
    seen: BTreeSet<String>,
    /// Own ops already tombstoned in the shared state.
    #[serde(default)]
    tombstoned: BTreeSet<String>,
    /// Received ops not yet applied by the app.
    #[serde(default)]
    inbox: Vec<OpRecord>,
    #[serde(default)]
    snapshot_out: Option<Snapshot>,
    #[serde(default)]
    snapshot_dirty: bool,
    #[serde(default)]
    snapshot_in: Option<Snapshot>,
    /// A snapshot still present in the transport view need only be offered once
    /// per session after its receipt is durable. Restart may offer it again.
    #[serde(skip)]
    acknowledged_snapshot: Option<(String, u64)>,
}
impl Journal {
    fn load(path: &Path) -> std::io::Result<Self> {
        match std::fs::read(path) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(std::io::Error::other),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(error),
        }
    }
    fn save(&self, path: &Path) -> std::io::Result<()> {
        write_atomic(path, &serde_json::to_vec(self)?)
    }
    fn publish<'a>(
        &mut self,
        path: &Path,
        ops: impl IntoIterator<Item = (&'a Op, &'a Action)>,
    ) -> std::io::Result<usize> {
        let mut candidate: Option<Self> = None;
        let mut added = 0;
        for (op, action) in ops {
            if self.seen.contains(&op.id) {
                continue;
            }
            let candidate = candidate.get_or_insert_with(|| self.clone());
            if !candidate.seen.insert(op.id.clone()) {
                continue;
            }
            candidate.own.push(OpRecord {
                id: op.id.clone(),
                t: op.t,
                origin: op.c.clone(),
                op: serde_json::to_value(op)?,
                action: serde_json::to_value(action)?,
            });
            added += 1;
        }
        if let Some(candidate) = candidate {
            candidate.save(path)?;
            *self = candidate;
        }
        Ok(added)
    }
    fn inbox(&self) -> (Vec<OpRecord>, Option<Snapshot>) {
        let mut ops = self.inbox.clone();
        ops.sort_by_key(|r| r.t);
        (ops, self.snapshot_in.clone())
    }
    fn acknowledge(&mut self, path: &Path, ops: &[OpRecord], snapshot: Option<&Snapshot>) -> std::io::Result<()> {
        let ids: BTreeSet<_> = ops.iter().map(|r| &r.id).collect();
        let mut candidate = self.clone();
        candidate.inbox.retain(|r| !ids.contains(&r.id));
        if snapshot.is_some() && candidate.snapshot_in.as_ref() == snapshot {
            candidate.acknowledged_snapshot = snapshot.map(|s| (s.origin.clone(), s.t));
            candidate.snapshot_in = None;
        }
        if candidate.inbox.len() != self.inbox.len() || candidate.snapshot_in != self.snapshot_in {
            candidate.save(path)?;
            *self = candidate;
        }
        Ok(())
    }
}

struct OpAdapter {
    journal: Arc<Mutex<Journal>>,
    path: PathBuf,
}
fn op_record(r: &OpRecord, tombstone: bool) -> SyncRecord {
    let mut fields = std::collections::BTreeMap::new();
    if !tombstone {
        fields.insert("t".into(), FieldValue::I64(r.t as i64));
        fields.insert("origin".into(), FieldValue::String(r.origin.clone()));
        fields.insert("op".into(), FieldValue::String(r.op.to_string()));
        fields.insert("action".into(), FieldValue::String(r.action.to_string()));
    }
    SyncRecord {
        schema: SCHEMA.into(),
        entity: OP_ENTITY.into(),
        id: r.id.clone(),
        fields,
        tombstone,
        updated_at: Some(r.t),
        ..SyncRecord::default()
    }
}
fn field_str<'a>(r: &'a SyncRecord, k: &str) -> Option<&'a str> {
    match r.fields.get(k) {
        Some(FieldValue::String(s)) => Some(s),
        _ => None,
    }
}
fn field_i64(r: &SyncRecord, k: &str) -> Option<i64> {
    match r.fields.get(k) {
        Some(FieldValue::I64(v)) => Some(*v),
        _ => None,
    }
}
impl LogicalAdapter for OpAdapter {
    fn id(&self) -> &str {
        ADAPTER_ID
    }
    fn namespace(&self) -> &str {
        APP_ID
    }
    /// Publishes new own ops, tombstones old ones, and refreshes the snapshot record.
    fn load_records(&self, records: &mut RecordState) -> Result<()> {
        let mut j = self
            .journal
            .lock()
            .map_err(|_| Error::Protocol("journal poisoned".into()))?;
        if let Some(cap) = &j.settings_own {
            let payload = serde_json::to_string(cap).map_err(|e| Error::Protocol(e.to_string()))?;
            let unchanged = records
                .get(SCHEMA, "SettingsCapability", &cap.device_id)?
                .is_some_and(|r| field_str(&r, "capability") == Some(payload.as_str()));
            if !unchanged {
                records.set(SyncRecord {
                    schema: SCHEMA.into(),
                    entity: "SettingsCapability".into(),
                    id: cap.device_id.clone(),
                    fields: std::collections::BTreeMap::from([("capability".into(), FieldValue::String(payload))]),
                    ..Default::default()
                })?;
            }
        }
        let cutoff = now_ms().saturating_sub(KEEP_DAYS * 86_400_000);
        let mut expired = BTreeSet::new();
        for r in &j.own {
            if r.t < cutoff {
                records.set(op_record(r, true))?;
                expired.insert(r.id.clone());
            } else {
                if records.get(SCHEMA, OP_ENTITY, &r.id)?.is_none() {
                    records.set(op_record(r, false))?;
                }
            }
        }
        if j.snapshot_dirty {
            if let Some(s) = &j.snapshot_out {
                let fields = std::collections::BTreeMap::from([
                    ("t".to_string(), FieldValue::I64(s.t as i64)),
                    ("origin".to_string(), FieldValue::String(s.origin.clone())),
                    ("gz_b64".to_string(), FieldValue::String(s.gz_b64.clone())),
                ]);
                records.set(SyncRecord {
                    schema: SCHEMA.into(),
                    entity: SNAPSHOT_ENTITY.into(),
                    id: SNAPSHOT_ID.into(),
                    fields,
                    updated_at: Some(s.t),
                    ..SyncRecord::default()
                })?;
            }
        }
        if !expired.is_empty() || j.snapshot_dirty {
            let mut candidate = j.clone();
            candidate.own.retain(|r| !expired.contains(&r.id));
            candidate.tombstoned.extend(expired);
            candidate.snapshot_dirty = false;
            candidate.save(&self.path).map_err(io)?;
            *j = candidate;
        }
        Ok(())
    }
    /// Collects ops and snapshots from other devices into the inbox.
    fn apply_records(&self, view: &RecordView) -> Result<()> {
        let mut j = self
            .journal
            .lock()
            .map_err(|_| Error::Protocol("journal poisoned".into()))?;
        let mut candidate = j.clone();
        let mut changed = false;
        for r in view.snapshot()? {
            if r.tombstone || r.schema != SCHEMA {
                continue;
            }
            if r.entity == "SettingsCapability" {
                if let Some(payload) = field_str(&r, "capability") {
                    if let Ok(cap) = serde_json::from_str::<SettingsCapability>(payload) {
                        if cap.device_id == r.id
                            && candidate.settings_own.as_ref().is_none_or(|own| own.device_id != r.id)
                            && candidate.settings_peers.get(&r.id) != Some(&cap)
                        {
                            candidate.settings_peers.insert(r.id.clone(), cap);
                            changed = true;
                        }
                    }
                }
            } else if r.entity == OP_ENTITY {
                if candidate.seen.contains(&r.id) {
                    continue;
                }
                let (Some(op), Some(action), Some(origin)) =
                    (field_str(&r, "op"), field_str(&r, "action"), field_str(&r, "origin"))
                else {
                    continue;
                };
                let (Ok(op), Ok(action)) = (serde_json::from_str(op), serde_json::from_str(action)) else {
                    continue;
                };
                candidate.inbox.push(OpRecord {
                    id: r.id.clone(),
                    t: field_i64(&r, "t").unwrap_or(0) as u64,
                    origin: origin.to_string(),
                    op,
                    action,
                });
                candidate.seen.insert(r.id);
                changed = true;
            } else if r.entity == SNAPSHOT_ENTITY {
                let t = field_i64(&r, "t").unwrap_or(0) as u64;
                let newer = candidate.snapshot_in.as_ref().is_none_or(|s| s.t < t);
                let ours = candidate
                    .snapshot_out
                    .as_ref()
                    .is_some_and(|s| s.t == t && field_str(&r, "origin") == Some(&s.origin));
                let acknowledged = candidate
                    .acknowledged_snapshot
                    .as_ref()
                    .is_some_and(|(origin, time)| t == *time && field_str(&r, "origin") == Some(origin));
                if newer && !ours && !acknowledged {
                    if let (Some(origin), Some(gz)) = (field_str(&r, "origin"), field_str(&r, "gz_b64")) {
                        candidate.snapshot_in = Some(Snapshot {
                            t,
                            origin: origin.into(),
                            gz_b64: gz.into(),
                        });
                        changed = true;
                    }
                }
            }
        }
        if changed {
            candidate.save(&self.path).map_err(io)?;
            *j = candidate;
        }
        Ok(())
    }
}

/// A device this one has linked with.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LinkedDevice {
    pub device_id: String,
    /// The peer's display name (its `Identity::user_id`, the host name).
    pub name: String,
    pub fingerprint: String,
    pub address: Option<SocketAddr>,
    pub last_seen: Option<u64>,
    /// Local observation only. Never used as a connection target.
    #[serde(default)]
    pub last_sync_ip: Option<std::net::IpAddr>,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct PeerOptions {
    pub alias: String,
    pub address: Option<SocketAddr>,
}

fn overlay(address: &SocketAddr) -> bool {
    matches!(address.ip(), std::net::IpAddr::V4(ip) if matches!(ip.octets(), [100, 64..=127, _, _]))
        && address.port() != 0
}

fn routes(
    manual: Option<SocketAddr>,
    prefer: bool,
    hint: Option<SocketAddr>,
    saved: Option<SocketAddr>,
) -> impl Iterator<Item = SocketAddr> {
    let mut attempted = BTreeSet::new();
    [manual, hint.filter(|a| prefer && overlay(a)), saved]
        .into_iter()
        .flatten()
        .filter(move |addr| attempted.insert(*addr))
}

#[test]
fn route_order_requires_consent_and_preserves_fallback() {
    let lan = "192.168.1.2:52345".parse().unwrap();
    let tail = "100.64.1.2:54321".parse().unwrap();
    let manual = "127.0.0.1:60000".parse().unwrap();
    let order = |first, enabled, hint| routes(first, enabled, Some(hint), Some(lan)).collect::<Vec<_>>();
    assert_eq!(order(Some(manual), true, tail), [manual, tail, lan]);
    assert_eq!(order(Some(tail), true, tail), [tail, lan]);
    assert_eq!(order(None, false, tail), [lan]);
    for invalid in ["100.63.1.1:80", "100.128.0.1:80", "100.82.1.1:0", "127.0.0.1:80"] {
        assert_eq!(order(None, true, invalid.parse().unwrap()), [lan]);
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
struct Devices {
    #[serde(default)]
    prefer_tailscale: bool,
    #[serde(default)]
    options: std::collections::BTreeMap<String, PeerOptions>,
    linked: Vec<LinkedDevice>,
}

/// Trust and key material for the engine. Linking is trust-on-first-use guarded by a
/// six-digit pairing code that the user reads off one device and types on the other.
pub struct Handler {
    identity: Identity,
    keys: Box<dyn KeyStore>,
    devices: Mutex<Devices>,
    devices_path: PathBuf,
    /// Our code and its expiry while "Link a device" is open.
    pairing: Mutex<Option<(String, Instant)>>,
    /// The code typed for an outgoing link request.
    entered: Mutex<Option<String>>,
    app_key: Mutex<Option<AppKey>>,
    device_keys: Mutex<Option<DeviceKeys>>,
}
impl Handler {
    fn new(identity: Identity, keys: Box<dyn KeyStore>, dir: &Path) -> Self {
        let devices_path = dir.join("devices.json");
        let devices = std::fs::read(&devices_path)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        Self {
            identity,
            keys,
            devices: Mutex::new(devices),
            devices_path,
            pairing: Mutex::new(None),
            entered: Mutex::new(None),
            app_key: Mutex::new(None),
            device_keys: Mutex::new(None),
        }
    }
    fn save_devices(&self, d: &Devices) -> Result<()> {
        let bytes = serde_json::to_vec(d).map_err(|e| Error::Protocol(e.to_string()))?;
        write_atomic(&self.devices_path, &bytes).map_err(io)
    }
    fn update_devices(&self, change: impl FnOnce(&mut Devices) -> Result<()>) -> Result<()> {
        let mut live = self
            .devices
            .lock()
            .map_err(|_| Error::Protocol("device list unavailable".into()))?;
        let mut candidate = live.clone();
        change(&mut candidate)?;
        self.save_devices(&candidate)?;
        *live = candidate;
        Ok(())
    }
    fn remember(&self, identity: &Identity, fingerprint: &str, address: Option<SocketAddr>) -> Result<()> {
        if fingerprint.is_empty() || identity.device_id == self.identity.device_id {
            return Err(Error::Protocol("invalid peer identity".into()));
        }
        let mut live = self
            .devices
            .lock()
            .map_err(|_| Error::Protocol("device list unavailable".into()))?;
        let mut d = live.clone();
        match d.linked.iter_mut().find(|x| x.device_id == identity.device_id) {
            Some(x) => {
                x.name = identity.user_id.clone();
                if x.fingerprint != fingerprint {
                    return Err(Error::Protocol(
                        "peer identity changed; unlink before pairing again".into(),
                    ));
                }
                x.address = address.or(x.address);
            }
            None => d.linked.push(LinkedDevice {
                device_id: identity.device_id.clone(),
                name: identity.user_id.clone(),
                fingerprint: fingerprint.into(),
                address,
                last_seen: None,
                last_sync_ip: None,
            }),
        }
        self.save_devices(&d)?;
        *live = d;
        Ok(())
    }
    fn observe(&self, device: &DeviceInfo, route: SocketAddr, synced: bool) -> bool {
        let Ok(mut d) = self.devices.lock() else { return false };
        let id = &device.identity.device_id;
        let manual = d.options.get(id).and_then(|o| o.address);
        let Some(peer) = d
            .linked
            .iter_mut()
            .find(|x| &x.device_id == id && Some(&x.fingerprint) == device.fingerprint.as_ref())
        else {
            return false;
        };
        // Keep the LAN fallback independent of a manual override or an overlay.
        let old = peer.address;
        if Some(route) != manual && (!overlay(&route) || old.is_none_or(|a| overlay(&a))) {
            peer.address = Some(route);
        }
        let mut changed = old != peer.address;
        if synced {
            let now = now_ms();
            changed |=
                peer.last_sync_ip != Some(route.ip()) || peer.last_seen.map(|t| t / 60_000) != Some(now / 60_000);
            peer.last_sync_ip = Some(route.ip());
            peer.last_seen = Some(now);
        }
        if changed && self.save_devices(&d).is_err() {
            log::warn!("libresync: could not save the latest route");
        }
        changed
    }
    fn linked(&self) -> Vec<LinkedDevice> {
        self.devices.lock().map(|d| d.linked.clone()).unwrap_or_default()
    }
}
impl DeviceHandler for Handler {
    fn app_id(&self) -> &str {
        &self.identity.app_id
    }
    fn is_linked(&self, identity: &Identity) -> bool {
        self.linked().iter().any(|d| d.device_id == identity.device_id)
    }
    fn is_linked_with_fingerprint(&self, identity: &Identity, fingerprint: &str) -> bool {
        self.linked()
            .iter()
            .any(|d| d.device_id == identity.device_id && d.fingerprint == fingerprint)
    }
    fn approve_link(&self, _: &Identity) -> Result<bool> {
        Ok(false)
    }
    // Check the incoming code and consume it under one lock. An outgoing
    // request's secret only belongs to the other device.
    fn approve_pairing(
        &self,
        identity: &Identity,
        fingerprint: &str,
        provided: Option<&str>,
        incoming_key: &AppKey,
    ) -> Result<bool> {
        let mut window = self
            .pairing
            .lock()
            .map_err(|_| Error::Protocol("pairing unavailable".into()))?;
        let valid = window
            .as_ref()
            .is_some_and(|(code, until)| Instant::now() < *until && provided == Some(code.as_str()));
        if !valid
            || fingerprint.is_empty()
            || identity.device_id == self.identity.device_id
            || self
                .linked()
                .iter()
                .any(|d| d.device_id == identity.device_id && d.fingerprint != fingerprint)
        {
            return Ok(false);
        }
        // A fresh listener joins the initiator. Once linked, keep the
        // group key so existing peers can still read subsequent edits.
        if self.linked().is_empty() && *incoming_key != self.app_key()? {
            self.set_app_key(incoming_key)?;
        }
        self.remember(identity, fingerprint, None)?;
        *window = None;
        Ok(true)
    }
    fn pairing_secret(&self) -> Option<String> {
        if let Some(code) = self.entered.lock().ok().and_then(|e| e.clone()) {
            return Some(code);
        }
        self.pairing.lock().ok().and_then(|p| {
            p.as_ref()
                .filter(|(_, until)| Instant::now() < *until)
                .map(|(c, _)| c.clone())
        })
    }
    fn app_key(&self) -> Result<AppKey> {
        if let Some(k) = self.app_key.lock().ok().and_then(|k| k.clone()) {
            return Ok(k);
        }
        let k = self.keys.load_or_create_app_key()?;
        *self
            .app_key
            .lock()
            .map_err(|_| Error::Protocol("key cache poisoned".into()))? = Some(k.clone());
        Ok(k)
    }
    fn set_app_key(&self, app_key: &AppKey) -> Result<()> {
        if !self.linked().is_empty() && self.app_key()? != *app_key {
            return Err(Error::Protocol("cannot replace a linked group’s key".into()));
        }
        self.keys.set_app_key(app_key)?;
        *self
            .app_key
            .lock()
            .map_err(|_| Error::Protocol("key cache poisoned".into()))? = Some(app_key.clone());
        Ok(())
    }
    fn device_keys(&self) -> Result<DeviceKeys> {
        if let Some(k) = self.device_keys.lock().ok().and_then(|k| k.clone()) {
            return Ok(k);
        }
        let k = self.keys.load_or_create_device_keys(&self.identity)?;
        *self
            .device_keys
            .lock()
            .map_err(|_| Error::Protocol("key cache poisoned".into()))? = Some(k.clone());
        Ok(k)
    }
    fn set_device_keys(&self, device_keys: &DeviceKeys) -> Result<()> {
        self.keys.set_device_keys(device_keys)?;
        *self
            .device_keys
            .lock()
            .map_err(|_| Error::Protocol("key cache poisoned".into()))? = Some(device_keys.clone());
        Ok(())
    }
}

/// Error evidence from the complete route search. Network absence is not a
/// protocol failure. Keep genuine failures until that same peer succeeds.
pub type SyncFailures = Arc<Mutex<std::collections::BTreeMap<String, String>>>;

fn peer_unreachable(error: &Error) -> bool {
    match error {
        Error::Io(error) => matches!(
            error.kind(),
            std::io::ErrorKind::ConnectionRefused
                | std::io::ErrorKind::NetworkUnreachable
                | std::io::ErrorKind::HostUnreachable
                | std::io::ErrorKind::NetworkDown
                | std::io::ErrorKind::TimedOut
                | std::io::ErrorKind::AddrNotAvailable
        ),
        _ => false,
    }
}

/// A running peer-to-peer node: listener, journal, and linked devices.
pub struct P2p {
    settings_channel: Arc<Mutex<Option<Arc<SettingsChannel>>>>,
    settings_handler: Arc<Mutex<Option<Arc<dyn SettingsHandler>>>>,
    engine: BackgroundEngine,
    /// `BackgroundEngine::run` does not receive its command's cancellation token.
    /// Sync-all supplies its own token to every request so shutdown closes live I/O.
    cancel: libresync::CancelToken,
    journal: Arc<Mutex<Journal>>,
    journal_path: PathBuf,
    handler: Arc<Handler>,
    state_path: PathBuf,
    identity: Identity,
    listen_addr: SocketAddr,
    _advertiser: Option<libresync::MdnsAdvertiser>,
}
impl P2p {
    /// Starts listening. `dir` holds the journal, device list and encrypted engine state;
    /// `device_id` must be stable (the store's client id); `device_name` is shown to peers.
    pub fn start(dir: PathBuf, device_id: &str, device_name: &str, keys: Box<dyn KeyStore>, port: u16) -> Result<P2p> {
        Self::start_inner(dir, device_id, device_name, keys, port, None)
    }
    /// Reconcile the persisted restore boundary before starting the listener. Trust,
    /// identities and seen operation IDs survive; queued pre-restore data does not.
    pub fn start_with_store(
        dir: PathBuf,
        device_id: &str,
        device_name: &str,
        keys: Box<dyn KeyStore>,
        port: u16,
        restore_epoch: u64,
        state_json: &[u8],
    ) -> Result<P2p> {
        Self::start_inner(
            dir,
            device_id,
            device_name,
            keys,
            port,
            Some((restore_epoch, state_json)),
        )
    }
    fn start_inner(
        dir: PathBuf,
        device_id: &str,
        device_name: &str,
        keys: Box<dyn KeyStore>,
        port: u16,
        store: Option<(u64, &[u8])>,
    ) -> Result<P2p> {
        std::fs::create_dir_all(&dir).map_err(io)?;
        let identity = Identity::new(device_id, APP_ID, device_name);
        let handler = Arc::new(Handler::new(identity.clone(), keys, &dir));
        let app_key = handler.app_key()?;
        let state_path = dir.join("state.bin");
        let journal_path = dir.join("journal.json");
        let mut journal = Journal::load(&journal_path).map_err(io)?;
        if let Some((epoch, state)) = store {
            if journal.restore_epoch != epoch {
                journal.inbox.clear();
                journal.snapshot_in = None;
                journal.own.clear();
                journal.restore_epoch = epoch;
            }
            journal.snapshot_out = Some(Snapshot::new(device_id, state));
            journal.snapshot_dirty = true;
            // Fail startup before opening sockets if the boundary cannot persist.
            journal.save(&journal_path).map_err(io)?;
        }
        let journal = Arc::new(Mutex::new(journal));
        // Prefer the documented port (firewall rules); if it is taken (a Devel build next to
        // the release, or a socket still closing) fall back to any free port. The listener is
        // started synchronously so the real port is known before advertising it.
        let build = |addr: SocketAddr| -> Result<Engine> {
            let mut engine = Engine::new(
                EngineConfig::new(identity.clone()).with_listen_addr(addr),
                State::load_maybe_encrypted(&app_key, &state_path)
                    .or_else(|_| Ok::<State, libresync::Error>(State::new(device_id)))?,
                handler.clone(),
            );
            engine.register_logical_adapter(Arc::new(OpAdapter {
                journal: journal.clone(),
                path: journal_path.clone(),
            }))?;
            Ok(engine)
        };
        let listen = |address| -> Result<(BackgroundEngine, SocketAddr)> {
            // Spawn installs the event sink. Starting the listener before this
            // point permanently loses inbound notifications in its captured options.
            let engine = build(address)?.spawn()?;
            let ticket = engine.try_start_listening()?;
            let (sender, receiver) = std::sync::mpsc::channel();
            engine.run(move |engine| {
                let _ = sender.send(engine.listener_addr());
                Ok(())
            })?;
            let address = receiver
                .recv_timeout(Duration::from_secs(5))
                .map_err(|_| Error::Protocol("nearby listener startup did not finish".into()))?;
            match address {
                Some(address) => Ok((engine, address)),
                None => {
                    // The serial barrier above leaves the failed start result queued.
                    // Successful starts never consume events needed by the app.
                    let events = engine.events();
                    while let Some(event) = events.try_recv()? {
                        if let Event::TaskFinished {
                            ticket: finished,
                            result: SyncResult::Failed(message),
                        } = event
                        {
                            if finished == ticket.0 {
                                return Err(Error::Protocol(message));
                            }
                        }
                    }
                    Err(Error::Protocol("nearby listener could not start".into()))
                }
            }
        };
        let (engine, listen_addr) = match listen(([0, 0, 0, 0], port).into()) {
            Ok(started) => started,
            Err(e) if port != 0 => {
                log::info!("libresync: port {port} unavailable ({e}); using a free port");
                listen(([0, 0, 0, 0], 0).into())?
            }
            Err(e) => return Err(e),
        };
        // The engine listens but does not announce itself; without this nobody finds us.
        // Multicast can be unavailable on a routed network. A direct
        // connection remains possible through the TCP listener.
        let advertiser = libresync::register_mdns(&identity, listen_addr)
            .map_err(|_| {
                log::warn!("libresync: discovery unavailable, use a direct address");
            })
            .ok();
        log::info!("libresync: advertising {} on {listen_addr}", identity.device_id);
        Ok(Self {
            settings_channel: Arc::new(Mutex::new(None)),
            settings_handler: Arc::new(Mutex::new(None)),
            engine,
            cancel: libresync::CancelToken::new(),
            journal,
            journal_path,
            handler,
            state_path,
            identity,
            listen_addr,
            _advertiser: advertiser,
        })
    }
    pub fn identity(&self) -> &Identity {
        &self.identity
    }
    pub fn events(&self) -> EventStream {
        self.engine.events()
    }
    /// The bound address once the listener is up (`ListenerStarted` carries the real port).
    pub fn listen_addr(&self) -> SocketAddr {
        self.engine.listener_addr().unwrap_or(self.listen_addr)
    }
    fn journal(&self) -> std::sync::MutexGuard<'_, Journal> {
        self.journal.lock().unwrap_or_else(|e| e.into_inner())
    }
    /// Queues a local op for the next sync. Ops already seen (own or inbound) are skipped.
    pub fn publish(&self, op: &Op, action: &Action) -> bool {
        self.publish_batch([(op, action)]).is_ok_and(|n| n > 0)
    }
    /// One durable commit for an offline backlog. A failed write leaves every op
    /// eligible for retry; no in-memory "seen" receipt gets ahead of disk.
    pub fn publish_batch<'a>(&self, ops: impl IntoIterator<Item = (&'a Op, &'a Action)>) -> Result<usize> {
        self.journal().publish(&self.journal_path, ops).map_err(io)
    }
    pub fn has_seen(&self, op_id: &str) -> bool {
        self.journal().seen.contains(op_id)
    }
    /// Publishes a snapshot of the whole state for devices that join later.
    pub fn publish_snapshot(&self, state_json: &[u8]) {
        let _ = self.publish_snapshot_checked(state_json);
    }
    pub fn publish_snapshot_checked(&self, state_json: &[u8]) -> Result<()> {
        let mut j = self.journal();
        let mut candidate = j.clone();
        candidate.snapshot_out = Some(Snapshot::new(&self.identity.device_id, state_json));
        candidate.snapshot_dirty = true;
        candidate.save(&self.journal_path).map_err(io)?;
        *j = candidate;
        Ok(())
    }
    /// Read a stable batch without removing it. Acknowledge only after the app store
    /// has committed it; newly arrived operations remain queued during acknowledgement.
    pub fn inbox(&self) -> (Vec<OpRecord>, Option<Snapshot>) {
        self.journal().inbox()
    }
    pub fn acknowledge_inbox(&self, ops: &[OpRecord], snapshot: Option<&Snapshot>) -> std::io::Result<()> {
        self.journal().acknowledge(&self.journal_path, ops, snapshot)
    }
    /// Legacy destructive read for simple consumers. Durable clients use `inbox`
    /// followed by `acknowledge_inbox` after committing their store.
    pub fn take_inbox(&self) -> (Vec<OpRecord>, Option<Snapshot>) {
        let mut j = self.journal();
        let mut ops = std::mem::take(&mut j.inbox);
        ops.sort_by_key(|r| r.t);
        let snap = j.snapshot_in.take();
        if !ops.is_empty() || snap.is_some() {
            j.save(&self.journal_path).ok();
        }
        (ops, snap)
    }
    /// Try the pinned routes before paying for multicast discovery. A
    /// stale route never bypasses the identity or certificate checks.
    pub fn sync_all(&self) -> Result<Ticket> {
        self.sync_all_with_failures(Default::default())
    }

    /// Keep typed transport evidence for the owning runtime rather than
    /// classifying the SDK's human-readable SyncFinished errors.
    pub fn sync_all_with_failures(&self, failures: SyncFailures) -> Result<Ticket> {
        let handler = self.handler.clone();
        let cancel = self.cancel.clone();
        let settings = self.settings_channel.clone();
        let settings_handler = self.settings_handler.clone();
        let journal = self.journal.clone();
        self.engine.run(move |engine| {
            cancel.check()?;
            let mut missing = Vec::new();
            let exchange = |peer: &LinkedDevice, address: SocketAddr| -> Result<()> {
                if peer.fingerprint.is_empty()
                    || !handler
                        .linked()
                        .iter()
                        .any(|d| d.device_id == peer.device_id && d.fingerprint == peer.fingerprint)
                {
                    return Err(Error::Protocol("peer is no longer linked".into()));
                }
                let request = SyncRequest::new(address, ADAPTER_ID)
                    .with_expected_fingerprint(peer.fingerprint.clone())
                    .with_expected_device_id(peer.device_id.clone())
                    .with_cancel(cancel.clone());
                engine.sync(&request)?;
                let current = LinkedDevice {
                    address: Some(address),
                    ..peer.clone()
                };
                settings::sync_optional(&settings, &settings_handler, &journal, &current);
                Ok(())
            };
            let attempt = |peer: &LinkedDevice, address: SocketAddr| -> bool {
                let result = exchange(peer, address);
                let mut failures = failures.lock().unwrap_or_else(|e| e.into_inner());
                match result {
                    Ok(()) => {
                        failures.remove(&peer.device_id);
                        true
                    }
                    Err(error) => {
                        if !peer_unreachable(&error) {
                            failures
                                .entry(peer.device_id.clone())
                                .or_insert_with(|| error.to_string());
                        }
                        false
                    }
                }
            };
            let mut peers = handler.linked();
            // A stale LAN-only peer can otherwise block a reachable phone for
            // a full TCP timeout on every handoff.
            if handler.devices.lock().is_ok_and(|d| d.prefer_tailscale) {
                let j = journal
                    .lock()
                    .map_err(|_| Error::Protocol("journal unavailable".into()))?;
                peers.sort_by_key(|peer| {
                    !j.settings_peers
                        .get(&peer.device_id)
                        .and_then(|cap| cap.tailscale)
                        .as_ref()
                        .is_some_and(overlay)
                });
            }
            for peer in peers {
                cancel.check()?;
                let (manual, prefer) = {
                    let d = handler
                        .devices
                        .lock()
                        .map_err(|_| Error::Protocol("device list unavailable".into()))?;
                    (
                        d.options.get(&peer.device_id).and_then(|o| o.address),
                        d.prefer_tailscale,
                    )
                };
                let hint = journal
                    .lock()
                    .map_err(|_| Error::Protocol("journal unavailable".into()))?
                    .settings_peers
                    .get(&peer.device_id)
                    .and_then(|cap| cap.tailscale);
                if !routes(manual, prefer, hint, peer.address).any(|addr| attempt(&peer, addr)) {
                    missing.push(peer);
                }
            }
            cancel.check()?;
            if !missing.is_empty() {
                let discovered = engine
                    .discover_devices_with_timeout(Duration::from_secs(2))
                    .unwrap_or_default();
                for peer in missing {
                    for device in discovered.iter().filter(|d| d.identity.device_id == peer.device_id) {
                        cancel.check()?;
                        if let Some(addr) = device.address.filter(|addr| Some(*addr) != peer.address) {
                            if attempt(&peer, addr) {
                                break;
                            }
                        }
                    }
                }
            }
            cancel.check()
        })
    }
    /// The socket source port is ephemeral. Learn only the authenticated IP,
    /// retaining a working explicit route on the same interface.
    pub fn received_from(&self, device: &DeviceInfo, discovered: &[DeviceInfo], synced: bool) -> bool {
        let Some(source) = device.address else { return false };
        let Some(peer) = self
            .devices()
            .into_iter()
            .find(|d| d.device_id == device.identity.device_id && Some(&d.fingerprint) == device.fingerprint.as_ref())
        else {
            return false;
        };
        let advertised = discovered
            .iter()
            .filter(|d| d.identity.device_id == peer.device_id)
            .filter_map(|d| d.address)
            .find(|addr| addr.ip() == source.ip() && addr.port() != 0);
        let port = advertised.or(peer.address).map(|a| a.port()).unwrap_or(DEFAULT_PORT);
        self.handler.observe(device, SocketAddr::new(source.ip(), port), synced)
    }
    pub fn sent_to(&self, device: &DeviceInfo) -> bool {
        device
            .address
            .is_some_and(|addr| self.handler.observe(device, addr, true))
    }
    /// Syncs with one linked device at a known address (tests, manual addresses).
    pub fn sync_with(&self, device: &LinkedDevice) -> Result<Ticket> {
        let addr = device
            .address
            .ok_or_else(|| Error::Protocol("device has no address".into()))?;
        self.engine.try_sync(
            SyncRequest::new(addr, ADAPTER_ID)
                .with_expected_fingerprint(device.fingerprint.clone())
                .with_expected_device_id(device.device_id.clone()),
        )
    }
    /// Browse outside the serial transfer queue. A running search must not
    /// hold up a link request or an edit to an already authenticated peer.
    pub fn browse(&self) -> Vec<DeviceInfo> {
        let linked = self.devices();
        let mut ids = BTreeSet::new();
        libresync::discover_devices(APP_ID, Duration::from_secs(2), DEFAULT_PORT)
            .unwrap_or_default()
            .into_iter()
            .filter(|d| d.identity.device_id != self.identity.device_id && ids.insert(d.identity.device_id.clone()))
            .map(|d| DeviceInfo {
                linked: linked.iter().any(|peer| peer.device_id == d.identity.device_id),
                identity: d.identity,
                address: Some(d.address),
                last_seen: Some(std::time::SystemTime::now()),
                fingerprint: None,
            })
            .collect()
    }
    pub fn discover(&self) -> Result<Ticket> {
        self.engine.try_discover(Duration::from_secs(2))
    }
    /// Opens a five-minute window in which one device may link using the returned code.
    pub fn begin_pairing(&self) -> Result<String> {
        let mut bytes = [0u8; 4];
        std::fs::File::open("/dev/urandom")
            .and_then(|mut f| f.read_exact(&mut bytes))
            .map_err(io)?;
        let n = u32::from_le_bytes(bytes) % 1_000_000;
        let code = format!("{n:06}");
        if let Ok(mut p) = self.handler.pairing.lock() {
            *p = Some((code.clone(), Instant::now() + PAIRING_WINDOW));
        }
        Ok(code)
    }
    /// Opens the pairing window with a given code (scripted tests).
    pub fn begin_pairing_with(&self, code: &str) {
        if let Ok(mut p) = self.handler.pairing.lock() {
            *p = Some((code.trim().into(), Instant::now() + PAIRING_WINDOW));
        }
    }
    pub fn end_pairing(&self) {
        if let Ok(mut p) = self.handler.pairing.lock() {
            *p = None;
        }
    }
    /// Requests a link with the device at `address` using the code shown on it.
    /// Finish with [`P2p::link_finished`] when `Event::LinkFinished` arrives.
    pub fn link(&self, address: SocketAddr, code: &str) -> Result<Ticket> {
        let mut entered = self
            .handler
            .entered
            .lock()
            .map_err(|_| Error::Protocol("pairing unavailable".into()))?;
        if entered.is_some() {
            return Err(Error::Protocol("pairing already in progress".into()));
        }
        *entered = Some(code.trim().replace(' ', ""));
        self.engine.try_request_link(address).inspect_err(|_| *entered = None)
    }
    pub fn link_finished(&self, device: Option<&DeviceInfo>) -> Result<()> {
        if let Ok(mut e) = self.handler.entered.lock() {
            *e = None;
        }
        if let Some(d) = device {
            self.end_pairing();
            self.handler
                .remember(&d.identity, d.fingerprint.as_deref().unwrap_or(""), d.address)?;
        }
        Ok(())
    }
    pub fn devices(&self) -> Vec<LinkedDevice> {
        self.handler.linked()
    }
    pub fn peer_options(&self, id: &str) -> PeerOptions {
        self.handler
            .devices
            .lock()
            .ok()
            .and_then(|d| d.options.get(id).cloned())
            .unwrap_or_default()
    }
    pub fn edit_device(&self, id: &str, options: PeerOptions) -> Result<()> {
        self.handler.update_devices(|d| {
            if !d.linked.iter().any(|peer| peer.device_id == id) {
                return Err(Error::Protocol("Device is no longer linked".into()));
            }
            d.options.insert(id.into(), options);
            Ok(())
        })
    }
    pub fn prefer_tailscale(&self) -> bool {
        self.handler.devices.lock().is_ok_and(|d| d.prefer_tailscale)
    }
    pub fn set_prefer_tailscale(&self, enabled: bool) -> Result<()> {
        self.handler.update_devices(|d| {
            d.prefer_tailscale = enabled;
            Ok(())
        })
    }
    pub fn unlink(&self, device_id: &str) -> Result<()> {
        self.handler.update_devices(|d| {
            d.linked.retain(|x| x.device_id != device_id);
            d.options.remove(device_id);
            Ok(())
        })
    }
    /// Persists the engine state (call after syncs; the engine keeps it in memory).
    pub fn save_state(&self) -> Result<Ticket> {
        self.engine.try_save_state(&self.state_path)
    }
    pub fn shutdown(&self) {
        if let Some(channel) = self.settings_channel.lock().unwrap_or_else(|e| e.into_inner()).take() {
            channel.stop();
        }
        self.cancel.cancel();
        let _ = self.engine.shutdown();
    }
}

#[cfg(test)]
mod feature_tests;
/// Independent optional settings channel owned by the application core.
pub const SETTINGS_CHANNEL_VERSION: u32 = 2;
pub trait SettingsHandler: Send + Sync {
    fn enabled(&self) -> bool;
    fn outgoing(&self) -> Result<String>;
    fn receive(&self, peer: &str, json: &str) -> Result<()>;
    fn failed(&self, error: String);
}
#[cfg(test)]
mod settings_tests;
