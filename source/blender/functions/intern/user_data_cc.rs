//! Rust port of upstream Blender file `source/blender/functions/intern/user_data.cc`.
//! Default user-data implementation: no thread-local data.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/intern/user_data.cc";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written";

use std::any::Any;

pub trait LocalUserData: Any {
    fn as_any(&self) -> &dyn Any;
}

/// Base user data. Subclasses may override `get_local`; the base
/// implementation provided by this file returns no local data and
/// ignores the allocator entirely.
pub trait UserData: Any {
    fn get_local(&self) -> Option<Box<dyn LocalUserData>> {
        default_get_local()
    }
    fn as_any(&self) -> &dyn Any;
}

/// The out-of-line default: no thread-local companion exists.
pub fn default_get_local() -> Option<Box<dyn LocalUserData>> { None }

#[cfg(test)]
mod tests {
    use super::*;
    struct Bare;
    impl UserData for Bare {
        fn as_any(&self) -> &dyn Any { self }
    }
    #[test]
    fn default_has_no_local() {
        assert!(Bare.get_local().is_none());
        assert!(default_get_local().is_none());
    }
}
