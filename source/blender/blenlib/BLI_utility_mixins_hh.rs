//! Rust port of upstream Blender file `source/blender/blenlib/BLI_utility_mixins.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_utility_mixins.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 43;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Marker mixins. In Rust, non-copyability is the default (no `Clone`/
//! `Copy` derive); these markers document intent and, for `NonMovable`,
//! pin the value via `PhantomPinned`.

use std::marker::PhantomPinned;

/// Embed in a struct to declare it must not be copied. The marker itself
/// is neither `Clone` nor `Copy`, so deriving those on the owner fails.
#[derive(Debug, Default)]
pub struct NonCopyable(NonCopyableInner);
#[derive(Debug, Default)]
struct NonCopyableInner;

impl NonCopyable {
    pub const fn new() -> Self { Self(NonCopyableInner) }
}

/// Embed in a struct to declare it must not be moved after creation.
/// `PhantomPinned` makes the owner `!Unpin`; safe code must then go
/// through `Pin` to use it in place.
#[derive(Debug, Default)]
pub struct NonMovable(PhantomPinned);

impl NonMovable {
    pub const fn new() -> Self { Self(PhantomPinned) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markers_construct() {
        let _a = NonCopyable::new();
        let _b = NonMovable::new();
        fn assert_unpin<T: Unpin>() {}
        assert_unpin::<NonCopyable>();
    }
}
