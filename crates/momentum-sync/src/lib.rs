// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Nextcloud (WebDAV) sync in upstream's file-based v2 format (`sync-data.json`).
//! Strategy: rebase pending local ops onto the newest remote snapshot, then upload
//! snapshot + ops with an ETag compare-and-swap. Remote ops are never replayed
//! here because the remote `state` already contains their effect.
pub mod crypto;
pub mod optimized;
pub mod push;
use base64::Engine;
use momentum_model::{now_ms, AppData, SCHEMA_VERSION};
use momentum_oplog::{apply, merge_clocks, Op, VectorClock};
use momentum_store::Store;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::io::{Read, Write};
use std::time::{Duration, Instant};

/// The whole-exchange budget for a foreground sync. A large sync file over a slow or
/// relayed connection needs minutes, not seconds; stalls are bounded separately by
/// the per-phase timeouts in `ExchangeGuard::agent`.
pub const DEFAULT_EXCHANGE_TIMEOUT: Duration = Duration::from_secs(300);
/// A budget a system background wake can honour before the OS ends the process.
pub const BACKGROUND_EXCHANGE_TIMEOUT: Duration = Duration::from_secs(25);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(20);
const RESPONSE_TIMEOUT: Duration = Duration::from_secs(45);

pub const SYNC_FILE: &str = "sync-data.json";
/// Where `replace_remote` parks an unreadable server copy before overwriting it.
pub const DAMAGED_FILE: &str = "sync-data.json.damaged";
const MAX_RECENT_OPS: usize = 2000;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncFile {
    pub version: u32,
    pub sync_version: u64,
    pub schema_version: u32,
    pub vector_clock: VectorClock,
    pub last_modified: u64,
    pub client_id: String,
    pub state: AppData,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_young: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archive_old: Option<Value>,
    #[serde(default)]
    pub recent_ops: Vec<Op>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_op_sync_version: Option<u64>,
}

#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("HTTP error: {0}")]
    Http(#[from] ureq::Error),
    #[error("remote file is encrypted; set the encryption password in Preferences")]
    Encrypted,
    #[error("the sync file on the server could not be read: {0}")]
    Decrypt(String),
    #[error("wrong encryption password for the sync file on the server")]
    WrongEncryptionPassword,
    #[error("remote file uses format v{0}, expected v2 (turn off \"Surgical sync\" upstream)")]
    Version(u64),
    #[error("schema version {0} is newer than this app supports ({SCHEMA_VERSION})")]
    Schema(u32),
    #[error("bad sync file: {0}")]
    Parse(String),
    #[error("no sync file on the server yet and this device has no full data set; import a backup or sync another device first")]
    FreshState,
    #[error("remote changed during upload; retry")]
    Conflict,
    #[error("sync was cancelled because its source changed")]
    Cancelled,
    #[error("sync exceeded its deadline; retry when the connection is available")]
    Deadline,
    #[error("the server kept {kept} of {sent} bytes of the upload; local edits remain queued")]
    UploadIncomplete { sent: u64, kept: u64 },
    #[error("the server did not confirm the uploaded file; local edits remain queued")]
    UploadUnverified,
    #[error("{0}")]
    Io(#[from] std::io::Error),
}

/// What went wrong, for interfaces that explain a failure in their own words.
/// Every variant maps to one plain-language headline and one remedy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncFailureKind {
    /// The server could not be reached: no network, DNS, connection refused, TLS.
    Unreachable,
    /// The server answered 401 or 403.
    Unauthorized,
    /// The server answered with another error status.
    ServerError,
    /// The whole-exchange budget ran out.
    TimedOut,
    /// The file is encrypted and no password is set locally.
    EncryptionPasswordMissing,
    /// The file could not be decrypted with the local password.
    EncryptionPasswordWrong,
    /// The server copy is truncated, corrupt or not a sync file.
    RemoteFileDamaged,
    /// The server copy uses a format or schema this app does not support.
    Incompatible,
    /// No server copy exists and this device has no full data set to publish.
    NothingToStartFrom,
    /// Another device changed the file during every upload attempt.
    Conflict,
    /// The exchange was cancelled or superseded locally.
    Cancelled,
    /// The server accepted fewer bytes than were sent; the previous copy remains.
    UploadIncomplete,
    /// Anything else: a local I/O failure while persisting, for example.
    Other,
}

impl SyncError {
    pub fn kind(&self) -> SyncFailureKind {
        use SyncFailureKind as K;
        match self {
            SyncError::Http(e) => match e {
                ureq::Error::StatusCode(401 | 403) => K::Unauthorized,
                ureq::Error::StatusCode(_) => K::ServerError,
                ureq::Error::Timeout(_) => K::TimedOut,
                ureq::Error::HostNotFound
                | ureq::Error::ConnectionFailed
                | ureq::Error::Io(_)
                | ureq::Error::Tls(_)
                | ureq::Error::Rustls(_)
                | ureq::Error::BodyStalled => K::Unreachable,
                _ => K::ServerError,
            },
            SyncError::Encrypted => K::EncryptionPasswordMissing,
            SyncError::WrongEncryptionPassword => K::EncryptionPasswordWrong,
            SyncError::Decrypt(_) | SyncError::Parse(_) => K::RemoteFileDamaged,
            SyncError::Version(_) | SyncError::Schema(_) => K::Incompatible,
            SyncError::FreshState => K::NothingToStartFrom,
            SyncError::Conflict => K::Conflict,
            SyncError::Cancelled => K::Cancelled,
            SyncError::Deadline => K::TimedOut,
            SyncError::UploadIncomplete { .. } | SyncError::UploadUnverified => K::UploadIncomplete,
            SyncError::Io(_) => K::Other,
        }
    }
}

/// Parse `pf_[C][E]<ver>__<body>`; body is JSON, or base64 gzip when `C`.
pub fn decode(body: &str, password: Option<&str>) -> Result<SyncFile, SyncError> {
    let rest = body
        .strip_prefix("pf_")
        .ok_or_else(|| SyncError::Parse("missing pf_ prefix".into()))?;
    let (flags, json) = rest
        .split_once("__")
        .ok_or_else(|| SyncError::Parse("missing separator".into()))?;
    let decrypted;
    let json = if flags.contains('E') {
        let pw = password.filter(|p| !p.is_empty()).ok_or(SyncError::Encrypted)?;
        decrypted = crypto::decrypt(json, pw).map_err(|e| match e {
            crypto::DecryptError::WrongPassword => SyncError::WrongEncryptionPassword,
            crypto::DecryptError::Damaged(detail) => SyncError::Decrypt(detail),
        })?;
        decrypted.as_str()
    } else {
        json
    };
    let text = if flags.contains('C') {
        let bytes = base64::engine::general_purpose::STANDARD
            .decode(json.trim())
            .map_err(|e| SyncError::Parse(e.to_string()))?;
        let mut s = String::new();
        flate2::read::GzDecoder::new(&bytes[..])
            .read_to_string(&mut s)
            .map_err(|error| SyncError::Parse(format!("invalid compressed sync file: {error}")))?;
        s
    } else {
        json.to_string()
    };
    let v: Value = serde_json::from_str(&text).map_err(|e| SyncError::Parse(e.to_string()))?;
    match v.get("version").and_then(Value::as_u64) {
        Some(2) => {}
        Some(n) => return Err(SyncError::Version(n)),
        None => return Err(SyncError::Parse("no version".into())),
    }
    let f: SyncFile = serde_json::from_value(v).map_err(|e| SyncError::Parse(e.to_string()))?;
    if f.schema_version > SCHEMA_VERSION {
        return Err(SyncError::Schema(f.schema_version));
    }
    Ok(f)
}
pub fn encode(f: &SyncFile, compress: bool, password: Option<&str>) -> Result<String, SyncError> {
    let mut body = serde_json::to_string(f).unwrap();
    if compress {
        let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        gz.write_all(body.as_bytes()).unwrap();
        body = base64::engine::general_purpose::STANDARD.encode(gz.finish().unwrap());
    }
    let key = password.filter(|p| !p.is_empty());
    if let Some(pw) = key {
        body = crypto::encrypt(&body, pw).map_err(SyncError::Decrypt)?;
    }
    Ok(format!(
        "pf_{}{}2__{body}",
        if compress { "C" } else { "" },
        if key.is_some() { "E" } else { "" }
    ))
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NextcloudCfg {
    pub server_url: String,
    pub user_name: String,
    pub password: String,
    pub folder: String,
    pub compress: bool,
    pub encrypt_key: Option<String>,
}
impl NextcloudCfg {
    fn account_url(&self) -> String {
        format!(
            "{}/remote.php/dav/files/{}/",
            self.server_url.trim_end_matches('/'),
            urlencode(self.user_name.trim())
        )
    }
    fn folder_url(&self) -> String {
        let folder = self.folder.trim_matches('/');
        format!(
            "{}/remote.php/dav/files/{}/{}",
            self.server_url.trim_end_matches('/'),
            urlencode(self.user_name.trim()),
            folder
        )
    }
    fn file_url(&self) -> String {
        format!("{}/{}", self.folder_url(), SYNC_FILE)
    }
    fn auth(&self) -> String {
        format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", self.user_name.trim(), self.password))
        )
    }
    pub fn is_complete(&self) -> bool {
        !self.server_url.trim().is_empty()
            && !self.user_name.trim().is_empty()
            && !self.password.is_empty()
            && !self.folder.trim().is_empty()
    }
}

/// Verify that a Nextcloud WebDAV account and configured collection are reachable
/// without reading the sync file or changing remote/local data. A missing collection
/// is valid because the first real sync creates it after authenticating the account root.
pub fn probe_guarded(cfg: &NextcloudCfg, timeout: Duration, is_current: impl Fn() -> bool) -> Result<(), SyncError> {
    let guard: ExchangeGuard<'_> = ExchangeGuard {
        current: &is_current,
        deadline: Instant::now() + timeout,
    };
    let propfind = |url: &str| {
        guard.check()?;
        let result = guard.agent()?.run(
            ureq::http::Request::builder()
                .method("PROPFIND")
                .uri(url)
                .header("Authorization", cfg.auth())
                .header("Depth", "0")
                .body(())
                .unwrap(),
        );
        guard.check()?;
        result.map(|_| ()).map_err(SyncError::from)
    };
    match propfind(&cfg.folder_url()) {
        Ok(()) => Ok(()),
        Err(SyncError::Http(ureq::Error::StatusCode(404))) => propfind(&cfg.account_url()),
        Err(error) => Err(error),
    }
}
fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

fn etag(r: &ureq::http::Response<ureq::Body>) -> Option<String> {
    ["oc-etag", "etag"]
        .iter()
        .find_map(|h| r.headers().get(*h)?.to_str().ok().map(|s| s.trim().to_string()))
}

/// Connections contain no default credentials or cookies: authentication remains
/// request-local. Pool size and idle lifetime are bounded across all sync channels.
fn transport_pool() -> ureq::Agent {
    static POOL: std::sync::OnceLock<ureq::Agent> = std::sync::OnceLock::new();
    POOL.get_or_init(|| {
        ureq::Agent::config_builder()
            .allow_non_standard_methods(true)
            .max_idle_connections(4)
            .max_idle_connections_per_host(2)
            .max_idle_age(Duration::from_secs(15))
            .build()
            .into()
    })
    .clone()
}
struct BudgetAgent {
    agent: ureq::Agent,
    remaining: Duration,
}
impl BudgetAgent {
    fn get(&self, url: &str) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
        self.agent
            .get(url)
            .config()
            .timeout_global(Some(self.remaining))
            .timeout_connect(Some(CONNECT_TIMEOUT.min(self.remaining)))
            .timeout_recv_response(Some(RESPONSE_TIMEOUT.min(self.remaining)))
            .build()
    }
    fn put(&self, url: &str) -> ureq::RequestBuilder<ureq::typestate::WithBody> {
        self.agent
            .put(url)
            .config()
            .timeout_global(Some(self.remaining))
            .timeout_connect(Some(CONNECT_TIMEOUT.min(self.remaining)))
            .timeout_recv_response(Some(RESPONSE_TIMEOUT.min(self.remaining)))
            .build()
    }
    fn run<B: ureq::AsSendBody>(
        &self,
        request: ureq::http::Request<B>,
    ) -> Result<ureq::http::Response<ureq::Body>, ureq::Error> {
        let request = self
            .agent
            .configure_request(request)
            .timeout_global(Some(self.remaining))
            .timeout_connect(Some(CONNECT_TIMEOUT.min(self.remaining)))
            .timeout_recv_response(Some(RESPONSE_TIMEOUT.min(self.remaining)))
            .build();
        self.agent.run(request)
    }
}

struct ExchangeGuard<'a, F: ?Sized = dyn Fn() -> bool + 'a> {
    current: &'a F,
    deadline: Instant,
}
impl<F: Fn() -> bool + ?Sized> ExchangeGuard<'_, F> {
    fn check(&self) -> Result<(), SyncError> {
        if !(self.current)() {
            return Err(SyncError::Cancelled);
        }
        if Instant::now() >= self.deadline {
            return Err(SyncError::Deadline);
        }
        Ok(())
    }
    fn agent(&self) -> Result<BudgetAgent, SyncError> {
        self.check()?;
        let remaining = self.deadline.saturating_duration_since(Instant::now());
        Ok(BudgetAgent {
            agent: transport_pool(),
            remaining,
        })
    }
    /// Only read requests are retried. A lost PUT response must not replay edits
    /// that may already have reached the server. Every wait shares the same budget.
    fn retry_read<T>(&self, mut read: impl FnMut() -> Result<T, SyncError>) -> Result<T, SyncError> {
        for attempt in 0..3 {
            self.check()?;
            match read() {
                Err(error)
                    if attempt < 2
                        && matches!(
                            &error,
                            SyncError::Http(
                                ureq::Error::StatusCode(408 | 500 | 502 | 503 | 504)
                                    | ureq::Error::ConnectionFailed
                                    | ureq::Error::HostNotFound
                                    | ureq::Error::Io(_)
                                    | ureq::Error::Timeout(_)
                                    | ureq::Error::BodyStalled
                            )
                        ) =>
                {
                    let until = Instant::now() + Duration::from_millis(250 << attempt);
                    while Instant::now() < until {
                        self.check()?;
                        std::thread::sleep(
                            Duration::from_millis(25).min(until.saturating_duration_since(Instant::now())),
                        );
                    }
                }
                result => {
                    self.check()?;
                    return result;
                }
            }
        }
        unreachable!("the last read returns its result")
    }
}

#[cfg(test)]
fn download(cfg: &NextcloudCfg) -> Result<Option<(SyncFile, String)>, SyncError> {
    download_guarded(
        cfg,
        &ExchangeGuard {
            current: &|| true,
            deadline: Instant::now() + DEFAULT_EXCHANGE_TIMEOUT,
        },
    )
}
#[cfg(test)]
fn download_guarded(cfg: &NextcloudCfg, guard: &ExchangeGuard<'_>) -> Result<Option<(SyncFile, String)>, SyncError> {
    match download_validated(cfg, guard, None)? {
        Download::File(file, tag, _) => Ok(Some((file, tag))),
        Download::Missing => Ok(None),
        Download::Unchanged => unreachable!("an unconditional GET cannot validate a cached copy"),
    }
}
enum Download {
    File(SyncFile, String, String),
    Missing,
    Unchanged,
}
enum DownloadBody {
    File(String, String),
    Missing,
    Unchanged,
}
impl DownloadBody {
    fn decode(self, cfg: &NextcloudCfg, guard: &ExchangeGuard<'_>) -> Result<Download, SyncError> {
        match self {
            Self::File(body, tag) => {
                guard.check()?;
                let decoded = decode(&body, cfg.encrypt_key.as_deref())?;
                guard.check()?;
                Ok(Download::File(decoded, tag, body))
            }
            Self::Missing => Ok(Download::Missing),
            Self::Unchanged => Ok(Download::Unchanged),
        }
    }
}
fn download_validated(
    cfg: &NextcloudCfg,
    guard: &ExchangeGuard<'_>,
    known: Option<&str>,
) -> Result<Download, SyncError> {
    guard.retry_read(|| download_once(cfg, guard, known))
}

fn download_once(cfg: &NextcloudCfg, guard: &ExchangeGuard<'_>, known: Option<&str>) -> Result<Download, SyncError> {
    download_body(cfg, guard, known)?.decode(cfg, guard)
}

fn download_body(
    cfg: &NextcloudCfg,
    guard: &ExchangeGuard<'_>,
    known: Option<&str>,
) -> Result<DownloadBody, SyncError> {
    let mut request = guard.agent()?.get(&cfg.file_url()).header("Authorization", &cfg.auth());
    if let Some(tag) = known {
        request = request.header("If-None-Match", tag);
    }
    let result = request.call();
    guard.check()?;
    match result {
        Ok(mut r) => {
            if let Some(known) = known.filter(|_| r.status() == 304) {
                return if etag(&r).is_none_or(|tag| tag == known) {
                    Ok(DownloadBody::Unchanged)
                } else {
                    Err(SyncError::UploadUnverified)
                };
            }
            let tag = etag(&r).unwrap_or_default();
            let body = r.body_mut().with_config().limit(512 << 20).read_to_string()?;
            guard.check()?;
            Ok(DownloadBody::File(body, tag))
        }
        Err(ureq::Error::StatusCode(404)) => Ok(DownloadBody::Missing),
        Err(e) => Err(e.into()),
    }
}
fn sha1_hex(body: &[u8]) -> String {
    use sha1::Digest;
    let digest = sha1::Sha1::digest(body);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// The server's stored size and ETag for the sync file, or `None` when it is absent.
/// Read with PROPFIND: a HEAD answer may omit Content-Length behind a proxy, and a
/// missing size must never pass for a matching one.
fn remote_size(cfg: &NextcloudCfg, guard: &ExchangeGuard<'_>) -> Result<Option<(u64, String)>, SyncError> {
    remote_size_named(cfg, SYNC_FILE, guard)
}
fn remote_size_once(
    cfg: &NextcloudCfg,
    name: &str,
    guard: &ExchangeGuard<'_>,
) -> Result<Option<(u64, String)>, SyncError> {
    let result = guard.agent()?.run(
        ureq::http::Request::builder()
            .method("PROPFIND")
            .uri(format!("{}/{}", cfg.folder_url(), name))
            .header("Authorization", cfg.auth())
            .header("Depth", "0")
            .body(())
            .unwrap(),
    );
    guard.check()?;
    match result {
        Ok(mut r) => {
            let xml = r.body_mut().with_config().limit(1 << 20).read_to_string()?;
            let size = xml_text(&xml, "getcontentlength")
                .and_then(|v| v.trim().parse().ok())
                .ok_or_else(|| SyncError::Parse("PROPFIND answer without getcontentlength".into()))?;
            let tag = xml_text(&xml, "getetag")
                .map(|t| t.trim().to_string())
                .unwrap_or_default();
            Ok(Some((size, tag)))
        }
        Err(ureq::Error::StatusCode(404)) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

fn remote_size_named(
    cfg: &NextcloudCfg,
    name: &str,
    guard: &ExchangeGuard<'_>,
) -> Result<Option<(u64, String)>, SyncError> {
    guard.retry_read(|| remote_size_once(cfg, name, guard))
}
/// The text of the first `<…:name>` element, namespace prefix ignored, entities decoded.
fn xml_text<'a>(xml: &'a str, name: &str) -> Option<String> {
    let open = format!(":{name}>");
    let start = xml.find(&open)? + open.len();
    let end = xml[start..].find("</")? + start;
    Some(xml[start..end].replace("&quot;", "\"").replace("&amp;", "&"))
}

/// Upload with three guards against a cut-off transfer being accepted as the file:
/// Nextcloud verifies `OC-Checksum` and `X-Expected-Entity-Length` itself, and the
/// stored size is read back afterwards. A partial copy is reported, never trusted.
fn upload(
    cfg: &NextcloudCfg,
    body: &str,
    expected: Option<&str>,
    file: &SyncFile,
    guard: &ExchangeGuard<'_>,
) -> Result<String, SyncError> {
    // Nextcloud can keep a cached ETag when the storage modification time
    // has not changed. Consecutive revisions select opposite seconds near
    // the edit time, so even writes in one second invalidate peer caches.
    let seconds = file.last_modified / 1_000;
    let modified = seconds - seconds % 2 + file.sync_version % 2;
    upload_named(cfg, SYNC_FILE, body, expected, Some(modified), guard)
}
fn upload_named(
    cfg: &NextcloudCfg,
    name: &str,
    body: &str,
    expected: Option<&str>,
    modified: Option<u64>,
    guard: &ExchangeGuard<'_>,
) -> Result<String, SyncError> {
    let sent = body.len() as u64;
    let checksum = format!("SHA1:{}", sha1_hex(body.as_bytes()));
    // At most one collection creation attempt; a server that keeps returning 404
    // must not cause unbounded recursion or continue after cancellation.
    for attempt in 0..2 {
        let mut req = guard
            .agent()?
            .put(&format!("{}/{}", cfg.folder_url(), name))
            .header("Authorization", &cfg.auth())
            .header("Content-Type", "application/octet-stream")
            .header("OC-Checksum", &checksum)
            .header("X-Expected-Entity-Length", sent.to_string());
        if let Some(modified) = modified {
            req = req.header("X-OC-Mtime", modified.to_string());
        }
        req = match expected {
            Some(tag) if tag.starts_with('"') && tag.ends_with('"') => req.header("If-Match", tag),
            Some(_) => return Err(SyncError::Conflict),
            None => req.header("If-None-Match", "*"),
        };
        let result = req.send(body);
        guard.check()?;
        match result {
            Ok(r) => {
                let tag = etag(&r).unwrap_or_default();
                let Some((kept, verified_tag)) = remote_size_named(cfg, name, guard)? else {
                    return Err(SyncError::UploadIncomplete { sent, kept: 0 });
                };
                if kept != sent {
                    return Err(SyncError::UploadIncomplete { sent, kept });
                }
                if !strong_etag(&tag) || tag != verified_tag || (modified.is_some() && expected == Some(tag.as_str())) {
                    // The verification may describe another device's same-size
                    // overwrite. Never cache its validator for our unadopted state.
                    return Err(SyncError::UploadUnverified);
                }
                return Ok(tag);
            }
            Err(ureq::Error::StatusCode(412)) => return Err(SyncError::Conflict),
            Err(ureq::Error::StatusCode(404 | 409)) if expected.is_none() && attempt == 0 => {
                guard.agent()?.run(
                    ureq::http::Request::builder()
                        .method("MKCOL")
                        .uri(cfg.folder_url())
                        .header("Authorization", cfg.auth())
                        .body(())
                        .unwrap(),
                )?;
                guard.check()?;
            }
            Err(e) => return Err(e.into()),
        }
    }
    unreachable!("the second PUT always returns")
}

/// Publish this device's full data set as the server copy, keeping the current
/// server file as `sync-data.json.damaged` first. This is the recovery for a server
/// copy nobody can read any more; it never merges, so the caller must have chosen
/// the device whose data should win. Other devices see a new sync version, download
/// it and re-upload their own pending edits on their next exchange.
pub fn replace_remote(
    cfg: &NextcloudCfg,
    store: &mut Store,
    timeout: Duration,
    is_current: impl Fn() -> bool,
) -> Result<Report, SyncError> {
    let guard: ExchangeGuard<'_> = ExchangeGuard {
        current: &is_current,
        deadline: Instant::now() + timeout,
    };
    guard.check()?;
    if store.state.rest.get("globalConfig").is_none() {
        return Err(SyncError::FreshState);
    }
    let current = remote_size(cfg, &guard)?;
    if current.is_some() {
        let result = guard.agent()?.run(
            ureq::http::Request::builder()
                .method("COPY")
                .uri(cfg.file_url())
                .header("Authorization", cfg.auth())
                .header("Destination", format!("{}/{}", cfg.folder_url(), DAMAGED_FILE))
                .header("Overwrite", "T")
                .body(())
                .unwrap(),
        );
        guard.check()?;
        result?;
    }
    let sv = store.meta.last_sync_version + 1;
    let mut file = SyncFile {
        version: 2,
        sync_version: sv,
        schema_version: SCHEMA_VERSION,
        vector_clock: store.meta.vector_clock.clone(),
        last_modified: now_ms(),
        client_id: store.meta.client_id.clone(),
        state: store.state.clone(),
        archive_young: None,
        archive_old: None,
        recent_ops: vec![],
        oldest_op_sync_version: None,
    };
    file.archive_young = file.state.rest.remove("archiveYoung");
    file.archive_old = file.state.rest.remove("archiveOld");
    let expected = current.as_ref().map(|(_, tag)| tag.as_str());
    let new_tag = upload(
        cfg,
        &encode(&file, cfg.compress, cfg.encrypt_key.as_deref())?,
        expected,
        &file,
        &guard,
    )?;
    store.pending.clear();
    store.meta.last_sync_version = sv;
    store.meta.last_etag = Some(new_tag);
    Ok(Report {
        downloaded: false,
        uploaded: true,
        ops_uploaded: 0,
    })
}

#[derive(Debug, Default)]
pub struct Report {
    pub downloaded: bool,
    pub uploaded: bool,
    pub ops_uploaded: usize,
}

/// Exact validated server image, never inferred from the local task snapshot.
struct ValidatedBaseline {
    cfg: NextcloudCfg,
    file: SyncFile,
    tag: String,
    body: String,
}
const BASELINE_FILE: &str = ".nextcloud-validated-baseline.json";
/// Remove cached Nextcloud task data and scratch files left by interrupted writes.
pub fn clear_validated_baseline(store_dir: &std::path::Path) -> std::io::Result<()> {
    use std::fs;
    use std::io::ErrorKind;

    for entry in fs::read_dir(store_dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let is_scratch = name
            .strip_prefix(BASELINE_FILE)
            .and_then(|suffix| suffix.strip_prefix('.'))
            .and_then(|suffix| suffix.strip_suffix(".tmp"))
            .and_then(|suffix| suffix.split_once('.'))
            .is_some_and(|(pid, sequence)| {
                [pid, sequence]
                    .into_iter()
                    .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
            });
        if name == BASELINE_FILE || is_scratch {
            match fs::remove_file(entry.path()) {
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                result => result?,
            }
        }
    }
    Ok(())
}

const MAX_BASELINE_BYTES: u64 = 64 << 20;
#[derive(Serialize, Deserialize)]
struct PersistedBaseline {
    configuration: String,
    tag: String,
    sync_version: u64,
    digest: String,
    body: String,
}
impl PersistedBaseline {
    fn read(cfg: &NextcloudCfg, store: &Store) -> Option<Self> {
        let input = std::fs::File::open(store.dir().join(BASELINE_FILE)).ok()?;
        if input.metadata().ok()?.len() > MAX_BASELINE_BYTES {
            return None;
        }
        let cached: Self = serde_json::from_reader(input.take(MAX_BASELINE_BYTES)).ok()?;
        if cached.configuration != configuration_fingerprint(cfg)
            || !strong_etag(&cached.tag)
            || store.meta.last_etag.as_ref() != Some(&cached.tag)
            || store.meta.last_sync_version != cached.sync_version
            || cached.digest != sha256_hex(cached.body.as_bytes())
        {
            return None;
        }
        Some(cached)
    }

    fn validate(self, cfg: &NextcloudCfg) -> Option<ValidatedBaseline> {
        let file = decode(&self.body, cfg.encrypt_key.as_deref()).ok()?;
        (file.sync_version == self.sync_version).then(|| ValidatedBaseline {
            cfg: cfg.clone(),
            file,
            tag: self.tag,
            body: self.body,
        })
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    sha2::Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}
// Persist only nonsecret configuration. Hashing a password here would create a
// fast offline oracle that bypasses the encrypted payload's strong KDF. Current
// HTTP credentials are checked by the server; encryption keys by payload decode.
fn configuration_fingerprint(cfg: &NextcloudCfg) -> String {
    sha256_hex(
        &serde_json::to_vec(&(
            &cfg.server_url,
            &cfg.user_name,
            &cfg.folder,
            cfg.compress,
            cfg.encrypt_key.as_ref().is_some_and(|key| !key.is_empty()),
        ))
        .expect("configuration strings serialize"),
    )
}
fn strong_etag(tag: &str) -> bool {
    tag.len() >= 2 && tag.starts_with('"') && tag.ends_with('"') && !tag[1..tag.len() - 1].contains(['"', '\r', '\n'])
}
impl ValidatedBaseline {
    fn matches(&self, cfg: &NextcloudCfg, store: &Store) -> bool {
        &self.cfg == cfg
            && self.file.sync_version == store.meta.last_sync_version
            && store.meta.last_etag.as_ref() == Some(&self.tag)
            && strong_etag(&self.tag)
    }
    fn persist(&self, store: &Store) {
        // The store commits task and sync state independently of this cache.
        // On restart a missing, incomplete or stale image triggers a server read.
        let cached = PersistedBaseline {
            configuration: configuration_fingerprint(&self.cfg),
            tag: self.tag.clone(),
            sync_version: self.file.sync_version,
            digest: sha256_hex(self.body.as_bytes()),
            body: self.body.clone(),
        };
        let Ok(bytes) = serde_json::to_vec(&cached) else {
            return;
        };
        if bytes.len() as u64 > MAX_BASELINE_BYTES {
            return;
        }
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let temporary = store.dir().join(format!(
            "{BASELINE_FILE}.{}.{}.tmp",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        if let Ok(mut output) = options.open(&temporary) {
            let written = output.write_all(&bytes).is_ok();
            drop(output);
            if written {
                let _ = std::fs::rename(&temporary, store.dir().join(BASELINE_FILE));
            }
            let _ = std::fs::remove_file(temporary);
        }
    }
}
/// The result of a conditional GET before the engine clones its task store.
pub enum IdleCheck {
    Unchanged,
    NeedsExchange(Option<PrefetchedDownload>),
}

/// A response from the current exchange, consumed once by its snapshot path.
pub struct PrefetchedDownload {
    cfg: NextcloudCfg,
    remote: DownloadBody,
}

/// Validated remote baselines survive restart in an optional bounded sidecar;
/// task, backup and sync formats remain unchanged.
#[derive(Default)]
pub struct SyncSession {
    validated: Option<std::sync::Arc<ValidatedBaseline>>,
    cache_path: Option<std::path::PathBuf>,
}
impl SyncSession {
    /// Check an idle store without cloning it. A changed response can be passed
    /// to the snapshot path after the engine rechecks its generation.
    pub fn check_idle_guarded(
        &mut self,
        cfg: &NextcloudCfg,
        last_sync_version: u64,
        last_etag: Option<&str>,
        timeout: Duration,
        is_current: impl Fn() -> bool,
    ) -> Result<IdleCheck, SyncError> {
        let guard: ExchangeGuard<'_> = ExchangeGuard {
            current: &is_current,
            deadline: Instant::now() + timeout,
        };
        let result = (|| {
            guard.check()?;
            let Some(baseline) = self.validated.as_ref().filter(|baseline| {
                &baseline.cfg == cfg
                    && baseline.file.sync_version == last_sync_version
                    && Some(baseline.tag.as_str()) == last_etag
                    && strong_etag(&baseline.tag)
            }) else {
                return Ok(IdleCheck::NeedsExchange(None));
            };
            match guard.retry_read(|| download_body(cfg, &guard, Some(&baseline.tag)))? {
                DownloadBody::Unchanged => Ok(IdleCheck::Unchanged),
                remote => Ok(IdleCheck::NeedsExchange(Some(PrefetchedDownload {
                    cfg: cfg.clone(),
                    remote,
                }))),
            }
        })();
        if !matches!(result, Ok(IdleCheck::Unchanged)) {
            self.validated = None;
            if let Some(path) = self.cache_path.as_ref() {
                let _ = std::fs::remove_file(path);
            }
        }
        result
    }

    #[cfg(test)]
    fn validate_unchanged_guarded(
        &mut self,
        cfg: &NextcloudCfg,
        last_sync_version: u64,
        last_etag: Option<&str>,
        timeout: Duration,
        is_current: impl Fn() -> bool,
    ) -> Result<bool, SyncError> {
        self.check_idle_guarded(cfg, last_sync_version, last_etag, timeout, is_current)
            .map(|result| matches!(result, IdleCheck::Unchanged))
    }

    pub fn exchange_guarded(
        &mut self,
        cfg: &NextcloudCfg,
        store: &mut Store,
        timeout: Duration,
        is_current: impl Fn() -> bool,
    ) -> Result<Report, SyncError> {
        self.exchange_prefetched_guarded(cfg, store, timeout, is_current, None)
    }

    pub fn exchange_prefetched_guarded(
        &mut self,
        cfg: &NextcloudCfg,
        store: &mut Store,
        timeout: Duration,
        is_current: impl Fn() -> bool,
        prefetched: Option<PrefetchedDownload>,
    ) -> Result<Report, SyncError> {
        let mut prefetched = prefetched
            .filter(|response| &response.cfg == cfg)
            .map(|response| response.remote);
        let guard: ExchangeGuard<'_> = ExchangeGuard {
            current: &is_current,
            deadline: Instant::now() + timeout,
        };
        self.cache_path = Some(store.dir().join(BASELINE_FILE));
        let mut validated = None;
        let result = (|| {
            guard.check()?;
            if self.validated.as_ref().is_some_and(|v| !v.matches(cfg, store)) {
                self.validated = None;
            }
            if self.validated.is_none() && prefetched.is_none() {
                if let Some(cached) = PersistedBaseline::read(cfg, store) {
                    let remote = guard.retry_read(|| download_body(cfg, &guard, Some(&cached.tag)))?;
                    // Decrypt the persisted image only if the authenticated GET
                    // confirms it is still current. An unusable 304 baseline
                    // falls through to the ordinary unconditional exchange.
                    if matches!(remote, DownloadBody::Unchanged) {
                        self.validated = cached.validate(cfg).map(std::sync::Arc::new);
                        if self.validated.is_some() {
                            prefetched = Some(remote);
                        }
                    } else {
                        prefetched = Some(remote);
                    }
                }
            }
            guard.check()?;
            let had_validated = self.validated.is_some();
            let report = exchange_inner(
                cfg,
                store,
                guard.deadline.saturating_duration_since(Instant::now()),
                &is_current,
                self.validated.as_ref(),
                &mut validated,
                prefetched,
            )?;
            guard.check()?;
            if let Some(baseline) = validated.as_ref() {
                if !had_validated || report.downloaded || report.uploaded {
                    baseline.persist(store);
                }
            }
            guard.check()?;
            Ok(report)
        })();
        self.validated = if result.is_ok() { validated } else { None };
        if self.validated.is_none() {
            let _ = std::fs::remove_file(store.dir().join(BASELINE_FILE));
        }
        result
    }
}

/// One sync cycle, including persistence for callers that exclusively own the store.
pub fn sync(cfg: &NextcloudCfg, store: &mut Store) -> Result<Report, SyncError> {
    let report = exchange(cfg, store)?;
    store.save()?;
    Ok(report)
}

/// Exchange a snapshot in memory without writing to its backing directory.
/// Concurrent store owners must merge local changes and validate their replacement
/// generation before persisting the result. Errors may leave this snapshot mutated.
pub fn exchange(cfg: &NextcloudCfg, store: &mut Store) -> Result<Report, SyncError> {
    exchange_guarded(cfg, store, DEFAULT_EXCHANGE_TIMEOUT, || true)
}

/// Cancellation is cooperative between requests and before returning a result.
/// An in-flight request is bounded by the remaining whole-exchange deadline.
/// Callers must still recheck their generation under the final persistence lock.
pub fn exchange_guarded(
    cfg: &NextcloudCfg,
    store: &mut Store,
    timeout: Duration,
    is_current: impl Fn() -> bool,
) -> Result<Report, SyncError> {
    exchange_inner(cfg, store, timeout, is_current, None, &mut None, None)
}
fn exchange_inner(
    cfg: &NextcloudCfg,
    store: &mut Store,
    timeout: Duration,
    is_current: impl Fn() -> bool,
    known: Option<&std::sync::Arc<ValidatedBaseline>>,
    validated: &mut Option<std::sync::Arc<ValidatedBaseline>>,
    mut prefetched: Option<DownloadBody>,
) -> Result<Report, SyncError> {
    let guard: ExchangeGuard<'_> = ExchangeGuard {
        current: &is_current,
        deadline: Instant::now() + timeout,
    };
    guard.check()?;
    let mut report = Report::default();
    for attempt in 0..3 {
        let conditional = known.filter(|_| attempt == 0);
        let optimistic = conditional.filter(|_| prefetched.is_none() && !store.pending.is_empty());
        let remote = match (prefetched.take(), optimistic) {
            (Some(remote), _) => remote.decode(cfg, &guard)?,
            // The existing If-Match on PUT validates this exact baseline. A
            // changed file triggers an ordinary fetch and rebase on retry.
            (None, Some(baseline)) => Download::File(baseline.file.clone(), baseline.tag.clone(), String::new()),
            (None, None) => download_validated(cfg, &guard, conditional.map(|v| v.tag.as_str()))?,
        };
        let remote = match remote {
            Download::Unchanged => {
                let baseline = conditional.ok_or(SyncError::UploadUnverified)?;
                if store.pending.is_empty() {
                    *validated = Some(baseline.clone());
                    guard.check()?;
                    return Ok(report);
                }
                Download::File(baseline.file.clone(), baseline.tag.clone(), baseline.body.clone())
            }
            other => other,
        };
        let mut staged = None;
        let (mut file, tag, original_body) = match remote {
            Download::Unchanged => unreachable!("conditional response resolved above"),
            Download::File(f, tag, body) => {
                if !store.pending.is_empty()
                    || f.sync_version != store.meta.last_sync_version
                    || store.meta.last_etag.as_ref() != Some(&tag)
                {
                    let mut state = f.state.clone();
                    // Archives live beside `state` in the file; keep them in `rest` locally so
                    // archiving ops can update them and they round-trip on upload.
                    for (k, v) in [("archiveYoung", &f.archive_young), ("archiveOld", &f.archive_old)] {
                        if let Some(v) = v {
                            state.rest.insert(k.into(), v.clone());
                        }
                    }
                    for p in &store.pending {
                        apply(&mut state, &p.action);
                    }
                    let clock = merge_clocks(&store.meta.vector_clock, &f.vector_clock);
                    if optimistic.is_some() {
                        // Keep the original snapshot intact if the server rejects
                        // the stale upload and subsequently reports a missing file.
                        staged = Some((state, clock));
                    } else {
                        store.state = state;
                        store.meta.vector_clock = clock;
                    }
                    report.downloaded = conditional.is_none_or(|v| v.tag != tag);
                }
                (f, Some(tag), body)
            }
            Download::Missing if store.state.rest.get("globalConfig").is_none() => return Err(SyncError::FreshState),
            Download::Missing => (
                SyncFile {
                    version: 2,
                    sync_version: 0,
                    schema_version: SCHEMA_VERSION,
                    vector_clock: VectorClock::new(),
                    last_modified: 0,
                    client_id: store.meta.client_id.clone(),
                    state: store.state.clone(),
                    archive_young: None,
                    archive_old: None,
                    recent_ops: vec![],
                    oldest_op_sync_version: None,
                },
                None,
                String::new(),
            ),
        };
        if store.pending.is_empty() && tag.is_some() {
            store.meta.last_sync_version = file.sync_version;
            store.meta.last_etag = tag.clone();
            if let Some(tag) = tag.filter(|tag| strong_etag(tag)) {
                *validated = Some(std::sync::Arc::new(ValidatedBaseline {
                    cfg: cfg.clone(),
                    file,
                    tag,
                    body: original_body,
                }));
            }
            guard.check()?;
            return Ok(report);
        }
        let sv = file.sync_version + 1;
        let known: std::collections::HashSet<&str> = file.recent_ops.iter().map(|o| o.id.as_str()).collect();
        let fresh: Vec<Op> = store
            .pending
            .iter()
            .filter(|p| !known.contains(p.op.id.as_str()))
            .map(|p| Op {
                sv: Some(sv),
                ..p.op.clone()
            })
            .collect();
        file.recent_ops.extend(fresh);
        let cut = file.recent_ops.len().saturating_sub(MAX_RECENT_OPS);
        file.recent_ops.drain(..cut);
        file.oldest_op_sync_version = file.recent_ops.first().and_then(|o| o.sv);
        file.sync_version = sv;
        file.schema_version = SCHEMA_VERSION;
        let (state, clock) = staged
            .as_ref()
            .map_or((&store.state, &store.meta.vector_clock), |(state, clock)| {
                (state, clock)
            });
        file.vector_clock = clock.clone();
        file.last_modified = now_ms();
        file.client_id = store.meta.client_id.clone();
        file.state = state.clone();
        file.archive_young = file.state.rest.remove("archiveYoung").or(file.archive_young);
        file.archive_old = file.state.rest.remove("archiveOld").or(file.archive_old);
        let body = encode(&file, cfg.compress, cfg.encrypt_key.as_deref())?;
        match upload(cfg, &body, tag.as_deref(), &file, &guard) {
            Ok(new_tag) => {
                if let Some((state, clock)) = staged {
                    store.state = state;
                    store.meta.vector_clock = clock;
                }
                report.uploaded = true;
                report.ops_uploaded = store.pending.len();
                store.pending.clear();
                store.meta.last_sync_version = sv;
                store.meta.last_etag = Some(new_tag.clone());
                *validated = Some(std::sync::Arc::new(ValidatedBaseline {
                    cfg: cfg.clone(),
                    file,
                    tag: new_tag,
                    body,
                }));
                guard.check()?;
                return Ok(report);
            }
            Err(SyncError::Conflict) => continue,
            Err(SyncError::Http(ureq::Error::StatusCode(404 | 409))) if optimistic.is_some() => continue,
            Err(e) => return Err(e),
        }
    }
    Err(SyncError::Conflict)
}

#[cfg(test)]
mod feature_tests;
#[cfg(test)]
mod hosted_tests;
#[cfg(test)]
mod mock_dav;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_prefix_and_gzip() {
        let f = SyncFile {
            version: 2,
            sync_version: 3,
            schema_version: 4,
            vector_clock: VectorClock::new(),
            last_modified: 1,
            client_id: "c".into(),
            state: AppData::fresh(),
            archive_young: None,
            archive_old: None,
            recent_ops: vec![],
            oldest_op_sync_version: None,
        };
        for c in [false, true] {
            let s = encode(&f, c, None).unwrap();
            assert!(s.starts_with(if c { "pf_C2__" } else { "pf_2__" }));
            assert_eq!(decode(&s, None).unwrap().sync_version, 3);
        }
        assert!(matches!(decode("pf_E2__x", None), Err(SyncError::Encrypted)));
        let enc = encode(&f, true, Some("secret")).unwrap();
        assert!(enc.starts_with("pf_CE2__"));
        assert_eq!(decode(&enc, Some("secret")).unwrap().sync_version, 3);
        assert!(matches!(
            decode(&enc, Some("wrong")),
            Err(SyncError::WrongEncryptionPassword)
        ));
    }
}

#[cfg(test)]
mod portable_tests;

mod portable;
pub use portable::{exchange_portable_guarded, PortableExchange, PortableSession, SETTINGS_FILE};
#[cfg(test)]
mod migration_tests;

mod migration;
pub use migration::{migrate_folder_guarded, FolderMigrationReport};

#[cfg(test)]
mod transport_tests;
