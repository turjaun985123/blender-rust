//! Rust port of Blender's `source/blender/makesdna/DNA_session_uid_types.h`.
//!
//! A session UID is a DNA struct rather than a bare integer so that more
//! bits can be added later (for example a second 64-bit word) without
//! changing every use site; makesdna also does not recognise custom types
//! as DNA members. Layout is `#[repr(C)]` and matches the C++ struct.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_session_uid_types.h";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 57;

/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Session-wide unique identifier for a data-block.
///
/// The raw word is public to mirror the DNA field, but callers should treat
/// it as opaque: direct partial access would make widening the UID later
/// much harder to audit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(C)]
pub struct SessionUID {
    pub uid_: u64,
}

impl SessionUID {
    pub const fn new(uid: u64) -> Self {
        Self { uid_: uid }
    }

    /// Hash of the UID; currently the raw word itself.
    pub const fn hash(&self) -> u64 {
        self.uid_
    }

    /// Whether this UID was properly generated (i.e. is not the none value).
    pub const fn is_generated(&self) -> bool {
        self.uid_ != SESSION_UID_NONE.uid_
    }
}

/// Sentinel meaning "no UID assigned yet" (`blender::detail::SESSION_UID_NONE`).
pub const SESSION_UID_NONE: SessionUID = SessionUID { uid_: 0 };

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_uid_none_and_generated() {
        assert_eq!(SESSION_UID_NONE.uid_, 0);
        assert!(!SESSION_UID_NONE.is_generated());
        assert!(!SessionUID::default().is_generated());
        let uid = SessionUID::new(42);
        assert!(uid.is_generated());
        assert_eq!(uid.hash(), 42);
        assert_eq!(uid, SessionUID { uid_: 42 });
        assert_eq!(core::mem::size_of::<SessionUID>(), 8);
    }
}
