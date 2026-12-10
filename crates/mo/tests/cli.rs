// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! The `mo` command line as a black box against its own data directory. The session bus
//! is pointed at nowhere so a running desktop app is never touched.
use std::path::Path;
use std::process::Command;

struct Mo {
    dir: tempfile::TempDir,
}
impl Mo {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
        }
    }
    fn run(&self, args: &[&str]) -> (bool, String) {
        let out = self.output(args);
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    }
    fn output(&self, args: &[&str]) -> std::process::Output {
        Command::new(env!("CARGO_BIN_EXE_mo"))
            .args(args)
            .env("MO_DATA_DIR", self.dir.path())
            .env("DBUS_SESSION_BUS_ADDRESS", "unix:path=/nonexistent/momentum-test-bus")
            .env("NO_COLOR", "1")
            .output()
            .unwrap()
    }
    fn ok(&self, args: &[&str]) -> String {
        let (ok, text) = self.run(args);
        assert!(ok, "mo {args:?} failed:\n{text}");
        text
    }
    fn json(&self, args: &[&str]) -> serde_json::Value {
        let mut a = vec!["--json"];
        a.extend_from_slice(args);
        serde_json::from_str(&self.ok(&a)).expect("json output")
    }
    fn state(&self) -> serde_json::Value {
        serde_json::from_slice(&std::fs::read(self.dir.path().join("state.json")).unwrap()).unwrap()
    }
}
fn task_titles(v: &serde_json::Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn add_parses_tags_estimate_and_scheduling_flags() {
    let mo = Mo::new();
    mo.ok(&["add", "Write", "docs", "#work", "1h30m"]);
    let tasks = mo.json(&["list"]);
    assert_eq!(task_titles(&tasks), ["Write docs"]);
    assert_eq!(tasks[0]["timeEstimate"], 5_400_000.0);
    let tags = mo.json(&["tags"]);
    assert!(tags.as_array().unwrap().iter().any(|t| t["title"] == "work"));
    mo.ok(&["add", "Today thing", "--today"]);
    mo.ok(&["add", "Evening thing", "--tonight"]);
    mo.ok(&["add", "Morning thing", "--morning"]);
    mo.ok(&["add", "Tomorrow thing", "--tomorrow"]);
    mo.ok(&["add", "Dated", "--due", "2030-01-02", "--notes", "some notes"]);
    let today_list = task_titles(&mo.json(&["today"]));
    assert!(today_list.contains(&"Today thing".to_string()) && today_list.contains(&"Evening thing".to_string()));
    assert_eq!(task_titles(&mo.json(&["tonight"])), ["Evening thing"]);
    assert_eq!(task_titles(&mo.json(&["morning"])), ["Morning thing"]);
    assert!(task_titles(&mo.json(&["today"])).contains(&"Morning thing".to_string()));
    let up = task_titles(&mo.json(&["upcoming", "--days", "3"]));
    assert_eq!(
        up,
        ["Tomorrow thing"],
        "upcoming is strictly after today and within the window"
    );
    let all = mo.json(&["list"]);
    let dated = all.as_array().unwrap().iter().find(|t| t["title"] == "Dated").unwrap();
    assert_eq!(dated["dueDay"], "2030-01-02");
    assert_eq!(dated["notes"], "some notes");
}
#[test]
fn done_undone_plan_and_rm_by_prefix_or_title() {
    let mo = Mo::new();
    mo.ok(&["add", "Alpha"]);
    mo.ok(&["add", "Beta"]);
    mo.ok(&["done", "alp"]);
    let is_done = |mo: &Mo, title: &str| {
        let st = mo.state();
        st["task"]["entities"]
            .as_object()
            .unwrap()
            .values()
            .find(|t| t["title"] == title)
            .unwrap()["isDone"]
            == true
    };
    assert!(is_done(&mo, "Alpha"));
    assert_eq!(task_titles(&mo.json(&["list"])), ["Beta"], "list shows open tasks only");
    mo.ok(&["undone", "Alpha"]);
    assert!(!is_done(&mo, "Alpha"));
    mo.ok(&["plan", "Beta"]);
    assert_eq!(task_titles(&mo.json(&["today"])), ["Beta"]);
    let (ok, text) = mo.run(&["done", "a"]);
    assert!(
        !ok || text.to_lowercase().contains("ambiguous") || text.contains("Alpha"),
        "ambiguous fragments must not silently pick one: {text}"
    );
    mo.ok(&["rm", "Beta"]);
    let mut left = task_titles(&mo.json(&["list"]));
    left.sort();
    assert_eq!(left, ["Alpha"]);
    let (ok, _) = mo.run(&["rm", "does-not-exist"]);
    assert!(!ok);
}
#[test]
fn projects_tags_search_and_filters() {
    let mo = Mo::new();
    mo.ok(&["add", "In inbox"]);
    mo.ok(&["add", "Tagged", "#home"]);
    let projects = mo.json(&["projects"]);
    assert!(projects.as_array().unwrap().iter().any(|p| p["title"] == "Inbox"));
    assert_eq!(task_titles(&mo.json(&["list", "#home"])), ["Tagged"]);
    assert_eq!(task_titles(&mo.json(&["list", "Inbox"])).len(), 2);
    assert_eq!(task_titles(&mo.json(&["search", "tagg"])), ["Tagged"]);
    let (ok, text) = mo.run(&["search", "zzz-nothing"]);
    assert!(ok && (text.contains("Nothing") || text.trim().is_empty() || text.trim() == "[]"));
}
#[test]
fn every_change_is_queued_as_a_sync_op_with_this_clients_id() {
    let mo = Mo::new();
    mo.ok(&["add", "One"]);
    mo.ok(&["done", "One"]);
    let pending: serde_json::Value =
        serde_json::from_slice(&std::fs::read(mo.dir.path().join("pending.json")).unwrap()).unwrap();
    let meta: serde_json::Value =
        serde_json::from_slice(&std::fs::read(mo.dir.path().join("meta.json")).unwrap()).unwrap();
    assert_eq!(pending.as_array().unwrap().len(), 2);
    assert_eq!(pending[0]["op"]["a"], "HA");
    assert_eq!(pending[0]["op"]["c"], meta["client_id"]);
    assert_eq!(mo.state()["task"]["ids"].as_array().unwrap().len(), 1);
}
#[test]
fn config_show_reads_the_local_file_and_set_writes_it() {
    let mo = Mo::new();
    mo.ok(&[
        "config",
        "--server",
        "https://cloud.example",
        "--user",
        "me",
        "--folder",
        "legacy",
    ]);
    let cfg: serde_json::Value =
        serde_json::from_slice(&std::fs::read(mo.dir.path().join("cli-config.json")).unwrap()).unwrap();
    assert_eq!(cfg["server"], "https://cloud.example");
    assert_eq!(cfg["user"], "me");
    let text = mo.ok(&["config"]);
    assert!(text.contains("cloud.example"));
    let (ok, text) = Mo::new().run(&["sync"]);
    assert!(
        !ok,
        "sync without configuration must fail before accessing credentials: {text}"
    );
}
#[test]
fn new_connection_uses_momentum_folder_and_persists_it() {
    let mo = Mo::new();
    assert!(mo.ok(&["config"]).contains("folder:  momentum"));
    let shown = mo.json(&["config", "--server", "https://cloud.example", "--user", "fixture"]);
    assert_eq!(shown["folder"], "momentum");
    let saved: serde_json::Value =
        serde_json::from_slice(&std::fs::read(mo.dir.path().join("cli-config.json")).unwrap()).unwrap();
    assert_eq!(saved["folder"], "momentum");
    assert_eq!(mo.json(&["config"])["folder"], "momentum");
}

#[test]
fn existing_implicit_connection_keeps_its_original_folder_until_explicit_change() {
    let mo = Mo::new();
    let path = mo.dir.path().join("cli-config.json");
    let original = br#"{"server":"https://cloud.example","user":"fixture","compress":true}"#;
    std::fs::write(&path, original).unwrap();
    let legacy_folder = ["super", "productivity"].join("-");
    assert_eq!(mo.json(&["config"])["folder"], legacy_folder);
    assert_eq!(
        std::fs::read(&path).unwrap(),
        original,
        "read-only configuration must not rewrite a saved connection"
    );
    let edited = mo.json(&["config", "--user", "updated-fixture"]);
    assert_eq!(edited["folder"], legacy_folder);
    assert_eq!(mo.json(&["config"])["folder"], legacy_folder);
    assert_eq!(mo.json(&["config", "--folder", "momentum"])["folder"], "momentum");
}

#[test]
fn existing_custom_folder_is_preserved_when_other_connection_fields_change() {
    let mo = Mo::new();
    mo.json(&[
        "config",
        "--server",
        "https://cloud.example",
        "--user",
        "fixture",
        "--folder",
        "my-tasks",
    ]);
    assert_eq!(
        mo.json(&["config", "--server", "https://other.example"])["folder"],
        "my-tasks"
    );
}

#[test]
fn help_lists_every_command() {
    let mo = Mo::new();
    let text = mo.ok(&["--help"]);
    for cmd in [
        "add", "today", "morning", "tonight", "upcoming", "list", "search", "done", "undone", "plan", "rm", "projects",
        "tags", "sync", "config", "open", "notes",
    ] {
        assert!(text.contains(cmd), "help lacks {cmd}");
    }
    assert!(!mo.dir.path().join("state.json").exists());
}

#[test]
fn help_has_examples_for_each_command_and_explains_notes_input() {
    let mo = Mo::new();
    for command in [
        "add", "today", "morning", "tonight", "upcoming", "list", "search", "done", "undone", "plan", "rm", "projects",
        "tags", "sync", "config", "open", "notes",
    ] {
        let help = mo.ok(&[command, "--help"]);
        assert!(help.contains("Examples"), "missing examples for {command}");
        assert!(
            help.contains(&format!("mo {command}")),
            "missing invocation for {command}"
        );
    }
    for command in ["show", "set", "edit", "clear"] {
        let help = mo.ok(&["notes", command, "--help"]);
        assert!(help.contains("Examples"), "missing notes examples for {command}");
        assert!(
            help.contains(&format!("mo notes {command}")),
            "missing notes invocation for {command}"
        );
    }
    let set = mo.ok(&["notes", "set", "--help"]);
    for detail in ["--text", "--file", "--stdin", "1 MiB"] {
        assert!(set.contains(detail), "missing note input guidance for {detail}");
    }
    assert!(!mo.dir.path().join("state.json").exists());
}

#[test]
fn help_and_version_use_stdout_without_stderr() {
    let mo = Mo::new();
    for args in [["--help"], ["--version"]] {
        let output = mo.output(&args);
        assert!(output.status.success(), "mo {args:?} failed");
        assert!(!output.stdout.is_empty(), "mo {args:?} produced no stdout");
        assert!(
            output.stderr.is_empty(),
            "mo {args:?} unexpectedly wrote stderr: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

// `mo open` hands the task to the desktop app over D-Bus, which only exists on Linux.
#[cfg(target_os = "linux")]
#[test]
fn open_resolves_current_tasks_but_requires_desktop_acceptance_without_mutating() {
    let mo = Mo::new();
    let added = mo.json(&["add", "Exact reveal target"]);
    let id = added[0]["id"].as_str().unwrap().to_string();
    let state_before = std::fs::read(mo.dir.path().join("state.json")).unwrap();
    let pending_before = std::fs::read(mo.dir.path().join("pending.json")).unwrap();

    for needle in [&id[..8], "REVEAL TARGET"] {
        let (ok, text) = mo.run(&["--json", "open", needle]);
        assert!(!ok, "a missing desktop app must not be reported as accepted: {text}");
        let error: serde_json::Value = serde_json::from_str(&text).expect("JSON error envelope");
        assert!(
            error["error"]
                .as_str()
                .is_some_and(|message| message.contains("Momentum") && message.contains("open")),
            "unexpected open error: {error}"
        );
    }

    assert_eq!(std::fs::read(mo.dir.path().join("state.json")).unwrap(), state_before);
    assert_eq!(
        std::fs::read(mo.dir.path().join("pending.json")).unwrap(),
        pending_before
    );
}

// `mo open` hands the task to the desktop app over D-Bus, which only exists on Linux.
#[cfg(target_os = "linux")]
#[test]
fn open_refuses_custom_data_dirs_without_writing() {
    let mo = Mo::new();
    let added = mo.json(&["add", "Custom store target"]);
    let id = added[0]["id"].as_str().unwrap().to_string();
    let state_before = std::fs::read(mo.dir.path().join("state.json")).unwrap();
    let pending_before = std::fs::read(mo.dir.path().join("pending.json")).unwrap();

    for args in [
        vec!["--json", "open", id.as_str()],
        vec![
            "--json",
            "--data-dir",
            mo.dir.path().to_str().unwrap(),
            "open",
            id.as_str(),
        ],
    ] {
        let (ok, text) = mo.run(&args);
        assert!(!ok, "custom store unexpectedly opened: {text}");
        let error: serde_json::Value = serde_json::from_str(&text).expect("JSON error envelope");
        assert!(
            error["error"]
                .as_str()
                .is_some_and(|message| message.contains("registered Momentum Flatpak profile")),
            "unexpected custom-store error: {error}"
        );
    }

    assert_eq!(std::fs::read(mo.dir.path().join("state.json")).unwrap(), state_before);
    assert_eq!(
        std::fs::read(mo.dir.path().join("pending.json")).unwrap(),
        pending_before
    );
}

// Off Linux there is no desktop app to hand the task to. `open` must still resolve the
// task, then refuse through the same JSON envelope and leave the store untouched.
#[cfg(not(target_os = "linux"))]
#[test]
fn open_is_unavailable_off_linux_and_never_writes() {
    let mo = Mo::new();
    let added = mo.json(&["add", "Exact reveal target"]);
    let id = added[0]["id"].as_str().unwrap().to_string();
    let state_before = std::fs::read(mo.dir.path().join("state.json")).unwrap();
    let pending_before = std::fs::read(mo.dir.path().join("pending.json")).unwrap();

    for args in [
        vec!["--json", "open", &id[..8]],
        vec!["--json", "open", "REVEAL TARGET"],
        vec![
            "--json",
            "--data-dir",
            mo.dir.path().to_str().unwrap(),
            "open",
            id.as_str(),
        ],
    ] {
        let (ok, text) = mo.run(&args);
        assert!(!ok, "open unexpectedly succeeded without a desktop app: {text}");
        let error: serde_json::Value = serde_json::from_str(&text).expect("JSON error envelope");
        assert!(
            error["error"].as_str().is_some_and(|message| message.contains("Linux")),
            "unexpected off-Linux open error: {error}"
        );
    }

    assert_eq!(std::fs::read(mo.dir.path().join("state.json")).unwrap(), state_before);
    assert_eq!(
        std::fs::read(mo.dir.path().join("pending.json")).unwrap(),
        pending_before
    );
}

#[test]
fn open_lookup_errors_use_the_existing_json_error_envelope_without_mutating() {
    let mo = Mo::new();
    mo.ok(&["add", "Ambiguous alpha"]);
    mo.ok(&["add", "Ambiguous beta"]);
    let state_before = std::fs::read(mo.dir.path().join("state.json")).unwrap();
    let pending_before = std::fs::read(mo.dir.path().join("pending.json")).unwrap();

    for (needle, expected) in [("missing", "no task matches"), ("Ambiguous", "2 tasks match")] {
        let (ok, text) = mo.run(&["--json", "open", needle]);
        assert!(!ok, "invalid open request succeeded: {text}");
        let error: serde_json::Value = serde_json::from_str(&text).expect("JSON error envelope");
        assert!(error["error"].as_str().unwrap().contains(expected), "{error}");
    }

    assert_eq!(std::fs::read(mo.dir.path().join("state.json")).unwrap(), state_before);
    assert_eq!(
        std::fs::read(mo.dir.path().join("pending.json")).unwrap(),
        pending_before
    );
}

#[test]
fn open_rejects_archived_deleted_and_stale_ids_without_mutating() {
    let mo = Mo::new();
    let mut store = momentum_store::Store::load(mo.dir.path().into());
    let mut archived = momentum_model::Task::new("Archived target", momentum_model::INBOX_PROJECT_ID);
    archived.id = "archived-target-id".into();
    let mut deleted = momentum_model::Task::new("Deleted target", momentum_model::INBOX_PROJECT_ID);
    deleted.id = "deleted-target-id".into();
    store.dispatch(momentum_oplog::Action::AddTask {
        task: archived.clone(),
        bottom: true,
    });
    store.dispatch(momentum_oplog::Action::AddTask {
        task: deleted.clone(),
        bottom: true,
    });
    store.dispatch(momentum_oplog::Action::MoveToArchive {
        tasks: vec![archived],
        sub_tasks: vec![],
    });
    store.dispatch(momentum_oplog::Action::DeleteTask {
        task: deleted,
        sub_tasks: vec![],
    });
    let state_before = std::fs::read(mo.dir.path().join("state.json")).unwrap();
    let pending_before = std::fs::read(mo.dir.path().join("pending.json")).unwrap();

    for id in ["archived-target-id", "deleted-target-id", "stale-target-id"] {
        let (ok, text) = mo.run(&["--json", "open", id]);
        assert!(!ok, "{id} unexpectedly opened: {text}");
        let error: serde_json::Value = serde_json::from_str(&text).expect("JSON error envelope");
        assert!(error["error"].as_str().unwrap().contains("no task matches"), "{error}");
    }
    assert_eq!(std::fs::read(mo.dir.path().join("state.json")).unwrap(), state_before);
    assert_eq!(
        std::fs::read(mo.dir.path().join("pending.json")).unwrap(),
        pending_before
    );
}

#[test]
fn quoted_and_split_short_syntax_are_equivalent() {
    for args in [
        vec!["add", "Write docs #work 1h 30m"],
        vec!["add", "Write", "docs", "#work", "1h", "30m"],
    ] {
        let mo = Mo::new();
        let tasks = mo.json(&args);
        assert_eq!(tasks[0]["title"], "Write docs");
        assert_eq!(tasks[0]["timeEstimate"], 5_400_000.0);
        assert_eq!(mo.json(&["tags"])[0]["title"], "work");
    }
}

#[test]
fn invalid_dates_and_conflicting_schedule_flags_do_not_write() {
    for args in [
        vec!["add", "Invalid #new", "--due", "2026-02-30"],
        vec!["add", "Invalid", "--due", "2026-13-01"],
        vec!["add", "Invalid", "--due", "2026-1-1"],
        vec!["add", "Invalid", "--due", "2026-01-01-extra"],
        vec!["add", "Invalid", "--today", "--tomorrow"],
        vec!["add", "Invalid", "--morning", "--tonight"],
        vec!["add", "Invalid", "--due", "2026-01-01", "--today"],
        vec!["add", "   "],
        vec!["upcoming", "--days", "0"],
        vec!["upcoming", "--days", "9223372036854775807"],
    ] {
        let mo = Mo::new();
        assert!(!mo.run(&args).0, "accepted {args:?}");
        assert!(!mo.dir.path().join("state.json").exists(), "wrote invalid {args:?}");
    }
}

#[test]
fn mutations_and_config_emit_json() {
    let mo = Mo::new();
    let added = mo.json(&["add", "JSON task"]);
    let id = added[0]["id"].as_str().unwrap();
    for (command, done) in [("done", true), ("undone", false)] {
        let result = mo.json(&[command, id]);
        assert_eq!(result["task"]["isDone"], done);
        assert_eq!(result["task"]["id"], id);
    }
    assert_eq!(mo.json(&["plan", id])["task"]["dueDay"], momentum_model::today_str());
    assert_eq!(mo.json(&["rm", id])["task"]["id"], id);
    let config = mo.json(&["config", "--server", "https://example.invalid", "--user", "test"]);
    assert_eq!(config["server"], "https://example.invalid");
    assert_eq!(mo.json(&["config"])["user"], "test");
}

#[test]
fn upcoming_includes_scheduled_tasks_using_their_local_day() {
    use momentum_model::*;
    let mo = Mo::new();
    let mut store = momentum_store::Store::load(mo.dir.path().into());
    let mut timed = Task::new("Timed tomorrow", INBOX_PROJECT_ID);
    timed.due_with_time = local_ms(&day_str(day_number(&today_str()).unwrap() + 1), 12, 0);
    store.dispatch(momentum_oplog::Action::AddTask {
        task: timed,
        bottom: true,
    });
    assert_eq!(task_titles(&mo.json(&["upcoming"])), ["Timed tomorrow"]);
}

#[test]
fn imported_short_and_unicode_ids_print_and_resolve_safely() {
    let mo = Mo::new();
    let mut store = momentum_store::Store::load(mo.dir.path().into());
    for (id, title) in [("a", "Same one"), ("ééééé", "Same two"), ("AbC", "Mixed case")] {
        let mut task = momentum_model::Task::new(title, momentum_model::INBOX_PROJECT_ID);
        task.id = id.into();
        store.dispatch(momentum_oplog::Action::AddTask { task, bottom: true });
    }
    assert!(mo.ok(&["list"]).contains("Same one"));
    let (ok, error) = mo.run(&["done", "Same"]);
    assert!(!ok && error.contains("2 tasks match"), "{error}");
    mo.ok(&["done", "AbC"]);
    assert!(!mo.run(&["done", ""]).0);
}

#[test]
fn ambiguous_id_prefix_does_not_fall_back_to_a_matching_title() {
    let mo = Mo::new();
    let mut store = momentum_store::Store::load(mo.dir.path().into());
    for (id, title) in [("ab1", "ab"), ("ab2", "Other")] {
        let mut task = momentum_model::Task::new(title, momentum_model::INBOX_PROJECT_ID);
        task.id = id.into();
        store.dispatch(momentum_oplog::Action::AddTask { task, bottom: true });
    }
    assert!(!mo.run(&["done", "ab"]).0);
}

#[test]
fn config_show_does_not_create_or_rewrite_config() {
    let mo = Mo::new();
    mo.ok(&["config"]);
    assert!(!mo.dir.path().join("cli-config.json").exists());
}

#[test]
fn data_directory_environment_and_flag_precedence() {
    let shared = tempfile::tempdir().unwrap();
    let cli = tempfile::tempdir().unwrap();
    let explicit = tempfile::tempdir().unwrap();
    let run = |args: &[&str], mo_dir: Option<&Path>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_mo"));
        command
            .args(args)
            .env("HOME", shared.path())
            .env_remove("MO_DATA_DIR")
            .env("MOMENTUM_DATA_DIR", shared.path());
        if let Some(dir) = mo_dir {
            command.env("MO_DATA_DIR", dir);
        }
        let out = command.output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    };
    run(&["add", "Shared override"], None);
    assert!(shared.path().join("state.json").exists());
    run(&["add", "CLI override"], Some(cli.path()));
    assert!(cli.path().join("state.json").exists());
    run(
        &["--data-dir", explicit.path().to_str().unwrap(), "add", "Flag override"],
        Some(cli.path()),
    );
    assert!(explicit.path().join("state.json").exists());
}

#[cfg(unix)]
#[test]
fn live_engine_receives_one_tag_and_json_sync_acknowledgment() {
    use momentum_core::{ipc::CliDelegate, Engine};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    struct Delegate(AtomicUsize);
    impl CliDelegate for Delegate {
        fn store_changed(&self) {}
        fn sync_requested(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }
    let mo = Mo::new();
    let engine = Engine::open(mo.dir.path().to_string_lossy().into());
    let delegate = Arc::new(Delegate(AtomicUsize::new(0)));
    engine.clone().serve_cli(delegate.clone()).unwrap();
    let added = mo.json(&["add", "Live", "#fresh", "#fresh"]);
    assert_eq!(added[0]["tagIds"].as_array().unwrap().len(), 1);
    assert_eq!(mo.json(&["tags"]).as_array().unwrap().len(), 1);
    let output = mo.ok(&["add", "Also live", "#another"]);
    assert!(
        output.contains("#another"),
        "forwarded add must print the new tag: {output}"
    );
    assert_eq!(mo.json(&["sync"])["status"], "requested");
    assert_eq!(delegate.0.load(Ordering::SeqCst), 1);
    engine.stop_cli_server();
}

#[cfg(unix)]
#[allow(dead_code)]
#[path = "../../momentum-sync/src/mock_dav.rs"]
mod mock_dav;

#[cfg(unix)]
#[test]
fn direct_cli_write_and_live_cli_requests_sync_once() {
    use momentum_core::{ipc::CliDelegate, Engine, NextcloudSettings};
    use std::sync::{mpsc, Arc};
    use std::time::Duration;

    struct Delegate(mpsc::Sender<()>);
    impl CliDelegate for Delegate {
        fn store_changed(&self) {}
        fn sync_requested(&self) {
            self.0.send(()).unwrap();
        }
    }

    let mo = Mo::new();
    let path = mo.dir.path().to_string_lossy().into_owned();
    let engine = Engine::open(path.clone());
    let dav = mock_dav::MockDav::start();
    let settings = NextcloudSettings {
        optimized: false,
        server_url: dav.url.clone(),
        user_name: "u".into(),
        password: "p".into(),
        folder: "fixture".into(),
        compress: false,
        encryption_password: None,
    };

    // The sandboxed desktop variant has no CLI listener. Use the real mo process,
    // and skip watcher reload to exercise the engine's independent sync safeguard.
    let direct = mo.json(&["task", "create", "Added while no socket listens"]);
    let first_id = direct["item"]["id"].as_str().unwrap();
    assert!(engine.all_tasks().is_empty());
    assert_eq!(engine.sync_nextcloud(settings.clone()).unwrap().ops_uploaded, 1);

    // The ordinary desktop variant routes through the live owner instead.
    let (requested, received) = mpsc::channel();
    engine.clone().serve_cli(Arc::new(Delegate(requested))).unwrap();
    let routed = mo.json(&["task", "create", "Added through the active socket"]);
    let second_id = routed["item"]["id"].as_str().unwrap();
    assert_eq!(engine.pending_count(), 1);
    assert_eq!(mo.json(&["sync"])["status"], "requested");
    received.recv_timeout(Duration::from_secs(2)).unwrap();
    assert!(received.try_recv().is_err());
    assert_eq!(engine.sync_nextcloud(settings.clone()).unwrap().ops_uploaded, 1);
    assert_eq!(engine.sync_nextcloud(settings.clone()).unwrap().ops_uploaded, 0);

    let peer = Mo::new();
    let receiving = Engine::open(peer.dir.path().to_string_lossy().into_owned());
    assert!(receiving.sync_nextcloud(settings).unwrap().downloaded);
    let mut expected = vec![first_id.to_string(), second_id.to_string()];
    expected.sort();
    for actual in [engine.clone(), Engine::open(path), receiving] {
        let mut actual_ids: Vec<_> = actual.all_tasks().into_iter().map(|task| task.id).collect();
        actual_ids.sort();
        assert_eq!(actual_ids, expected);
        assert_eq!(actual.pending_count(), 0);
    }
    engine.stop_cli_server();
}

#[cfg(unix)]
#[test]
fn live_rejection_and_timeout_never_fall_back_to_direct_write() {
    use std::io::{BufRead, BufReader, Write};
    use std::os::unix::net::UnixListener;
    for (command, reply) in [
        ("add", Some("error: rejected\n")),
        ("sync", Some("error: rejected\n")),
        ("add", None),
    ] {
        let mo = Mo::new();
        let listener = UnixListener::bind(momentum_core::ipc::socket_path(mo.dir.path())).unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut line = String::new();
            BufReader::new(&stream).read_line(&mut line).unwrap();
            if let Some(reply) = reply {
                stream.write_all(reply.as_bytes()).unwrap();
            } else {
                std::thread::sleep(std::time::Duration::from_secs(6));
            }
        });
        let args = if command == "add" {
            vec!["add", "Do not write"]
        } else {
            vec!["sync"]
        };
        let (ok, output) = mo.run(&args);
        server.join().unwrap();
        assert!(!ok, "live app failure must fail: {output}");
        if reply.is_some() {
            assert!(output.contains("rejected"), "{output}");
        }
        assert!(!mo.dir.path().join("state.json").exists());
    }
}

#[test]
fn failed_persistence_exits_unsuccessfully() {
    let mo = Mo::new();
    // Force atomic state write to fail, even when tests run with elevated permissions.
    std::fs::create_dir(mo.dir.path().join("state.json.tmp")).unwrap();
    let (ok, output) = mo.run(&["add", "Cannot save"]);
    assert!(!ok, "save failure was reported as success: {output}");
    assert!(!mo.dir.path().join("pending.json").exists());
}

#[cfg(unix)]
#[test]
fn config_changes_notify_running_app_after_atomic_write() {
    use momentum_core::{ipc::CliDelegate, Engine};
    use std::sync::{Arc, Mutex};
    struct Delegate {
        dir: std::path::PathBuf,
        observed: Mutex<Vec<serde_json::Value>>,
    }
    impl CliDelegate for Delegate {
        fn store_changed(&self) {
            let config = serde_json::from_slice(&std::fs::read(self.dir.join("cli-config.json")).unwrap()).unwrap();
            self.observed.lock().unwrap().push(config);
        }
        fn sync_requested(&self) {}
    }
    let mo = Mo::new();
    let engine = Engine::open(mo.dir.path().to_string_lossy().into());
    let delegate = Arc::new(Delegate {
        dir: mo.dir.path().into(),
        observed: Mutex::new(vec![]),
    });
    engine.clone().serve_cli(delegate.clone()).unwrap();
    mo.json(&["config", "--server", "https://example.invalid"]);
    assert_eq!(
        delegate.observed.lock().unwrap()[0]["server"],
        "https://example.invalid"
    );
    mo.ok(&["config"]);
    assert_eq!(
        delegate.observed.lock().unwrap().len(),
        1,
        "read-only config must not notify"
    );
    engine.stop_cli_server();
}

#[test]
fn printed_ids_are_unique_prefixes_and_exact_ids_win() {
    let mo = Mo::new();
    let mut store = momentum_store::Store::load(mo.dir.path().into());
    for (id, title) in [("sameprefix-1", "First"), ("sameprefix-2", "Second"), ("same", "Exact")] {
        let mut task = momentum_model::Task::new(title, momentum_model::INBOX_PROJECT_ID);
        task.id = id.into();
        store.dispatch(momentum_oplog::Action::AddTask { task, bottom: true });
    }
    let printed = mo.ok(&["list"]);
    let ids: Vec<&str> = printed
        .lines()
        .map(|line| line.split_whitespace().nth(2).unwrap())
        .collect();
    assert_ne!(ids[0], ids[1], "printed IDs must distinguish tasks: {printed}");
    for id in ids {
        mo.ok(&["done", id]);
    }
    assert_eq!(mo.json(&["list"]), serde_json::json!([]));
}

#[cfg(unix)]
#[test]
fn live_engine_persistence_failure_is_not_acknowledged_or_retried() {
    use momentum_core::{ipc::CliDelegate, Engine};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    struct Delegate(AtomicUsize);
    impl CliDelegate for Delegate {
        fn store_changed(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
        fn sync_requested(&self) {}
    }
    let mo = Mo::new();
    let engine = Engine::open(mo.dir.path().to_string_lossy().into());
    let delegate = Arc::new(Delegate(AtomicUsize::new(0)));
    engine.clone().serve_cli(delegate.clone()).unwrap();
    mo.ok(&["add", "Saved first"]);
    assert_eq!(delegate.0.load(Ordering::SeqCst), 1);
    std::fs::create_dir(mo.dir.path().join("state.json.tmp")).unwrap();
    let (ok, output) = mo.run(&["--json", "add", "Failed save"]);
    assert!(!ok, "running engine must not acknowledge a failed save: {output}");
    let error: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert!(error["error"]
        .as_str()
        .is_some_and(|s| s.contains("could not persist CLI change")));
    assert_eq!(
        delegate.0.load(Ordering::SeqCst),
        1,
        "no success callback for failed persistence"
    );
    let store = momentum_store::Store::load(mo.dir.path().into());
    assert_eq!(store.state.task.ids.len(), 1, "failed task must not appear on disk");
    assert_eq!(store.pending.len(), 1);
    engine.with_store(|store| {
        assert_eq!(
            store.state.task.ids.len(),
            1,
            "failed operation must not be published in memory"
        );
        assert_eq!(
            store.pending.len(),
            1,
            "failure must not dispatch or retain an uncommitted operation"
        );
    });
    engine.stop_cli_server();
}

#[cfg(unix)]
#[test]
fn live_done_honors_auto_archive_and_undo_for_parent_and_children() {
    use momentum_core::{ipc::CliDelegate, Engine, Preferences};
    use momentum_model::{Task, INBOX_PROJECT_ID};
    use momentum_oplog::Action;
    use std::sync::Arc;
    struct Delegate;
    impl CliDelegate for Delegate {
        fn store_changed(&self) {}
        fn sync_requested(&self) {}
    }
    let mo = Mo::new();
    let engine = Engine::open(mo.dir.path().to_string_lossy().into());
    let parent = Task::new("Parent from CLI", INBOX_PROJECT_ID);
    let child = Task::new("Child", INBOX_PROJECT_ID);
    let parent_id = parent.id.clone();
    let child_id = child.id.clone();
    engine.dispatch(Action::AddTask {
        task: parent,
        bottom: true,
    });
    engine.dispatch(Action::AddSubTask {
        task: child,
        parent_id: parent_id.clone(),
    });
    engine.set_preferences(Preferences {
        auto_archive: true,
        ..Preferences::default()
    });
    engine.clone().serve_cli(Arc::new(Delegate)).unwrap();
    mo.json(&["done", &parent_id]);
    engine.with_store(|store| {
        assert!(!store.state.task.entities.contains_key(&parent_id));
        assert!(!store.state.task.entities.contains_key(&child_id));
    });
    assert!(engine.can_undo());
    assert!(engine.undo().changed);
    engine.with_store(|store| {
        assert!(!store.state.task.entities[&parent_id].is_done);
        assert!(!store.state.task.entities[&child_id].is_done);
        assert_eq!(
            store.state.task.entities[&parent_id].sub_task_ids,
            vec![child_id.clone()]
        );
    });
    // Reopening an existing completed task uses the shared undoable reopen path and
    // must keep the task live even with auto-archive enabled.
    engine.dispatch(Action::UpdateTask {
        id: parent_id.clone(),
        changes: [("isDone".into(), serde_json::json!(true))].into_iter().collect(),
    });
    mo.json(&["undone", &parent_id]);
    engine.with_store(|store| assert!(!store.state.task.entities[&parent_id].is_done));
    assert!(engine.undo().changed);
    engine.with_store(|store| assert!(store.state.task.entities[&parent_id].is_done));
    engine.stop_cli_server();
}

#[test]
fn sync_respects_selected_provider_without_falling_back_to_nextcloud() {
    let mo = Mo::new();
    for (method, expected) in [
        ("off", "turned off"),
        ("libresync", "Open Momentum"),
        ("unknown", "Unknown sync method"),
    ] {
        std::fs::write(
            mo.dir.path().join("cli-config.json"),
            format!(r#"{{"method":"{method}"}}"#),
        )
        .unwrap();
        let (ok, text) = mo.run(&["sync"]);
        assert!(!ok);
        assert!(text.contains(expected), "{text}");
    }
}

#[test]
fn unreadable_recovery_record_returns_a_normal_json_error_and_preserves_data() {
    let mo = Mo::new();
    mo.ok(&["add", "Keep me"]);
    let before = std::fs::read(mo.dir.path().join("state.json")).unwrap();
    std::fs::create_dir(mo.dir.path().join(".momentum-transaction")).unwrap();
    std::fs::write(mo.dir.path().join(".momentum-transaction/manifest.json"), b"{}").unwrap();
    let (ok, output) = mo.run(&["--json", "list"]);
    assert!(!ok);
    let error: serde_json::Value = serde_json::from_str(&output).expect("structured CLI error, not a panic");
    assert!(error["error"].is_string());
    assert_eq!(std::fs::read(mo.dir.path().join("state.json")).unwrap(), before);
}

#[test]
fn notes_round_trip_and_only_change_the_notes_field() {
    let mo = Mo::new();
    let added = mo.json(&["add", "Prepare", "--notes", "original", "--due", "2030-01-02"]);
    let id = added[0]["id"].as_str().unwrap();
    let before = mo.json(&["list"]);
    assert_eq!(mo.ok(&["notes", "show", id]), "original");
    let path = mo.dir.path().join("notes.txt");
    let notes = "  Gespräch\n\nFin 📎\n";
    std::fs::write(&path, notes).unwrap();
    let source = path.to_str().unwrap();
    assert_eq!(mo.json(&["notes", "set", id, "--file", source])["status"], "changed");
    assert_eq!(mo.json(&["notes", "set", id, "--file", source])["status"], "unchanged");
    assert_eq!(mo.ok(&["notes", "show", id]), notes);
    let updated = mo.json(&["list"]);
    let mut expected = before[0].clone();
    expected["notes"] = notes.into();
    expected["modified"] = updated[0]["modified"].clone();
    assert_eq!(updated[0], expected);
    assert_eq!(mo.json(&["notes", "clear", id])["status"], "changed");
    assert!(mo.json(&["notes", "show", id])["notes"].is_null());
    assert_eq!(mo.json(&["notes", "clear", id])["status"], "unchanged");
    let store = momentum_store::Store::load(mo.dir.path().into());
    assert_eq!(store.pending.len(), 3);
}

#[cfg(unix)]
#[test]
fn notes_use_the_running_desktop_engine_and_read_back_its_changes() {
    use momentum_core::{ipc::CliDelegate, Engine};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    #[derive(Default)]
    struct Delegate(AtomicUsize);
    impl CliDelegate for Delegate {
        fn store_changed(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
        fn sync_requested(&self) {}
    }

    let mo = Mo::new();
    let added = mo.json(&["add", "Live", "--notes", "before"]);
    let id = added[0]["id"].as_str().unwrap();
    let engine = Engine::open(mo.dir.path().to_string_lossy().into());
    let delegate = Arc::new(Delegate::default());
    engine.clone().serve_cli(delegate.clone()).unwrap();
    assert_eq!(
        mo.json(&["notes", "set", id, "--text", "over the socket"])["status"],
        "changed"
    );
    assert_eq!(engine.task_detail(id.into()).unwrap().notes, "over the socket");
    assert_eq!(delegate.0.load(Ordering::SeqCst), 1);
    let mut draft = momentum_core::TaskDraft {
        title: "Live".into(),
        project_id: String::new(),
        due_day: None,
        time: None,
        reminder_minutes_before: None,
        estimate_ms: 0.0,
        notes: String::new(),
        tag_ids: vec![],
        new_tags: vec![],
    };
    draft.notes = "in the desktop engine".into();
    assert!(engine.save_task(id.into(), draft).changed);
    assert_eq!(mo.ok(&["notes", "show", id]), "in the desktop engine");
    let conflict = momentum_core::ipc::forward_notes(
        mo.dir.path(),
        &momentum_core::ipc::NotesRequest {
            selector: id.into(),
            change: momentum_core::ipc::NotesChange::Edit {
                previous: Some("over the socket".into()),
                notes: Some("stale editor contents".into()),
            },
        },
    );
    assert!(conflict.unwrap_err().contains("notes changed while editing"));
    assert_eq!(mo.ok(&["notes", "show", id]), "in the desktop engine");
    engine.stop_cli_server();
    assert_eq!(mo.json(&["notes", "clear", id])["status"], "changed");
    assert_eq!(momentum_store::Store::load(mo.dir.path().into()).pending.len(), 4);
}

#[test]
fn notes_read_stdin_validate_input_and_reach_completed_tasks() {
    use std::io::Write;
    use std::process::Stdio;

    let mo = Mo::new();
    let added = mo.json(&["add", "Prepare complete"]);
    let id = added[0]["id"].as_str().unwrap();
    mo.ok(&["done", id]);
    let mut process = Command::new(env!("CARGO_BIN_EXE_mo"))
        .args(["notes", "set", "prepare COMPLETE", "--stdin"])
        .env("MO_DATA_DIR", mo.dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    process
        .stdin
        .take()
        .unwrap()
        .write_all("Second line\nGrüße\n".as_bytes())
        .unwrap();
    let output = process.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(mo.ok(&["notes", "show", id]), "Second line\nGrüße\n");
    let pending = mo.dir.path().join("pending.json");
    let before = std::fs::read(&pending).unwrap();
    let invalid_path = mo.dir.path().join("invalid.txt");
    std::fs::write(&invalid_path, [0xff]).unwrap();
    for args in [
        vec!["notes", "set", id],
        vec!["notes", "set", id, "--text", "replace", "--stdin"],
        vec!["notes", "set", id, "--text", ""],
        vec!["notes", "set", id, "--file", invalid_path.to_str().unwrap()],
        vec!["notes", "clear", "missing"],
        vec!["notes", "edit", id],
    ] {
        assert!(!mo.run(&args).0, "{args:?}");
    }
    assert_eq!(std::fs::read(pending).unwrap(), before);
}

#[test]
fn notes_handle_subtasks_ambiguity_and_read_only_archives() {
    use momentum_core::Engine;

    let mo = Mo::new();
    let engine = Engine::open(mo.dir.path().to_string_lossy().into_owned());
    engine.add_task_for_today("Parent".into());
    let parent = engine.last_added_id().unwrap();
    engine.add_subtask(parent.clone(), "Parent follow-up".into());
    let child = engine.task_detail(parent.clone()).unwrap().sub_tasks[0].id.clone();
    assert!(!mo.run(&["notes", "clear", "parent"]).0);
    assert_eq!(
        mo.json(&["notes", "set", &child, "--text", "Child line"])["task_id"],
        child
    );
    assert!(engine.reload_from_disk());
    engine.set_done(parent, true);
    engine.archive_done();
    assert_eq!(mo.ok(&["notes", "show", &child]), "Child line");
    assert!(mo.json(&["notes", "show", &child])["archived"].as_bool().unwrap());
    let before = mo.state();
    let (success, output) = mo.run(&["notes", "clear", &child]);
    assert!(!success);
    assert!(output.contains("read-only"));
    assert_eq!(mo.state(), before);
}

#[cfg(unix)]
#[test]
fn notes_never_replay_an_unacknowledged_live_write() {
    use momentum_core::ipc::socket_path;
    use std::io::BufRead;
    use std::os::unix::net::UnixListener;

    let mo = Mo::new();
    mo.ok(&["add", "Document", "--notes", "original"]);
    let before = mo.state();
    let listener = UnixListener::bind(socket_path(mo.dir.path())).unwrap();
    let server = std::thread::spawn(move || {
        let (stream, _) = listener.accept().unwrap();
        let mut line = String::new();
        std::io::BufReader::new(stream).read_line(&mut line).unwrap();
        assert!(line.contains("notes_v1"));
        // Deliberately disconnect before acknowledgement.
    });
    let (success, output) = mo.run(&["notes", "set", "Document", "--text", "unsafe replay"]);
    assert!(!success);
    assert!(output.contains("without acknowledging"));
    server.join().unwrap();
    assert_eq!(mo.state(), before);
}

fn organization_crud(mo: &Mo) {
    let project = mo.json(&["project", "create", "Studio", "--color", "#123456"]);
    assert_eq!(project["status"], "created");
    let project_id = project["item"]["id"].as_str().unwrap();
    assert_eq!(
        mo.json(&["project", "show", "studio"])["item"]["theme"]["primary"],
        "#123456"
    );
    assert_eq!(
        mo.json(&["project", "update", project_id, "--title", "Studio Team"])["status"],
        "changed"
    );
    let tag = mo.json(&["tag", "create", "review", "--color", "#aabbcc"]);
    let tag_id = tag["item"]["id"].as_str().unwrap();
    assert_eq!(mo.json(&["tag", "list"])[0]["id"], tag_id);
    assert_eq!(
        mo.json(&["tag", "update", tag_id, "--title", "ready", "--color", "#abcdef"])["status"],
        "changed"
    );
    assert_eq!(mo.json(&["tag", "show", "ready"])["item"]["color"], "#abcdef");

    let created = mo.json(&[
        "task",
        "create",
        "Draft outline",
        "--project",
        "Studio Team",
        "--tag",
        "ready",
        "--notes",
        "Keep",
        "--due",
        "2030-03-01",
        "--at",
        "14:30",
        "--remind-before",
        "15",
        "--estimate",
        "1h 30m",
    ]);
    let task_id = created["item"]["id"].as_str().unwrap();
    assert_eq!(created["item"]["projectId"], project_id);
    assert_eq!(created["item"]["tagIds"][0], tag_id);
    assert_eq!(created["item"]["timeEstimate"], 5_400_000.0);

    let child = mo.json(&["subtask", "create", task_id, "Review draft", "--tag", "ready"]);
    let child_id = child["item"]["id"].as_str().unwrap();
    assert_eq!(mo.json(&["subtask", "list", task_id])[0]["parentId"], task_id);
    assert_eq!(
        mo.json(&[
            "subtask",
            "update",
            child_id,
            "--title",
            "Read draft",
            "--notes",
            "Child notes"
        ])["item"]["title"],
        "Read draft"
    );
    assert_eq!(mo.json(&["subtask", "show", child_id])["item"]["notes"], "Child notes");
    assert!(!mo.run(&["task", "update", child_id, "--title", "wrong kind"]).0);
    assert!(!mo.run(&["subtask", "create", child_id, "Grandchild"]).0);

    let initial = mo.json(&["task", "show", task_id]);
    assert!(
        !mo.run(&["task", "update", task_id, "--title", "Discard", "--tag", "missing"])
            .0
    );
    assert_eq!(mo.json(&["task", "show", task_id]), initial);
    let moved = mo.json(&[
        "task",
        "update",
        task_id,
        "--project",
        "Inbox",
        "--title",
        "Publish outline",
    ]);
    assert_eq!(mo.json(&["task", "show", task_id])["item"]["notes"], "Keep");
    assert_eq!(moved["item"]["dueWithTime"], initial["item"]["dueWithTime"]);
    assert_eq!(moved["item"]["remindAt"], initial["item"]["remindAt"]);
    assert_eq!(
        mo.json(&["subtask", "show", child_id])["item"]["projectId"],
        "INBOX_PROJECT"
    );
    assert_eq!(
        mo.json(&["task", "update", task_id, "--clear-schedule", "--clear-estimate"])["item"]["timeEstimate"],
        0.0
    );
    assert!(mo.json(&["task", "show", task_id])["item"]["dueWithTime"].is_null());
    assert_eq!(
        mo.json(&["task", "update", task_id, "--title", "Publish outline"])["status"],
        "unchanged"
    );
    assert_eq!(mo.json(&["task", "list"])[0]["id"], task_id);

    assert_eq!(mo.json(&["tag", "delete", tag_id])["status"], "deleted");
    assert_eq!(
        mo.json(&["task", "show", task_id])["item"]["tagIds"],
        serde_json::json!([])
    );
    assert_eq!(mo.json(&["subtask", "delete", child_id])["status"], "deleted");
    assert_eq!(mo.json(&["subtask", "list", task_id]), serde_json::json!([]));

    let to_delete = mo.json(&["task", "create", "Temporary", "--project", project_id]);
    let to_delete_id = to_delete["item"]["id"].as_str().unwrap();
    assert!(!mo.run(&["project", "delete", project_id]).0);
    assert!(mo.run(&["task", "show", to_delete_id]).0);
    assert!(!mo.run(&["project", "delete", "Inbox", "--yes"]).0);
    assert_eq!(
        mo.json(&["project", "delete", project_id, "--yes"])["status"],
        "deleted"
    );
    assert!(!mo.run(&["task", "show", to_delete_id]).0);
    assert_eq!(mo.json(&["task", "delete", task_id])["status"], "deleted");
    assert_eq!(mo.json(&["task", "list"]), serde_json::json!([]));
}

#[test]
fn crud_round_trip_on_standalone_store() {
    organization_crud(&Mo::new());
}

#[cfg(unix)]
#[test]
fn crud_round_trip_on_running_engine() {
    use momentum_core::{ipc::CliDelegate, Engine};
    use std::sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    };
    #[derive(Default)]
    struct Delegate(AtomicUsize);
    impl CliDelegate for Delegate {
        fn store_changed(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
        fn sync_requested(&self) {}
    }
    let mo = Mo::new();
    let engine = Engine::open(mo.dir.path().to_string_lossy().into_owned());
    let delegate = Arc::new(Delegate::default());
    engine.clone().serve_cli(delegate.clone()).unwrap();
    organization_crud(&mo);
    assert_eq!(delegate.0.load(Ordering::SeqCst), 14);
    assert!(engine.all_tasks().is_empty());
    engine.stop_cli_server();
}

#[test]
fn crud_help_explains_each_resource_and_operation() {
    let mo = Mo::new();
    for resource in ["task", "subtask", "project", "tag"] {
        let help = mo.ok(&[resource, "--help"]);
        assert!(help.contains("Examples"));
        for command in ["create", "list", "show", "update", "delete"] {
            let help = mo.ok(&[resource, command, "--help"]);
            assert!(help.contains("Examples"));
            assert!(help.contains(&format!("mo {resource} {command}")));
        }
    }
    let task_help = mo.ok(&["task", "--help"]);
    assert!(task_help.contains("--repeat-every-days 15"));
    let create_help = mo.ok(&["task", "create", "--help"]);
    assert!(create_help.contains("Requires --due"));
    assert!(create_help.contains("conflicts with --at and --remind-before"));
    let show_help = mo.ok(&["task", "show", "--help"]);
    assert!(show_help.contains("repeat schedule"));
    assert!(!mo.dir.path().join("state.json").exists());
}

#[test]
fn crud_updates_schedule_and_tags_without_touching_other_fields() {
    let mo = Mo::new();
    let red = mo.json(&["tag", "create", "red"]);
    let blue = mo.json(&["tag", "create", "blue"]);
    let task = mo.json(&[
        "task",
        "create",
        "Timed task",
        "--due",
        "2030-02-28",
        "--at",
        "14:30",
        "--remind-before",
        "15",
        "--tag",
        "red",
        "--notes",
        "Private",
    ]);
    let id = task["item"]["id"].as_str().unwrap();
    let next = mo.json(&[
        "task",
        "update",
        id,
        "--due",
        "2030-03-01",
        "--remove-tag",
        "red",
        "--tag",
        "blue",
    ]);
    assert_eq!(next["item"]["tagIds"], serde_json::json!([blue["item"]["id"]]));
    assert_eq!(
        next["item"]["dueWithTime"].as_u64().unwrap() - next["item"]["remindAt"].as_u64().unwrap(),
        900_000
    );
    assert_eq!(mo.json(&["task", "show", id])["item"]["notes"], "Private");
    let old_tag_id = red["item"]["id"].as_str().unwrap();
    assert_eq!(
        mo.json(&["tag", "show", old_tag_id])["item"]["taskIds"],
        serde_json::json!([])
    );
    let list = mo.json(&["task", "list", "--tag", "blue"]);
    assert_eq!(list[0]["id"], id);
    assert!(list[0].get("notes").is_none());
    let cleared = mo.json(&["task", "update", id, "--clear-time", "--clear-tags"]);
    assert_eq!(cleared["item"]["dueDay"], "2030-03-01");
    assert!(cleared["item"]["dueWithTime"].is_null());
    assert!(cleared["item"]["remindAt"].is_null());
    assert!(!mo.run(&["task", "update", id, "--remind-before", "15"]).0);
    let before = mo.state();
    assert!(!mo.run(&["task", "create", "Bad date", "--due", "2030-02-30"]).0);
    assert_eq!(mo.state(), before);
}

#[cfg(unix)]
#[test]
fn crud_live_completion_honors_auto_archive_and_project_delete_keeps_other_projects() {
    use momentum_core::{ipc::CliDelegate, Engine};
    struct Delegate;
    impl CliDelegate for Delegate {
        fn store_changed(&self) {}
        fn sync_requested(&self) {}
    }
    let mo = Mo::new();
    let engine = Engine::open(mo.dir.path().to_string_lossy().into_owned());
    engine.set_preferences(momentum_core::Preferences {
        auto_archive: true,
        ..Default::default()
    });
    engine.clone().serve_cli(std::sync::Arc::new(Delegate)).unwrap();
    mo.ok(&["project", "create", "Retired"]);
    let task = mo.json(&["task", "create", "Archive me", "--project", "Retired"]);
    let id = task["item"]["id"].as_str().unwrap();
    let child = mo.json(&["subtask", "create", id, "Archive child"]);
    let child_id = child["item"]["id"].as_str().unwrap();
    assert_eq!(mo.json(&["task", "update", id, "--done"])["item"]["isDone"], true);
    assert_eq!(mo.json(&["task", "list", "--archived"])[0]["id"], id);
    assert_eq!(mo.json(&["subtask", "show", child_id])["item"]["parentId"], id);
    assert!(!mo.run(&["task", "update", id, "--undone"]).0);
    mo.ok(&["task", "create", "Keep in Inbox"]);
    mo.ok(&["project", "delete", "Retired", "--yes"]);
    assert_eq!(mo.json(&["task", "list", "--archived"]), serde_json::json!([]));
    assert_eq!(mo.json(&["task", "list"])[0]["title"], "Keep in Inbox");
    engine.stop_cli_server();
}

#[test]
fn crud_id_prefixes_cannot_fall_through_to_a_different_task_title() {
    use momentum_model::{Task, INBOX_PROJECT_ID};
    use momentum_oplog::Action;

    let mo = Mo::new();
    let mut store = momentum_store::Store::load(mo.dir.path().into());
    for (id, title) in [
        ("archived-123", "An archived task"),
        ("current-456", "archived-1 live draft"),
        ("parent-123", "Parent"),
    ] {
        let mut task = Task::new(title, INBOX_PROJECT_ID);
        task.id = id.into();
        store.dispatch(Action::AddTask { task, bottom: true });
    }
    let mut child = Task::new("parent-1 child", INBOX_PROJECT_ID);
    child.id = "child-456".into();
    store.dispatch(Action::AddSubTask {
        task: child,
        parent_id: "parent-123".into(),
    });
    let engine = momentum_core::Engine::open(mo.dir.path().to_string_lossy().into_owned());
    assert!(engine.set_done("archived-123".into(), true).changed);
    assert!(engine.archive_done().changed);
    let before = mo.state();
    assert!(!mo.run(&["task", "delete", "archived-1"]).0);
    assert!(!mo.run(&["subtask", "delete", "parent-1"]).0);
    assert_eq!(mo.state(), before);
}

#[cfg(unix)]
#[test]
fn crud_live_delete_leaves_a_native_undo_that_restores_the_subtask() {
    let mo = Mo::new();
    mo.ok(&["tag", "create", "review"]);
    let parent = mo.json(&["task", "create", "Parent"]);
    let parent = parent["item"]["id"].as_str().unwrap();
    let child = mo.json(&["subtask", "create", parent, "Child", "--tag", "review"]);
    let child = child["item"]["id"].as_str().unwrap();
    let engine = momentum_core::Engine::open(mo.dir.path().to_string_lossy().into_owned());
    engine.clone().serve_cli(std::sync::Arc::new(CrudTestDelegate)).unwrap();

    mo.ok(&["subtask", "delete", child]);
    assert!(engine.undo().changed);
    let children = mo.json(&["subtask", "list", parent]);
    assert_eq!(children[0]["id"], child);
    assert_eq!(
        mo.json(&["tag", "show", "review"])["item"]["taskIds"],
        serde_json::json!([child])
    );
    assert_eq!(
        mo.json(&["project", "show", "Inbox"])["item"]["taskIds"],
        serde_json::json!([parent])
    );
    engine.stop_cli_server();
}

#[cfg(unix)]
#[test]
fn crud_owner_adopts_the_commit_made_before_its_socket_started() {
    let mo = Mo::new();
    mo.ok(&["task", "create", "Existing"]);
    let engine = momentum_core::Engine::open(mo.dir.path().to_string_lossy().into_owned());
    // A standalone write can finish after the app opened its engine and before
    // the app registers its file monitor and begins serving commands.
    mo.ok(&["project", "create", "Startup change"]);
    engine.clone().serve_cli(std::sync::Arc::new(CrudTestDelegate)).unwrap();
    assert_eq!(
        mo.json(&["project", "show", "Startup change"])["item"]["title"],
        "Startup change"
    );
    mo.ok(&["project", "update", "Startup change", "--title", "Live change"]);
    assert_eq!(
        mo.json(&["project", "show", "Live change"])["item"]["title"],
        "Live change"
    );
    engine.stop_cli_server();
}

#[cfg(unix)]
struct CrudTestDelegate;

#[cfg(unix)]
impl momentum_core::ipc::CliDelegate for CrudTestDelegate {
    fn store_changed(&self) {}
    fn sync_requested(&self) {}
}

#[test]
fn crud_create_uses_native_tag_order_and_one_sync_action_per_task() {
    let mo = Mo::new();
    mo.ok(&["tag", "create", "review"]);
    let first = mo.json(&["task", "create", "First", "--tag", "review"]);
    let second = mo.json(&["task", "create", "Second", "--tag", "review"]);
    assert_eq!(
        mo.json(&["tag", "show", "review"])["item"]["taskIds"],
        serde_json::json!([second["item"]["id"], first["item"]["id"]])
    );
    let store = momentum_store::Store::load(mo.dir.path().into());
    assert_eq!(store.pending.len(), 3);
    mo.ok(&["tag", "create", "Today follow-up"]);
    assert!(!mo.run(&["tag", "delete", momentum_model::TODAY_TAG_ID]).0);
    assert!(mo.run(&["tag", "show", "Today follow-up"]).0);
}

#[cfg(unix)]
#[test]
fn crud_live_mutations_do_not_echo_large_imported_data() {
    let mo = Mo::new();
    let mut store = momentum_store::Store::load(mo.dir.path().into());
    let mut task = momentum_model::Task::new("Imported", momentum_model::INBOX_PROJECT_ID);
    task.extra
        .insert("upstreamBlob".into(), "x".repeat(16 * 1024 * 1024).into());
    let id = task.id.clone();
    store.state.task.insert(&id, task);
    store.save().unwrap();
    let engine = momentum_core::Engine::open(mo.dir.path().to_string_lossy().into_owned());
    engine.clone().serve_cli(std::sync::Arc::new(CrudTestDelegate)).unwrap();
    let updated = mo.json(&["task", "update", &id, "--title", "Renamed"]);
    assert_eq!(updated["status"], "changed");
    assert_eq!(updated["item"]["title"], "Renamed");
    assert!(updated["item"].get("upstreamBlob").is_none());
    assert_eq!(engine.task_title(id).as_deref(), Some("Renamed"));
    engine.stop_cli_server();
}

fn create_daily_repeat(mo: &Mo) -> String {
    let project = mo.json(&["project", "create", "Studio"]);
    let tag = mo.json(&["tag", "create", "review"]);
    let result = mo.json(&[
        "task",
        "create",
        "Review access",
        "--project",
        "Studio",
        "--tag",
        "review",
        "--due",
        "2037-01-05",
        "--repeat-every-days",
        "15",
    ]);
    assert_eq!(result["status"], "created");
    let id = result["item"]["id"].as_str().unwrap();
    let shown = mo.json(&["task", "show", id]);
    let item = &shown["item"];
    assert_eq!(item["dueDay"], "2037-01-05");
    assert_eq!(item["projectId"], project["item"]["id"]);
    assert_eq!(item["tagIds"], serde_json::json!([tag["item"]["id"]]));
    assert_eq!(shown["repeat"]["cycle"], "DAILY");
    assert_eq!(shown["repeat"]["every"], 15);
    assert_eq!(shown["repeat"]["startDate"], "2037-01-05");
    assert_eq!(shown["repeat"]["paused"], false);

    let store = momentum_store::Store::load(mo.dir.path().into());
    let cfg_id = item["repeatCfgId"].as_str().unwrap();
    let cfg = &store.state.task_repeat_cfg.entities[cfg_id];
    assert_eq!(
        cfg.newest_due_day("2037-01-05"),
        None,
        "first occurrence already exists"
    );
    assert_eq!(cfg.newest_due_day("2037-01-19"), None);
    assert_eq!(cfg.newest_due_day("2037-01-20").as_deref(), Some("2037-01-20"));
    let next = cfg.task_for_day("2037-01-20", momentum_model::INBOX_PROJECT_ID, 0);
    assert_eq!(next.title, "Review access");
    assert_eq!(next.project_id, project["item"]["id"].as_str().unwrap());
    assert_eq!(next.tag_ids, [tag["item"]["id"].as_str().unwrap()]);
    id.into()
}

#[test]
fn daily_repeat_standalone() {
    create_daily_repeat(&Mo::new());
}

#[cfg(unix)]
#[test]
fn daily_repeat_live_owner() {
    use std::sync::Arc;
    let mo = Mo::new();
    let engine = momentum_core::Engine::open(mo.dir.path().to_string_lossy().into_owned());
    engine.clone().serve_cli(Arc::new(CrudTestDelegate)).unwrap();
    let id = create_daily_repeat(&mo);
    let draft = engine.repeat_draft(id).expect("native repeat draft");
    assert!(draft.existing);
    assert_eq!(draft.cycle, momentum_core::RepeatCycle::Daily);
    assert_eq!(draft.every, 15);
    assert_eq!(draft.start_date.as_deref(), Some("2037-01-05"));
    engine.stop_cli_server();
}

#[test]
fn daily_repeat_rejects_invalid_options_without_creating_a_task() {
    let mo = Mo::new();
    for (options, error) in [
        (&["--repeat-every-days", "15"][..], "--due"),
        (&["--repeat-every-days", "0", "--due", "2037-01-05"][..], "non-zero"),
        (&["--repeat-every-days", "15", "--due", "2037-02-30"][..], "valid date"),
        (
            &["--repeat-every-days", "15", "--due", "2037-01-05", "--at", "09:00"][..],
            "cannot be used",
        ),
    ] {
        let args = [["task", "create", "Bad repeat"].as_slice(), options].concat();
        let (ok, output) = mo.run(&args);
        assert!(!ok && output.contains(error), "{args:?}: {output}");
    }
    assert_eq!(mo.json(&["task", "list"]), serde_json::json!([]));
}
