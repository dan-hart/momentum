<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- Copyright (C) 2026 Dan Hart -->
# Momentum CLI reference

`mo` manages Momentum tasks on Linux and macOS. Local task and note commands
work with the desktop app running or closed, including when you're offline.
Run `mo --help` to list commands, `mo help add` for a command's options, or
`mo notes set --help` for help on a nested command.

**macOS TestFlight:** The sandboxed app build does not bundle `mo` or serve its
command socket. If a separately installed CLI is pointed explicitly at that same
profile, its task edits go directly to disk. The app observes those task edits,
and ordinary Nextcloud sync refreshes the durable task image before exchange.
Run TestFlight sync from the app; its credentials and sync settings are separate
from the ordinary desktop CLI configuration.

## Install

| Installation | Command |
|---|---|
| Homebrew, on Linux or macOS | `brew install dan-hart/tap/momentum-cli` |
| Build from a Momentum checkout | `cargo install --locked --path crates/mo` |
| Use the CLI in the Linux Flatpak | `flatpak run --command=mo io.github.dan_hart.Momentum --help` |
| Link the CLI bundled in the macOS app | `macos/scripts/install-cli.sh /Applications/Momentum.app` from a Momentum checkout |

Use `mo --version` to check which release is running. If multiple copies are
installed, `command -v mo` shows which binary your shell chooses. See the
[macOS install instructions](../macos/README.md#command-line-on-macos) for the
bundled CLI and installer options.

## Try it in a disposable profile

This walkthrough uses a temporary store and doesn't require a sync account.
The subshell keeps the profile selection local to the example.

```sh
(
  export MO_DATA_DIR="$(mktemp -d)"
  printf 'Disposable Momentum profile %s\n' "$MO_DATA_DIR"

  mo add "Call the bank #admin 15m" --today --notes "Ask about the fee"
  mo add "Review agenda" --morning
  mo add "Take out recycling" --tonight
  mo add "Prepare slides #work 1h 30m" --tomorrow

  mo today
  mo morning
  mo tonight
  mo upcoming --days 14
  mo list '#admin'
  mo search bank fee

  printf '%s\n' 'Ask about the fee' 'Request a written confirmation' |
    mo notes set "Call the bank" --stdin
  mo notes show "Call the bank" --json
  mo done "Call the bank"
  mo undone "Call the bank"
  mo plan "Prepare slides"
)
```

## Select a profile

Precedence is `--data-dir DIR`, then `MO_DATA_DIR`, then
`MOMENTUM_DATA_DIR`, then the platform default.

- On Linux, the CLI looks for an existing stable Flatpak store, then an
  existing Devel Flatpak store, then `${XDG_DATA_HOME:-$HOME/.local/share}/momentum`.
  The Flatpak stores are under `~/.var/app/<app-id>/data/momentum`.
- On macOS, the default is `~/Library/Application Support/momentum`. See
  [macOS automation](MACOS-AUTOMATION.md) for native shortcuts and app-channel
  differences.

```sh
mo --data-dir "$PWD/scratch-store" add "Try Momentum"
MO_DATA_DIR="$PWD/scratch-store" mo list --json
mo --data-dir "$PWD/scratch-store" config --json
```

For an app and CLI to share a custom profile, point both at the same directory
using `MOMENTUM_DATA_DIR` for the desktop app and one of the CLI overrides above.
The `config --json` response includes the selected `data_dir`.

## Find a task

For commands that take one `TASK`, an exact ID wins, followed by a unique
case-sensitive ID prefix and a unique case-insensitive title fragment. Quote
fragments containing spaces. If several tasks match, use the full ID from
`mo search --json`. Note reads can also find archived tasks. Note writes
require a task in the current store, including subtasks and completed tasks.

```sh
mo search bank admin
mo search "written confirmation"
mo search bank --json
mo notes show 01a0835a
mo notes show "call the BANK"
```

`search` checks current task titles, task notes, and associated project and
tag names. Every argument must match somewhere. A quoted argument searches for
one phrase. Text listings show a usable ID prefix, while JSON returns the full ID.

## Command reference

| Command | Behavior and example |
|---|---|
| `task` | Create, list, show, update and delete top-level tasks. Supports [date-only recurring tasks](#recurring-tasks). See [Tasks and subtasks](#tasks-and-subtasks). |
| `subtask` | Create, list, show, update and delete subtasks. See [Tasks and subtasks](#tasks-and-subtasks). |
| `project` | Create, list, show, rename, recolor and delete projects. See [Projects and tags](#projects-and-tags). |
| `tag` | Create, list, show, rename, recolor and delete tags. See [Projects and tags](#projects-and-tags). |
| `add TITLE...` | Create a task. Quote `#tags` to keep the shell from treating them as comments. Include an estimate like `1h 30m`. Example `mo add "Prepare slides #work 1h 30m" --tomorrow`. |
| `today` | List tasks due today. Example `mo today --json`. |
| `morning` | List today's tasks tagged Morning. Example `mo morning`. |
| `tonight` | List today's tasks tagged Evening. Example `mo tonight`. |
| `upcoming [--days N]` | List open top-level tasks from tomorrow through the next `N` local calendar days. Default seven. Example `mo upcoming --days 14`. |
| `list [FILTER]` | List open top-level tasks by default, or tasks linked to the named project or tag. Example `mo list 'Home Projects'` or `mo list '#admin'`. |
| `search QUERY...` | Find current tasks by title, notes, project or tag. Example `mo search bank fee --json`. |
| `done TASK` | Mark a task complete. With the app running, its auto-archive preference can move the task to the archive. Example `mo done "Call the bank"`. |
| `undone TASK` | Reopen a completed task in the current store. Example `mo undone "Call the bank"`. |
| `plan TASK` | Plan a task for today. Example `mo plan "Prepare slides"`. |
| `rm TASK` | Delete a task and its subtasks immediately. Find the exact ID with `mo search "Old draft" --json`, then run `mo rm 01a0835a` with the matching ID. |
| `open TASK` | Reveal a current task in a registered Linux Flatpak app. Example `mo open 01a0835a`. See [Linux automation](LINUX-AUTOMATION.md) for profile requirements. |
| `projects` | List active projects. Example `mo projects --json`. |
| `tags` | List tags. Example `mo tags --json`. |
| `notes` | Read, replace, edit or clear a task's notes. See [Task notes](#task-notes). |
| `config` | Show or set Nextcloud connection fields. Example `mo config --json`. |
| `sync` | Request a live exchange or run a configured Nextcloud exchange with the app closed. Example `mo sync --json`. |

### Creating and planning tasks

Pick at most one of `--today`, `--morning`, `--tonight`, `--tomorrow`, and
`--due YYYY-MM-DD`. The morning and tonight flags schedule a task for today
and add the corresponding tag. Omit these flags to create an unscheduled task.
`--project NAME` selects an existing project and `--notes TEXT` attaches
initial note text.

```sh
mo add "Prepare slides #work #writing 1h 30m" --project Work --tomorrow
mo add "File documents" --due 2030-02-28 --notes "Include both signed copies"
mo add "Follow up with Lee"
mo plan "Follow up with Lee"
```

### Tasks and subtasks

Use `create`, `list`, `show`, `update`, and `delete` with either resource.
`task` selects top-level tasks. `subtask` selects children, and
`subtask create` and `subtask list` take a top-level parent selector. Use a
full ID when titles are similar. New top-level tasks go to Inbox by default.
A subtask inherits the parent's project, and moving a top-level task moves the
whole family.

```sh
mo project create Studio
mo tag create review
mo task create "Draft outline" --project Studio --tag review \
  --due 2030-03-01 --at 14:30 --remind-before 15 --estimate "1h 30m"
mo task list --project Studio --tag review --open
mo task show "Draft outline" --json
mo subtask create "Draft outline" "Check sources" --estimate 20m
mo subtask list "Draft outline"
mo subtask show "Check sources"
mo subtask update "Check sources" --notes "Check the bibliography too" --done
mo task update "Draft outline" --title "Revised outline" --project Inbox
mo subtask delete "Check sources"
mo task delete "Revised outline"
mo project delete Studio --yes
mo tag delete review
```

Updates preserve fields you leave out. Each command applies its changes
together or leaves the profile unchanged. Use `--tag TAG` and
`--remove-tag TAG` more than once to edit membership. Tags must already exist.
Use `--clear-tags --tag review` to replace the membership with one tag.

| Field | Set or remove |
|---|---|
| Title | `--title "Revised outline"` |
| Notes | `--notes TEXT` or `--clear-notes`. Use [Task notes](#task-notes) for files and stdin. |
| Estimate | `--estimate "1h 30m"` or `--clear-estimate` |
| Schedule | `--due YYYY-MM-DD` changes the day and keeps an existing local time. `--at HH:MM` uses the scheduled day, or today when unscheduled. `--clear-time` leaves the date and removes the reminder. `--clear-schedule` removes the date, time, and reminder. |
| Reminder | `--remind-before MINUTES` needs a timed task. `--clear-reminder` leaves the schedule in place. |
| Completion | `--done` or `--undone` |
| Project | `--project NAME` on the top-level task. Moves its subtasks with it. |

`mo task list` includes completed tasks still in the current store. Use
`--open` for incomplete tasks or `--archived` to browse the archive.
Archived tasks and subtasks are read-only. A running app can archive a task
when you complete it through the CLI if auto-archive is enabled. Task
and subtask deletion happens immediately. Deleting a parent also deletes its
subtasks.

### Recurring tasks

Use `mo task create` with `--due YYYY-MM-DD` for the first occurrence and
`--repeat-every-days N` for a positive interval in calendar days. In this
example, Studio and review are an existing project and tag.

```sh
mo task create "Review access" --project Studio --tag review \
  --due 2030-03-01 --repeat-every-days 15 --json
# Replace TASK_ID with item.id from the create response.
mo task show TASK_ID --json
```

The first task and its native repeat schedule save together. Later occurrences
inherit the title, project, tags, estimate, and notes from the schedule.
Check `item.dueDay` for the first due date and the top-level `repeat` object for
the saved schedule. The example should return:

```json
{
  "cycle": "DAILY",
  "every": 15,
  "startDate": "2030-03-01",
  "paused": false
}
```

The native Repeat editor can change, pause, or stop the schedule. Use
`--at` and `--remind-before` for one-time tasks with a timed reminder.
Date-only recurrence is incompatible with those options. If an older desktop
app rejects the command while it owns the profile, update or quit that app
before retrying.

### Projects and tags

Selectors can be exact IDs, ID prefixes, exact names, or unique name
fragments. Quote color values and selectors with a leading `#` so the shell
treats them as arguments. Color values use `#rrggbb`.

```sh
mo project create "Home projects" --color '#287a56'
mo project list --json
mo project show "Home projects"
mo project update "Home projects" --title "Home" --color '#2d8056'
mo task list --project Home
mo project delete Home --yes

mo tag create review --color '#2266aa'
mo tag list --json
mo tag show '#review'
mo tag update review --title ready
mo tag delete ready
```

Project deletion requires `--yes` and includes current and archived tasks.
Inbox is protected from deletion. Tag deletion preserves tasks and removes the
tag from current tasks. Tag creation and renaming require a unique name.
The virtual Today tag is managed automatically.

## Task notes

### Read or export

`mo notes show TASK` writes the exact note, including trailing newlines. If
there is no note, it writes zero bytes. Use `--json` for a task ID and an
explicit `null` for an absent note. Archived notes are available to read.

```sh
mo notes show "Call the bank"
mo notes show "Call the bank" > call-notes.txt
mo notes show 01a0835a --json
```

### Replace

`mo notes set TASK` replaces the entire note. Choose exactly one of `--text`,
`--file`, and `--stdin`. Input must be nonempty UTF-8 and at most 1 MiB.
Whitespace and line endings are preserved. Use `clear` to remove a note.

```sh
mo notes set "Call the bank" --text "Ask about the transfer fee"
mo notes set "Call the bank" --file ./agenda.md
mo notes set "Call the bank" --stdin < ./agenda.md
printf '%s\n' 'First question' 'Second question' |
  mo notes set "Call the bank" --stdin --json
```

### Edit or clear

`mo notes edit TASK` requires a terminal. It uses `VISUAL`, then `EDITOR`,
then `vi`. Editor options are split on whitespace. A full executable path
with spaces works, and a wrapper script can supply arguments containing
spaces. Saving an empty file clears the note. An unchanged file produces
no update.

```sh
mo notes edit "Call the bank"
VISUAL="nano -w" mo notes edit 01a0835a
mo notes clear "Call the bank" --json
```

If the note changes while the editor is open, the committed note stays in
Momentum. `mo` reports the path to your draft so you can compare it with
`mo notes show TASK` and reapply the desired text. A failed or unacknowledged
live request returns an error. After an uncertain result, check the current note
before trying again.

## Output and scripting

Place `--json` before or after the command. Results go to stdout. Operation
errors go to stderr with a nonzero exit status and, in JSON mode, an
`{"error":"..."}` envelope. Argument parsing errors, including missing
required flags, use the CLI's usage format on stderr.

| Command family | JSON result |
|---|---|
| `add`, task views and `search` | Array of task objects, including full `id` values |
| `projects`, `tags`, `project list`, `tag list` | Array of project or tag objects |
| `task list`, `subtask list` | Array of task summaries, including IDs, completion and schedule fields. Use `show` for full notes and attachments. |
| Resource `show` | Object with `status: shown` and the full resource in `item`. |
| Resource `create`, `update`, `delete` | Object with `status` and a resource summary in `item`. The summary includes the stable ID and title. Task summaries include schedule and membership fields. Use `show` for notes and other stored fields. Status is `created`, `changed`, `unchanged`, or `deleted`. |
| `done`, `undone`, `plan`, `rm`, Linux `open` | Object with `status` and a `task` object |
| `notes show` | Object with `status: shown`, `task_id`, `notes` and `archived` |
| `notes set`, `edit`, `clear` | Object with `task_id` and `status` of `changed` or `unchanged` |
| `config` | Non-secret settings and the selected `data_dir` |
| `sync` | `requested` from the live app, or `synced` with `downloaded` and `ops_uploaded` for a completed direct exchange |

```sh
# jq examples. Capture the exact ID when creating a task.
id="$(mo --json add "Check invoices #finance" --today | jq -er '.[0].id')"
mo notes set "$id" --file ./invoice-checklist.txt
mo notes show "$id" --json | jq '{task_id, archived, notes}'
mo today --json | jq -r '.[] | [.id, .title] | @tsv'
```

Prefer `mo notes show "$id" > note.txt` when exporting exact text. Shell
command substitution and some JSON tools can change trailing newlines.

## Work offline and sync later

The app and CLI use the same store. A running app handles note requests over
its same-profile socket and acknowledges changes after saving. With the app
closed, `mo` saves locally and queues changes for later sync. A connection
error or rejection from a running app prevents an offline replay. For a
standalone conflict, check the current value and run the command again if
needed.

Sync is optional. The current provider determines what `mo sync` can do.

- **Off** refuses sync.
- **Nextcloud** can run with the app open or closed when the provider is
  configured and reachable.
- **LibreSync** runs through the desktop app. Start Momentum before requesting
  an exchange.

```sh
mo config --json
mo config --server https://cloud.example.com --user alex --folder momentum --password
mo config --encryption-password
mo sync --json
```

Password flags prompt interactively and save to the system credential store.
Sync settings and status live in Momentum. A response of `requested` means
the app accepted the request. Check the app's sync status for the result.
The `--replace-remote` flag is for damaged legacy Nextcloud copies. It
replaces the server copy with this computer's tasks after you close the app
and preserves the damaged file as `sync-data.json.damaged`.

## Troubleshooting

| Symptom | What to check |
|---|---|
| A task is missing or ambiguous | Check the selected store with `mo config --json`. Run `mo search QUERY --json` and use the full ID. |
| Notes are read-only | The task is archived. Use `mo notes show` to retrieve its text. |
| The app cannot answer a notes request | Wait for startup, or close the app and try the same profile again. Update older desktop builds to a version with notes support. |
| Live write acknowledgement is missing | Use `show` to check whether the update was applied before rerunning it. |
| A full record exceeds the live response limit | Close the app and run `show --json` against the same profile to read the stored record. |
| A tag filter vanishes in the shell | Quote it, for example `mo list '#admin'`. |
| `mo notes edit` reports it needs a terminal | Run it interactively or use `mo notes set --stdin` in a script. |
| Standalone sync reports LibreSync or asks you to open Momentum | Start the matching desktop app, then run `mo sync` again. |
| `mo open` refuses a profile | Use the exact stable or Devel Linux Flatpak store. On macOS, use the Momentum **Open Task** Shortcut. |
