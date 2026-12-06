// SPDX-License-Identifier: GPL-3.0-or-later
use super::{NextcloudCfg, SyncSession, DEFAULT_EXCHANGE_TIMEOUT};
use momentum_model::{Task, INBOX_PROJECT_ID};
use momentum_oplog::Action;
use momentum_store::Store;
use std::time::{Duration, Instant};
use ureq::{http::Request, Agent};
use url::{Host, Url};

fn allowed_endpoint(endpoint: &Url) -> bool {
    let local = match endpoint.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        _ => false,
    };
    (endpoint.scheme() == "https" || (endpoint.scheme() == "http" && local))
        && endpoint.host().is_some()
        && endpoint.username().is_empty()
        && endpoint.password().is_none()
        && endpoint.query().is_none()
        && endpoint.fragment().is_none()
}

struct HostedCollection {
    cfg: NextcloudCfg,
    http: Agent,
    created: bool,
}

impl HostedCollection {
    fn create() -> Self {
        let required = |name| std::env::var(name).unwrap_or_else(|_| panic!("set {name} for the hosted benchmark"));
        let server_url = required("MOMENTUM_NEXTCLOUD_TEST_URL");
        let endpoint = Url::parse(&server_url).expect("invalid hosted benchmark URL");
        assert!(
            allowed_endpoint(&endpoint),
            "benchmark requires HTTPS or literal loopback HTTP"
        );
        let mut nonce = [0; 16];
        getrandom::fill(&mut nonce).expect("create disposable collection identifier");
        let cfg = NextcloudCfg {
            server_url,
            user_name: required("MOMENTUM_NEXTCLOUD_TEST_USERNAME"),
            password: required("MOMENTUM_NEXTCLOUD_TEST_PASSWORD"),
            folder: format!("momentum-bench-{:032x}", u128::from_le_bytes(nonce)),
            ..Default::default()
        };
        assert!(cfg.is_complete(), "incomplete hosted benchmark configuration");
        let mut collection = Self {
            cfg,
            http: Agent::config_builder()
                .allow_non_standard_methods(true)
                .max_redirects(0)
                .timeout_global(Some(Duration::from_secs(15)))
                .http_status_as_error(false)
                .build()
                .into(),
            created: false,
        };
        assert_eq!(
            collection.request("MKCOL"),
            Some(201),
            "could not reserve a fresh test collection"
        );
        collection.created = true;
        collection
    }

    fn request(&self, method: &str) -> Option<u16> {
        let request = Request::builder()
            .method(method)
            .uri(self.cfg.folder_url())
            .header("authorization", self.cfg.auth())
            .header("depth", "0")
            .body(())
            .ok()?;
        self.http.run(request).ok().map(|reply| reply.status().as_u16())
    }

    fn cleanup(&mut self) -> bool {
        if !self.created {
            return true;
        }
        let absent = matches!(self.request("DELETE"), Some(200 | 204 | 404)) && self.request("PROPFIND") == Some(404);
        self.created = !absent;
        absent
    }
}

impl Drop for HostedCollection {
    fn drop(&mut self) {
        if !self.cleanup() {
            eprintln!("Could not verify cleanup of disposable collection {}", self.cfg.folder);
        }
    }
}

#[test]
fn hosted_benchmark_refuses_credentials_in_urls_and_cleartext_remote_hosts() {
    for rejected in ["http://192.0.2.1", "https://u:p@localhost", "https://localhost/?q=1"] {
        assert!(!allowed_endpoint(&Url::parse(rejected).unwrap()));
    }
    for allowed in [
        "http://127.0.0.1:8080",
        "http://[::1]:8080",
        "https://cloud.example/nextcloud",
    ] {
        assert!(allowed_endpoint(&Url::parse(allowed).unwrap()));
    }
}

#[test]
#[ignore = "writes synthetic tasks to a fresh collection on an explicitly configured Nextcloud server"]
fn benchmark_hosted_nextcloud_edit() {
    let mut collection = HostedCollection::create();
    let (writer_dir, reader_dir) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut writer = Store::load(writer_dir.path().to_path_buf());
    let mut reader = Store::load(reader_dir.path().to_path_buf());
    writer.state.rest.insert("globalConfig".into(), serde_json::json!({}));
    let (mut publisher, mut receiver) = (SyncSession::default(), SyncSession::default());
    let cfg = &collection.cfg;
    let upload = |session: &mut SyncSession, store: &mut Store| {
        let report = session.exchange_guarded(cfg, store, DEFAULT_EXCHANGE_TIMEOUT, || true);
        assert!(
            report.is_ok_and(|report| report.uploaded),
            "hosted benchmark upload failed"
        );
        store.save().unwrap();
    };
    let download = |session: &mut SyncSession, store: &mut Store| {
        let report = session.exchange_guarded(cfg, store, DEFAULT_EXCHANGE_TIMEOUT, || true);
        assert!(
            report.is_ok_and(|report| report.downloaded),
            "hosted benchmark download failed"
        );
        store.save().unwrap();
    };
    let edit = |store: &mut Store, title: &str| {
        store.stage(Action::AddTask {
            task: Task::new(title, INBOX_PROJECT_ID),
            bottom: true,
        });
        store.save().unwrap();
    };
    edit(&mut writer, "Hosted benchmark seed");
    upload(&mut publisher, &mut writer);
    download(&mut receiver, &mut reader);

    let mut samples = Vec::new();
    let mut uploads = Vec::new();
    let mut downloads = Vec::new();
    let rapid = std::env::var_os("MOMENTUM_NEXTCLOUD_TEST_RAPID").is_some();
    for n in 0..9 {
        // Measure quiet edits on distinct wall-clock seconds. The rapid mode
        // exercises servers that can reuse an ETag across different writes
        // within a single second.
        if !rapid {
            std::thread::sleep(Duration::from_millis(1_100));
        }
        let title = format!("Hosted benchmark edit {n}");
        let start = Instant::now();
        edit(&mut writer, &title);
        let upload_started = Instant::now();
        upload(&mut publisher, &mut writer);
        let download_started = Instant::now();
        download(&mut receiver, &mut reader);
        let visible = Instant::now();
        uploads.push(download_started.duration_since(upload_started).as_micros());
        downloads.push(visible.duration_since(download_started).as_micros());
        samples.push(visible.duration_since(start).as_micros());
        let reopened = Store::try_load(reader_dir.path().to_path_buf()).unwrap();
        assert!(reopened.state.task.iter().any(|task| task.title == title));
    }
    assert!(writer.pending.is_empty() && reader.pending.is_empty());
    assert!(
        collection.cleanup(),
        "could not verify hosted benchmark collection deletion"
    );
    samples.sort_unstable();
    uploads.sort_unstable();
    downloads.sort_unstable();
    eprintln!(
        "Hosted edit: median_us={} upload_median_us={} download_median_us={} samples_us={samples:?} cleanup=verified",
        samples[4], uploads[4], downloads[4],
    );
}
