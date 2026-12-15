//! Rust port of `main_idmap.cc`: cached ID lookups by (type, name,
//! library) and by session UID, for code doing many lookups against a
//! Main that is not changing underneath it.
//!
//! Name maps are built lazily per ID type on first lookup, exactly as
//! upstream. IDs are handles; the caller supplies the current ID list
//! when creating the map and when a lazy type map is first built.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/main_idmap.cc";
pub const ORIGINAL_LINES: usize = 295;
pub const STATUS: &str = "written";

/// `eMainIDMapType` from `BKE_main_idmap.hh`.
pub mod idmap_type {
    pub const MAIN_IDMAP_TYPE_NAME: i32 = 1 << 0;
    pub const MAIN_IDMAP_TYPE_UID: i32 = 1 << 1;
}

/// `MAIN_ID_SESSION_UID_UNSET`.
pub const MAIN_ID_SESSION_UID_UNSET: u32 = 0;

pub type IdHandle = u64;
pub type LibraryHandle = u64;
pub type MainHandle = u64;

/// An ID as far as lookup caching cares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdEntry {
    pub handle: IdHandle,
    pub id_type: u16,
    /// Name without the two-letter type prefix.
    pub name: String,
    pub library: Option<LibraryHandle>,
    pub session_uid: u32,
}

/// Lookup key within one type map: name plus owning library.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct IdNameLibKey {
    name: String,
    library: Option<LibraryHandle>,
}

/// `IDNameLib_Map`.
#[derive(Clone, Debug)]
pub struct MainIdMap {
    main: MainHandle,
    idmap_types: i32,
    /// Per-type name maps; `None` until first lookup of that type.
    type_maps: HashMap<u16, Option<HashMap<IdNameLibKey, IdHandle>>>,
    uid_map: Option<HashMap<u32, IdHandle>>,
    /// Handles known to be valid (for undo-style pointer checks); `None`
    /// disables the check, as upstream.
    valid_id_pointers: Option<HashSet<IdHandle>>,
}

impl MainIdMap {
    /// `BKE_main_idmap_create`. `ids` is the Main's current ID list;
    /// `old_ids` optionally adds a previous Main's IDs to the valid set.
    pub fn create(
        main: MainHandle,
        ids: &[IdEntry],
        create_valid_ids_set: bool,
        old_ids: Option<&[IdEntry]>,
        idmap_types: i32,
    ) -> Self {
        let uid_map = if idmap_types & idmap_type::MAIN_IDMAP_TYPE_UID != 0 {
            let mut map = HashMap::new();
            for id in ids {
                debug_assert!(id.session_uid != MAIN_ID_SESSION_UID_UNSET);
                map.insert(id.session_uid, id.handle);
            }
            Some(map)
        } else {
            None
        };
        let valid_id_pointers = if create_valid_ids_set {
            let mut set: HashSet<IdHandle> = ids.iter().map(|id| id.handle).collect();
            if let Some(old) = old_ids {
                set.extend(old.iter().map(|id| id.handle));
            }
            Some(set)
        } else {
            None
        };
        MainIdMap {
            main,
            idmap_types,
            type_maps: HashMap::new(),
            uid_map,
            valid_id_pointers,
        }
    }

    /// `BKE_main_idmap_main_get`.
    pub fn main_get(&self) -> MainHandle {
        self.main
    }

    fn name_map_enabled(&self) -> bool {
        self.idmap_types & idmap_type::MAIN_IDMAP_TYPE_NAME != 0
    }

    /// `BKE_main_idmap_insert_id`. Inserting into a not-yet-built type map
    /// is a no-op for names (it will be built from the ID list later);
    /// the UID map is always maintained when enabled.
    pub fn insert_id(&mut self, id: &IdEntry) {
        if self.name_map_enabled() {
            if let Some(Some(map)) = self.type_maps.get_mut(&id.id_type) {
                map.insert(
                    IdNameLibKey { name: id.name.clone(), library: id.library },
                    id.handle,
                );
            }
        }
        if let Some(uid_map) = &mut self.uid_map {
            debug_assert!(id.session_uid != MAIN_ID_SESSION_UID_UNSET);
            uid_map.insert(id.session_uid, id.handle);
        }
    }

    /// `BKE_main_idmap_remove_id`.
    pub fn remove_id(&mut self, id: &IdEntry) {
        if self.name_map_enabled() {
            if let Some(Some(map)) = self.type_maps.get_mut(&id.id_type) {
                map.remove(&IdNameLibKey { name: id.name.clone(), library: id.library });
            }
        }
        if let Some(uid_map) = &mut self.uid_map {
            debug_assert!(id.session_uid != MAIN_ID_SESSION_UID_UNSET);
            uid_map.remove(&id.session_uid);
        }
    }

    /// `BKE_main_idmap_lookup_name`. `ids` supplies the Main's current
    /// IDs for the lazy first build of this type's map; afterwards the
    /// cache is authoritative until insert/remove/clear.
    pub fn lookup_name(
        &mut self,
        ids: &[IdEntry],
        id_type: u16,
        name: &str,
        library: Option<LibraryHandle>,
    ) -> Option<IdHandle> {
        if !self.name_map_enabled() {
            return None;
        }
        let entry = self.type_maps.entry(id_type).or_insert(None);
        if entry.is_none() {
            let mut map = HashMap::new();
            for id in ids.iter().filter(|id| id.id_type == id_type) {
                map.insert(
                    IdNameLibKey { name: id.name.clone(), library: id.library },
                    id.handle,
                );
            }
            *entry = Some(map);
        }
        entry
            .as_ref()
            .and_then(|map| map.get(&IdNameLibKey { name: name.to_string(), library }))
            .copied()
    }

    /// `BKE_main_idmap_lookup_id`: resolve an ID from (possibly) another
    /// Main to this Main's ID with the same type/name/library. When a
    /// valid-pointer set exists, unknown handles resolve to `None`
    /// without touching their (possibly freed) data — here the caller
    /// passes the entry, so the check is on its handle.
    pub fn lookup_id(&mut self, ids: &[IdEntry], id: &IdEntry) -> Option<IdHandle> {
        let valid = match &self.valid_id_pointers {
            None => true,
            Some(set) => set.contains(&id.handle),
        };
        if !valid {
            return None;
        }
        self.lookup_name(ids, id.id_type, &id.name, id.library)
    }

    /// `BKE_main_idmap_lookup_uid`.
    pub fn lookup_uid(&self, session_uid: u32) -> Option<IdHandle> {
        if self.idmap_types & idmap_type::MAIN_IDMAP_TYPE_UID == 0 {
            return None;
        }
        self.uid_map
            .as_ref()
            .and_then(|map| map.get(&session_uid))
            .copied()
    }

    /// `BKE_main_idmap_clear`: empties built maps and the valid set, but
    /// keeps the (now empty) type maps allocated, as upstream. Note the
    /// consequence: a cleared name map stays empty until IDs are
    /// re-inserted; it is not lazily rebuilt.
    pub fn clear(&mut self) {
        if self.name_map_enabled() {
            for map in self.type_maps.values_mut() {
                if let Some(map) = map {
                    map.clear();
                }
            }
        }
        if let Some(uid_map) = &mut self.uid_map {
            uid_map.clear();
        }
        if let Some(set) = &mut self.valid_id_pointers {
            set.clear();
        }
    }

    /// Whether a type's name map has been lazily built yet.
    pub fn type_map_built(&self, id_type: u16) -> bool {
        matches!(self.type_maps.get(&id_type), Some(Some(_)))
    }
}

/// `BKE_main_idmap_destroy` is dropping the map; provided as a named
/// function for parity with call sites being ported.
pub fn destroy(id_map: MainIdMap) {
    drop(id_map);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID_OB: u16 = ((b'B' as u16) << 8) | (b'O' as u16);
    const ID_ME: u16 = ((b'E' as u16) << 8) | (b'M' as u16);

    fn ids() -> Vec<IdEntry> {
        vec![
            IdEntry { handle: 1, id_type: ID_OB, name: "Cube".into(), library: None, session_uid: 101 },
            IdEntry { handle: 2, id_type: ID_OB, name: "Cube".into(), library: Some(9), session_uid: 102 },
            IdEntry { handle: 3, id_type: ID_ME, name: "Cube".into(), library: None, session_uid: 103 },
        ]
    }

    #[test]
    fn lookup_name_distinguishes_type_and_library() {
        let ids = ids();
        let mut map = MainIdMap::create(1, &ids, false, None, idmap_type::MAIN_IDMAP_TYPE_NAME);
        assert!(!map.type_map_built(ID_OB));
        assert_eq!(map.lookup_name(&ids, ID_OB, "Cube", None), Some(1));
        assert!(map.type_map_built(ID_OB));
        assert_eq!(map.lookup_name(&ids, ID_OB, "Cube", Some(9)), Some(2));
        assert_eq!(map.lookup_name(&ids, ID_ME, "Cube", None), Some(3));
        assert_eq!(map.lookup_name(&ids, ID_OB, "Sphere", None), None);
        // UID lookups disabled.
        assert_eq!(map.lookup_uid(101), None);
    }

    #[test]
    fn uid_map_and_insert_remove() {
        let ids = ids();
        let types = idmap_type::MAIN_IDMAP_TYPE_NAME | idmap_type::MAIN_IDMAP_TYPE_UID;
        let mut map = MainIdMap::create(1, &ids, false, None, types);
        assert_eq!(map.lookup_uid(102), Some(2));
        // Build the object name map, then insert/remove through the cache.
        assert_eq!(map.lookup_name(&ids, ID_OB, "Cube", None), Some(1));
        let new_id = IdEntry {
            handle: 4,
            id_type: ID_OB,
            name: "Sphere".into(),
            library: None,
            session_uid: 104,
        };
        map.insert_id(&new_id);
        assert_eq!(map.lookup_name(&ids, ID_OB, "Sphere", None), Some(4));
        assert_eq!(map.lookup_uid(104), Some(4));
        map.remove_id(&new_id);
        assert_eq!(map.lookup_name(&ids, ID_OB, "Sphere", None), None);
        assert_eq!(map.lookup_uid(104), None);
    }

    #[test]
    fn insert_before_lazy_build_is_covered_by_build() {
        let mut ids = ids();
        let mut map = MainIdMap::create(1, &ids, false, None, idmap_type::MAIN_IDMAP_TYPE_NAME);
        let new_id = IdEntry {
            handle: 4,
            id_type: ID_OB,
            name: "Sphere".into(),
            library: None,
            session_uid: 104,
        };
        // Type map not built yet: insert is a name no-op...
        map.insert_id(&new_id);
        assert!(!map.type_map_built(ID_OB));
        // ...and the lazy build from the updated ID list finds it.
        ids.push(new_id);
        assert_eq!(map.lookup_name(&ids, ID_OB, "Sphere", None), Some(4));
    }

    #[test]
    fn lookup_id_valid_pointer_gate() {
        let ids = ids();
        let types = idmap_type::MAIN_IDMAP_TYPE_NAME;
        let mut map = MainIdMap::create(1, &ids, true, None, types);
        assert_eq!(map.lookup_id(&ids, &ids[0].clone()), Some(1));
        let foreign = IdEntry {
            handle: 999,
            id_type: ID_OB,
            name: "Cube".into(),
            library: None,
            session_uid: 999,
        };
        assert_eq!(map.lookup_id(&ids, &foreign), None);
        // Without the valid set, the same foreign ID resolves by name.
        let mut map2 = MainIdMap::create(1, &ids, false, None, types);
        assert_eq!(map2.lookup_id(&ids, &foreign), Some(1));
    }

    #[test]
    fn clear_empties_but_keeps_maps_built() {
        let ids = ids();
        let types = idmap_type::MAIN_IDMAP_TYPE_NAME | idmap_type::MAIN_IDMAP_TYPE_UID;
        let mut map = MainIdMap::create(7, &ids, true, None, types);
        assert_eq!(map.main_get(), 7);
        assert_eq!(map.lookup_name(&ids, ID_OB, "Cube", None), Some(1));
        map.clear();
        assert!(map.type_map_built(ID_OB));
        assert_eq!(map.lookup_name(&ids, ID_OB, "Cube", None), None);
        assert_eq!(map.lookup_uid(101), None);
        destroy(map);
    }
}
