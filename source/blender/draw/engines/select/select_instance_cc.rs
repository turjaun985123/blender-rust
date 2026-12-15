//! Rust equivalent of upstream `source/blender/draw/engines/select/select_instance.cc` (write-only conversion, commit 7d892b4e).
//! Selection overlay instance: overlay instance with selection enabled.
//! Tests below are written, not run (standing no-build order).

pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/select/select_instance.cc";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionType { Disabled = 0, Enabled = 1 }
/// select::Instance derives overlay::Instance(SelectionType::ENABLED).
#[derive(Clone, Copy, Debug)]
pub struct Instance { pub selection_type: SelectionType }
impl Instance {
    pub fn new() -> Self { Self { selection_type: SelectionType::Enabled } }
}
impl Default for Instance { fn default() -> Self { Self::new() } }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn enabled() { assert_eq!(Instance::new().selection_type, SelectionType::Enabled); }
}
