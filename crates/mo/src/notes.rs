// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart

use clap::{Args, Subcommand};
use momentum_core::ipc::{self, NotesChange, NotesRequest, NotesResponse, MAX_NOTE_BYTES};
use momentum_core::Engine;
use std::io::{self, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Print the exact note text
    #[command(
        long_about = "Print note text as stored, including trailing newlines. A missing note produces zero bytes in text mode and null in JSON. Archived notes are available to read.",
        after_help = "Examples\n  mo notes show 'Call the bank'\n  mo notes show 01a0835a > notes.txt\n  mo notes show 'Call the bank' --json"
    )]
    Show {
        /// Task ID, unique ID prefix or unique title fragment
        task: String,
    },
    /// Replace the note with nonempty UTF-8 text
    #[command(
        long_about = "Replace the full note using exactly one of --text, --file, or --stdin. Text must be valid UTF-8 and no larger than 1 MiB. Whitespace and trailing newlines are preserved. Use 'mo notes clear' to remove a note.",
        after_help = r#"Examples
  mo notes set 'Call the bank' --text 'Ask about the fee'
  mo notes set 'Call the bank' --file ./agenda.md
  printf '%s\n' 'First line' 'Second line' | mo notes set 'Call the bank' --stdin
  mo notes set 01a0835a --stdin < agenda.md"#
    )]
    Set {
        /// Task ID, unique ID prefix or unique title fragment
        task: String,
        #[command(flatten)]
        input: Input,
    },
    /// Edit a note in a terminal editor
    #[command(
        long_about = "Edit the note in a terminal using VISUAL, then EDITOR, with vi as the default. Save an empty file to clear a note. If the note changes while the editor is open, the newer note stays in Momentum and mo reports where to recover your draft.",
        after_help = "Examples\n  mo notes edit 'Call the bank'\n  VISUAL='nano -w' mo notes edit 01a0835a"
    )]
    Edit {
        /// Task ID, unique ID prefix or unique title fragment
        task: String,
    },
    /// Remove the note while keeping the task
    #[command(
        long_about = "Remove a task's note and keep the task. Clearing an already empty note makes no change. Archived notes are read-only.",
        after_help = "Examples\n  mo notes clear 'Call the bank'\n  mo notes clear 01a0835a --json"
    )]
    Clear {
        /// Task ID, unique ID prefix or unique title fragment
        task: String,
    },
}

#[derive(Args)]
#[group(required = true, multiple = false)]
pub(crate) struct Input {
    /// Use text supplied as one quoted shell argument
    #[arg(long, allow_hyphen_values = true)]
    text: Option<String>,
    /// Read the full note from a UTF-8 file
    #[arg(long, value_name = "PATH")]
    file: Option<PathBuf>,
    /// Read the full note from standard input until EOF
    #[arg(long)]
    stdin: bool,
}

pub(crate) fn run(command: Command, dir: &Path, json: bool, out: &mut dyn Write) -> Result<(), String> {
    let result = match command {
        Command::Show { task } => send(dir, task, NotesChange::Show)?,
        Command::Set { task, input } => {
            let notes = match (input.text, input.file) {
                (Some(text), _) => text,
                (_, Some(path)) => read_text(std::fs::File::open(path).map_err(|e| format!("open notes file: {e}"))?)?,
                _ => read_text(io::stdin().lock())?,
            };
            if notes.is_empty() {
                return Err("use 'mo notes clear' to remove notes".into());
            }
            if notes.len() > MAX_NOTE_BYTES {
                return Err("notes exceed the 1 MiB input limit".into());
            }
            send(dir, task, NotesChange::Set { notes })?
        }
        Command::Clear { task } => send(dir, task, NotesChange::Clear)?,
        Command::Edit { task } => edit(dir, task)?,
    };
    let printed = if json {
        writeln!(
            out,
            "{}",
            serde_json::to_string(&result).map_err(|error| error.to_string())?
        )
    } else {
        match result {
            NotesResponse::Shown { notes, .. } => out.write_all(notes.as_deref().unwrap_or("").as_bytes()),
            NotesResponse::Changed { .. } => writeln!(out, "Notes updated."),
            NotesResponse::Unchanged { .. } => writeln!(out, "Notes unchanged."),
        }
    };
    printed.map_err(|error| error.to_string())
}

fn send(dir: &Path, selector: String, change: NotesChange) -> Result<NotesResponse, String> {
    let request = NotesRequest { selector, change };
    if let Some(reply) = ipc::forward_notes(dir, &request)? {
        return Ok(reply);
    }
    check_legacy_owner(dir)?;
    let path = dir.to_str().ok_or("Momentum data directory is not valid UTF-8")?;
    let engine = Engine::open_checked(path.into()).map_err(|e| e.to_string())?;
    // The app may have bound its socket while this process opened the profile.
    // A writer starting after this probe still shares the store's commit check.
    if let Some(reply) = ipc::forward_notes(dir, &request)? {
        return Ok(reply);
    }
    engine.cli_notes(request).map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
fn check_legacy_owner(dir: &Path) -> Result<(), String> {
    let app = super::app_id_for_data_dir(dir)
        .ok()
        .or_else(|| (dir == super::default_data_dir()).then_some(super::APP_IDS[0]));
    let Some(app) = app else {
        return Ok(());
    };
    let Ok(connection) = super::linux_session_connection() else {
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
        return Err("running Momentum has no notes socket; wait for startup, update it, or close it and retry".into());
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn check_legacy_owner(_dir: &Path) -> Result<(), String> {
    Ok(())
}

fn read_text(reader: impl Read) -> Result<String, String> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_NOTE_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| format!("read notes: {error}"))?;
    if bytes.len() > MAX_NOTE_BYTES {
        return Err("notes exceed the 1 MiB input limit".into());
    }
    String::from_utf8(bytes).map_err(|_| "notes must be valid UTF-8".into())
}

fn edit(dir: &Path, task: String) -> Result<NotesResponse, String> {
    if !io::stdin().is_terminal() {
        return Err("notes edit requires a terminal; use notes set --stdin for piped text".into());
    }
    let NotesResponse::Shown {
        task_id,
        notes,
        archived,
    } = send(dir, task, NotesChange::Show)?
    else {
        return Err("running Momentum returned an unexpected notes reply".into());
    };
    if archived {
        return Err("archived task notes are read-only".into());
    }
    if notes.as_ref().is_some_and(|text| text.len() > MAX_NOTE_BYTES) {
        return Err("existing notes exceed the 1 MiB editor limit".into());
    }

    // Use a private directory as editors may replace the file or make backups.
    let mut builder = tempfile::Builder::new();
    builder.prefix("momentum-notes-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    let scratch = builder
        .tempdir()
        .map_err(|error| format!("create private editor directory: {error}"))?;
    let file = scratch.path().join("notes.txt");
    let initial = tempfile::NamedTempFile::new_in(scratch.path()).map_err(|error| error.to_string())?;
    initial
        .as_file()
        .write_all(notes.as_deref().unwrap_or("").as_bytes())
        .map_err(|error| error.to_string())?;
    initial.persist(&file).map_err(|error| error.error.to_string())?;

    let editor = ["VISUAL", "EDITOR"]
        .iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "vi".into());
    let mut words = editor.split_whitespace();
    let mut command = if Path::new(&editor).is_file() {
        std::process::Command::new(&editor)
    } else {
        let mut command = std::process::Command::new(words.next().ok_or("no terminal editor configured")?);
        command.args(words);
        command
    };
    #[cfg(unix)]
    {
        let tty = std::fs::OpenOptions::new()
            .write(true)
            .open("/dev/tty")
            .map_err(|error| format!("open editor terminal: {error}"))?;
        command.stdout(tty);
    }
    let status = command
        .arg(&file)
        .status()
        .map_err(|error| format!("start editor: {error}"))?;
    if !status.success() {
        return Err(format!("editor exited with {status}; notes were not saved"));
    }
    let save = (|| {
        let edited = read_text(std::fs::File::open(&file).map_err(|error| error.to_string())?)?;
        if edited == notes.as_deref().unwrap_or("") {
            return Ok(NotesResponse::Unchanged { task_id });
        }
        send(
            dir,
            task_id,
            NotesChange::Edit {
                previous: notes,
                notes: (!edited.is_empty()).then_some(edited),
            },
        )
    })();
    save.map_err(|error: String| {
        let path = scratch.keep().join("notes.txt");
        format!("{error}; edited notes kept in {}", path.display())
    })
}
