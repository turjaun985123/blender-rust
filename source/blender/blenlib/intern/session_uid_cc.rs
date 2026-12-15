//! Rust port of upstream Blender file `source/blender/blenlib/intern/session_uid.cc`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Session-unique UID generator: a process-global atomic counter starting
//! at the "none" value (0), handing out pre-incremented values and
//! skipping 0 again after wraparound overflow.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/session_uid.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 35;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicU64, Ordering};

/// A session UID (upstream `SessionUID` from `DNA_session_uid_types.h`:
/// a wrapper around one `u64`, 0 meaning "not assigned").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionUid(pub u64);

impl SessionUid {
    /// The unassigned sentinel (`detail::SESSION_UID_NONE`).
    pub const NONE: SessionUid = SessionUid(0);
    /// Whether this UID was actually generated (non-sentinel).
    pub fn is_generated(self) -> bool {
        self != Self::NONE
    }
    /// Hash value: the UID itself, as upstream.
    pub fn hash(self) -> u64 {
        self.0
    }
}

/// Last used UID; starts at the sentinel, as upstream.
static GLOBAL_SESSION_UID: AtomicU64 = AtomicU64::new(SessionUid::NONE.0);

/// Core step on an explicit counter (factored out for testing overflow):
/// fetch-add 1, use the incremented value, and if that wrapped onto the
/// sentinel, fetch once more. Collisions after overflow are possible,
/// exactly as upstream notes.
fn generate_from(counter: &AtomicU64) -> SessionUid {
    let mut result = SessionUid(counter.fetch_add(1, Ordering::SeqCst).wrapping_add(1));
    if !result.is_generated() {
        result = SessionUid(counter.fetch_add(1, Ordering::SeqCst).wrapping_add(1));
    }
    result
}

/// Generate a new UID unique throughout the session
/// (`BLI_session_uid_generate`).
pub fn bli_session_uid_generate() -> SessionUid {
    generate_from(&GLOBAL_SESSION_UID)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn increments_and_skips_sentinel_on_overflow() {
        let counter = AtomicU64::new(0);
        assert_eq!(generate_from(&counter), SessionUid(1));
        assert_eq!(generate_from(&counter), SessionUid(2));
        assert!(SessionUid(2).is_generated());
        assert!(!SessionUid::NONE.is_generated());
        assert_eq!(SessionUid(7).hash(), 7);
        let near_wrap = AtomicU64::new(u64::MAX);
        assert_eq!(generate_from(&near_wrap), SessionUid(1));
        let (a, b) = (bli_session_uid_generate(), bli_session_uid_generate());
        assert!(a.is_generated() && b.is_generated() && a != b);
    }
}
