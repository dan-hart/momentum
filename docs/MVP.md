# Momentum MVP

This document records everything Momentum does as of version 0.1.5 (see the version
notes at the end), written
so that the same product can be rebuilt on another platform. It is the spec, not the
history. If you start an iOS or macOS Momentum, this is the file to read first.

The [base requirements](../BUSINESS_RULES.md) select current behaviors for
automated regression checks and [Drift review](drift.md).

## 1. What Momentum is

Momentum is a daily task planner with one design rule: **feel native, first**. On Linux
that means GTK 4 and libadwaita, the GNOME Human Interface Guidelines, the system accent
color, portals, undo instead of confirmation dialogs, and no custom widgets. On another
platform it would mean the equivalent native toolkit and its guidelines, not a port of this
UI.

Momentum preserves its established open task, backup and sync formats and offers
serverless synchronization between its own instances (section 2.12). Shared operations
retain conflict handling and opaque imported data. The app focuses on native task
planning; interfaces and OS integrations belong to each platform.

The original Linux MVP is the established baseline. Current per-platform implementation
and verification status is tracked in [FEATURES.md](FEATURES.md); approved product and
agent guidance is in [AGENTS.md](../AGENTS.md). Do not treat this baseline as a blanket
verification claim for subsequent changes.

## 2. Feature inventory

### 2.1 Views

| View | Contents | Notes |
|---|---|---|
| **Today** | Top-level tasks due today, in the stored Today order, then any other task due today | Open overdue tasks are included with their due dates visible; the selected Group By is the only grouping layer; completed tasks move to a "Completed (N)" section at the bottom (this applies to every list view). The Today membership follows upstream's virtual TODAY tag rule: the local day of `dueWithTime` if set, else `dueDay == today`. |
| **Morning** | Today's tasks tagged "Morning" (case-insensitive; the tag is created on first use) | Same rules as Tonight; Morning appears as a group only with Morning & Night grouping. Ctrl+Shift+M, context menu "Move to Morning", drop target. A task is in one slot at most: moving to Morning drops the Evening tag and vice versa. The Morning and Tonight sidebar entries appear only while a task planned for today carries the tag; if the entry disappears while it is the current view, the window falls back to Today. |
| **Tonight** | Today's tasks that carry the "Evening" tag (case-insensitive) | With Morning & Night grouping these tasks appear under "Evening"; other group modes do not split them by day period. Quick-add and the dialog from this view add today's date and the Evening tag, creating the tag if needed. Dropping a task here does the same. |
| **Coming Up** | Open top-level tasks due in the next 7 days (default) or 30 days | One section per day, soonest first: Tomorrow, then weekday names for the rest of the week, then dates (14 October, 3 January 2027). Group By does not apply and its control is disabled here; the sort preference orders tasks within a day. Rows do not repeat the day. |
| **Archive** | Archived tasks from both archive tiers, newest completion first | Read-only rows: no checkbox, no drag, no menu. Paged 100 at a time with a Show More button. |
| **Search** | Live results across everything | See 2.7. |
| **Project** | The project's task list in its stored order | One per non-archived, non-hidden project. Subtasks appear indented under their parent. |
| **Tag** | Tasks carrying the tag, in the tag's stored order | One per tag except the virtual TODAY tag. |

Lists are rendered as **sections**: each selected group is its own inset boxed list with its heading
above the card and empty space between sections, the same structure libadwaita's preference
groups use. Views without groups are a single card.

The sidebar can be hidden with a toggle at the start of its header bar (F9 does the same);
while hidden, the same toggle appears at the start of the content header to bring it back.
On narrow windows the sidebar overlays the content and closes when you pick a view.

Sidebar order: Today, Tonight, Coming Up, Archive, Search, then a collapsible **Projects** section
and a collapsible **Tags** section. Collapsed state persists. Section headers show a
chevron and toggle on click, tap or Enter. If the current view is inside a collapsed
section, the view stays and nothing is selected.

Every task row shows: a done checkbox, the title, and a subtitle made of (in order) the
project name with a color dot (outside project views), an estimate like `~1h 30m`, a
relative due day (outside Today and Coming Up), a repeat description, and `#tag` names in
the tag's color. Repeating tasks also get a repeat badge with the description as tooltip.
Done rows are dimmed.

### 2.2 Creating tasks

- **Quick-add box** at the top of every view except Search. Enter creates. Short syntax:
  `#tag` adds an existing tag or creates it; a trailing `1h 30m`, `45m` or `2h` sets the
  estimate. Typing `#` opens an autocomplete popover anchored under the cursor listing
  matching tags with icon, color and task count; Up/Down select, Enter or Tab inserts,
  Escape closes; it closes when the box loses focus.
- **New Task dialog**, opened by the sidebar's Create Task button, Ctrl+N, or the
  system-wide shortcut. Header has Cancel and Create; Create is disabled until there is a
  title; Enter in the title creates. Fields: Title, Project (dropdown, preselected to the
  current view's project, color-coded), Due (calendar popover with Today, Tomorrow, None),
  Estimate, existing tags as toggle chips plus a "new tags, comma separated" field, Notes.
  Opening it from Today preselects today; from a tag view, that tag is added.
- Tasks created in a project view go to that project; elsewhere to the first project
  (Inbox on a fresh install).

### 2.3 Editing tasks

- Tapping a row (or Enter on it) opens the same form as an edit dialog; changes are applied
  when it closes. The Notes group has a copy button in its header that puts the whole
  note text on the clipboard; the editor is sized for paragraphs. Rows with notes show a
  document badge on the right whose tooltip is the first line of the note. It adds an "Add subtask" field (top-level tasks only) and a Delete button.
- Saved HTTP and HTTPS links appear above the editable fields on Linux, macOS, iOS
  and Android. Each button shows whether the link came from the title or notes and
  displays the destination. Buttons stack in reading order, with title links first.
  Repeated destinations share a button. Select a button to open the link through the
  system, or save and reopen the task to see links added during editing.
- Done/undone via the checkbox, Ctrl+D on the focused row, or the context menu. Marking
  done sets `doneOn`; undone clears it.
- Subtasks live under their parent, inherit its project, and move with it.

### 2.3b Scheduled times and reminders

The task dialog has a **Time** row under Due, free text so `14:30`, `14.30`, `0930`,
`2pm` and `2:30 pm` all work (invalid text is marked with the error style and ignored).
A time pins the task to a moment: `dueWithTime` = due day (today if none was picked) at
that local time, and `dueDay` is cleared, because upstream never stores both. Clearing the
time restores a plain `dueDay`. Day moves (Today, Tomorrow, Next Week, drop on Today)
always clear `dueWithTime`, as before.

The **Reminder** row is a combo enabled only while a valid time is typed: None, At the
scheduled time, 5/10/15/30 minutes before, 1 hour before, 1 day before; it writes
`remindAt` as an absolute timestamp. Editing a reminder re-arms it even if the old one
already fired. Both are plain `updateTask` changes. Rows show the time after the day
("Tomorrow 09:00", or just "15:30" in day views) and a bell badge with "Reminder at
HH:MM" while a reminder is pending; the notification body reads "Due at HH:MM".

### 2.4 Organising

- **Drag and drop.** A task row is a drag source. Drop targets: a project row (move task
  and subtasks; upstream `moveToOtherProject`), a tag row (add the tag), the Today row
  (plan for today), or another task row (reorder before it, Manual Order only; upstream
  work-context move op). Rows highlight in the accent color while hovered.
- **Group By** via View Options: Morning & Night (default), None, Project, Tag, or Time
  Estimate. Morning & Night shows Today/Morning/Evening from the Morning/Evening tags.
  Other modes show only their chosen grouping, with no extra day-period/date sections.
  None is flat; Completed remains separate; subtasks stay with parents and due dates
  remain visible on rows. Tag/project headings retain their saved colors.
  Exact rules, estimate intervals and mobile acceptance: [GROUPING.md](GROUPING.md).

  F-071 adds native separators between populated Morning/Today/Evening groups in
  Today. A default-on **Show Morning and Evening tasks in Today** setting hides
  today's slotted families, including completed rows, when disabled, under every
  grouping mode. Morning/Evening remain accessible through native list navigation;
  overdue tasks remain visible. The choice persists only on this device.
- **Sorting** via the header's View Options menu: Manual Order (upstream's list order),
  Title, Due Day, Estimate, Created; plus Ascending or Descending. Applies to open and done
  tasks separately. Persists.
- **Projects and tags** can be created (Ctrl+Shift+N for projects; tags via `#` or the
  dialog), renamed and recolored (Edit dialog with a native color chooser), and deleted
  (confirmation dialog stating how many tasks go with a project; tags leave tasks intact).
  Inbox cannot be deleted.
- **Archive Completed Tasks** (View Options menu, disabled when nothing is done) moves every
  done top-level task and its subtasks into the young archive with upstream's
  `moveToArchive` op, then syncs.

### 2.4b Selection mode and bulk actions

Enter with "Select Tasks" in the header's View Options menu, Ctrl+click on a task, or
Ctrl+A (select all rows in the view). Rows swap their done checkbox for a selection checkbox, the title shows "N
selected", Cancel appears at the start of the header, and a bottom action bar offers Select
All, Mark as Done, Plan for Today, Move to Project…, Add Tag… (existing tag or a new one),
and Delete. Each bulk action gets one Undo toast for the whole batch and leaves selection
mode. Dragging a selected row drags the whole selection (ids newline-separated) onto a
project, tag, Today, Tonight, or another task for reordering. Escape or switching views
leaves selection mode.

### 2.4c Day moves: Today, Tonight, Tomorrow

Three one-keystroke moves, each available on the focused task, on the whole selection in
selection mode, and in the context menu, and each undoable as one batch:

- **Plan for Today / Remove from Today** (Ctrl+T, drop on Today): sets or clears `dueDay`.
- **Move to Tonight / Move to Today** (Ctrl+Shift+T, drop on Tonight) and **Move to
  Morning / Move to Today** (Ctrl+Shift+M, drop on Morning): add or remove the "Evening"
  or "Morning" tag, creating the tag on first use; moving into a slot also plans the task
  for today if it was not and removes the other slot's tag. A batch goes the direction of
  its first task.
- **Move to Tomorrow** (Ctrl+Shift+Right): sets `dueDay` to tomorrow, keeps tags, clears
  `dueWithTime`. Tasks already due tomorrow are skipped.
- **Move to Next Week** (Ctrl+Shift+Down): same, to the next Monday strictly after today
  (on a Monday that is the following Monday).

All three are plain `updateTask` ops (or `planTasksForToday` / `removeTasksFromTodayTag`),
so other clients see exactly the same change.

### 2.5 Repeating tasks

Repeat configurations come from the sync data. At startup, after each sync, and when the
date changes, every config that is due today and has not yet produced today's instance
spawns a task with the deterministic id `rpt_<cfgId>_<YYYY-MM-DD>` (so two clients never
double-create), the config's title, project, tags, estimate and notes, due today; the
config's `lastTaskCreationDay` is then updated. Due rules: DAILY every N days from the
start date; WEEKLY on the flagged weekdays every N weeks; MONTHLY on the start day of month
(clamped), the last day, or the nth weekday (`monthlyWeekOfMonth` 1–4 or -1 with
`monthlyWeekday`); YEARLY on the start date. Only the current day is checked; there is
no catch-up for days when no client ran. Description strings: "Repeats daily", "Repeats
every Monday", "Repeats weekly on Mon, Wed", "Repeats every 2 weeks on Monday", "Repeats
monthly on the 5th", "Repeats monthly on the second Tuesday", "Repeats yearly on 5 March".

**Catch-up.** Instances are created on launch and on every refresh, for each config's
*newest* missed day (upstream `getNewestPossibleDueDate`): scanning back from today to the
day after `lastTaskCreationDay`, never before `startDate`, and at most one cycle length
(`repeatEvery` days, weeks, months or years). A weekly Monday task opened on Wednesday is
created dated Monday and appears in Today with its overdue date; a daily task closed for a week yields one
instance, today. The instance id is `rpt_<cfgId>_<day>` and `lastTaskCreationDay` becomes
that day, so a client that was offline never duplicates what another client created.

### 2.5b Editing the repeat schedule

Opened from the task dialog's Repeat row, the context menu ("Repeat…" / "Edit Repeat…",
top-level tasks only) or Ctrl+Shift+R. The Repeat dialog shows a live description of the
schedule and offers: Repeats (Daily, Weekly, Monthly, Yearly), Every N (unit follows the
cycle), weekday chips (weekly, at least one required), "On the last day of the month"
(monthly: "Monthly on" = the same date, the last day, or a weekday of the month with
First–Fourth/Last and a weekday, i.e. upstream's `monthlyWeekOfMonth`/`monthlyWeekday`),
Starts (calendar), Paused. Cancel / Repeat (or Save) in the header; existing
schedules also get a destructive Stop Repeating button.

A new schedule is created with upstream's defaults: weekly on Monday to Friday, start day
= the task's due day or today, title/project/tags/estimate/notes copied from the task,
`lastTaskCreationDay` = today so the current task counts as today's instance. Ops:
`[TaskRepeatCfg][Task] Add TaskRepeatCfg to Task` (`{taskId, taskRepeatCfg}`, links the
task), `[TaskRepeatCfg] Update TaskRepeatCfg`, and `[Task Shared] deleteTaskRepeatCfg`
(`{taskRepeatCfgId}`, clears `repeatCfgId` on tasks).

### 2.6 Undo, feedback, errors

- Undo toasts, not confirmation dialogs, for: delete task, mark done, archive, plan for
  today, remove from today, move to project, add tag by drop.
- Confirmation dialogs only for deleting a project or tag.
- Toasts for sync outcomes; a persistent **banner** with a Preferences button for sync
  problems the user can fix (wrong or missing encryption password, unsupported file
  version or newer schema, sync not configured, fresh device with no data set).
- Sync progress: the caption under the list says "Syncing…" immediately and the header's
  sync button is disabled; a spinner replaces its icon only if the sync passes one second.
  The content header bar carries exactly two controls, Sync Now and View Options (plus
  Cancel while selecting), which is the HIG's "small number of controls" for a header bar.
  Sync Now is also in the primary menu and on Ctrl+R. The button is hidden while sync is
  off. Afterwards "Last synced just now" for the first ten seconds, then "N seconds /
  minutes / hours / days ago", refreshed every 30 seconds. The caption is hidden on
  empty views and when sync is off.
- Reminders (`remindAt`) fire desktop notifications, checked every 30 seconds (see 2.3b for
  how they are set).

### 2.6b Empty states and "all done"

Every view has its own empty state (icon, title, description) that says what to do next.
The description ends with the sync hint "turn on sync in Preferences to bring in your
tasks" when sync is not configured, or "press Ctrl+N" when it is.

| View | Icon | Title | Hint |
|---|---|---|---|
| Today | star | Nothing planned for today | Add a task above; drag tasks here from Coming Up; Ctrl+T on any task |
| Morning | sun | Nothing planned for the morning | Tag a task "Morning", or Ctrl+Shift+M on a task |
| Tonight | moon | Nothing planned for tonight | Tag a task "Evening", or Ctrl+Shift+T on a task |
| Coming Up | calendar | Nothing coming up | Tasks due in the next 7 (or 30) days appear here; set a due day in a task's details |
| Archive | archive box | No archived tasks | Completed tasks land here when archived with Ctrl+E |
| Search | magnifier | Search | Tasks, notes, subtasks, projects, tags and the archive |
| Project | folder | No tasks in <project> | Add a task above; drag tasks here from any other view |
| Tag | tag | No tasks tagged #<tag> | Add a task above; drag tasks here to tag them |

**All done.** When a view has completed tasks but nothing open, the list shows a panel
above the Completed section instead of an empty state: a large checkmark, a title, a line
of copy, and a suggested-action Archive Completed button (same action as Ctrl+E, which
archives and then syncs). Copy by view:

- Today: "All done for today" / "You completed N tasks. Time to switch off."
- Tonight: "All done for tonight" / "Enjoy the rest of your evening."
- Project or tag: "All caught up" / "Every task here is complete."

The panel is a plain vertical box, not a status page, because a status page collapses
when placed inside the scrolling list column. After archiving, the view falls back to its
normal empty state.

### 2.6c Accomplishments (F-085)

Enable Accomplishments in task preferences to show its native navigation entry.
The device setting starts off. Enabling it reveals available history immediately,
including archived tasks and synced tasks already present on the device.
The shared engine reads task completion dates. Reopening or deleting a task
removes its completion from the view. Each task ID, including each completed
recurring occurrence and explicitly completed subtask, contributes once.
Tasks without a recorded completion date are omitted.

- **Day:** four six-hour local time ranges.
- **Week:** calendar days. Apple and Android use the native calendar's first
  weekday. Linux follows GTK's translated week-start convention, which can
  differ from the date locale when the two locale settings intentionally differ.
- **Month:** groups of up to seven days beginning on the first of the month.
- **Year:** calendar months.
- **All time:** calendar years covering the retained history.

The view opens to Day. The time chart uses the selected period's intervals.
The project chart shows the distribution of the period's completions by project.
Select a chart value or project to review its tasks. Every chart value exposes
a readable label and exact count. The charts use native theme colors.

Celebrate is available for periods with completed tasks. It plays a visual
marching-band procession in the app window when requested, with a static
celebration when Reduce Motion or the platform's equivalent is enabled.
Accomplishments needs no network, separate tracking, goals or streaks.

### 2.7 Search

Own screen with a search field replacing the quick-add box. Live results with a 120 ms
debounce, backed by a lowercase index rebuilt only when data changes. Every word of the
query must match somewhere in a task's title, notes, tag names or project name. Groups
with counts: Tasks (open first, then done, alphabetical; capped at 60 with a "showing 60 of
N, add another word" note), Projects, Tags (both navigate on activation), Archived (capped
at 30). Empty prompt "Search" (2026-09-29, formerly "Search Everything"); no-results state
"No Results Found".

### 2.8 Keyboard and input

"Ctrl" below is the configured modifier (2.9): with `modifier-key = super` every row reads
Super+…, and the Keyboard Shortcuts overlay and hints say so.

| Key | Action |
|---|---|
| Ctrl+N | New Task dialog |
| Ctrl+Shift+N | New project |
| Ctrl+F | Search screen, field focused |
| Ctrl+D | Toggle done on focused task |
| Ctrl+T | Plan focused task for today |
| Ctrl+Shift+T | Move focused task (or selection) between Today and Tonight |
| Ctrl+Shift+M | Move focused task (or selection) between Today and Morning |
| Ctrl+Shift+Right | Move focused task (or selection) to tomorrow |
| Ctrl+Shift+Down | Move focused task (or selection) to next week (the next Monday) |
| Ctrl+Shift+R | Repeat schedule for the focused task |
| Ctrl+Z | Undo the last change |
| Ctrl+M | Move focused task to a project (dialog) |
| Delete | Delete focused task |
| Enter | Open focused task |
| Alt+1…9 | Jump to the n-th sidebar entry |
| Ctrl+R, F5 | Sync now |
| Ctrl+, | Preferences |
| Ctrl+A | Select all (enters selection mode) |
| Ctrl+E | Archive completed tasks |
| Ctrl+Up / Ctrl+Down | Move focused task up / down (Manual Order) |
| Ctrl+Shift+D | Duplicate focused task |
| Ctrl+Shift+C | Copy focused task title |
| Ctrl+O | Open focused task details |
| Ctrl+Shift+A | Clear selection |
| Ctrl+L | Focus the quick-add box |
| F9 | Show or hide the sidebar |
| Ctrl+PageDown / Ctrl+PageUp | Next / previous view |
| Ctrl+? | Shortcuts dialog |
| Ctrl+W, Ctrl+Q | Close, quit |
| Menu, Shift+F10, right-click, long-press | Context menu on a task, project or tag row |
| Ctrl+Alt+T, Ctrl+Alt+M (system-wide) | Add a task from anywhere; show the window |

Context menu contents (revised 2026-09-29). Task: Open, Mark as Done/Not Done; a separated group with
Plan for Today/Remove from Today and a **Move To** submenu holding Morning or Today, Tonight or Today,
Tomorrow, the two following days by weekday name, Next Week, and Project… (top-level tasks); Repeat… / Edit Repeat… (top-level tasks); then
Delete. When the clicked row is part of a selection, every item acts on the whole selection. Project:
Open, New Task Here…, Edit…, Delete Project… (not Inbox). Tag: Open, Edit…, Delete Tag….

### 2.9 Preferences

- Tasks › Archive completed tasks immediately (`auto-archive`, off by default): completing
  a top-level task (check box, Ctrl+D, bulk Mark as Done, a notification's Done button,
  `mo done` through the running app) moves it and its subtasks to the archive at once
  with `moveToArchive`, then syncs as Archive Completed does. The toast reads "Task
  completed and archived"; undo restores it as an open task. Reopening a task never
  archives.
- Tasks › Play a sound when a task is completed (`completion-sound`, off by default):
  choose any of ten bundled acoustic clips with `completion-sound-choice`. The default
  selection is **6 · Bright Finish** (`bright-finish`), including for an absent or unknown
  saved choice. Turning sound off retains the choice. Native settings offer a sound
  picker and an explicit preview while enabled; changing the selection alone is silent.
  Clips are 0.22–0.55 seconds, arranged from VCSL CC0 recordings (see [NOTICE.md](../NOTICE.md)).
  Linux/macOS play once for a completion outcome, including bulk and auto-archived tasks.
  Reopening, undo, failures and other changes stay silent. Linux uses GTK media; Apple
  uses system sounds. iOS retains its in-app completion scope and respects Ring/Silent;
  notification, URL and App Intents completions remain silent. Android plays for
  interactive completion outcomes through native SoundPool and respects silent/vibrate
  mode and system volume. Automatic background work and `mo done` do not play a sound. Desktop notification
  Done retains its existing completion feedback.
- Desktop › Modifier key: `modifier-key` (`control` default, `alt`, `super`; `option`,
  `command` on macOS). Every app accelerator is written with `<Control>` and rewritten
  through one function at startup and on change; the Keyboard Shortcuts overlay and the
  empty-state hints ("press Super+N") follow. Portal global shortcuts (Ctrl+Alt+T/M) are
  not GTK accelerators and stay as they are. Desktop-reserved combinations (Super+A on
  GNOME) never reach the app; the row says so.

- Nextcloud Sync: master switch (off by default; nothing leaves the device until on),
  server URL, username, app password, sync folder, encryption password, sync
  automatically (at startup, every 150 seconds, and 10 seconds after the last local
  change so a burst of edits becomes one upload; archiving syncs at once), compress sync
  file, Sync Now. Rows are
  disabled while the switch is off. Secrets go to the system keyring.
- Appearance: color-code projects and tags (on by default).
- Linux › Typography: choose the application font with the native GTK font dialog and
  scale task content and interface text independently from 75–250% in 5% steps. Content
  covers task titles, subtitles, notes and task entry; interface covers navigation,
  preferences and controls. Changes apply immediately across open surfaces and persist
  locally outside task sync. Reset restores the system font and 100%/100%; a missing font
  falls back to the system font.
- macOS › Fonts: choose the app font family and face with the system Fonts panel.
  Content and interface sizes are independent (10–32 pt; both default to 13 pt).
  Content includes task titles, subtitles, notes and task entry; interface includes
  navigation, settings and app controls. Changes apply immediately to open windows and
  persist locally, outside task sync. The font panel's size changes content size.
  Reset restores the system font and both default sizes; missing fonts fall back to
  the system font. macOS-managed menu bars and window titles retain system typography.
- Backup: import and export task backup JSON. Import replaces local state and
  discards pending ops.
- **Reset This Device** in Data & Backups. Delete All Task Data removes the local
  workspace, archives, pending changes and the private recovery copy. Restore
  Default Settings keeps tasks and clears this device's app preferences and saved
  sync connections. Erase All Data & Settings does both. All three show a native
  confirmation explaining device scope. After confirmation, the app persists
  Sync Off and finishes stopping the active transports before applying changes.
  Synced copies on servers and peers and already exported files remain available.

### 2.10 Appearance

- Follows the system light/dark setting and accent color; nothing hard-codes a color.
- Project and tag colors come from the data (`theme.primary`, tag `color`) and are used for
  sidebar icons, subtitle dots and tag names, dialog chips and dropdown icons, all gated by
  one setting.
- Relative dates everywhere: Today, Tomorrow, Yesterday, weekday within six days, then
  "14 October" or "3 January 2027".
- App icon: orange tile (GNOME palette Orange 2 to 4), white check with three motion lines,
  plus a symbolic variant and a striped development variant.

### 2.11 Desktop integration

- **Search provider.** GNOME Shell `org.gnome.Shell.SearchProvider2` at
  `<app path>/SearchProvider` and a KRunner `org.kde.krunner1` runner at `<app path>/KRunner`,
  both served by the app process (D-Bus activated, window stays hidden). Results: up to eight
  open tasks matching every query word in the title, plus "Create task “…”". Activating a task
  opens it in Search; the create result adds it to Today.
- **Notifications with actions.** Reminders carry Done and Snooze 1 hour buttons; the default
  action opens Search on the title. A morning summary ("Good morning: 5 tasks today, 2
  tonight") is **off by default**, including for existing installations. Enable
  **Morning summary** in Settings/Preferences → Notifications and choose its local time
  (initially 08:00). While running, Momentum checks at or after that time, including on
  a later launch, at most once per local day. No open tasks means no notification.
  Turning it off preserves the chosen time and leaves task reminders unchanged. These
  preferences stay local to each device. See [NOTIFICATIONS.md](NOTIFICATIONS.md) (F-038).
- **Background mode** (Preferences → Desktop → Run in the background): requests the Background
  portal with autostart (`momentum --background`); closing the window hides it instead of
  quitting. The Background Apps status can show tasks due or scheduled today, all open
  tasks in Today including overdue, or the neutral "Momentum is running" message. The
  choice remains saved while background mode is disabled.
- **Launcher actions** (desktop file `Actions=`): New Task (quick-add), Today, Search; they map
  to app actions through D-Bus activation.
- **Quick-add window**: a one-line window from the system-wide shortcut, `--quick-add`, or the
  launcher action; Enter adds to Today, Escape closes.
- **Drop and paste**: text or a URL dropped on the list, or a multi-line paste into the add
  box, becomes one task (URL or paragraph, text in notes) or one task per short line.
- **Command line**: `momentum --add TITLE`, `--quick-add`, `--today`, `--search QUERY`,
  `--background`. **URL schemes**: `momentum://add?title=&notes=&due=&tags=`,
  `momentum://open-task?id=TASK`,
  `momentum://create-task?title=&notes=`, `momentum://complete-task?title=`.
- **Global undo**: Ctrl+Z pops the last batch off an undo stack (50 deep) fed by every undo
  toast, plus quiet changes with no toast (drag reorder). Delete, done, archive, day
  moves, tag and project drops, bulk actions and reorders are all on the stack; with
  auto-archive on, a completion's undo is the restore of the archived task.
- **`mo` CLI** (Linux and macOS, `crates/mo`): add / today / tonight / upcoming / list /
  search / done / undone / plan / rm / notes / projects / tags / sync / config, `--json` on every
  listing. `undone` and `rm` also match completed tasks; a missing session bus means "no
  app running", never an error. Uses the
  app's data directory (Flatpak release, then Devel, then the platform data dir; `MO_DATA_DIR`
  overrides). On Linux, when the app is running, actions are forwarded as JSON over
  `org.gtk.Actions.Activate("cli")` on the app's bus name; otherwise `mo` writes the store
  directly and the app reloads on file change. Sync from `mo` reads the Flatpak app's
  GSettings keyfile for server/user/folder and the system keychain for passwords.
  The `task`, `subtask`, `project` and `tag` command groups each provide
  `create`, `list`, `show`, `update` and `delete`. They use the same engine with
  the desktop app running or closed. See [CLI examples](CLI.md#tasks-and-subtasks).
  `mo notes show|set|edit|clear` uses the checked engine for task notes. It addresses
  current tasks, completed tasks and subtasks. Archived task notes can be read.
  See [CLI reference](CLI.md#task-notes) for selectors, input and
  running-app behavior.
  Linux additionally provides `mo open TASK`, which resolves one current task and asks
  the exact stable or Devel GApplication profile to reveal it without writing the store;
  custom data directories are refused because they cannot map safely to one registered
  app. macOS uses the native Open Task Shortcut instead.
- **Localisation**: gettext pipeline live, German as the first translation (`po/de.po`);
  `po/POTFILES.in` completeness and `.po` compilation are CI checks, the template
  `po/momentum.pot` is committed, and translation happens on Weblate
  (`docs/TRANSLATING.md`).
- **Accessibility** (`docs/ACCESSIBILITY.md`): every control named for AT-SPI (task check
  boxes read "Done: <title>"), badges labelled, Menu/Shift+F10 context menus, high
  contrast disables colour coding live, `build-aux/a11y-dump.py` verifies the tree.

### 2.12 Sync with nearby devices (LibreSync)

An optional sync provider that needs no server: Preferences → Sync → LibreSync.
Sync is off by default; exactly one provider is selected at a time.

- **Transport, not merge authority.** LibreSync moves records; Momentum's op log stays the
  source of truth. Every op is one immutable record `Op/<op id>` (fields: `t`, `origin`,
  `op` JSON, `action` JSON) in namespace `io.github.dan_hart.Momentum`, adapter `ops`.
  Distinct ids never conflict, so the transport's last-writer-wins is loss-free. Received
  ops are applied through `momentum_oplog::apply` in `t` order, their vector clocks merged, and
  queued for a future Nextcloud upload if the user switches to that provider (skipped
  there if the server already lists the op id). Ops from this client, or already applied, are ignored.
- **Bootstrap snapshot.** Record `Snapshot/latest` holds a gzip+base64 JSON of the whole
  `AppData`, republished at most once a minute when the state hash changed. On first
  contact a device with no tasks and nothing pending adopts it whole (and skips ops older
  than the snapshot); otherwise it adds the projects, tags, repeat configs and tasks it
  lacks without emitting ops. `meta.p2p_bootstrapped` then blocks later snapshots so they
  cannot resurrect deleted items.
- **Bounded history.** A device tombstones its own ops older than 30 days.
- **Linking.** Trust on first use guarded by a single-use six-digit code valid five minutes while
  the Nearby Devices dialog is open (`DeviceHandler::approve_pairing`). Both sides pin the
  peer certificate fingerprint; a changed fingerprint is refused and reported. The device
  list (`p2p/devices.json`) keeps name, fingerprint, last address and last-seen time.
- **Discovery and routing.** Pick a nearby device or enter its LAN or tailnet IP
  and optional port. Use the authenticated remote IP for the return route with
  the matching advertised port, saved port or 52345. Try each pinned address
  first. Retry missing peers through discovery. A failed advertisement must
  leave direct pairing available.
- **Scheduling.** Start an exchange on link and on local task publication.
  Coalesce rapid edits with a minimum 32 ms between automatic task starts.
  Request immediate catch-up on startup and return to foreground. Retain
  five-minute catch-up and Sync Now. See [LibreSync](P2P.md) for per-link
  aliases and overrides, opt-in Tailscale preference and desktop daily backups.
  Pairing discovery runs independently. The listener accepts inbound syncs
  while active. Commit changes before acknowledging the inbox and update
  only metadata on empty exchanges.
- **Keys.** App key and device certificate/key in the keyring (`p2p-app-key`,
  `p2p-device-cert`, `p2p-device-key`, base64). Engine state encrypted at
  `p2p/state.bin`; journal at `p2p/journal.json`.
- **Identity.** `device_id` = the store's client id, `user_id` = host name (shown to
  peers), app id shared by Devel and release. Port 52345, else any free port.
- **Status.** The persistent footer shows the selected provider, progress and last
  successful exchange, including on empty lists. Failures remain visible with Details
  and Retry. Only the selected provider runs.

## 3. Data model (what to reimplement)

Momentum types the slices it needs and preserves everything else opaquely so a round trip
never loses fields.

- `AppData`: `task`, `project`, `tag`, `taskRepeatCfg` as entity states (`ids` +
  `entities`), and every other slice (`globalConfig`, `note`, `boards`, archives, …) as raw
  JSON.
- `Task`: `id, title, notes?, timeEstimate, timeSpent, timeSpentOnDay{day: ms}, isDone,
  doneOn?, projectId, tagIds[], parentId?, subTaskIds[], created, modified?, dueDay?,
  dueWithTime?, remindAt?, repeatCfgId?, attachments[]` + extra fields.
- `Project`: `id, title, taskIds[], backlogTaskIds[], noteIds[], isArchived,
  isHiddenFromMenu, isEnableBacklog, icon?, theme{primary,…}` + extra.
- `Tag`: `id, title, taskIds[], color?, icon?, created, theme` + extra. The `TODAY` tag is
  virtual: never stored in a task's `tagIds`; its `taskIds` is the Today order.
- `RepeatCfg`: `id, projectId?, title?, tagIds[], defaultEstimate?, notes?, isPaused,
  repeatCycle, repeatEvery, startDate?, lastTaskCreationDay?, monthlyLastDay,
  monday…sunday` + extra.
- Days are `YYYY-MM-DD` strings in local time; timestamps are epoch milliseconds.
- Fresh state: an `INBOX_PROJECT` project and a `TODAY` tag with upstream's default themes.

Authoritative field lists: upstream `packages/shared-schema` and `src/app/features/*/
*.model.ts`; Momentum's `crates/momentum-model/src/lib.rs`.

## 4. Operations Momentum emits and applies

Every change is an operation: `{id (uuid v7), a (action code), o (CRT/UPD/DEL/MOV), e
(entity type), d/ds (entity ids), p (payload), c (client id), v (vector clock), t
(timestamp ms), s (schema version 4)}`. The client id is `momentum_<random>`; the vector
clock increments the client's own counter on every op.

| Momentum action | Upstream action type | Payload |
|---|---|---|
| AddTask | `[Task Shared] addTask` | `{task, workContextId, workContextType:"PROJECT", isAddToBacklog:false, isAddToBottom, isIgnoreShortSyntax:true}` |
| AddSubTask | `[Task] Add SubTask` | `{task, parentId}` |
| UpdateTask | `[Task Shared] updateTask` | `{task:{id, changes}}` |
| DeleteTask | `[Task Shared] deleteTask` | `{task: {…task, subTasks:[…]}}` |
| MoveToProject | `[Task Shared] moveToOtherProject` | `{task:{…,subTasks}, targetProjectId}` |
| MoveToArchive | `[Task Shared] moveToArchive` | `{tasks:[{…,subTasks}]}` |
| RestoreTask | `[Task Shared] restoreTask` | `{task:{…,subTasks}, subTasks}` |
| PlanForToday | `[Task Shared] planTasksForToday` | `{taskIds, today}` |
| RemoveFromToday | `[Task Shared] removeTasksFromTodayTag` | `{taskIds}` |
| MoveInList | `[WorkContextMeta] Move Task in Today` | `{taskId, afterTaskId, workContextType, workContextId}` |
| AddProject / UpdateProject | `[Project] Add Project` / `Update Project` | `{project}` / `{project:{id,changes}}` |
| DeleteProject | `[Task Shared] deleteProject` | `{projectId, noteIds, allTaskIds, projectDeleteWins:true}` |
| AddTag / UpdateTag / DeleteTag | `[Tag] Add Tag` / `Update Tag` / `Delete Tag` | `{tag}` / `{tag:{id,changes}}` / `{id}` |
| UpdateRepeatCfg | `[TaskRepeatCfg] Update TaskRepeatCfg` | `{taskRepeatCfg:{id,changes}}` |

Local `apply()` semantics mirror upstream's meta-reducers: adding a task appends to the
project list (top or bottom), each tag's list, and the Today list if due today; updates
maintain tag lists, Today membership, project lists, `doneOn` and `modified`; deletes and
archives detach from every list; archives move tasks into `archiveYoung.task`. The full
short-code table (155 action types) is generated from upstream into `action_codes.rs`.

## 5. Sync protocol (Nextcloud, file based)

Section 2.12 describes the peer-to-peer path; this section is the server path both share
the op format with.

- Remote path: `<server>/remote.php/dav/files/<user>/<folder>/sync-data.json`, HTTP
  Basic auth with an app password.
- Upload guards (B-092): every PUT carries `OC-Checksum: SHA1:…` and
  `X-Expected-Entity-Length`, which Nextcloud verifies, and the client reads the stored
  size back with a Depth-0 PROPFIND (`getcontentlength`); a mismatch is reported as
  `UploadIncomplete` and the pending edits stay. A cut-off body is never the sync file.
- Budgets: a foreground exchange may take 300 s overall (20 s to connect, 45 s to the
  first response byte); an iOS background wake passes 25 s. A damaged server copy is
  recovered with `replace_remote`, which copies it aside as `sync-data.json.damaged`
  and publishes one device's full data set.
- File body: prefix `pf_` + `C` if gzip + `E` if encrypted + `2__`, then the payload.
  Payload = JSON → optional gzip+base64 → optional encryption.
- JSON envelope (version 2): `{version:2, syncVersion, schemaVersion:4, vectorClock,
  lastModified, clientId, state, archiveYoung?, archiveOld?, recentOps[≤2000], oldestOpSyncVersion?}`.
  Momentum keeps the archives in `state.rest` locally and moves them back into the
  envelope on upload.
- Encryption: Argon2id (64 MiB, 3 iterations, 1 lane, 32-byte key, 16-byte random salt)
  then AES-256-GCM with a 12-byte nonce; wire = base64(salt ‖ nonce ‖ ciphertext+tag).
  Legacy files: PBKDF2-HMAC-SHA256, 1000 rounds, salt = password, base64(nonce ‖ ct).
- When sync runs (with "Sync automatically" on): at startup; every 150 seconds (to pull
  remote changes); 10 seconds after the last local change, debounced, so a burst of edits
  becomes one upload; immediately after Archive Completed; and on demand (Ctrl+R, header
  button, menus). The debounced sync is skipped when nothing is pending and deferred while
  another sync is running. A port should keep the same three triggers and the same order:
  pull first, then rebase and push.
- Cycle: download (ETag from `OC-ETag` or `ETag`); if the remote `syncVersion` differs
  from the last seen one, take the remote `state` and replay pending local ops onto it,
  merging vector clocks; if there are pending ops, append them to `recentOps` tagged with
  `sv = syncVersion+1`, trim to 2000, write the full state, and `PUT` with `If-Match` (or
  `If-None-Match: *` for a new file); on 412 retry the whole cycle, up to three times.
  Momentum never replays other clients' ops; the remote snapshot already contains them.
- Guards: refuse to create the remote file from a device that has no `globalConfig`
  slice (fresh install); reject the v3 split-file format and schema versions above 4 with
  actionable errors; demo mode never syncs.
- Verified: two-client convergence test against a mock WebDAV server, including the
  encrypted path, in `crates/momentum-sync`.

## 6. Local storage

Three JSON files in the app data directory: `state.json` (the `AppData` snapshot),
`pending.json` (unsynced ops, each with its typed action for replay), `meta.json`
(client id, vector clock, last sync version, last ETag). Writes are atomic (temp file +
rename). GSettings hold non-secret preferences; the keyring holds secrets.

## 7. Explicitly out of scope for the MVP

Time tracking and the timer, pomodoro and break reminders, idle detection, boards,
metrics and worklog, issue providers (Jira, GitHub, …), standalone notes, attachments,
planner day view, the SuperSync server, Dropbox/OneDrive/WebDAV-generic/LocalFile
providers, the v3 split sync format, and Flathub publication. All of their data is
preserved untouched.

## 7b. Distribution

- **Own Flatpak repository** served from GitHub Pages (`gh-pages` branch, OSTree archive
  mode). A workflow on every `v*` tag builds x86_64 then aarch64 in sequence into the same
  repo, signs commits with a dedicated GPG key held in repository secrets, generates static
  deltas, prunes to three builds, and pushes. Users install with a `.flatpakref` (one click
  in GNOME Software or Discover) or `flatpak remote-add` with the `.flatpakrepo`; updates
  arrive automatically.
- **GitHub Releases** get standalone `.flatpak` bundles for both architectures from a
  second workflow on the same tag.
- **Flathub** files are kept ready (offline manifest pinned to the tag, vendored
  `cargo-sources.json`) but not submitted; Flathub's generative-AI policy applies.
- Release procedure: bump `meson.build`, `Cargo.toml` and the metainfo `<release>`, add a
  changelog entry, point the metainfo screenshot URLs at the new tag, commit, tag, push.

## 8. How the same product runs on two platforms

Momentum is one product with two native front ends. Everything that decides *what* the app
does lives in `crates/momentum-core`, a crate with no toolkit and no locale in it; each
platform decides only *how* it looks. This is what section 1's "feel native, first" turns
into once there is more than one platform.

**The core (`crates/momentum-core`).** One `Engine` owns the store and answers every
question a UI asks — `sidebar()`, `listing(view, archive_limit)`, `search(query)`,
`task_detail(id)`, `task_menu(id)` — and performs every change the user makes. A change
returns an `Outcome`: whether anything changed, a structured `Message` for the toast, the
id of the undo batch to attach to it, and whether to sync at once. The engine also spawns
repeating tasks, reports due reminders, runs the Nextcloud cycle off the main thread, and
hosts the nearby-device transport. It is `Send + Sync`, so Swift can call it from any
thread.

**Nothing in the core is a sentence.** It hands over a `DayLabel` (a day plus its relation
to today), a `ClockTime`, a `RepeatDescription`, an `EmptyState`, a `Message`. Each UI
renders those in its own language and date format: `crates/app/src/messages.rs` with
gettext on Linux, `Strings.swift` with `String(localized:)` on macOS. Both switches are
exhaustive, so a new case in the core stops the other platform compiling rather than
quietly showing a blank label.

**Linux** stays GTK 4 and libadwaita: the GNOME HIG, the system accent colour, portals,
undo toasts, no custom widgets. **macOS** is SwiftUI against the same engine through
UniFFI (`crates/momentum-ffi` builds the library; `macos/scripts/build-core.sh` generates
the bindings from it, so they can never drift). The views are the Mac's own: a
`NavigationSplitView` sidebar, inset lists with native multi-selection, real menus with
the configured modifier, `searchable`, `draggable`/`dropDestination`, sheets, Settings
tabs, a menu bar item. See `macos/README.md`.

**Platform services map, they do not port.** Keyring → Keychain (service `momentum`, the
same items `mo` uses). GSettings → `UserDefaults`, under the same key names. XDG data dir →
`~/Library/Application Support/momentum`, the directory `mo` already used. `GNotification`
→ `UNUserNotificationCenter`, same Done and Snooze buttons. GNOME Shell search provider and
KRunner → Core Spotlight. GlobalShortcuts portal → Carbon hot keys (⌃⌥T, ⌃⌥M). Background
portal with autostart → `SMAppService` plus an optional menu bar item. Accent colour →
`.accentColor`.

**Desktop sync selection.** Settings/Preferences → Sync chooses one provider: Off, Nextcloud, or
LibreSync. Only the selected provider runs, for manual, automatic, and CLI-triggered
sync. Changing providers preserves tasks, credentials, and linked devices. The main
window shows the selected service, progress, last successful sync, and persistent
failure details with Retry, including on empty lists. Demo previews never sync.
On Linux, legacy dual-enabled settings resolve to LibreSync until the user makes an
explicit choice, matching macOS. An in-flight Nextcloud cycle finishes before Linux
starts a newly selected LibreSync service. Linux runtime acceptance is tracked as
Implemented, not Verified, in the feature ledger.

**Spotlight creation on macOS 26.** Existing open tasks are indexed with Core Spotlight;
activating one opens Search on its current title. Task creation is a discoverable
Create Task App Intent: choose the action in Spotlight, supply the title (including
optional `#tags` and an estimate), and run it to add to Today. This is the native macOS
equivalent of the GNOME provider's query-dependent create result, not a custom Spotlight
query provider. An active editor saves before navigation; unfinished creation drafts
remain until the user finishes or cancels them.

**The `mo` CLI reaches a running app on both.** `momentum_core::ipc` serves a Unix socket
in the data directory, which the macOS app listens on and the GNOME app offers alongside
its existing D-Bus channel; `mo` tries the socket first and writes the store directly when
no app answers.

**Modifier key.** The preference offers Command, Control and Option on macOS and Ctrl, Alt
and Super on Linux; every one of the app's own shortcuts follows it, while system
shortcuts (Settings, Quit, Select All) keep their platform keys.

**For a future iOS port**, the same core applies: link `momentum-ffi`, drive the same
`Engine`, reuse `Strings.swift` almost unchanged, and replace only the platform services
(Background portal → BGTaskScheduler; no global shortcuts). `momentum-p2p` is plain Rust on
LibreSync, whose Bonjour service (`_libresync._tcp`) and record shape are already shared,
so an iOS device would link with a Linux or macOS one as they link with each other.

**Behaviours that must survive any port** (the core's tests cover all of them): Enter to
create with Create disabled on an empty title; `#` autocomplete; relative dates; the Today
order rule and the Morning/Tonight split on their tags, one slot at a time; the day moves
with batch undo; multi-selection with bulk actions; undo for every destructive action; the
fresh-device guard; deterministic repeat instance ids; the search index and its result
caps; secrets never in plain storage; sync off by default.

## 8b. Test contract

`docs/TESTING.md` describes the suite. For a port, the layers that need no toolkit are the
specification to keep green: `momentum-model` (dates, repeats, Today and Overdue), `momentum-oplog`
(every action's payload and reducer), `momentum-store` (persistence, peer ops, snapshots),
`momentum-sync` (the whole Nextcloud cycle against an in-process WebDAV mock), `momentum-p2p`
(journal, adapter, pairing, two live nodes) and the `mo` CLI. The Linux UI tests in
`crates/app/src/tests/ui.rs` list the behaviours of section 2 by name; a native UI on
another platform should have an equivalent for each.

## 9. Version notes

- **0.1.0** (2026-09-08): first preview; everything in sections 2 to 6 except the items
  below.
- **0.1.1** (2026-09-09): repeat schedule editor (2.5b) including monthly on the nth
  weekday; per-view empty states and the all-done panel (2.6b); Move to Next Week (2.4c);
  notes copy button, larger editor and notes badge (2.3); sync 20 s after the last local
  change (5); sidebar show/hide toggle (2.1); context-menu Move grouping (2.8); own Flatpak
  repository (7b).
- **0.1.5** (2026-09-09): desktop integration (2.11): `mo` command line for Linux and
  macOS, GNOME search provider and KRunner runner, notification Done/Snooze buttons and
  the morning summary, background mode with autostart and status line, launcher actions,
  quick-add window, drop and paste to create tasks, `momentum --add/--today/--search/
  --quick-add/--background`, `momentum://` URL actions, Ctrl+Z
  global undo, German translation; the app window now exists hidden from startup so
  services have a store to talk to; a store file monitor reloads external writes.
- **0.2.0** (2026-09-14): sync with nearby devices over LibreSync (2.12), including the
  Nearby Devices dialog, pairing codes, bootstrap snapshot and Nextcloud relay; scheduled
  times and reminders in the task dialog (2.3b); Overdue section in Today (2.1); repeat
  catch-up for missed days (2.5); accessibility pass with the AT-SPI check script (2.11);
  translation pipeline with the Weblate workflow (2.11); Nextcloud upload skips ops the
  server already lists (5).
- **0.3.0** (2026-09-15): modifier-key preference for every shortcut (2.8, 2.9); the test
  suite (8b, `docs/TESTING.md`: 110+ portable tests plus 40 headless window tests, run by
  CI) and the defects it found: duplicated subtask links on restore and snapshot merge,
  delete and reorder missing from Ctrl+Z (2.6), timed tasks losing their day in the
  editor (2.3b), `mo undone`/`rm` on completed tasks and `mo --json` for projects and
  tags (2.11), the shortcuts overlay rewrite.

- **0.3.5** (2026-09-15): Morning slot (2.1, 2.4c): view, section at the top of Today,
  Ctrl+Shift+M, context menu, drop target, one slot per task; Morning and Tonight sidebar
  entries shown only on days that use them, with a fall-back to Today; `mo morning` and
  `mo add --morning` (2.11).
- **Unreleased** (2026-09-15): "Archive completed tasks immediately" preference (2.9):
  completion moves the task and its subtasks to the archive with one `moveToArchive` op
  and syncs; the toast's undo restores it open.
- **Unreleased** (2026-09-15): a native macOS app, and the shared core that makes it
  possible (8). `crates/momentum-core` now owns every behaviour in section 2 — view
  listings, changes and their undo batches, repeats, reminders, sync orchestration, nearby
  devices, and a Unix socket for `mo` — with its own test suite; the GTK app renders it
  instead of holding the logic itself, and `macos/` is a SwiftUI app driving the same
  engine through UniFFI, with unit tests that need no running app.

### Bundled font choices (F-022)

Every native typography page offers System Font, Atkinson Hyperlegible Mono and
OpenDyslexic, bundled with licenses for offline use. Existing installed-font
pickers (Apple/GTK) and Android built-in families remain available. Changing
family preserves separate content/interface sizes and OS text scaling. Existing
reset behavior still restores system family and default sizes. Font preferences
stay local and are excluded from portable settings/sync. Native OS-owned chrome
uses platform typography; app-owned semantic text follows the selected family.
