<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Designing Momentum

Momentum is a calm, keyboard-friendly task planner for capturing work, planning
the day, and finishing tasks. Keep the meaning of actions, the order of
information, and the outcome of a task change familiar across devices. When a
shared presentation conflicts with a platform convention, use the native
control or interaction and preserve the action and its outcome. Record the
choice here so the next contributor can follow it.

## Supported targets

| Client | Native stack | 0.5.0 distribution |
| --- | --- | --- |
| Linux | Rust, GTK 4 and libadwaita, with Blueprint templates | Public Flatpak for x86_64 and aarch64 |
| macOS | SwiftUI with AppKit and system services where needed | Public universal Mac app and Homebrew cask, plus internal TestFlight |
| iOS and iPadOS | SwiftUI with UIKit integration | Internal TestFlight |
| Android | Kotlin and Jetpack Compose Material 3 | APK and AAB release artifacts, with signing required for unsigned APKs |

The desktop `mo` CLI also uses the shared task model and ships for Linux and
macOS. The visual patterns in this guide apply to the native apps. See the
[release workflow](.github/workflows/release.yml), [release guide](docs/RELEASING.md),
and [0.5.0 distribution handoff](docs/PROGRESS.md#2026-12-06-momentum-050-release-and-testflight-f-083).

## What stays consistent

### Linking nearby devices

Both devices show a six-digit code and search for each other. Keep the usual
path short. Choose a device by name on one screen, then enter the code shown
on the other. Keep the code visible as text and distinguish it from the field
for the other device's code. A successful link consumes the code, moves the
device to the linked list and starts sync. Keep a retry path for a wrong code
and let the user start again after five minutes.

Use native lists and entry dialogs on GTK and Apple platforms, and an inline
choice and code field on Android. Keep IP entry secondary. Show this device's
addresses so people using a tailnet can pair when the list is empty. Preserve
the separate unlink action. Offer Edit device beside it, keeping the local
name and preferred address separate from the paired identity. Explain the
device-wide Tailscale sharing preference at the switch. Show the last successful peer IP separately from saved routing preferences. See [pairing and recovery](docs/P2P.md).

### Terminology and task states

- Use **task** and **subtask**. A **project** is a task's home. **Tags** are
  labels a task can carry in combination. Use **Inbox** for the default
  project on a fresh install.
- **Today** is the place to act on today's plan and surface overdue work.
  **Upcoming** and **Coming Up** currently name the same future-date
  destination. **Search** finds existing work. See the [shared list
  projections](crates/momentum-core/src/listing.rs) and [grouping rules](docs/GROUPING.md).
- An **open** task still needs work. A **completed** task is marked done.
  **Archive** keeps completed work out of active lists while retaining it for
  review. **Delete** removes the task. **Reopen** returns a completed task to
  open work. Overdue, scheduled, and repeating describe timing and recurrence.
  See the [task model](crates/momentum-model/src/lib.rs) and
  [view and outcome types](crates/momentum-core/src/types.rs).

### Actions and feedback

- Make **Add Task** easy to find wherever creation is available. Let the
  current list supply the applicable project, date, or tag when the shared
  engine supports it. Make the title the first editing priority, and keep
  unfinished input available when saving fails.
- Voice Quick Add saves recognized tasks as a single undoable batch after release.
  Keep in-progress status inline; don't interrupt successful capture with a review
  screen. If extraction or saving fails, leave selectable text and an inline error.
- Make completion a direct action with immediate list feedback and an
  **Undo** affordance when the engine returns an undo batch. Distinguish
  **Archive** from **Delete** in menus, labels, and feedback. Use native
  confirmation for destructive actions with broad or irreversible effects.
- Tasks can be created and edited offline without an account. Show the
  result of the local save independently of sync. Use localized and
  actionable errors, and retain recoverable errors long enough to act on them.
  The [Rust engine](crates/momentum-core/src/engine.rs) owns mutations, Undo,
  and persistence outcomes. The clients present those outcomes through
  native UI. See also the [task workflow specification](docs/MVP.md).

### Hierarchy and semantic color

Put the current view and task titles first. Use section headings for grouping,
then use spacing, type, and indentation to show how tasks relate. Keep project,
due date, estimate, repeat, reminders, tags, and notes secondary. Make the
primary action easy to find. Keep selection, editing, and completion visually
distinct.

| Role | Use |
| --- | --- |
| Surface and text | Use native surfaces and primary and secondary text. Keep supporting text readable in regular, dark, selected, and high-contrast states. |
| Accent and selection | Use the platform theme for emphasis, focus, selection, and primary controls. Pair selection with a mark or an accessible selected state. |
| Completion | Use a checked control or symbol, clear action labels, and list placement. Keep completion feedback brief and respect motion and sound preferences. |
| Attention and destructive actions | Use the platform warning, error, or destructive role with a label, message, or symbol. Keep overdue dates readable and distinguish a task condition from a failed operation. |
| Project and tag identity | Use saved colors through the platform's label helper, with the name and an appropriate icon or marker. Preserve a readable fallback when colorful labels are off or contrast requires it. |

### Accessibility

Expose names, roles, values, and states to assistive technology. Give icon-only
controls accessible names and add desktop tooltips. Maintain logical focus
through editing, dismissal, and list changes. Provide a visible or discoverable
alternative to swipe and drag, and support the platform keyboard and text
composition conventions. Honor OS text scaling, app typography settings, and
reduced motion. Use the platform's target sizes and leave room for long English
and German strings. Verify changed flows with keyboard or touch, screen reader,
large text, compact and wide layouts, and light, dark, and high-contrast
appearance on the platforms involved. See the [project testing guide](docs/TESTING.md).

## Native implementation

### Linux

- Keep the libadwaita header bars, boxed lists, and sidebar in the
  [window Blueprint](data/resources/ui/window.blp). Its `Adw.OverlaySplitView`
  collapses the sidebar into an overlay at narrow widths. Use native
  keyboard accelerators, focus, and pointer menus. [Application actions and
  accelerators](crates/app/src/application.rs).
- Reuse the [task rows and toasts](crates/app/src/window.rs),
  [task form](crates/app/src/task_form.rs), and
  [preferences dialog](data/resources/ui/prefs.blp). Use libadwaita dialogs
  for forms and decisions, and keep long forms scrollable.
- Follow the system appearance and accent through libadwaita. Keep app-specific
  rules in the small [stylesheet](data/resources/style.css) and use existing
  native color roles. Preserve system scaling and app font choices through
  [GTK typography](crates/app/src/typography.rs). [GNOME HIG](https://developer.gnome.org/hig/) · [Momentum Linux accessibility](docs/ACCESSIBILITY.md).

### macOS

- Use the resizable [NavigationSplitView and toolbar](macos/Momentum/Views/ContentView.swift)
  with its collapsible sidebar. Reuse the [task list](macos/Momentum/Views/TaskListView.swift),
  [row](macos/Momentum/Views/TaskRowView.swift), and
  [task sheet](macos/Momentum/Views/TaskFormSheet.swift). Use window sheets for
  task editing and system alerts for decisions. Let rows and forms accommodate
  narrow windows and large fonts.
- Keep keyboard and pointer access through native controls, context menus,
  and [menu commands](macos/Momentum/App/Commands.swift). Inline Quick Add and
  the menu bar provide fast desktop access without a mobile-style floating button.
- Use system surfaces and accent, [label colors](macos/Momentum/Views/LabelColors.swift),
  and [MomentumKit typography](macos/Packages/MomentumKit/Sources/MomentumKit/Typography.swift).
  Keep the system font as the default and system chrome in its native type.
  [Apple HIG for macOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-macos) · [Apple accessibility guidance](https://developer.apple.com/design/human-interface-guidelines/accessibility).

### iOS and iPadOS

- Keep primary destinations in the [native tab view](ios/Momentum/App/RootView.swift).
  The [task workspace](ios/Momentum/Tasks/TaskWorkspace.swift) uses a leading
  list picker in compact layouts and a split workspace when space permits.
  Test iPad multitasking widths as well as full-screen layouts.
- Reuse the [task screen](ios/Momentum/Tasks/TaskScreen.swift),
  [floating Add Task control](ios/Momentum/Design/FloatingAddTaskButton.swift),
  and [task editor](ios/Momentum/Tasks/TaskEditor.swift). Add opens the full
  editor sheet with explicit fields for tags and estimate. Use native pickers,
  sheets, and alerts.
  Provide direct buttons and menus alongside gestures, and use the existing
  [hardware keyboard commands](ios/Momentum/App/MobileKeyboardCommands.swift).
- Use [AccentTheme](ios/Momentum/Design/AccentTheme.swift) for the app accent
  and readable foregrounds on system surfaces. Use
  [mobile typography](ios/Momentum/Design/MobileTypography.swift) for Dynamic
  Type and app font choices. [Apple HIG for iOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-ios) · [Apple HIG for iPadOS](https://developer.apple.com/design/human-interface-guidelines/designing-for-ipados).

### Android

- Build within the [Material 3 scaffold](android/app/src/main/java/com/codedbydan/momentum/ui/MomentumApp.kt).
  Its adaptive navigation suite can use a bar or rail, with a Lists drawer
  for projects, tags, and other task destinations. Respect system Back,
  window insets, and the software keyboard.
- Reuse the [task list](android/app/src/main/java/com/codedbydan/momentum/ui/TaskList.kt)
  and [task editor](android/app/src/main/java/com/codedbydan/momentum/ui/TaskEditor.kt).
  Android offers both inline [Quick Add](android/app/src/main/java/com/codedbydan/momentum/ui/QuickAdd.kt)
  and a Material floating action button for the editor. Use the editor's
  window-width-aware dialog, native-style Material pickers and decision
  dialogs, and accessible row controls and [keyboard commands](android/app/src/main/java/com/codedbydan/momentum/ui/KeyboardCommands.kt).
- Use [MomentumTheme](android/app/src/main/java/com/codedbydan/momentum/ui/Theme.kt)
  for Material color roles, optional wallpaper colors, and separate UI and
  content typography that respects system font scaling. Use the existing
  [label-color helper](android/app/src/main/java/com/codedbydan/momentum/ui/LabelColors.kt).
  [Android mobile design](https://developer.android.com/design/ui/mobile) ·
  [Adaptive Compose layouts](https://developer.android.com/develop/ui/compose/layouts/adaptive/get-started-with-adaptive-apps) ·
  [Compose accessibility](https://developer.android.com/develop/ui/compose/accessibility).

## Worked example — complete a task in Today

Open Today with an unfinished top-level task called **Water the plants**.
Activate the completion control next to its title. After the local save, the
task leaves the open list. With automatic archiving off, it appears in
**Completed**. With automatic archiving on, it can move directly to **Archive**
and the success feedback indicates that it was archived. **Undo** restores the open task
in either case. A failed save should keep the original task state and show
an error. The [engine](crates/momentum-core/src/engine.rs) provides the outcome
and undo batch, and [listing](crates/momentum-core/src/listing.rs) determines where the row appears.

| Platform | Find and activate | See the result |
| --- | --- | --- |
| Linux | Click the leading GTK checkbox or use **Ctrl+D** on the focused task. | The row moves and libadwaita shows a toast with **Undo**. [Row and toast](crates/app/src/window.rs) · [Accelerator](crates/app/src/application.rs). |
| macOS | Click the native checkbox, press **Space** on the focused task list, or invoke the task menu command. | The row moves and Momentum shows an inline window toast with **Undo**. The Edit menu also exposes Undo. [Row](macos/Momentum/Views/TaskRowView.swift) · [List input](macos/Momentum/Views/TaskListView.swift) · [Toast](macos/Momentum/Views/ContentView.swift) · [Commands](macos/Momentum/App/Commands.swift). |
| iOS and iPadOS | Tap the leading circle button labeled **Complete Water the plants**, or use the leading swipe action. The hardware keyboard task command can act on a selection. | The row moves and the root feedback toast offers **Undo**. Routine feedback also posts an accessibility announcement. [Row and actions](ios/Momentum/Tasks/TaskScreen.swift) · [Feedback view](ios/Momentum/App/RootView.swift) · [Announcement](ios/Momentum/App/MobileAppModel.swift). |
| Android | Tap the leading Material checkbox, choose **Mark as done** from the row’s overflow menu, or use the task keyboard command. | The row moves and the Material snackbar offers **Undo**. [Checkbox](android/app/src/main/java/com/codedbydan/momentum/ui/TaskList.kt) · [Row actions and snackbar](android/app/src/main/java/com/codedbydan/momentum/ui/MomentumApp.kt). |

Use each platform's input and feedback above. The completion control signals
the same state change whether it looks like a desktop checkbox, an SF Symbol
button, or a Material checkbox.

## Follow-up design decisions

- **Destination and action wording.** Desktop uses **Coming Up** while mobile
  uses **Upcoming**. **Mark as Not Done** and **Reopen** also vary by surface.
  Decide which pairs need shared terminology, accounting for menu context
  and German wording. [Mac copy](macos/Packages/MomentumKit/Sources/MomentumKit/Strings.swift) ·
  [iOS task actions](ios/Momentum/Tasks/TaskScreen.swift) ·
  [Android strings](android/app/src/main/res/values/strings.xml).
- **Completion recovery.** Toasts and snackbars differ in duration,
  accessibility announcements, and where users can find Undo after feedback
  clears. Agree on the accessible recovery expectation and verify it on each
  platform. [Feature ledger](docs/FEATURES.md) · [Testing guide](docs/TESTING.md).
- **Appearance policy.** Desktop uses the system accent, iOS ships a Momentum
  orange default, and Android supports wallpaper colors and curated accents.
  Decide whether shared branding needs anything beyond the current semantic
  roles, and verify contrast with each native theme. [Native appearance and
  typography entries F-019 and F-022](docs/FEATURES.md#existing-capabilities-and-mobile-requirements).

## Keeping this guide current

Before changing UI, read the shared guidance and the sections for the affected
platforms. Reuse the platform's components and theme. Update this guide in the
same change when introducing or revising a shared pattern or a platform-specific
decision. Record the native convention and the outcome it preserves. See
[contributor instructions](CONTRIBUTING.md) and [agent instructions](AGENTS.md).
