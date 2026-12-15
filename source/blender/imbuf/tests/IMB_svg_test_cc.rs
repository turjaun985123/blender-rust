//! Rust equivalent of upstream `source/blender/imbuf/tests/IMB_svg_test.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/tests/IMB_svg_test.cc";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written-partial: global operator-new failure modeled with a counting handler";

use std::cell::Cell;
/// Model of the SVG loader's allocation-failure behavior: a failing
/// global allocation invokes the new-handler once, then throws.
pub struct AllocationGuard {
    pub handler_calls: Cell<u32>,
    pub asan: bool,
}
impl AllocationGuard {
    pub fn new(asan: bool) -> Self {
        Self { handler_calls: Cell::new(0), asan } }
    /// Try to allocate `size` bytes; huge sizes fail after one handler call.
    pub fn try_allocate(&self, size: usize) -> Result<Vec<u8>, String> {
        if self.asan {
            return Err("skipped under AddressSanitizer".into());
        }
        // An impossible allocation (near usize::MAX) always fails.
        if size > (1usize << 48) {
            self.handler_calls.set(self.handler_calls.get() + 1);
            return Err("bad_alloc".into());
        }
        Ok(vec![0; size])
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn failed_global_new_throws() {
        let guard = AllocationGuard::new(false);
        let huge = usize::MAX / 2;
        assert!(guard.try_allocate(huge).is_err());
        assert_eq!(guard.handler_calls.get(), 1);
        assert!(guard.try_allocate(64).is_ok());
    }
}
