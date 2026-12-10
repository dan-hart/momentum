// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Momentum's application core: everything the app does that is not a widget.
//!
//! The GTK app on Linux and the Swift app on macOS both drive one [`Engine`]. It owns the
//! store (`momentum-store`), answers what each view shows ([`Listing`], [`Sidebar`]), performs
//! every change with its undo batch, spawns repeating tasks, finds due reminders, runs the
//! Nextcloud cycle off the main thread and hosts the nearby-device transport. Text the
//! user reads is structured ([`Message`], [`DayLabel`], [`RepeatDescription`]) so each
//! toolkit localises and formats it its own way.
//!
//! With the `ffi` feature the same types carry UniFFI attributes; `crates/momentum-ffi`
//! builds the library the Swift package links against.

mod accomplishments;
pub use accomplishments::{
    AccomplishmentBucket, AccomplishmentPeriod, AccomplishmentProject, AccomplishmentTask, Accomplishments,
};
mod backup;
pub mod crud;
pub mod demo;
mod engine;
mod folder_migration;
pub use folder_migration::NextcloudFolderMigrationReport;
mod inbox_cleanup;
pub mod ipc;
mod listing;
mod settings;
pub use settings::*;
mod notification_schedule;
pub mod notifications;
mod occurrences;
mod portable;
pub use portable::*;
#[cfg(feature = "p2p")]
pub mod p2p;
mod sync_cancellation;
mod sync_policy;
pub use sync_policy::*;
mod task_links;
pub use task_links::{task_links, TaskLink, TaskLinkSource};
pub mod text;
pub mod types;

pub use engine::{Engine, QUICK_MATCHES};
pub use notifications::{
    NotificationAcceptance, NotificationAction, NotificationContent, NotificationObservation, NotificationPlan,
    NotificationRequest, ProjectedOccurrence,
};
pub use sync_cancellation::SyncCancellation;
pub use text::QuickAdd;
pub use types::*;

// Re-exported so the apps need only this crate for the model types they still touch.
pub use momentum_model;
pub use momentum_oplog;
pub use momentum_store;
pub use momentum_sync;

/// Parsing helpers exposed one by one for the bindings (free functions, not methods).
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn parse_estimate(text: String) -> Option<f64> {
    text::parse_estimate(&text)
}
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn format_estimate(ms: f64) -> String {
    text::format_estimate(ms)
}
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn parse_time(text: String) -> Option<ClockTime> {
    text::parse_time(&text)
}
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn parse_quick_add(text: String) -> QuickAdd {
    text::parse_quick_add(&text)
}
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn hash_word_at(text: String, cursor: u32) -> Option<HashWord> {
    text::hash_word_at(&text, cursor)
}
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn complete_hash_word(text: String, cursor: u32, name: String) -> Option<CompletedText> {
    text::complete_hash_word(&text, cursor, &name)
}
/// Content shared from another app (a share sheet, a service), drafted into one task.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn shared_task_draft(title: Option<String>, text: Option<String>, url: Option<String>) -> SharedTaskDraft {
    text::shared_task_draft(title.as_deref(), text.as_deref(), url.as_deref())
}
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn day_label(day: String) -> DayLabel {
    text::day_label(&day)
}
/// The day period a task's tag names put it in (Morning wins over Evening), for menus
/// that only have a row's tags at hand. The same rule shapes Today's sections.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn slot_of_tag_names(names: Vec<String>) -> Option<Slot> {
    listing::slot_from_names(names.iter().map(String::as_str))
}
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn today() -> String {
    momentum_model::today_str()
}
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn now_ms() -> u64 {
    momentum_model::now_ms()
}
/// The idle automatic-sync cycle every desktop and mobile app runs, in milliseconds.
pub const PERIODIC_SYNC_MS: u64 = 150_000;

/// Whether a window coming back should sync right away rather than wait for the next
/// cycle. With background sync off nothing ran while it was hidden, so always. With it
/// on, the timer may have been held back (App Nap, a sleeping laptop), so only when the
/// last successful exchange is older than one cycle, or there has never been one.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn window_return_sync_due(background_sync: bool, last_sync_ms: u64, now_ms: u64) -> bool {
    !background_sync || last_sync_ms == 0 || now_ms.saturating_sub(last_sync_ms) >= PERIODIC_SYNC_MS
}

/// `YYYY-MM-DD` shifted by `days`.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn day_offset(day: String, days: i64) -> String {
    match momentum_model::day_number(&day) {
        Some(n) => momentum_model::day_str(n + days),
        None => day,
    }
}

#[cfg(feature = "ffi")]
uniffi::setup_scaffolding!("momentum");

#[cfg(test)]
mod window_return_tests {
    use super::*;

    #[test]
    fn a_window_coming_back_syncs_when_nothing_could_have_run_or_the_cycle_was_missed() {
        let now = 10 * PERIODIC_SYNC_MS;
        assert!(
            window_return_sync_due(false, now - 1_000, now),
            "background sync off: nothing ran meanwhile"
        );
        assert!(window_return_sync_due(true, 0, now), "never synced");
        assert!(
            !window_return_sync_due(true, now - 1_000, now),
            "a fresh background exchange: wait for the cycle"
        );
        assert!(!window_return_sync_due(true, now - PERIODIC_SYNC_MS + 1, now));
        assert!(
            window_return_sync_due(true, now - PERIODIC_SYNC_MS, now),
            "one full cycle without an exchange"
        );
        assert!(
            !window_return_sync_due(true, now + 5_000, now),
            "a clock that went backwards is not a missed cycle"
        );
    }
}

#[cfg(test)]
mod notification_tests;
#[cfg(test)]
mod tests;

#[cfg(test)]
mod transport_tests;

#[cfg(test)]
mod mutation_tests;

#[cfg(test)]
mod portable_tests;

/// Whether a native decorative divider precedes this populated Today day-period section.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn day_period_separator_before(listing: &Listing, section_index: u32, group_by: GroupBy) -> bool {
    let is_populated_day_period = |section: &Section| {
        section.kind == SectionKind::Plain
            && !section.rows.is_empty()
            && matches!(
                section.group,
                Some(TaskGroup::Morning | TaskGroup::Today | TaskGroup::Evening)
            )
    };
    let index = section_index as usize;
    listing.view == View::Today
        && group_by == GroupBy::MorningNight
        && listing.sections.get(index).is_some_and(is_populated_day_period)
        && listing.sections[..index].iter().any(is_populated_day_period)
}

/// Stable catalog IDs; native code selects and keeps one message stable while visible.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn completion_message_ids(view: View, completion: DayCompletion, hour: u32) -> Vec<u32> {
    if !matches!(completion, DayCompletion::PeriodComplete | DayCompletion::DayComplete) {
        return vec![];
    }
    match view {
        View::Morning => (1..=20).collect(),
        View::Tonight => (81..=100).collect(),
        View::Today if completion == DayCompletion::DayComplete => {
            let mut ids: Vec<_> = (21..=40).collect();
            match hour.min(23) {
                12..=17 => ids.extend(41..=60),
                18..=23 => ids.extend(61..=80),
                _ => {}
            }
            ids
        }
        _ => vec![],
    }
}
