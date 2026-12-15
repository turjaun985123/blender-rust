//! Rust equivalent of upstream Blender file `source/blender/io/common/IO_path_util.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/IO_path_util.hh";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: path operations implemented on strings in path_util.cc stand-in";

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PathReferenceMode {
    Auto = 0,
    Absolute = 1,
    Relative = 2,
    Match = 3,
    Strip = 4,
    Copy = 5,
}

/// (source, destination) pairs collected in Copy mode, executed later
/// by `path_reference_copy`.
pub type CopySet = BTreeSet<(String, String)>;

/// Declarations; definitions in path_util.cc:
/// - `path_reference(filepath, base_src, base_dst, mode, copy_set)`
///   returns a filepath relative to a destination directory for
///   exporters; in Copy mode the pair is added to `copy_set`.
/// - `path_reference_copy(copy_set)` executes the collected copies.
pub trait PathReference {
    fn path_reference(
        &mut self,
        filepath: &str,
        base_src: &str,
        base_dst: &str,
        mode: PathReferenceMode,
        copy_set: Option<&mut CopySet>,
    ) -> String;
    fn path_reference_copy(&mut self, copy_set: &CopySet) -> Vec<String>;
}
