//! Freeing and deleting data-blocks, singly and in batches.
//!
//! IDs live in a `Main` arena; references between them are arena indices
//! recorded on each ID (`uses`, with a `never_null_uses` subset for
//! pointers that may not be nulled, e.g. object data).  Batch deletion
//! follows the upstream shape: pull targets (plus everything linked from a
//! deleted library, plus shape keys) out of Main, repeatedly absorb
//! never-null users, then free what remains.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_id_delete.cc";
pub const ORIGINAL_LINES: usize = 469;
pub const STATUS: &str = "written-partial: per-type free_data dispatch, IDProperty/animdata/asset/lib-override payload freeing, Python instance release, depsgraph tagging, editor notifier/remap callbacks and Main namemap/invariants/lib-override revalidation are recorded as state/counters rather than performed on real subsystems";

/// `LIB_ID_FREE_*` flags (`BKE_lib_id.hh`).
pub mod free_flag {
    pub const NO_MAIN: i32 = 1 << 0;
    pub const NO_USER_REFCOUNT: i32 = 1 << 1;
    pub const NOT_ALLOCATED: i32 = 1 << 2;
    pub const NO_DEG_TAG: i32 = 1 << 8;
    pub const NO_UI_USER: i32 = 1 << 9;
    pub const NO_NAMEMAP_REMOVE: i32 = 1 << 10;
}
/// Tag/flag bits (`DNA_ID.h`).
pub mod tag {
    pub const DOIT: i32 = 1 << 31;
    pub const NO_MAIN: i32 = 1 << 21;
    pub const NO_USER_REFCOUNT: i32 = 1 << 25;
    pub const NOT_ALLOCATED: i32 = 1 << 26;
}
pub mod id_flag {
    pub const FAKEUSER: i16 = 1 << 9;
    pub const LIB_OVERRIDE_REAL: i16 = 1 << 8;
}

#[derive(Clone, Debug, Default)]
pub struct Id {
    pub name: String, // includes two-char type prefix
    pub lib: Option<usize>,
    pub us: i32,
    pub flag: i16,
    pub tag: i32,
    pub in_main: bool,
    /// IDs this one references; cleared on free when refcounting applies.
    pub uses: Vec<usize>,
    /// Subset of `uses` that cannot be nulled: deleting one deletes this ID.
    pub never_null_uses: Vec<usize>,
    /// Shape-key ID owned by this data-block, if any.
    pub shape_key: Option<usize>,
    pub has_properties: bool,
    pub has_system_properties: bool,
    pub has_override_library: bool,
    pub has_asset_data: bool,
    pub has_library_weak_reference: bool,
    pub has_animdata: bool,
    pub has_runtime: bool,
    pub has_py_instance: bool,
    pub freed: bool,
}
impl Id {
    pub fn new(name: &str) -> Self {
        Self { name: name.to_string(), in_main: true, ..Self::default() }
    }
    pub fn type_code(&self) -> [u8; 2] {
        let b = self.name.as_bytes();
        [b.first().copied().unwrap_or(0), b.get(1).copied().unwrap_or(0)]
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_lib_override(&self) -> bool {
        self.flag & id_flag::LIB_OVERRIDE_REAL != 0
    }
    pub fn fake_users(&self) -> i32 {
        i32::from(self.flag & id_flag::FAKEUSER != 0)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Id>,
    pub locked: bool,
    pub resync_forbidden: u32,
    pub is_memfile_undo_written: bool,
    // Recorded side effects of subsystems not present in this file.
    pub deg_tagged_types: Vec<[u8; 2]>,
    pub notifier_frees: Vec<String>,
    pub editor_remaps_to_none: Vec<String>,
    pub collection_sync_remaps: u32,
    pub invariants_updates: u32,
    pub library_hierarchy_rebuilds: u32,
    pub liboverride_revalidations: u32,
    pub namemap_removals: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BkeIdDeleteOptions {
    pub extra_remapping_flags: i32,
    pub prevent_invariants_update: bool,
    pub prevent_liboverride_revalidation: bool,
}

/// Free the generic payloads attached to any ID (properties, override,
/// asset metadata, weak library reference, animdata, runtime).
pub fn bke_libblock_free_data(id: &mut Id, _do_id_user: bool) {
    id.has_properties = false;
    id.has_system_properties = false;
    id.has_override_library = false;
    id.has_asset_data = false;
    id.has_library_weak_reference = false;
    id.has_animdata = false;
    bke_libblock_free_runtime_data(id);
}
/// Per-type data freeing; here the type payload is just the reference list.
pub fn bke_libblock_free_datablock(id: &mut Id, _flag: i32) {
    id.uses.clear();
    id.never_null_uses.clear();
}
pub fn bke_libblock_free_runtime_data(id: &mut Id) {
    id.has_runtime = false;
}
pub fn bke_libblock_free_data_py(id: &mut Id) {
    id.has_py_instance = false;
}

fn derive_flags_from_tag(id: &Id, mut flag: i32) -> i32 {
    if id.tag & tag::NO_MAIN != 0 {
        flag |= free_flag::NO_MAIN | free_flag::NO_UI_USER | free_flag::NO_DEG_TAG;
    } else {
        flag &= !free_flag::NO_MAIN;
    }
    if id.tag & tag::NO_USER_REFCOUNT != 0 {
        flag |= free_flag::NO_USER_REFCOUNT;
    } else {
        flag &= !free_flag::NO_USER_REFCOUNT;
    }
    if id.tag & tag::NOT_ALLOCATED != 0 {
        flag |= free_flag::NOT_ALLOCATED;
    } else {
        flag &= !free_flag::NOT_ALLOCATED;
    }
    flag
}

/// Decrement user counts of everything `index` references (relink-to-none).
fn relink_clear_uses(bmain: &mut Main, index: usize) {
    let uses = std::mem::take(&mut bmain.ids[index].uses);
    for used in uses {
        if used != index && !bmain.ids[used].freed {
            let limit = bmain.ids[used].fake_users();
            if bmain.ids[used].us > limit {
                bmain.ids[used].us -= 1;
            }
        }
    }
    bmain.ids[index].never_null_uses.clear();
}

fn id_free(bmain: &mut Main, index: usize, flag_in: i32, use_flag_from_idtag: bool) -> i32 {
    let flag = if use_flag_from_idtag {
        derive_flags_from_tag(&bmain.ids[index], flag_in)
    } else {
        flag_in
    };
    debug_assert!(flag & free_flag::NO_MAIN != 0 || flag & free_flag::NOT_ALLOCATED == 0);
    debug_assert!(flag & free_flag::NO_MAIN != 0 || flag & free_flag::NO_USER_REFCOUNT == 0);
    let id_type = bmain.ids[index].type_code();
    if flag & free_flag::NO_DEG_TAG == 0 {
        bmain.deg_tagged_types.push(id_type);
    }
    bke_libblock_free_data_py(&mut bmain.ids[index]);
    let key = if flag & free_flag::NO_MAIN == 0 { bmain.ids[index].shape_key } else { None };
    if flag & free_flag::NO_USER_REFCOUNT == 0 {
        relink_clear_uses(bmain, index);
    }
    if let Some(key) = key {
        if !bmain.ids[key].freed {
            id_free(bmain, key, flag, use_flag_from_idtag);
        }
    }
    bke_libblock_free_datablock(&mut bmain.ids[index], flag);
    if flag & free_flag::NO_MAIN == 0 {
        bmain.locked = true;
    }
    if flag & free_flag::NO_UI_USER == 0 {
        let name = bmain.ids[index].name.clone();
        bmain.notifier_frees.push(name.clone());
        bmain.editor_remaps_to_none.push(name);
    }
    if flag & free_flag::NO_MAIN == 0 {
        bmain.ids[index].in_main = false;
        if flag & free_flag::NO_NAMEMAP_REMOVE == 0 {
            let name = bmain.ids[index].name.clone();
            bmain.namemap_removals.push(name);
        }
    }
    bke_libblock_free_data(&mut bmain.ids[index], flag & free_flag::NO_USER_REFCOUNT == 0);
    if flag & free_flag::NO_MAIN == 0 {
        bmain.locked = false;
    }
    if flag & free_flag::NOT_ALLOCATED == 0 {
        bmain.ids[index].freed = true;
        bmain.ids[index].in_main = false;
    }
    flag
}

pub fn bke_id_free_ex(bmain: &mut Main, index: usize, flag_orig: i32, use_flag_from_idtag: bool) {
    if flag_orig & free_flag::NO_MAIN == 0 {
        bmain.resync_forbidden += 1; // view-layer resync delayed during free
    }
    let id_type = bmain.ids[index].type_code();
    let flag_final = id_free(bmain, index, flag_orig, use_flag_from_idtag);
    if flag_orig & free_flag::NO_MAIN == 0 {
        bmain.resync_forbidden = bmain.resync_forbidden.saturating_sub(1);
    }
    if flag_final & free_flag::NO_MAIN == 0 && matches!(&id_type, b"SC" | b"GR" | b"OB") {
        bmain.collection_sync_remaps += 1;
    }
}
pub fn bke_id_free(bmain: &mut Main, index: usize) {
    bke_id_free_ex(bmain, index, 0, true);
}

/// Free only when the user count reaches zero after decrementing.
pub fn bke_id_free_us(bmain: &mut Main, index: usize) {
    let limit = bmain.ids[index].fake_users();
    if bmain.ids[index].us > limit {
        bmain.ids[index].us -= 1;
    } else {
        bmain.ids[index].us = limit;
    }
    // Local objects keep one collection user; clear it once no scene user
    // remains so the object can actually go away (upstream legacy hack,
    // expressed here through the fake-user-like extra count of 1).
    if &bmain.ids[index].type_code() == b"OB"
        && bmain.ids[index].us == 1
        && !bmain.ids[index].is_linked()
        && bmain.ids[index].fake_users() == 0
    {
        bmain.ids[index].us = 0;
    }
    if bmain.ids[index].us == 0 {
        let is_lib = &bmain.ids[index].type_code() == b"LI";
        // Unlink: drop references other IDs hold to this one is the remap
        // subsystem's job; freeing itself is done here.
        bke_id_free(bmain, index);
        if is_lib {
            bmain.library_hierarchy_rebuilds += 1;
        }
    }
}

fn id_delete(bmain: &mut Main, mut ids_to_delete: HashSet<usize>, options: &BkeIdDeleteOptions) -> usize {
    let _ = options.extra_remapping_flags;
    let mut has_deleted_library = false;
    let mut has_deleted_linked_or_liboverride = false;
    let free_flags = free_flag::NO_UI_USER | free_flag::NO_MAIN | free_flag::NO_USER_REFCOUNT;

    bmain.locked = true;
    bmain.resync_forbidden += 1;

    // Absorb: library members, shape keys, never-null users; repeat until
    // the set stops growing.
    loop {
        let mut grew = false;
        let snapshot: Vec<usize> = ids_to_delete.iter().copied().collect();
        for index in 0..bmain.ids.len() {
            if !bmain.ids[index].in_main || bmain.ids[index].freed {
                continue;
            }
            let from_deleted_lib = bmain.ids[index]
                .lib
                .map(|lib| snapshot.contains(&lib))
                .unwrap_or(false);
            if ids_to_delete.contains(&index) || from_deleted_lib {
                if !has_deleted_linked_or_liboverride
                    && (bmain.ids[index].is_linked() || bmain.ids[index].is_lib_override())
                {
                    has_deleted_linked_or_liboverride = true;
                }
                if ids_to_delete.insert(index) {
                    grew = true;
                }
                bmain.ids[index].in_main = false;
                let name = bmain.ids[index].name.clone();
                if !bmain.namemap_removals.contains(&name) {
                    bmain.namemap_removals.push(name);
                }
                if let Some(key) = bmain.ids[index].shape_key {
                    if ids_to_delete.insert(key) {
                        grew = true;
                    }
                    bmain.ids[key].in_main = false;
                }
            }
        }
        // Never-null users of anything being deleted must go too.
        for index in 0..bmain.ids.len() {
            if bmain.ids[index].freed || ids_to_delete.contains(&index) {
                continue;
            }
            if bmain.ids[index].never_null_uses.iter().any(|u| ids_to_delete.contains(u)) {
                ids_to_delete.insert(index);
                grew = true;
            }
        }
        if !grew {
            break;
        }
    }

    // Clear outgoing references of the doomed set without touching counts
    // of survivors twice: counts are reset per-ID below, as upstream.
    let doomed: Vec<usize> = ids_to_delete.iter().copied().collect();
    for &index in &doomed {
        let uses = std::mem::take(&mut bmain.ids[index].uses);
        for used in uses {
            if !ids_to_delete.contains(&used) && !bmain.ids[used].freed {
                let limit = bmain.ids[used].fake_users();
                if bmain.ids[used].us > limit {
                    bmain.ids[used].us -= 1;
                }
            }
        }
        bmain.ids[index].never_null_uses.clear();
    }
    // Survivors lose plain references to deleted IDs.
    for index in 0..bmain.ids.len() {
        if !ids_to_delete.contains(&index) {
            bmain.ids[index].uses.retain(|u| !ids_to_delete.contains(u));
        }
    }

    for &index in &doomed {
        bmain.ids[index].tag |= tag::NO_MAIN;
        bmain.ids[index].us = bmain.ids[index].fake_users();
        if &bmain.ids[index].type_code() == b"LI" {
            has_deleted_library = true;
        }
        id_free(bmain, index, free_flags, false);
    }

    bmain.locked = false;
    bmain.resync_forbidden = bmain.resync_forbidden.saturating_sub(1);
    bmain.collection_sync_remaps += 1;
    if !options.prevent_invariants_update {
        bmain.invariants_updates += 1;
    }
    if has_deleted_library {
        bmain.library_hierarchy_rebuilds += 1;
    }
    if has_deleted_linked_or_liboverride && !options.prevent_liboverride_revalidation {
        bmain.liboverride_revalidations += 1;
    }
    bmain.is_memfile_undo_written = false;
    ids_to_delete.len()
}

pub fn bke_id_delete(bmain: &mut Main, index: usize, options: &BkeIdDeleteOptions) {
    debug_assert!(bmain.ids[index].tag & tag::NO_MAIN == 0, "ID outside Main");
    id_delete(bmain, HashSet::from([index]), options);
}
pub fn bke_id_multi_tagged_delete(bmain: &mut Main, options: &BkeIdDeleteOptions) -> usize {
    let set: HashSet<usize> = bmain
        .ids
        .iter()
        .enumerate()
        .filter(|(_, id)| id.in_main && id.tag & tag::DOIT != 0)
        .map(|(i, _)| i)
        .collect();
    id_delete(bmain, set, options)
}
pub fn bke_id_multi_delete(
    bmain: &mut Main,
    ids_to_delete: HashSet<usize>,
    options: &BkeIdDeleteOptions,
) -> usize {
    id_delete(bmain, ids_to_delete, options)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn delete_library_cascades_to_members_and_never_null_users() {
        let mut bmain = Main::default();
        let mut lib = Id::new("LIlibrary");
        lib.us = 1;
        bmain.ids.push(lib); // 0
        let mut mesh = Id::new("MECube");
        mesh.lib = Some(0);
        mesh.us = 1;
        mesh.shape_key = Some(3);
        bmain.ids.push(mesh); // 1
        let mut object = Id::new("OBCube");
        object.uses = vec![1];
        object.never_null_uses = vec![1];
        bmain.ids.push(object); // 2
        let mut key = Id::new("KEKey");
        key.lib = Some(0);
        bmain.ids.push(key); // 3
        bmain.ids.push(Id::new("SCScene")); // 4 survivor

        let deleted = bke_id_multi_delete(&mut bmain, HashSet::from([0]), &BkeIdDeleteOptions::default());
        assert_eq!(deleted, 4);
        assert!(bmain.ids[..4].iter().all(|id| id.freed && !id.in_main));
        assert!(!bmain.ids[4].freed);
        assert_eq!(bmain.library_hierarchy_rebuilds, 1);
    }
    #[test]
    fn free_us_only_at_zero() {
        let mut bmain = Main::default();
        let mut mesh = Id::new("MECube");
        mesh.us = 2;
        bmain.ids.push(mesh);
        bke_id_free_us(&mut bmain, 0);
        assert!(!bmain.ids[0].freed);
        bke_id_free_us(&mut bmain, 0);
        assert!(bmain.ids[0].freed);
    }
    #[test]
    fn tagged_delete() {
        let mut bmain = Main::default();
        bmain.ids.push(Id::new("OBA"));
        let mut b = Id::new("OBB");
        b.tag |= tag::DOIT;
        bmain.ids.push(b);
        assert_eq!(bke_id_multi_tagged_delete(&mut bmain, &BkeIdDeleteOptions::default()), 1);
        assert!(!bmain.ids[0].freed && bmain.ids[1].freed);
    }
}
