//! Empty package marker for the spines rig subpackage.
//!
//! Rust model of upstream `scripts/addons_core/rigify/rigs/spines/__init__.py` (commit 7d892b4e). Data tables are
//! extracted in full; bpy object creation/mutation is the named omission
//! in `STATUS` where present. No upstream Python is reproduced.

pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/rigs/spines/__init__.py";
pub const ORIGINAL_LINES: u32 = 0;
pub const STATUS: &str = "written";



/// Rig types provided by this subpackage.
pub const RIG_TYPES: &[&str] = &["spines.basic_spine","spines.basic_tail",
    "spines.super_head","spines.super_spine"];
pub fn is_spine_rig(rig_type:&str)->bool{RIG_TYPES.contains(&rig_type)}
#[cfg(test)] mod tests{use super::*;
    #[test] fn types(){assert!(is_spine_rig("spines.super_head")); assert!(!is_spine_rig("limbs.arm"));}}

