//! Mapping from old data-blocks to their replacements (or to nothing).
//!
//! Upstream keys the map by raw `ID *`.  Here IDs live in an arena and are
//! referenced by index (`IdRef`), which keeps identity semantics without
//! pointers.  Applying a mapping optionally maintains user counts and the
//! "extra user" real-user bookkeeping, exactly as upstream does.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_id_remapper.cc";
pub const ORIGINAL_LINES: usize = 126;
pub const STATUS: &str = "written";

/// Arena index identifying one data-block.
pub type IdRef = usize;

/// Tag bits from `DNA_ID.h`.
pub mod tag {
    pub const EXTRAUSER: i32 = 1 << 4;
    pub const EXTRAUSER_SET: i32 = 1 << 5;
}
/// Flag bits from `DNA_ID.h`.
pub mod flag {
    pub const FAKEUSER: i16 = 1 << 9;
}

#[derive(Clone, Debug, Default)]
pub struct Id {
    pub name: String,
    pub us: i32,
    pub flag: i16,
    pub tag: i32,
}
impl Id {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), ..Self::default() }
    }
    pub fn fake_users(&self) -> i32 {
        i32::from(self.flag & flag::FAKEUSER != 0)
    }
}

/// `FILTER_ID_*` bit for a two-character type code (`DNA_ID.h`); 0 if unknown.
pub fn idcode_to_idfilter(code: [u8; 2]) -> u64 {
    let bit = match &code {
        b"AC" => 0, b"AR" => 1, b"BR" => 2, b"CA" => 3, b"CU" => 4, b"GD" => 5,
        b"GR" => 6, b"IM" => 7, b"LA" => 8, b"LS" => 9, b"LT" => 10, b"MA" => 11,
        b"MB" => 12, b"MC" => 13, b"ME" => 14, b"MS" => 15, b"NT" => 16, b"OB" => 17,
        b"PA" => 27, b"PC" => 19, b"SC" => 20, b"SP" => 21, b"SO" => 22, b"TE" => 23,
        b"TX" => 24, b"VF" => 25, b"WO" => 26, b"CF" => 28, b"WS" => 29, b"LP" => 31,
        b"CV" => 32, b"PT" => 33, b"VO" => 34, b"SI" => 35, b"KE" => 36, b"SR" => 37,
        b"WM" => 38, b"LI" => 39, b"GP" => 40, b"IP" => 41, b"OV" => 42,
        _ => return 0,
    };
    1u64 << bit
}

fn type_code(id: &Id) -> [u8; 2] {
    let b = id.name.as_bytes();
    [b.first().copied().unwrap_or(0), b.get(1).copied().unwrap_or(0)]
}

/// Result of applying / querying a mapping (`BKE_lib_remap.hh` order kept).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdRemapperApplyResult {
    SourceUnavailable,
    SourceNotMappable,
    SourceRemapped,
    SourceUnassigned,
}

/// Apply options (`ID_REMAP_APPLY_*`).
pub mod apply_options {
    pub const UPDATE_REFCOUNT: i32 = 1 << 0;
    pub const ENSURE_REAL: i32 = 1 << 1;
    pub const UNMAP_WHEN_REMAPPING_TO_SELF: i32 = 1 << 2;
    pub const DEFAULT: i32 = 0;
}

fn id_us_min(id: &mut Id) {
    let limit = id.fake_users();
    if id.us <= limit {
        id.us = limit; // underflow is logged upstream, count is clamped
    } else {
        id.us -= 1;
    }
    if id.us == limit && id.tag & tag::EXTRAUSER != 0 {
        id_us_ensure_real(id);
    }
}
fn id_us_plus_no_lib(id: &mut Id) {
    if id.tag & tag::EXTRAUSER != 0 && id.tag & tag::EXTRAUSER_SET != 0 {
        id.tag &= !tag::EXTRAUSER_SET;
    } else {
        id.us += 1;
    }
}
fn id_us_ensure_real(id: &mut Id) {
    let limit = id.fake_users();
    id.tag |= tag::EXTRAUSER;
    if id.us <= limit {
        id.us = limit + 1;
        id.tag |= tag::EXTRAUSER_SET;
    }
}

#[derive(Clone, Debug, Default)]
pub struct IdRemapper {
    mappings: HashMap<IdRef, Option<IdRef>>,
    source_types: u64,
    pub allow_idtype_mismatch: bool,
    never_null_users: HashSet<IdRef>,
}

impl IdRemapper {
    pub fn new() -> Self {
        Self::default()
    }
    fn check(&self, arena: &[Id], old: IdRef, new: Option<IdRef>) {
        debug_assert!(
            new.is_none()
                || self.allow_idtype_mismatch
                || type_code(&arena[old]) == type_code(&arena[new.unwrap()])
        );
        debug_assert!(idcode_to_idfilter(type_code(&arena[old])) != 0);
    }
    /// Insert a mapping; panics on duplicate keys like the upstream map.
    pub fn add(&mut self, arena: &[Id], old_id: IdRef, new_id: Option<IdRef>) {
        self.check(arena, old_id, new_id);
        assert!(self.mappings.insert(old_id, new_id).is_none(), "duplicate remap source");
        self.source_types |= idcode_to_idfilter(type_code(&arena[old_id]));
    }
    pub fn add_overwrite(&mut self, arena: &[Id], old_id: IdRef, new_id: Option<IdRef>) {
        self.check(arena, old_id, new_id);
        self.mappings.insert(old_id, new_id);
        self.source_types |= idcode_to_idfilter(type_code(&arena[old_id]));
    }
    pub fn clear(&mut self) {
        self.mappings.clear();
        self.source_types = 0;
        self.never_null_users.clear();
    }
    pub fn contains(&self, id: IdRef) -> bool {
        self.mappings.contains_key(&id)
    }
    pub fn source_types(&self) -> u64 {
        self.source_types
    }
    pub fn iter(&self) -> impl Iterator<Item = (IdRef, Option<IdRef>)> + '_ {
        self.mappings.iter().map(|(&k, &v)| (k, v))
    }
    pub fn add_never_null_user(&mut self, id: IdRef) {
        self.never_null_users.insert(id);
    }
    pub fn never_null_users(&self) -> &HashSet<IdRef> {
        &self.never_null_users
    }

    pub fn get_mapping_result(
        &self,
        id: IdRef,
        options: i32,
        id_self: Option<IdRef>,
    ) -> IdRemapperApplyResult {
        let Some(&new_id) = self.mappings.get(&id) else {
            return IdRemapperApplyResult::SourceUnavailable;
        };
        let new_id = if options & apply_options::UNMAP_WHEN_REMAPPING_TO_SELF != 0
            && id_self.is_some()
            && new_id == id_self
        {
            None
        } else {
            new_id
        };
        if new_id.is_none() {
            IdRemapperApplyResult::SourceUnassigned
        } else {
            IdRemapperApplyResult::SourceRemapped
        }
    }

    /// Rewrite `*ptr` through the mapping, maintaining counts if requested.
    pub fn apply(
        &self,
        arena: &mut [Id],
        ptr: &mut Option<IdRef>,
        options: i32,
        id_self: Option<IdRef>,
    ) -> IdRemapperApplyResult {
        debug_assert!(
            options & apply_options::UNMAP_WHEN_REMAPPING_TO_SELF == 0 || id_self.is_some()
        );
        let Some(old) = *ptr else {
            return IdRemapperApplyResult::SourceNotMappable;
        };
        let Some(&new_id) = self.mappings.get(&old) else {
            return IdRemapperApplyResult::SourceUnavailable;
        };
        if options & apply_options::UPDATE_REFCOUNT != 0 {
            id_us_min(&mut arena[old]);
        }
        *ptr = new_id;
        if options & apply_options::UNMAP_WHEN_REMAPPING_TO_SELF != 0 && *ptr == id_self {
            *ptr = None;
        }
        let Some(new_ref) = *ptr else {
            return IdRemapperApplyResult::SourceUnassigned;
        };
        if options & apply_options::UPDATE_REFCOUNT != 0 {
            id_us_plus_no_lib(&mut arena[new_ref]);
        }
        if options & apply_options::ENSURE_REAL != 0 {
            id_us_ensure_real(&mut arena[new_ref]);
        }
        IdRemapperApplyResult::SourceRemapped
    }

    pub fn result_to_string(result: IdRemapperApplyResult) -> &'static str {
        match result {
            IdRemapperApplyResult::SourceNotMappable => "not_mappable",
            IdRemapperApplyResult::SourceUnavailable => "unavailable",
            IdRemapperApplyResult::SourceUnassigned => "unassigned",
            IdRemapperApplyResult::SourceRemapped => "remapped",
        }
    }

    /// Human-readable dump, one mapping per line (upstream prints to stdout).
    pub fn print(&self, arena: &[Id]) -> String {
        let mut out = String::new();
        let mut entries: Vec<_> = self.mappings.iter().collect();
        entries.sort_by_key(|(&k, _)| k);
        for (&old, &new) in entries {
            match new {
                Some(n) => out.push_str(&format!("Remap {}({old}) to {}({n})\n", arena[old].name, arena[n].name)),
                None => out.push_str(&format!("Unassign {}({old})\n", arena[old].name)),
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apply_updates_refcounts() {
        let mut arena = vec![Id::new("OB1"), Id::new("OB2")];
        arena[0].us = 1;
        let mut r = IdRemapper::new();
        r.add(&arena, 0, Some(1));
        let mut ptr = Some(0);
        let res = r.apply(&mut arena, &mut ptr, apply_options::UPDATE_REFCOUNT, None);
        assert_eq!(res, IdRemapperApplyResult::SourceRemapped);
        assert_eq!(ptr, Some(1));
        assert_eq!((arena[0].us, arena[1].us), (0, 1));
        assert_eq!(r.source_types(), idcode_to_idfilter(*b"OB"));
    }
    #[test]
    fn unassign_and_strings() {
        let mut arena = vec![Id::new("OB1")];
        let mut r = IdRemapper::new();
        r.add_overwrite(&arena, 0, None);
        let mut ptr = Some(0);
        assert_eq!(r.apply(&mut arena, &mut ptr, 0, None), IdRemapperApplyResult::SourceUnassigned);
        assert_eq!(ptr, None);
        assert_eq!(IdRemapper::result_to_string(IdRemapperApplyResult::SourceUnassigned), "unassigned");
        assert!(r.print(&arena).contains("Unassign OB1"));
    }
}
