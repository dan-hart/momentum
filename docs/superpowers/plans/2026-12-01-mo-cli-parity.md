# Momentum CLI Parity Implementation Plan

**Goal** Make Momentum usable from `mo` on Linux and macOS without installing or launching the graphical app. Deliver complete task-note operations first on `task/0.5.0`.

**Architecture** Keep the existing CLI commands and add resource commands for missing workflows. Use the same checked Rust engine for standalone execution and live desktop requests. Keep storage, backup, sync and native frontend contracts compatible.

**Baseline** `task/0.5.0` at `884fa98`, inspected 2026-12-01. F-030 tracks CLI parity. F-006 tracks task editing, notes and subtasks. This is a proposed plan. Release inclusion beyond notes is a separate milestone decision.

## 1. Task notes on `task/0.5.0`

Proposed commands:

```sh
mo notes show TASK
mo notes set TASK --text 'Call after 3'
mo notes set TASK --file agenda.md
mo notes set TASK --stdin < agenda.md
mo notes edit TASK
mo notes clear TASK
```

Keep `mo add --notes` working. Require exactly one input for `set`. `show` prints the exact stored text for pipes and files. Support multiline UTF-8, Unicode, whitespace and trailing newlines. Reject invalid UTF-8 and report source or editor errors before writing. Treat empty input as a validation error with guidance to use `clear`. For `edit`, use `VISUAL` then `EDITOR` with a documented terminal fallback. Use a private temporary file, launch the editor with an argument vector, and clean up on normal and error exits. An unsuccessful or unchanged edit produces zero writes. An intentionally emptied file follows the same semantics as `clear`. Reserve interactive editing for a terminal. Scripts use `set` or `clear`.

Resolve exact ID first, then unique ID prefix, then unique case-insensitive title fragment. Include current parents, subtasks and completed tasks still in the active store. Return ambiguity or absence before writing. Archived notes follow the native archive's read-only semantics. Inventory archive inspection and any existing reopen/restore path in milestone 2. Full notes appear only in explicit reads. New JSON reads return the task ID and exact notes or null. Mutations return task ID and a changed/no-change status. Preserve the existing error envelope and success/error exit conventions.

- [x] **Write black-box command regressions** in `crates/mo/tests/cli.rs`. Cover create/read/replace/clear, multiline files and pipes, preservation of trailing newlines and non-note fields, spaces and non-ASCII text, invalid inputs, exact/ambiguous selectors, completed tasks, subtasks, missing and archived tasks, JSON and no-op behavior. Use editor fixtures for save, empty file, unchanged file, error, and stale edits. Keep all stores disposable.
- [x] **Add one checked notes-only operation** in `crates/momentum-core/src/engine.rs` or a focused sibling module. Reuse the field-update action and the engine's checked candidate/commit path. Resolve the selector against the executing owner's view of the store. Validate the task still exists and can be edited. Use existing editor-compatible cleared-note representation. Queue one normal note update per actual change. Add core coverage in `crates/momentum-core/src/mutation_tests.rs` for field isolation, failed saves and unchanged saves. For editor saves, compare the original note at commit time so concurrent changes to that note cause a conflict. Changes to unrelated fields remain intact. Define how to recover the editor text after a conflict without storing it in the task database or printing it automatically.
- [x] **Route owner and standalone requests through that operation.** Extend `crates/momentum-core/src/ipc.rs` with a bounded, versioned request and structured result. Keep older requests working. A timeout, failed persistence or unsupported request from a running app returns an error without replaying against disk. On Linux, require the acknowledged socket for this new operation when the matching GUI owns the store. Legacy D-Bus activation acknowledges delivery. For standalone notes, test and address the race between the CLI's load and commit and app startup. The existing store lock protects individual reads/saves, while `crates/momentum-store/src/lib.rs` and `durability.rs` release it between those calls. Extend the existing transaction or add a checked generation at commit so a stale snapshot cannot clobber another writer. Coordinate with desktop writes and sync commits too. Reuse existing durability and recovery. Report same-note conflicts, and retry only a proven pre-commit conflict on an unrelated write. Add tests for two CLI writers, live owner startup/shutdown, mixed versions, persistence failure, timeout and exactly-once queued ops.
- [x] **Wire the CLI and document it.** Register notes in `crates/mo/src/lib.rs`. Keep input and terminal-editor handling local to `mo`, in a notes module if helpful. Preserve current profile selection, JSON output and existing commands. Update `README.md`, `docs/LINUX-AUTOMATION.md`, `docs/MACOS-AUTOMATION.md`, `docs/MVP.md` and `docs/TESTING.md`. Keep the feature, bug and progress ledgers current, using F-006/F-030 and linking any reproduced concurrency regression.
- [ ] **Verify at the shipping boundaries.** Run `cargo fmt --all -- --check`, `cargo test -p mo`, and `cargo test --workspace --exclude momentum --all-features --all-targets`. Run the Linux headless app gate through `build-aux/test.sh` and the applicable macOS package/build checks from `docs/TESTING.md`. Test the standalone binary with no GUI or Linux session bus. For each desktop app, verify CLI-to-app refresh and GUI-to-CLI readback over a disposable profile, plus an offline save followed by a mock-provider sync round trip. Record Linux/macOS independently. Run existing generated FFI consumer checks if shared interfaces change.

See the [CLI task notes handoff](../../PROGRESS.md#2026-12-01--cli-task-notes) for current verification and the macOS GUI launch gap.

## 2. Complete task and organization workflows

- [x] Add and document `create`, `list`, `show`, `update` and `delete` for
  tasks, subtasks, projects and tags. Cover explicit field updates, scheduling,
  reminders, completion, project moves, tag membership, colors and archive
  reads. Verify both standalone and live desktop execution. Tracked under F-087.
- [ ] Audit each applicable row in `docs/FEATURES.md` and the Linux/macOS automation docs. Record feature ID, existing command or gap, authoritative engine API, native restrictions, proposed command and runnable acceptance scenario. Use existing task notes as a field. Inventory current native capabilities before adding any new entity.
- [ ] Add duplication, recurrence template list/show/create/update/pause/stop, bulk actions, ordering, archive completed, and any restore behavior the engine and native product already support. For native Undo actions that currently depend on an in-memory session, define durable CLI undo semantics before exposing cross-invocation Undo.
- [ ] Inventory and expose any remaining project lifecycle actions. Expose Inbox cleanup preview/apply and reversible actions, search with match excerpts, day views, and Accomplishments once the corresponding entity commands exist. Use stable IDs for machine output and preserve old command formats. Test every supported action as an isolated invocation against the corresponding engine behavior.

## 3. Backups, settings and sync administration

- [ ] Use `crates/momentum-core/src/backup.rs` for verified export, import/restore, recovery and device-local reset. Support explicit settings inclusion, scripted confirmation for destructive commands, actionable errors, and failure tests that preserve originals and pending changes.
- [ ] Enumerate semantic/device and portable settings against `crates/momentum-core/src/settings.rs` and `portable.rs`, plus the native preference adapters. Provide list/get/set/reset with typed values and consistent precedence. Cover behavior users depend on, such as recurrence, reminders, auto-archive, and the applicable local notification options. Preserve sync opt-in, existing persisted keys and portable-settings consent.
- [ ] Support provider selection, status, connection test, manual sync, failure/retry and recovery with the app closed. Nextcloud covers normal and optimized setup. Use the existing `p2p.rs` runtime and pairing flow for LibreSync peer listing, pairing, revocation and exchange. Preserve the saved configuration of the inactive provider. Route credentials through platform credential storage or an explicitly approved unattended secret source. Scope secrets to the selected profile and keep them out of arguments, JSON, and logs. Verify with loopback Nextcloud fixtures and two disposable LibreSync profiles.

## 4. Make unattended use possible

- [ ] First prove that every applicable workflow can run as a one-shot CLI command. Then assess whether existing scheduler hooks or an opt-in headless service should own continuous LibreSync, automatic sync, recurrence and reminder delivery. Choose service lifecycle and credential strategy with the user if a new service or dependency is needed. Keep background work off until configured.
- [ ] Inventory desktop-only integrations explicitly. A CLI command should provide the task-management outcome where useful, such as importing text that a GUI user would share or drop. Window layout, gestures, toolbar customization and OS share surfaces have no terminal state to manage. Track any potentially useful app-data integration, such as one-way Reminders import, separately with its OS permission dependencies.
- [ ] Add a fresh-profile acceptance journey on real Linux and macOS CLI builds. Create and manage tasks/subtasks/projects/tags, edit notes through files and pipes, schedule and run recurrence/reminders, complete/archive/reopen where supported, query Accomplishments, export and recover a backup, and set up and verify each provider without launching the GUI. Repeat coordination tests with a same-profile desktop app running. Update F-030 with a linked matrix and per-platform evidence before claiming parity.
