//! Rust port of upstream `source/blender/makesdna/intern/dna_utils.h`.
//!
//! Shared declarations for DNA member-name handling and rename maps.
//! Terminology used throughout: a *full* member name includes pointer
//! prefixes and array suffixes (`*var[3]`), while the *member id* is the
//! bare identifier (`var`). "Static" names are the ones stored in
//! blend-files; "alias" names are the current C++ source names.
//!
//! Implementations live in the `dna_utils.cc` port; this file is
//! self-contained, so the free functions are expressed as a trait.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/intern/dna_utils.h";
pub const ORIGINAL_LINES: usize = 88;
pub const STATUS: &str = "written";

/// Forward-declared upstream as an opaque arena type. In this port it is
/// a simple owning arena for renamed member strings: allocations are
/// kept alive by the arena and handed back as indices.
#[derive(Clone, Debug, Default)]
pub struct MemArena {
    strings: Vec<String>,
}

impl MemArena {
    pub fn new() -> Self {
        Self::default()
    }

    /// Store `value` in the arena and return its handle (index).
    pub fn alloc_string(&mut self, value: String) -> usize {
        self.strings.push(value);
        self.strings.len() - 1
    }

    pub fn get(&self, handle: usize) -> Option<&str> {
        self.strings.get(handle).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.strings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.strings.is_empty()
    }
}

/// Rename maps built from `dna_rename_defs.h` and other versioning.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DnaRenameMaps {
    /// Type name mapping.
    pub types: HashMap<String, String>,
    /// Member name mapping; the first key element is always the static
    /// (blend-file) struct name.
    pub members: HashMap<(String, String), String>,
}

impl DnaRenameMaps {
    pub fn new() -> Self {
        Self::default()
    }

    /// Mapped type name, or `name` itself when unmapped.
    pub fn lookup_type<'a>(&'a self, name: &'a str) -> &'a str {
        self.types.get(name).map_or(name, String::as_str)
    }

    /// Mapped member name for `(static_struct_name, member_name)`.
    pub fn lookup_member(&self, static_struct_name: &str, member_name: &str) -> Option<&str> {
        self.members
            .get(&(static_struct_name.to_owned(), member_name.to_owned()))
            .map(String::as_str)
    }
}

/// The free functions declared by the header.
pub trait DnaUtilsApi {
    /// Total array element count from trailing `[n1][n2]...`, or 1 when
    /// the member is not an array.
    fn dna_member_array_num(&self, member_full: &str) -> i32;

    /// Start offset of the member id within the full member definition.
    fn dna_member_id_offset_start(&self, member_full: &str) -> u32;

    /// The bare member identifier portion of `member_full`.
    fn dna_member_id_string_ref<'a>(&self, member_full: &'a str) -> &'a str;

    /// Whether `member_id` matches the id of `member_full`; on success
    /// also yields the offset of the match inside `member_full`.
    fn dna_member_id_match(&self, member_id: &str, member_full: &str) -> Option<u32>;

    /// Rename a member id inside its full definition, preserving any
    /// prefix/suffix. `member_full_src_offset_len` is the offset of the
    /// source id (from `dna_member_id_match`). The result is allocated
    /// from `mem_arena` and returned as an arena handle.
    fn dna_member_id_rename(
        &self,
        mem_arena: &mut MemArena,
        member_id_src: &str,
        member_id_dst: &str,
        member_full_src: &str,
        member_full_src_offset_len: u32,
    ) -> usize;

    /// Maps from current (alias) names to blend-file (static) names.
    fn dna_rename_maps_alias_to_static(&self) -> DnaRenameMaps;

    /// Maps from blend-file (static) names to current (alias) names.
    fn dna_rename_maps_static_to_alias(&self) -> DnaRenameMaps;

    /// Legacy compatibility hack: current name to stored name.
    fn dna_struct_rename_legacy_hack_static_from_alias<'a>(&self, name: &'a str) -> &'a str;

    /// Legacy compatibility hack: stored name to current name.
    fn dna_struct_rename_legacy_hack_alias_from_static<'a>(&self, name: &'a str) -> &'a str;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arena_hands_out_stable_handles() {
        let mut arena = MemArena::new();
        assert!(arena.is_empty());
        let first = arena.alloc_string("*verts".to_owned());
        let second = arena.alloc_string("name[64]".to_owned());
        assert_eq!(arena.len(), 2);
        assert_eq!(arena.get(first), Some("*verts"));
        assert_eq!(arena.get(second), Some("name[64]"));
        assert_eq!(arena.get(99), None);
    }

    #[test]
    fn rename_maps_lookup_defaults() {
        let mut maps = DnaRenameMaps::new();
        assert_eq!(maps.lookup_type("Mesh"), "Mesh");
        maps.types.insert("Light".to_owned(), "Lamp".to_owned());
        assert_eq!(maps.lookup_type("Light"), "Lamp");
        maps.members.insert(
            ("Mesh".to_owned(), "verts_num".to_owned()),
            "totvert".to_owned(),
        );
        assert_eq!(maps.lookup_member("Mesh", "verts_num"), Some("totvert"));
        assert_eq!(maps.lookup_member("Mesh", "totvert"), None);
    }
}
