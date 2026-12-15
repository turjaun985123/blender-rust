//! Rust port of upstream Blender file `source/blender/blenlib/BLI_session_uid.hh`.
//! Upstream commit: 7d892b4e. Status: written (written, unverified; no build run).
//! Session UIDs: unique only within the current Blender session (not true
//! UUIDs; upstream points at `BLI_uuid.hh` for those). This header declares
//! the generator and pulls in the `SessionUID` type; both are provided
//! here, with the generator implemented as in `intern/session_uid.cc`.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_session_uid.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 25;
/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::atomic::{AtomicU64, Ordering};

/// A session UID (upstream `SessionUID`, `DNA_session_uid_types.h`):
/// a struct wrapping one `u64` so more bits can be added later without
/// changing call sites; 0 means "not assigned yet".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionUid {
    /// Raw value; upstream warns against accessing it directly.
    pub uid_: u64,
}

impl SessionUid {
    /// The unassigned sentinel (`detail::SESSION_UID_NONE`).
    pub const NONE: SessionUid = SessionUid { uid_: 0 };
    /// Whether the UID is properly generated (non-sentinel).
    pub fn is_generated(self) -> bool {
        self != Self::NONE
    }
    /// Hash value: the UID itself, as upstream.
    pub fn hash(self) -> u64 {
        self.uid_
    }
}

/// Last used UID, starting at the sentinel (as in `intern/session_uid.cc`).
static GLOBAL_SESSION_UID: AtomicU64 = AtomicU64::new(SessionUid::NONE.uid_);

/// Generate a new UID unique throughout the Blender session
/// (`BLI_session_uid_generate`). On wraparound the sentinel value is
/// skipped by fetching once more; collisions after overflow are possible,
/// exactly as upstream notes.
pub fn bli_session_uid_generate() -> SessionUid {
    let mut result = SessionUid {
        uid_: GLOBAL_SESSION_UID.fetch_add(1, Ordering::SeqCst).wrapping_add(1),
    };
    if !result.is_generated() {
        result = SessionUid {
            uid_: GLOBAL_SESSION_UID.fetch_add(1, Ordering::SeqCst).wrapping_add(1),
        };
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn generated_uids_are_valid_and_distinct() {
        assert!(!SessionUid::NONE.is_generated());
        assert_eq!(SessionUid::default(), SessionUid::NONE);
        let (a, b) = (bli_session_uid_generate(), bli_session_uid_generate());
        assert!(a.is_generated() && b.is_generated());
        assert_ne!(a, b);
        assert_eq!(a.hash(), a.uid_);
    }
}
