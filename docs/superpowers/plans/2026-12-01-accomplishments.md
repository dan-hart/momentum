# Accomplishments implementation plan

**Goal.** Add the approved chart-first Accomplishments experience to Momentum 0.5.0 on every native platform.

**Architecture.** The Rust engine reads dated completions from the live store and both archive tiers under one snapshot. Native clients supply their first weekday and render the date buckets, project groups, and matching tasks. The feature toggle is device-local, defaults off, and gates navigation and queries. GTK, SwiftUI, and Compose own presentation and accessible chart interaction. No activity log or sync protocol change is needed.

- [x] Test the Rust query against duplicate archive entries, open or undated tasks, calendar edges, and cross-year aggregation. Expose one read-only query through UniFFI.
- [x] Wire GTK preferences and navigation, render the time and project charts, and add an explicit in-window parade with a static equivalent when animations are disabled.
- [x] Wire macOS and iOS preferences and navigation. Render the charts with Swift Charts and the parade with native SwiftUI effects that respect Reduce Motion.
- [x] Wire Android preferences and the navigation drawer. Render with Compose and Material colors, and honor the system animation setting for the parade.
- [x] Verify core and generated binding consumers, per-platform build and available native interaction coverage, localized resources, and feature ledgers.
