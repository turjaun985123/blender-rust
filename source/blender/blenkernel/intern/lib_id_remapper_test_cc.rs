//! Tests for the ID remapper, mirroring the upstream test cases:
//! unavailable, not-mappable, mapped, unassigned, and unassign-on-self.
//!
//! Self-contained: a minimal remapper with the same apply semantics is
//! duplicated here so the tests exercise real behaviour in this file.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_id_remapper_test.cc";
pub const ORIGINAL_LINES: usize = 108;
pub const STATUS: &str = "written";

pub const ID_REMAP_APPLY_UNMAP_WHEN_REMAPPING_TO_SELF: i32 = 1 << 2;
pub const ID_REMAP_APPLY_DEFAULT: i32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdRemapperApplyResult {
    SourceUnavailable,
    SourceNotMappable,
    SourceRemapped,
    SourceUnassigned,
}
use IdRemapperApplyResult::*;

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
}
impl Id {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string() }
    }
}

/// Arena-index remapper (`usize` stands in for the upstream `ID *`).
#[derive(Default)]
pub struct IdRemapper {
    mappings: HashMap<usize, Option<usize>>,
}
impl IdRemapper {
    pub fn add(&mut self, arena: &[Id], old: usize, new: Option<usize>) {
        debug_assert!(new.is_none() || arena[old].name[..2] == arena[new.unwrap()].name[..2]);
        self.mappings.insert(old, new);
    }
    pub fn clear(&mut self) {
        self.mappings.clear();
    }
    pub fn apply(
        &self,
        ptr: &mut Option<usize>,
        options: i32,
        id_self: Option<usize>,
    ) -> IdRemapperApplyResult {
        let Some(old) = *ptr else { return SourceNotMappable };
        let Some(&new) = self.mappings.get(&old) else { return SourceUnavailable };
        *ptr = new;
        if options & ID_REMAP_APPLY_UNMAP_WHEN_REMAPPING_TO_SELF != 0 && *ptr == id_self {
            *ptr = None;
        }
        if ptr.is_none() {
            SourceUnassigned
        } else {
            SourceRemapped
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unavailable() {
        let arena = vec![Id::new("OB1")];
        let _ = &arena;
        let mut ptr = Some(0);
        let remapper = IdRemapper::default();
        assert_eq!(remapper.apply(&mut ptr, ID_REMAP_APPLY_DEFAULT, None), SourceUnavailable);
        assert_eq!(ptr, Some(0));
    }

    #[test]
    fn not_mappable() {
        let mut ptr: Option<usize> = None;
        let remapper = IdRemapper::default();
        assert_eq!(remapper.apply(&mut ptr, ID_REMAP_APPLY_DEFAULT, None), SourceNotMappable);
    }

    #[test]
    fn mapped() {
        let arena = vec![Id::new("OB1"), Id::new("OB2")];
        let mut remapper = IdRemapper::default();
        remapper.add(&arena, 0, Some(1));
        let mut ptr = Some(0);
        assert_eq!(remapper.apply(&mut ptr, ID_REMAP_APPLY_DEFAULT, None), SourceRemapped);
        assert_eq!(ptr, Some(1));
    }

    #[test]
    fn unassigned() {
        let arena = vec![Id::new("OB2")];
        let mut remapper = IdRemapper::default();
        remapper.add(&arena, 0, None);
        let mut ptr = Some(0);
        assert_eq!(remapper.apply(&mut ptr, ID_REMAP_APPLY_DEFAULT, None), SourceUnassigned);
        assert_eq!(ptr, None);
    }

    #[test]
    fn unassign_when_mapped_to_self() {
        // arena: 0 = self, 1 = id1, 2 = id2
        let arena = vec![Id::new("OBSelf"), Id::new("OB1"), Id::new("OB2")];
        let mut remapper = IdRemapper::default();

        remapper.add(&arena, 1, Some(2));
        let mut ptr = Some(1);
        assert_eq!(
            remapper.apply(&mut ptr, ID_REMAP_APPLY_UNMAP_WHEN_REMAPPING_TO_SELF, Some(0)),
            SourceRemapped
        );
        assert_eq!(ptr, Some(2));

        remapper.clear();
        remapper.add(&arena, 1, None);
        let mut ptr = Some(1);
        assert_eq!(
            remapper.apply(&mut ptr, ID_REMAP_APPLY_UNMAP_WHEN_REMAPPING_TO_SELF, Some(0)),
            SourceUnassigned
        );
        assert_eq!(ptr, None);

        remapper.clear();
        remapper.add(&arena, 1, Some(0));
        let mut ptr = Some(1);
        assert_eq!(
            remapper.apply(&mut ptr, ID_REMAP_APPLY_UNMAP_WHEN_REMAPPING_TO_SELF, Some(0)),
            SourceUnassigned
        );
        assert_eq!(ptr, None);
    }
}
