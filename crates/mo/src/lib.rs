// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! `mo`: Momentum from the terminal, on Linux and macOS.
//!
//! Reads the same data as the app. When the desktop app is running, changes are
//! handed to its local socket (or Linux D-Bus); otherwise `mo` applies
//! them to the store directly. Notes can also be read through the live app.
mod crud;
mod notes;

use clap::{Parser, Subcommand};
use momentum_model::*;
use momentum_oplog::Action;
use momentum_store::Store;
use serde::{Deserialize, Serialize};
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "mo",
    version,
    about = "Manage Momentum tasks on Linux and macOS",
    long_about = "Manage Momentum tasks on Linux and macOS. Local task commands work with the desktop app running or closed. Use --data-dir to try commands in a separate profile.",
    after_help = r##"Examples
  mo add "Call the bank #admin 15m" --today
  mo list "#admin"
  mo search "call" "bank" --json
  mo task update "Call the bank" --estimate 20m
  mo notes set "Call the bank" --file agenda.md
  mo notes show "Call the bank"
  mo --data-dir ./scratch-store add "Try Momentum"

Use 'mo help COMMAND' or 'mo COMMAND --help' for command details.
Use 'mo notes set --help' for note input and pipeline examples."##
)]
struct Cli {
    /// Print machine-readable JSON instead of the human-readable result
    #[arg(long, global = true)]
    json: bool,
    /// Select a Momentum data directory
    #[arg(
        long,
        global = true,
        env = "MO_DATA_DIR",
        value_name = "DIR",
        long_help = "Select a Momentum data directory. Precedence is --data-dir, MO_DATA_DIR, MOMENTUM_DATA_DIR, then the platform default. Point the app and CLI at the same directory to share a profile."
    )]
    data_dir: Option<PathBuf>,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Add a task with optional tags, estimate, schedule and notes
    #[command(
        long_about = "Add a task. Words starting with # become tags, and estimates use h or m, for example 1h 30m. Quote the title when it includes #. Supply at most one scheduling option.",
        after_help = r##"Examples
  mo add "Call the bank #admin 15m" --today
  mo add "Prepare slides #work 1h 30m" --project Work --tomorrow
  mo add "Renew registration" --due 2030-02-28 --notes "Bring proof of insurance"
  mo add "Review agenda" --morning
  mo add "Take out recycling" --tonight"##
    )]
    Add {
        /// Task title with optional #tags and estimate
        title: Vec<String>,
        /// Name of an existing project
        #[arg(short, long, value_name = "NAME")]
        project: Option<String>,
        /// Schedule for today
        #[arg(long, conflicts_with_all = ["tonight", "morning", "tomorrow", "due"])]
        today: bool,
        /// Schedule for today with the Evening tag
        #[arg(long, conflicts_with_all = ["morning", "tomorrow", "due"])]
        tonight: bool,
        /// Schedule for today with the Morning tag
        #[arg(long, conflicts_with_all = ["tomorrow", "due"])]
        morning: bool,
        /// Schedule for tomorrow
        #[arg(long, conflicts_with = "due")]
        tomorrow: bool,
        /// Schedule for this local calendar date
        #[arg(long, value_name = "YYYY-MM-DD", value_parser = valid_day)]
        due: Option<String>,
        /// Attach initial note text
        #[arg(short, long, value_name = "TEXT")]
        notes: Option<String>,
    },
    /// List tasks due today
    #[command(after_help = "Examples\n  mo today\n  mo today --json")]
    Today,
    /// List today's tasks tagged Morning
    #[command(after_help = "Examples\n  mo add 'Review agenda' --morning\n  mo morning")]
    Morning,
    /// List today's tasks tagged Evening
    #[command(after_help = "Examples\n  mo add 'Take out recycling' --tonight\n  mo tonight")]
    Tonight,
    /// List open top-level tasks scheduled after today
    #[command(after_help = "Examples\n  mo upcoming\n  mo upcoming --days 14 --json")]
    Upcoming {
        /// Number of local calendar days to look ahead, starting tomorrow
        #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(i64).range(1..=36500))]
        days: i64,
    },
    /// List open top-level tasks or tasks in a named project or tag
    #[command(after_help = "Examples\n  mo list\n  mo list 'Home Projects'\n  mo list '#admin' --json")]
    List {
        /// Project name or a tag name prefixed with #
        filter: Option<String>,
    },
    /// Find tasks by title, notes, tag or project
    #[command(
        long_about = "Search current tasks case-insensitively. Each query argument must occur somewhere in the title, notes, tag names or project name. Quote words to search for them as a phrase.",
        after_help = "Examples\n  mo search bank admin\n  mo search 'proof of insurance' --json"
    )]
    Search {
        /// Search terms or quoted phrases
        query: Vec<String>,
    },
    /// Mark a task complete
    #[command(after_help = "Examples\n  mo done 'Call the bank'\n  mo done 01a0835a --json")]
    Done {
        /// Exact ID, unique ID prefix or unique title fragment
        task: String,
    },
    /// Reopen a completed task in the current store
    #[command(after_help = "Examples\n  mo undone 'Call the bank'\n  mo undone 01a0835a --json")]
    Undone {
        /// Exact ID, unique ID prefix or unique title fragment
        task: String,
    },
    /// Plan a task for today
    #[command(after_help = "Examples\n  mo plan 'Prepare slides'\n  mo plan 01a0835a --json")]
    Plan {
        /// Exact ID, unique ID prefix or unique title fragment
        task: String,
    },
    /// Read, replace, edit or clear a task's notes
    #[command(
        long_about = "Manage notes on current tasks, completed tasks and subtasks. Archived notes are available to read. Select a task by exact ID, unique case-sensitive ID prefix, or unique case-insensitive title fragment. Use 'mo notes COMMAND --help' for details.",
        after_help = "Examples\n  mo notes show 'Call the bank'\n  mo notes set 'Call the bank' --text 'Ask about the fee'\n  mo notes edit 'Call the bank'\n  mo notes clear 'Call the bank'"
    )]
    Notes {
        #[command(subcommand)]
        command: notes::Command,
    },
    /// Create, list, show, update or delete top-level tasks
    #[command(
        after_help = "Examples\n  mo task create 'Draft outline' --due 2030-03-01\n  mo task create 'Review access' --due 2030-03-01 --repeat-every-days 15\n  mo task update 'Draft outline' --done"
    )]
    Task {
        #[command(subcommand)]
        command: crud::TaskCommand,
    },
    /// Create, list, show, update or delete subtasks
    #[command(
        after_help = "Examples\n  mo subtask create 'Draft outline' 'Check sources'\n  mo subtask list 'Draft outline'"
    )]
    Subtask {
        #[command(subcommand)]
        command: crud::SubtaskCommand,
    },
    /// Create, list, show, update or delete projects
    #[command(
        after_help = "Examples\n  mo project create Studio --color '#287a56'\n  mo project update Studio --title 'Studio Team'"
    )]
    Project {
        #[command(subcommand)]
        command: crud::ProjectCommand,
    },
    /// Create, list, show, update or delete tags
    #[command(after_help = "Examples\n  mo tag create review --color '#2266aa'\n  mo tag show review --json")]
    Tag {
        #[command(subcommand)]
        command: crud::TagCommand,
    },
    /// Open a task in the Linux Momentum desktop app
    #[command(
        long_about = "Reveal a current task in the matching Linux Flatpak app. This requires a registered stable or Devel profile. On macOS, use the Momentum Open Task Shortcut.",
        after_help = "Examples\n  mo open 'Call the bank'\n  mo open 01a0835a --json"
    )]
    Open {
        /// Exact ID, unique ID prefix or unique title fragment
        task: String,
    },
    /// Delete a current task and its subtasks
    #[command(
        long_about = "Delete a current task and its subtasks without a confirmation prompt. Use the exact ID from a listing when titles are similar.",
        after_help = "Examples\n  mo search 'Old draft' --json\n  mo rm 01a0835a"
    )]
    Rm {
        /// Exact ID, unique ID prefix or unique title fragment
        task: String,
    },
    /// List projects in the current profile
    #[command(after_help = "Examples\n  mo projects\n  mo projects --json")]
    Projects,
    /// List tags in the current profile
    #[command(after_help = "Examples\n  mo tags\n  mo tags --json")]
    Tags,
    /// Request sync with the selected provider
    #[command(
        long_about = "Request sync from a running Momentum app. With the app closed, a configured Nextcloud connection can sync directly. LibreSync needs the running app. In JSON, requested acknowledges a live request and synced reports a finished exchange.",
        after_help = "Examples\n  mo sync\n  mo sync --json\n\nLegacy Nextcloud repair with Momentum closed\n  mo sync --replace-remote"
    )]
    Sync {
        /// Replace a damaged legacy Nextcloud copy with this computer's tasks
        #[arg(
            long,
            long_help = "Replace a damaged legacy Nextcloud copy with this computer's tasks. Close Momentum first. The old copy is kept as sync-data.json.damaged. This is unavailable for optimized connections."
        )]
        replace_remote: bool,
    },
    /// Show or set Nextcloud connection settings
    #[command(
        long_about = "Show or set non-secret Nextcloud connection settings. Password options prompt interactively and save to the system keychain. The selected sync provider is set in Momentum Settings.",
        after_help = "Examples\n  mo config --json\n  mo config --server https://cloud.example.com --user alex --folder momentum --password\n  mo config --encryption-password"
    )]
    Config {
        /// Nextcloud server URL
        #[arg(long, value_name = "URL")]
        server: Option<String>,
        /// Nextcloud account name
        #[arg(long, value_name = "NAME")]
        user: Option<String>,
        /// Remote data folder
        #[arg(long, value_name = "DIR")]
        folder: Option<String>,
        /// Prompt for the Nextcloud app password
        #[arg(long)]
        password: bool,
        /// Prompt for the end-to-end encryption password
        #[arg(long)]
        encryption_password: bool,
    },
}

/// Desktop boundary used by `mo open`. Implementations must return success only after
/// the application accepted the non-mutating request.
pub trait OpenActivator {
    fn open_task(&self, data_dir: &Path, task_id: &str) -> Result<(), String>;
}

struct DesktopOpenActivator;

#[cfg(target_os = "linux")]
pub struct DbusOpenActivator {
    connection: zbus::blocking::Connection,
    app_id: &'static str,
}

#[cfg(target_os = "linux")]
impl DbusOpenActivator {
    pub fn new(connection: zbus::blocking::Connection, data_dir: &Path) -> Result<Self, String> {
        Ok(Self {
            connection,
            app_id: app_id_for_data_dir(data_dir)?,
        })
    }

    fn has_owner(&self) -> Result<bool, String> {
        let reply = self
            .connection
            .call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "NameHasOwner",
                &(self.app_id,),
            )
            .map_err(|error| format!("could not query Momentum activation state: {error}"))?;
        reply
            .body()
            .deserialize::<bool>()
            .map_err(|error| format!("Momentum returned a malformed activation-state reply: {error}"))
    }

    fn activate_action(&self, task_id: &str) -> Result<(), String> {
        use std::collections::HashMap;
        use zbus::zvariant::Value;

        let path = format!("/{}", self.app_id.replace('.', "/"));
        let params: Vec<Value> = vec![Value::from(task_id)];
        let platform: HashMap<String, Value> = HashMap::new();
        let reply = self
            .connection
            .call_method(
                Some(self.app_id),
                path.as_str(),
                Some("org.gtk.Actions"),
                "Activate",
                &("open-task", params, platform),
            )
            .map_err(|error| format!("Momentum rejected the open request: {error}"))?;
        reply
            .body()
            .deserialize::<()>()
            .map_err(|error| format!("Momentum returned a malformed open acknowledgement: {error}"))
    }
}

#[cfg(target_os = "linux")]
impl OpenActivator for DbusOpenActivator {
    fn open_task(&self, data_dir: &Path, task_id: &str) -> Result<(), String> {
        use std::collections::HashMap;
        use zbus::zvariant::Value;

        if app_id_for_data_dir(data_dir)? != self.app_id {
            return Err("Momentum activation profile does not match the requested store".into());
        }
        if self.has_owner()? {
            return self.activate_action(task_id);
        }

        let platform: HashMap<String, Value> = HashMap::new();
        let path = format!("/{}", self.app_id.replace('.', "/"));
        let reply = self
            .connection
            .call_method(
                Some(self.app_id),
                path.as_str(),
                Some("org.freedesktop.Application"),
                "Activate",
                &(platform,),
            )
            .map_err(|error| format!("could not open Momentum: {error}"))?;
        reply
            .body()
            .deserialize::<()>()
            .map_err(|error| format!("Momentum returned a malformed activation acknowledgement: {error}"))?;
        if !self.has_owner()? {
            return Err("Momentum disappeared during activation".into());
        }
        self.activate_action(task_id)
    }
}

#[cfg(target_os = "linux")]
impl OpenActivator for DesktopOpenActivator {
    fn open_task(&self, data_dir: &Path, task_id: &str) -> Result<(), String> {
        app_id_for_data_dir(data_dir)?;
        let connection = linux_session_connection().map_err(|error| format!("could not open Momentum: {error}"))?;
        DbusOpenActivator::new(connection, data_dir)?.open_task(data_dir, task_id)
    }
}

#[cfg(not(target_os = "linux"))]
impl OpenActivator for DesktopOpenActivator {
    fn open_task(&self, _data_dir: &Path, _task_id: &str) -> Result<(), String> {
        Err("opening a task is available through the Linux desktop app".into())
    }
}

#[derive(Default, Serialize, Deserialize)]
struct CliConfig {
    method: Option<String>,
    server: Option<String>,
    user: Option<String>,
    folder: Option<String>,
    #[serde(default)]
    compress: bool,
    #[serde(default)]
    optimized: bool,
}

#[cfg(target_os = "linux")]
const APP_IDS: [&str; 2] = ["io.github.dan_hart.Momentum", "io.github.dan_hart.Momentum.Devel"];

#[cfg(target_os = "linux")]
const DBUS_METHOD_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

#[cfg(target_os = "linux")]
fn dbus_method_timeout() -> std::time::Duration {
    #[cfg(debug_assertions)]
    if let Some(milliseconds) = std::env::var_os("MO_TEST_DBUS_METHOD_TIMEOUT_MS")
        .and_then(|value| value.to_str()?.parse::<u64>().ok())
        .filter(|value| *value > 0)
    {
        return std::time::Duration::from_millis(milliseconds);
    }
    DBUS_METHOD_TIMEOUT
}

#[cfg(target_os = "linux")]
fn app_id_for_data_dir(data_dir: &Path) -> Result<&'static str, String> {
    let home = dirs::home_dir().unwrap_or_default();
    APP_IDS
        .into_iter()
        .find(|id| data_dir == home.join(".var/app").join(id).join("data/momentum"))
        .ok_or_else(|| {
            "cannot open a task from this data directory: it is not a registered Momentum Flatpak profile".into()
        })
}

#[cfg(target_os = "linux")]
fn linux_session_connection() -> zbus::Result<zbus::blocking::Connection> {
    zbus::blocking::connection::Builder::session()?
        .method_timeout(dbus_method_timeout())
        .build()
}

fn execute_checked<R, T>(
    dir: &Path,
    request: R,
    forward: impl Fn(&Path, &R) -> Result<Option<T>, String>,
    local: impl FnOnce(&momentum_core::Engine, R) -> Result<T, String>,
) -> Result<T, String> {
    if let Some(reply) = forward(dir, &request)? {
        return Ok(reply);
    }
    check_legacy_owner(dir)?;
    let path = dir.to_str().ok_or("Momentum data directory is not valid UTF-8")?;
    let engine = momentum_core::Engine::open_checked(path.into()).map_err(|error| error.to_string())?;
    // The app may have bound its socket while we opened the profile. An owner
    // starting after this probe still shares the store's commit check.
    if let Some(reply) = forward(dir, &request)? {
        return Ok(reply);
    }
    local(&engine, request)
}

#[cfg(target_os = "linux")]
fn check_legacy_owner(dir: &Path) -> Result<(), String> {
    let app = app_id_for_data_dir(dir)
        .ok()
        .or_else(|| (dir == default_data_dir()).then_some(APP_IDS[0]));
    let Some(app) = app else {
        return Ok(());
    };
    let Ok(connection) = linux_session_connection() else {
        return Ok(());
    };
    let has_owner: bool = connection
        .call_method(
            Some("org.freedesktop.DBus"),
            "/org/freedesktop/DBus",
            Some("org.freedesktop.DBus"),
            "NameHasOwner",
            &(app,),
        )
        .and_then(|message| message.body().deserialize())
        .map_err(|error| format!("could not check the Momentum desktop owner: {error}"))?;
    if has_owner {
        return Err(
            "running Momentum has no command socket; wait for startup, update it, or close it and retry".into(),
        );
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn check_legacy_owner(_dir: &Path) -> Result<(), String> {
    Ok(())
}

fn data_dir(explicit: Option<PathBuf>) -> PathBuf {
    if let Some(d) = explicit {
        return d;
    }
    if let Some(d) = std::env::var_os("MOMENTUM_DATA_DIR").filter(|d| !d.is_empty()) {
        return PathBuf::from(d);
    }
    default_data_dir()
}

fn default_data_dir() -> PathBuf {
    let home = dirs::home_dir().unwrap_or_default();
    #[cfg(target_os = "linux")]
    for id in APP_IDS {
        let p = home.join(".var/app").join(id).join("data/momentum");
        if p.join("state.json").exists() {
            return p;
        }
    }
    dirs::data_dir().unwrap_or(home).join("momentum")
}

/// Nextcloud settings: `cli-config.json` first, then the Flatpak app's GSettings keyfile.
fn load_config(dir: &PathBuf) -> CliConfig {
    #[allow(unused_mut)] // Linux fills missing settings from the app's keyfile.
    let mut cfg: CliConfig = std::fs::read(dir.join("cli-config.json"))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default();
    preserve_existing_implicit_folder(&mut cfg);
    #[cfg(target_os = "linux")]
    if dir == &default_data_dir() {
        let home = dirs::home_dir().unwrap_or_default();
        for id in APP_IDS {
            let keyfile = home.join(".var/app").join(id).join("config/glib-2.0/settings/keyfile");
            if let Ok(text) = std::fs::read_to_string(keyfile) {
                merge_linux_settings(&mut cfg, &text);
                if cfg.server.is_some() {
                    break;
                }
            }
        }
    }
    cfg
}

/// Older saved connections inherited this folder without serializing it. Resolve
/// that inheritance before using Momentum's default for newly configured connections.
fn preserve_existing_implicit_folder(cfg: &mut CliConfig) {
    if cfg.folder.is_none()
        && cfg.server.as_deref().is_some_and(|value| !value.is_empty())
        && cfg.user.as_deref().is_some_and(|value| !value.is_empty())
    {
        cfg.folder = Some("super-productivity".into());
    }
}

/// Connection fields may come from `mo config`, but the native app owns which
/// service is allowed to run. Read that choice even when cached server fields exist.
#[cfg(any(target_os = "linux", test))]
fn merge_linux_settings(cfg: &mut CliConfig, text: &str) {
    let get = |key: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(&format!("{key}=")))
            .map(|value| value.trim().trim_matches('\'').to_string())
    };
    let method = get("sync-method").filter(|value| !value.is_empty());
    cfg.method = Some(method.unwrap_or_else(|| {
        if get("p2p-enabled").as_deref() == Some("true") {
            "libresync"
        } else if get("sync-enabled").as_deref() == Some("true") {
            "nextcloud"
        } else {
            "off"
        }
        .into()
    }));
    if cfg.server.is_none() {
        cfg.compress = get("compress").as_deref() == Some("true");
    }
    cfg.server = cfg.server.take().or_else(|| get("nextcloud-server"));
    cfg.user = cfg.user.take().or_else(|| get("nextcloud-user"));
    cfg.folder = cfg.folder.take().or_else(|| get("nextcloud-folder"));
    if cfg.folder.is_none() && get("nextcloud-folder-default-pinned").as_deref() == Some("true") {
        cfg.folder = Some("momentum".into());
    }
    preserve_existing_implicit_folder(cfg);
}

fn secret(purpose: &str) -> Option<String> {
    keyring::Entry::new("momentum", purpose).ok()?.get_password().ok()
}

/// Hand a payload to a running app: the data directory's socket first (any platform,
/// see `momentum_core::ipc`), then D-Bus on Linux for the case the socket is not up yet.
/// Ok(false) means no running app answered, so the caller writes the store itself.
/// Whether the desktop app currently answers on its CLI socket, without sending it
/// any request. A stale socket file from a crashed app counts as not running.
#[cfg(unix)]
fn app_is_running(dir: &Path) -> bool {
    std::os::unix::net::UnixStream::connect(momentum_core::ipc::socket_path(dir)).is_ok()
}
#[cfg(not(unix))]
fn app_is_running(_dir: &Path) -> bool {
    false
}

fn forward(dir: &Path, payload: &str) -> Result<bool, String> {
    if momentum_core::ipc::forward(dir, payload)? {
        return Ok(true);
    }
    // A separate profile must never send actions to the default app on D-Bus.
    if dir == default_data_dir() {
        forward_dbus(payload)
    } else {
        Ok(false)
    }
}

/// Hand an action to the running desktop app over D-Bus (Linux). Ok(false) = app not running.
#[cfg(target_os = "linux")]
fn forward_dbus(payload: &str) -> Result<bool, String> {
    use zbus::zvariant::Value;
    let Ok(conn) = linux_session_connection() else {
        return Ok(false);
    };
    for id in APP_IDS {
        let path = format!("/{}", id.replace('.', "/"));
        let has_owner: bool = conn
            .call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "NameHasOwner",
                &(id,),
            )
            .ok()
            .and_then(|m| m.body().deserialize().ok())
            .unwrap_or(false);
        if !has_owner {
            continue;
        }
        let params: Vec<Value> = vec![Value::from(payload)];
        let platform: std::collections::HashMap<String, Value> = Default::default();
        conn.call_method(
            Some(id),
            path.as_str(),
            Some("org.gtk.Actions"),
            "Activate",
            &("cli", params, platform),
        )
        .map_err(|e| e.to_string())?;
        return Ok(true);
    }
    Ok(false)
}
#[cfg(not(target_os = "linux"))]
fn forward_dbus(_payload: &str) -> Result<bool, String> {
    Ok(false)
}

fn apply(store: &mut Store, dir: &Path, action: Action) -> Result<(), String> {
    let payload = serde_json::to_string(&action).map_err(|e| e.to_string())?;
    // No running app (CI, a headless box, the app not started) means write it ourselves.
    if forward(dir, &payload)? {
        // D-Bus activation can be asynchronous; apply only to this process's snapshot.
        // Never queue or persist the action a second time.
        momentum_oplog::apply(&mut store.state, &action);
        return Ok(());
    }
    // A previous action may have been forwarded before the app exited. Refresh its
    // persisted metadata so an offline continuation retains that action and its op.
    *store = Store::try_load(dir.to_path_buf()).map_err(|e| e.to_string())?;
    momentum_oplog::apply(&mut store.state, &action);
    let op = action.to_op(&store.meta.client_id, &mut store.meta.vector_clock);
    store.pending.push(momentum_store::Pending { op, action });
    store.save().map_err(|e| e.to_string())
}

/// A task by id prefix or unique title fragment. Open tasks only, unless `done_ok`
/// (undone and rm must be able to reach completed tasks).
fn find_task<'a>(store: &'a Store, needle: &str, done_ok: bool) -> Result<&'a Task, String> {
    if needle.trim().is_empty() {
        return Err("a task id or title fragment is required".into());
    }
    if let Some(task) = store.state.task.entities.get(needle) {
        return Ok(task);
    }
    // Imported IDs are case-sensitive opaque strings, not necessarily UUIDs.
    let by_id: Vec<&Task> = store.state.task.iter().filter(|t| t.id.starts_with(needle)).collect();
    if !by_id.is_empty() {
        return unique_task(by_id, needle);
    }
    let n = needle.to_lowercase();
    unique_task(
        store
            .state
            .task
            .iter()
            .filter(|t| (done_ok || !t.is_done) && t.title.to_lowercase().contains(&n))
            .collect(),
        needle,
    )
}

fn unique_task<'a>(tasks: Vec<&'a Task>, needle: &str) -> Result<&'a Task, String> {
    match tasks.len() {
        1 => Ok(tasks[0]),
        0 => Err(format!("no task matches “{needle}”")),
        _ => Err(format!(
            "{} tasks match “{needle}”; use a longer id prefix:\n{}",
            tasks.len(),
            tasks
                .iter()
                .map(|t| format!("  {}  {}", t.id, t.title))
                .collect::<Vec<_>>()
                .join("\n")
        )),
    }
}

fn short_id(store: &Store, id: &str) -> String {
    let mut length = 8.min(id.chars().count());
    loop {
        let prefix: String = id.chars().take(length).collect();
        if prefix == id || !store.state.task.iter().any(|t| t.id != id && t.id.starts_with(&prefix)) {
            return prefix;
        }
        length += 1;
    }
}

fn valid_day(day: &str) -> Result<String, String> {
    momentum_core::crud::validate_day(day)
        .map(|()| day.to_owned())
        .map_err(|error| error.to_string())
}

fn print_change(out: &mut dyn Write, store: &Store, task: &Task, status: &str, label: &str, json: bool) {
    if json {
        let current = store.state.task.entities.get(&task.id).unwrap_or(task);
        writeln!(out, "{}", serde_json::json!({"status": status, "task": current})).unwrap();
    } else {
        writeln!(out, "{label}: {}", task.title).unwrap();
    }
}

fn fmt_ms(ms: f64) -> String {
    let m = (ms / 60000.0).round() as u64;
    if m >= 60 {
        format!("{}h{:02}", m / 60, m % 60)
    } else {
        format!("{m}m")
    }
}

fn print_tasks(out: &mut dyn Write, store: &Store, tasks: &[&Task], json: bool) {
    if json {
        writeln!(out, "{}", serde_json::to_string_pretty(tasks).unwrap()).unwrap();
        return;
    }
    if tasks.is_empty() {
        writeln!(out, "Nothing here.").unwrap();
        return;
    }
    let today = today_str();
    for t in tasks {
        let mut bits = vec![];
        if let Some(p) = store.state.project.entities.get(&t.project_id) {
            bits.push(p.title.clone());
        }
        if t.time_estimate > 0.0 {
            bits.push(format!("~{}", fmt_ms(t.time_estimate)));
        }
        if let Some(d) = t.plan_day() {
            let mut when = if d == today { "today".to_string() } else { d };
            if let Some(ms) = t.due_with_time {
                let (h, m) = time_of_ms(ms);
                when = format!("{when} {h:02}:{m:02}");
            }
            bits.push(when);
        }
        for g in t.tag_ids.iter().filter_map(|i| store.state.tag.entities.get(i)) {
            bits.push(format!("#{}", g.title));
        }
        let indent = if t.parent_id.is_some() { "    " } else { "" };
        writeln!(
            out,
            "[{}] {}  {}{}{}",
            if t.is_done { "x" } else { " " },
            short_id(store, &t.id),
            indent,
            t.title,
            if bits.is_empty() {
                String::new()
            } else {
                format!("  · {}", bits.join(" · "))
            }
        )
        .unwrap();
    }
}

pub fn run(args: impl IntoIterator<Item = OsString>) -> i32 {
    run_with(
        args,
        &DesktopOpenActivator,
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    )
}

/// Reusable CLI runner. Tests inject the desktop activation boundary and byte sinks;
/// production uses [`run`] with the native activator and process streams.
pub fn run_with<I, T>(args: I, open_activator: &dyn OpenActivator, out: &mut dyn Write, err: &mut dyn Write) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<OsString> + Clone,
{
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            if error.use_stderr() {
                write!(err, "{error}").ok();
            } else {
                write!(out, "{error}").ok();
            }
            return error.exit_code();
        }
    };
    let dir = data_dir(cli.data_dir.clone());
    let json = cli.json;
    let result: Result<(), String> = (|| {
        let command = match cli.cmd {
            Cmd::Notes { command } => return notes::run(command, &dir, json, out),
            Cmd::Task { command } => return crud::run(command.into(), &dir, json, out),
            Cmd::Subtask { command } => return crud::run(command.into(), &dir, json, out),
            Cmd::Project { command } => return crud::run(command.into(), &dir, json, out),
            Cmd::Tag { command } => return crud::run(command.into(), &dir, json, out),
            command => command,
        };
        let mut store = Store::try_load(dir.clone()).map_err(|e| e.to_string())?;
        match command {
            Cmd::Notes { .. } | Cmd::Task { .. } | Cmd::Subtask { .. } | Cmd::Project { .. } | Cmd::Tag { .. } => {
                unreachable!()
            }
            Cmd::Add {
                title,
                project,
                today,
                tonight,
                morning,
                tomorrow,
                due,
                notes,
            } => {
                let parsed = momentum_core::text::parse_quick_add(&title.join(" "));
                let mut tags = parsed.tags;
                if parsed.title.is_empty() {
                    return Err("a title is required".into());
                }
                let project_id = match &project {
                    Some(name) => store
                        .state
                        .project
                        .iter()
                        .find(|p| p.title.eq_ignore_ascii_case(name))
                        .map(|p| p.id.clone())
                        .ok_or_else(|| format!("no project named “{name}”"))?,
                    None => store
                        .state
                        .project
                        .ids
                        .first()
                        .cloned()
                        .unwrap_or(INBOX_PROJECT_ID.into()),
                };
                if tonight {
                    tags.push("Evening".into());
                }
                if morning {
                    tags.push("Morning".into());
                }
                let mut task = Task::new(&parsed.title, &project_id);
                task.time_estimate = parsed.estimate_ms;
                task.notes = notes;
                task.due_day = if today || tonight || morning {
                    Some(today_str())
                } else if tomorrow {
                    Some(day_str(day_number(&today_str()).unwrap_or(0) + 1))
                } else {
                    due
                };
                for name in tags {
                    let existing = store
                        .state
                        .tag
                        .iter()
                        .find(|g| g.title.eq_ignore_ascii_case(&name))
                        .map(|g| g.id.clone());
                    let id = match existing {
                        Some(id) => id,
                        None => {
                            let tag = Tag::new(&name);
                            let id = tag.id.clone();
                            apply(&mut store, &dir, Action::AddTag { tag })?;
                            id
                        }
                    };
                    if !task.tag_ids.contains(&id) {
                        task.tag_ids.push(id);
                    }
                }
                let shown = task.clone();
                apply(&mut store, &dir, Action::AddTask { task, bottom: true })?;
                print_tasks(out, &store, &[&shown], json);
            }
            Cmd::Today => {
                let ids = store.state.today_ids();
                let tasks: Vec<&Task> = ids.iter().filter_map(|i| store.state.task.entities.get(i)).collect();
                print_tasks(out, &store, &tasks, json);
            }
            Cmd::Tonight | Cmd::Morning => {
                let want = if matches!(command, Cmd::Morning) {
                    "morning"
                } else {
                    "evening"
                };
                let evening = store
                    .state
                    .tag
                    .iter()
                    .find(|t| t.title.eq_ignore_ascii_case(want))
                    .map(|t| t.id.clone());
                let ids = store.state.today_ids();
                let tasks: Vec<&Task> = ids
                    .iter()
                    .filter_map(|i| store.state.task.entities.get(i))
                    .filter(|t| evening.as_ref().is_some_and(|e| t.tag_ids.contains(e)))
                    .collect();
                print_tasks(out, &store, &tasks, json);
            }
            Cmd::Upcoming { days } => {
                let today_n = day_number(&today_str()).unwrap_or(0);
                let mut tasks: Vec<&Task> = store
                    .state
                    .task
                    .iter()
                    .filter(|t| !t.is_done && t.parent_id.is_none())
                    .filter(|t| {
                        t.plan_day()
                            .as_deref()
                            .and_then(day_number)
                            .is_some_and(|d| d > today_n && d <= today_n + days)
                    })
                    .collect();
                tasks.sort_by_key(|t| (t.plan_day(), t.due_with_time));
                print_tasks(out, &store, &tasks, json);
            }
            Cmd::List { filter } => {
                let tasks: Vec<&Task> = match filter.as_deref() {
                    Some(f) if f.starts_with('#') => {
                        let g = store
                            .state
                            .tag
                            .iter()
                            .find(|g| g.title.eq_ignore_ascii_case(&f[1..]))
                            .ok_or_else(|| format!("no tag {f}"))?;
                        g.task_ids
                            .iter()
                            .filter_map(|i| store.state.task.entities.get(i))
                            .collect()
                    }
                    Some(name) => {
                        let p = store
                            .state
                            .project
                            .iter()
                            .find(|p| p.title.eq_ignore_ascii_case(name))
                            .ok_or_else(|| format!("no project named “{name}”"))?;
                        p.task_ids
                            .iter()
                            .filter_map(|i| store.state.task.entities.get(i))
                            .collect()
                    }
                    None => store
                        .state
                        .task
                        .iter()
                        .filter(|t| !t.is_done && t.parent_id.is_none())
                        .collect(),
                };
                print_tasks(out, &store, &tasks, json);
            }
            Cmd::Search { query } => {
                let q: Vec<String> = query.iter().map(|w| w.to_lowercase()).collect();
                let tasks: Vec<&Task> = store
                    .state
                    .task
                    .iter()
                    .filter(|t| {
                        let mut hay = t.title.to_lowercase();
                        if let Some(n) = &t.notes {
                            hay.push('\n');
                            hay.push_str(&n.to_lowercase());
                        }
                        for g in t.tag_ids.iter().filter_map(|i| store.state.tag.entities.get(i)) {
                            hay.push('\n');
                            hay.push_str(&g.title.to_lowercase());
                        }
                        if let Some(p) = store.state.project.entities.get(&t.project_id) {
                            hay.push('\n');
                            hay.push_str(&p.title.to_lowercase());
                        }
                        q.iter().all(|w| hay.contains(w.as_str()))
                    })
                    .collect();
                print_tasks(out, &store, &tasks, json);
            }
            Cmd::Done { task } => {
                let t = find_task(&store, &task, false)?.clone();
                apply(
                    &mut store,
                    &dir,
                    Action::UpdateTask {
                        id: t.id.clone(),
                        changes: [("isDone".to_string(), serde_json::json!(true))].into_iter().collect(),
                    },
                )?;
                print_change(out, &store, &t, "done", "Done", json);
            }
            Cmd::Undone { task } => {
                let t = find_task(&store, &task, true)?.clone();
                apply(
                    &mut store,
                    &dir,
                    Action::UpdateTask {
                        id: t.id.clone(),
                        changes: [("isDone".to_string(), serde_json::json!(false))].into_iter().collect(),
                    },
                )?;
                print_change(out, &store, &t, "undone", "Not done", json);
            }
            Cmd::Plan { task } => {
                let t = find_task(&store, &task, false)?.clone();
                apply(
                    &mut store,
                    &dir,
                    Action::PlanForToday {
                        task_ids: vec![t.id.clone()],
                        today: today_str(),
                    },
                )?;
                print_change(out, &store, &t, "planned", "Planned for today", json);
            }
            Cmd::Open { task } => {
                let t = find_task(&store, &task, false)?.clone();
                open_activator.open_task(&dir, &t.id)?;
                if json {
                    writeln!(out, "{}", serde_json::json!({"status":"requested", "task":t})).unwrap();
                } else {
                    writeln!(out, "Requested: {}", t.title).unwrap();
                }
            }
            Cmd::Rm { task } => {
                let t = find_task(&store, &task, true)?.clone();
                let subs: Vec<Task> = t
                    .sub_task_ids
                    .iter()
                    .filter_map(|i| store.state.task.entities.get(i).cloned())
                    .collect();
                apply(
                    &mut store,
                    &dir,
                    Action::DeleteTask {
                        task: t.clone(),
                        sub_tasks: subs,
                    },
                )?;
                print_change(out, &store, &t, "deleted", "Deleted", json);
            }
            Cmd::Projects => {
                if json {
                    let v: Vec<&momentum_model::Project> =
                        store.state.project.iter().filter(|p| !p.is_archived).collect();
                    writeln!(out, "{}", serde_json::to_string_pretty(&v).unwrap()).unwrap();
                    return Ok(());
                }
                for p in store.state.project.iter().filter(|p| !p.is_archived) {
                    let open = p
                        .task_ids
                        .iter()
                        .filter_map(|i| store.state.task.entities.get(i))
                        .filter(|t| !t.is_done)
                        .count();
                    writeln!(out, "{:<28} {open} open", p.title).unwrap();
                }
            }
            Cmd::Tags => {
                if json {
                    let v: Vec<&momentum_model::Tag> =
                        store.state.tag.iter().filter(|g| g.id != TODAY_TAG_ID).collect();
                    writeln!(out, "{}", serde_json::to_string_pretty(&v).unwrap()).unwrap();
                    return Ok(());
                }
                for g in store.state.tag.iter().filter(|g| g.id != TODAY_TAG_ID) {
                    writeln!(out, "#{:<27} {} tasks", g.title, g.task_ids.len()).unwrap();
                }
            }
            Cmd::Sync { replace_remote } => {
                let c = load_config(&dir);
                match c.method.as_deref() {
                    Some("off") => return Err("Sync is turned off. Select a sync method in Momentum Settings.".into()),
                    None | Some("nextcloud") | Some("libresync") => {}
                    Some(_) => return Err("Unknown sync method. Select a sync method in Momentum Settings.".into()),
                }
                if replace_remote && app_is_running(&dir) {
                    return Err(
                        "Quit Momentum first: replacing the server copy needs exclusive access to the data.".into(),
                    );
                }
                if !replace_remote && forward(&dir, "\"sync\"")? {
                    if json {
                        writeln!(out, "{}", serde_json::json!({"status": "requested"})).unwrap();
                    } else {
                        writeln!(out, "Sync requested from the running app.").unwrap();
                    }
                    return Ok(());
                }
                if c.method.as_deref() == Some("libresync") {
                    return Err("Open Momentum to sync with LibreSync.".into());
                }
                let cfg = momentum_sync::NextcloudCfg {
                    server_url: c.server.clone().ok_or(
                        "no server configured; run `mo config --server URL --user NAME --folder DIR --password`",
                    )?,
                    user_name: c.user.clone().unwrap_or_default(),
                    password: secret("nextcloud").ok_or("no app password stored; run `mo config --password`")?,
                    folder: c.folder.clone().unwrap_or_else(|| "momentum".into()),
                    compress: c.compress,
                    encrypt_key: secret("encryption"),
                };
                let upgraded =
                    momentum_sync::optimized::require_optimized(&cfg, store.dir()).map_err(|e| e.to_string())?;
                if upgraded && !c.optimized {
                    return Err("This connection requires optimized sync; reconnect through Momentum.".into());
                }
                if c.optimized && replace_remote {
                    return Err("Legacy server replacement is unavailable for optimized connections.".into());
                }
                let r = if c.optimized {
                    momentum_sync::optimized::pin_optimized(&cfg, store.dir()).map_err(|e| e.to_string())?;
                    let r = momentum_sync::optimized::exchange_guarded(
                        &cfg,
                        &mut store,
                        momentum_sync::DEFAULT_EXCHANGE_TIMEOUT,
                        || true,
                    )
                    .map_err(|e| e.to_string())?;
                    store.save().map_err(|e| e.to_string())?;
                    r
                } else if replace_remote {
                    let r = momentum_sync::replace_remote(
                        &cfg,
                        &mut store,
                        momentum_sync::DEFAULT_EXCHANGE_TIMEOUT,
                        || true,
                    )
                    .map_err(|e| e.to_string())?;
                    store.save().map_err(|e| e.to_string())?;
                    r
                } else {
                    momentum_sync::sync(&cfg, &mut store).map_err(|e| e.to_string())?
                };
                if json {
                    writeln!(
                        out,
                        "{}",
                        serde_json::json!({"status": "synced", "downloaded": r.downloaded, "ops_uploaded": r.ops_uploaded})
                    )
                    .unwrap();
                } else {
                    writeln!(
                        out,
                        "Synced (downloaded: {}, uploaded: {} op{}).",
                        r.downloaded,
                        r.ops_uploaded,
                        if r.ops_uploaded == 1 { "" } else { "s" }
                    )
                    .unwrap();
                }
            }
            Cmd::Config {
                server,
                user,
                folder,
                password,
                encryption_password,
            } => {
                let settings_changed = server.is_some() || user.is_some() || folder.is_some();
                let mut c = load_config(&dir);
                if let Some(s) = server {
                    c.server = Some(s);
                }
                if let Some(u) = user {
                    c.user = Some(u);
                }
                if let Some(f) = folder {
                    c.folder = Some(f);
                }
                if settings_changed {
                    c.folder.get_or_insert_with(|| "momentum".into());
                    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                    let temporary = dir.join("cli-config.json.tmp");
                    std::fs::write(&temporary, serde_json::to_vec_pretty(&c).unwrap()).map_err(|e| e.to_string())?;
                    std::fs::rename(temporary, dir.join("cli-config.json")).map_err(|e| e.to_string())?;
                }
                for (on, purpose, prompt) in [
                    (password, "nextcloud", "Nextcloud app password: "),
                    (encryption_password, "encryption", "Encryption password: "),
                ] {
                    if on {
                        let p = rpassword::prompt_password(prompt).map_err(|e| e.to_string())?;
                        keyring::Entry::new("momentum", purpose)
                            .and_then(|e| e.set_password(&p))
                            .map_err(|e| e.to_string())?;
                    }
                }
                if settings_changed || password || encryption_password {
                    momentum_core::ipc::forward(&dir, "\"config\"")?;
                }
                if json {
                    let mut value = serde_json::to_value(&c).unwrap();
                    value["data_dir"] = serde_json::json!(dir);
                    writeln!(out, "{}", value).unwrap();
                } else {
                    writeln!(
                        out,
                        "server:  {}\nuser:    {}\nfolder:  {}\ndata:    {}",
                        c.server.as_deref().unwrap_or("-"),
                        c.user.as_deref().unwrap_or("-"),
                        c.folder.as_deref().unwrap_or("momentum"),
                        dir.display()
                    )
                    .unwrap();
                }
            }
        }
        Ok(())
    })();
    if let Err(e) = result {
        if json {
            writeln!(err, "{}", serde_json::json!({"error": e})).ok();
        } else {
            writeln!(err, "mo: {e}").ok();
        }
        return 1;
    }
    0
}

#[cfg(test)]
mod sync_config_tests {
    use super::*;
    #[test]
    fn linux_provider_preference_overrides_cached_connection_settings() {
        let mut config = CliConfig {
            server: Some("https://saved.example".into()),
            ..Default::default()
        };
        merge_linux_settings(
            &mut config,
            "sync-method='off'\nnextcloud-server='https://other.example'\n",
        );
        assert_eq!(config.method.as_deref(), Some("off"));
        assert_eq!(config.server.as_deref(), Some("https://saved.example"));
        merge_linux_settings(&mut config, "sync-method='libresync'\nsync-enabled=true\n");
        assert_eq!(config.method.as_deref(), Some("libresync"));
    }
    #[test]
    fn linux_implicit_connection_preserves_its_previous_folder() {
        let mut config = CliConfig::default();
        merge_linux_settings(
            &mut config,
            "nextcloud-server='https://cloud.example'\nnextcloud-user='fixture'\nsync-method='nextcloud'\n",
        );
        assert_eq!(config.folder, Some(["super", "productivity"].join("-")));
        let mut explicit = CliConfig::default();
        merge_linux_settings(
            &mut explicit,
            "nextcloud-server='https://cloud.example'\nnextcloud-user='fixture'\nnextcloud-folder='my-tasks'\n",
        );
        assert_eq!(explicit.folder.as_deref(), Some("my-tasks"));
        let mut empty = CliConfig::default();
        merge_linux_settings(&mut empty, "sync-method='off'\n");
        assert_eq!(empty.folder, None);
    }
    #[test]
    fn linux_new_connection_marker_uses_momentum_when_folder_is_implicit() {
        let mut config = CliConfig::default();
        merge_linux_settings(&mut config, "nextcloud-server='https://cloud.example'\nnextcloud-user='fixture'\nnextcloud-folder-default-pinned=true\n");
        assert_eq!(config.folder.as_deref(), Some("momentum"));
    }
    #[test]
    fn legacy_linux_dual_sync_prefers_libresync_and_unknown_method_fails_closed() {
        let mut config = CliConfig::default();
        merge_linux_settings(&mut config, "sync-enabled=true\np2p-enabled=true\n");
        assert_eq!(config.method.as_deref(), Some("libresync"));
        merge_linux_settings(&mut config, "sync-method='future-provider'\n");
        assert_eq!(
            config.method.as_deref(),
            Some("future-provider"),
            "the caller rejects unknown providers rather than falling back to Nextcloud"
        );
    }
}
