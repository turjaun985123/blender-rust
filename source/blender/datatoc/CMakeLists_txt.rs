//! Rust port of upstream Blender file `source/blender/datatoc/CMakeLists.txt` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/datatoc/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written-partial: CMake execution recorded as build plan";


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlan {
    pub target: &'static str,
    pub kind: &'static str,
    pub src: Vec<&'static str>,
    pub optimize_debug: bool,
}
pub fn build_plan() -> BuildPlan {
    BuildPlan { target: "datatoc", kind: "executable", src: vec!["datatoc.cc"], optimize_debug: true }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn plan() { assert_eq!(build_plan().target, "datatoc"); } }
