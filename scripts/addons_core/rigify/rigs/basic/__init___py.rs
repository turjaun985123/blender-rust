//! Empty package marker in the original; Basic rig types: copy_chain, pivot, raw_copy, super_copy and siblings.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rigs/basic/__init__.py";
pub const ORIGINAL_LINES:u32=0;
pub const STATUS:&str="written";
/// The original file is empty: no symbols, registration or side effects.
/// Rig discovery skips names starting with '_' (see rig_lists), so this
/// marker itself is never loaded as a rig type.
pub const IS_EMPTY_PACKAGE_MARKER:bool=true;
#[cfg(test)]
mod tests{use super::*;#[test]fn empty_marker(){assert!(IS_EMPTY_PACKAGE_MARKER);assert_eq!(ORIGINAL_LINES,0);}}
