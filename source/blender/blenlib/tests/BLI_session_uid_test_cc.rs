//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_session_uid_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (SessionUID generation) below the
//! header consts.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_session_uid_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 26;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SessionUid {
    uid: u64,
}
impl SessionUid {
    pub fn is_generated(&self) -> bool {
        self.uid != 0
    }
}

static NEXT_UID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

pub fn bli_session_uid_generate() -> SessionUid {
    let uid = NEXT_UID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    SessionUid { uid }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_basic() {
        {
            let uid = bli_session_uid_generate();
            assert!(uid.is_generated());
        }
        {
            let uid1 = bli_session_uid_generate();
            let uid2 = bli_session_uid_generate();
            assert!(uid1 != uid2);
        }
    }
}
