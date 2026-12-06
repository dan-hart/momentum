// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! One foreground cadence policy for every native client. OS background scheduling
//! remains native; these durations never authorize waking a suspended app.

/// Ask the native foreground executor to check for a latched Nextcloud hint.
/// Implementations enqueue work and return immediately.
#[cfg_attr(feature = "ffi", uniffi::export(with_foreign))]
pub trait NextcloudPushDelegate: Send + Sync {
    fn hint_available(&self);
}

/// Coalescing window for recent exchanges and in-flight follow-ups.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn sync_edit_delay_ms() -> u64 {
    750
}

/// Time until another automatic edit or hint can start an exchange.
/// Time already spent in the current exchange counts toward the window.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn sync_first_edit_delay_ms(since_exchange_ms: u64) -> u64 {
    sync_edit_delay_ms().saturating_sub(since_exchange_ms)
}

/// Foreground reconciliation interval from monotonic idle time, not wall-clock time.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn sync_poll_delay_ms(idle_ms: u64) -> u64 {
    match idle_ms {
        0..60_000 => 5_000,
        60_000..300_000 => 15_000,
        _ => 150_000,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_have_a_bounded_subsecond_coalescing_window() {
        assert_eq!(sync_edit_delay_ms(), 750);
    }

    #[test]
    fn an_edit_after_a_quiet_exchange_interval_is_eligible_immediately() {
        assert_eq!(sync_first_edit_delay_ms(0), 750);
        assert_eq!(sync_first_edit_delay_ms(500), 250);
        assert_eq!(sync_first_edit_delay_ms(749), 1);
        for elapsed_ms in [750, 751, u64::MAX] {
            assert_eq!(sync_first_edit_delay_ms(elapsed_ms), 0);
        }
    }

    #[test]
    fn active_polling_backs_off_at_inclusive_monotonic_boundaries() {
        for idle in [0, 1, 59_999] {
            assert_eq!(sync_poll_delay_ms(idle), 5_000);
        }
        for idle in [60_000, 60_001, 299_999] {
            assert_eq!(sync_poll_delay_ms(idle), 15_000);
        }
        for idle in [300_000, u64::MAX] {
            assert_eq!(sync_poll_delay_ms(idle), 150_000);
        }
    }
}

/// Stable opaque connection identity shared by native consent preferences.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn nextcloud_connection_identity(server_url: String, user_name: String, folder: String) -> String {
    momentum_sync::optimized::collection_identity(&momentum_sync::NextcloudCfg {
        server_url,
        user_name,
        folder,
        password: String::new(),
        compress: false,
        encrypt_key: None,
    })
}
