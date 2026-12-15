// Rust port of `main_namemap.cc`: per-type unique ID name allocation.
//
// Names are tracked in three scopes: local IDs, each library's IDs, and
// a global map over everything. For each base name the used numeric
// suffixes are tracked exactly up to 1023 (bit mask) and by maximum
// above that, so collisions get the smallest free `.NNN` suffix.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/main_namemap.cc";
pub const ORIGINAL_LINES: usize = 787;
pub const STATUS: &str = "written";

/// `MAX_ID_NAME` from `DNA_ID.h`; usable name length is two less (the
/// type prefix occupies the first two bytes of `ID.name`).
pub const MAX_ID_NAME: usize = 258;
pub const MAX_NAME_LEN: usize = MAX_ID_NAME - 2;

const MAX_NUMBER: i32 = 999_999_999;
const NO_AVAILABLE_NUMBER: i32 = -1;
const MAX_EXACT_TRACKING: i32 = 1023;

pub type IdHandle = u64;
pub type LibraryHandle = u64;

/// Split `name.number`: returns (base, number). A trailing dot, a
/// non-digit suffix, or an overflowing number yields the full name and 0,
/// matching `BLI_string_split_name_number`.
pub fn split_name_number(name: &str) -> (&str, i32) {
    let Some(delim) = name.rfind('.') else {
        return (name, 0);
    };
    if delim == name.len() - 1 {
        return (name, 0);
    }
    let suffix = &name[delim + 1..];
    if !suffix.bytes().all(|b| b.is_ascii_digit()) {
        return (name, 0);
    }
    match suffix.parse::<i32>() {
        Ok(number) => (&name[..delim], number),
        Err(_) => (name, 0),
    }
}

/// Used-suffix tracking for one base name.
#[derive(Clone, Debug, Default)]
struct UniqueNameValue {
    max_value_in_use: Option<i32>,
    mask: Vec<bool>,
    /// Suffix -> how many distinct full names use it (e.g. `Foo.1` and
    /// `Foo.001`), only allocated when that actually happens.
    numbers_multi_usages: Option<HashMap<i32, i32>>,
}

impl UniqueNameValue {
    fn mark_used(&mut self, number: i32) {
        debug_assert!(number >= 0);
        if (0..=MAX_EXACT_TRACKING).contains(&number) {
            let idx = number as usize;
            if self.mask.len() <= idx {
                self.mask.resize(idx + 1, false);
            }
            if self.mask[idx] {
                let multi = self.numbers_multi_usages.get_or_insert_with(HashMap::new);
                let count = multi.entry(number).or_insert(1);
                *count += 1;
            } else {
                self.mask[idx] = true;
            }
        }
        if number <= MAX_NUMBER {
            self.max_value_in_use = Some(match self.max_value_in_use {
                Some(max) => max.max(number),
                None => number,
            });
        }
    }

    fn mark_unused(&mut self, number: i32) {
        debug_assert!(number >= 0);
        if (0..=MAX_EXACT_TRACKING).contains(&number) {
            if let Some(multi) = &mut self.numbers_multi_usages {
                if let Some(count) = multi.get_mut(&number) {
                    *count -= 1;
                    if *count == 1 {
                        multi.remove(&number);
                    }
                    // Other full names still use this suffix value.
                    return;
                }
            }
            if (number as usize) < self.mask.len() {
                self.mask[number as usize] = false;
            }
        }
        if self.max_value_in_use == Some(number) {
            if number > 0 {
                self.max_value_in_use = Some(number - 1);
            } else {
                self.max_value_in_use = None;
            }
        }
    }

    /// Smallest known free non-zero suffix. Exact up to the tracked mask;
    /// above it, one more than the maximum in use.
    fn get_smallest_unused(&self) -> i32 {
        if self.mask.len() < 2 {
            return 1;
        }
        // Never pick 0: a colliding `Foo.001` becomes `Foo.002`, not `Foo`.
        for (i, used) in self.mask.iter().enumerate().skip(1) {
            if !used {
                return i as i32;
            }
        }
        if self.mask.len() as i32 <= MAX_EXACT_TRACKING {
            return self.mask.len() as i32;
        }
        match self.max_value_in_use {
            Some(max) if max + 1 <= MAX_NUMBER => max + 1,
            Some(_) => NO_AVAILABLE_NUMBER,
            None => 1,
        }
    }
}

/// Name tracking for one ID type.
#[derive(Clone, Debug, Default)]
struct UniqueNameTypeMap {
    /// Full name -> use count (always 1 in local/library maps).
    full_names: HashMap<String, i32>,
    base_name_to_num_suffix: HashMap<String, UniqueNameValue>,
}

/// One scope's name map (local, one library, or global).
#[derive(Clone, Debug)]
pub struct UniqueNameMap {
    type_maps: HashMap<u16, UniqueNameTypeMap>,
    is_global: bool,
}

impl UniqueNameMap {
    pub fn new(is_global: bool) -> Self {
        UniqueNameMap { type_maps: HashMap::new(), is_global }
    }

    fn type_map(&mut self, id_type: u16) -> &mut UniqueNameTypeMap {
        self.type_maps.entry(id_type).or_default()
    }

    fn contains(&self, id_type: u16, name: &str) -> bool {
        self.type_maps
            .get(&id_type)
            .map(|tm| tm.full_names.contains_key(name))
            .unwrap_or(false)
    }

    fn add_name(&mut self, id_type: u16, name_full: &str, name_base: &str, number: i32) {
        debug_assert!(name_full.len() < MAX_NAME_LEN);
        let is_global = self.is_global;
        let type_map = self.type_map(id_type);
        if is_global {
            let count = type_map.full_names.entry(name_full.to_string()).or_insert(0);
            if *count == 0 {
                type_map
                    .base_name_to_num_suffix
                    .entry(name_base.to_string())
                    .or_default()
                    .mark_used(number);
            }
            *count += 1;
            return;
        }
        if type_map.full_names.contains_key(name_full) {
            debug_assert!(false, "adding a name already in the namemap");
            return;
        }
        type_map.full_names.insert(name_full.to_string(), 1);
        type_map
            .base_name_to_num_suffix
            .entry(name_base.to_string())
            .or_default()
            .mark_used(number);
    }

    fn remove_full_name(&mut self, id_type: u16, name_full: &str) {
        debug_assert!(name_full.len() < MAX_NAME_LEN);
        let (name_base, number) = split_name_number(name_full);
        let name_base = name_base.to_string();
        let is_global = self.is_global;
        let Some(type_map) = self.type_maps.get_mut(&id_type) else {
            return;
        };
        let mut mark_unused = false;
        if is_global {
            match type_map.full_names.get_mut(name_full) {
                None => return,
                Some(count) if *count > 1 => {
                    *count -= 1;
                }
                Some(_) => {
                    type_map.full_names.remove(name_full);
                    mark_unused = true;
                }
            }
        } else {
            if type_map.full_names.remove(name_full).is_none() {
                return;
            }
            mark_unused = true;
        }
        if mark_unused {
            if let Some(value) = type_map.base_name_to_num_suffix.get_mut(&name_base) {
                value.mark_unused(number);
                if value.max_value_in_use.is_none() {
                    type_map.base_name_to_num_suffix.remove(&name_base);
                }
            }
        }
    }
}

/// An ID as far as name allocation cares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdEntry {
    pub handle: IdHandle,
    pub id_type: u16,
    /// Name without the two-letter type prefix.
    pub name: String,
    pub library: Option<LibraryHandle>,
}

/// A Main database reduced to its IDs and lazily built name maps.
#[derive(Clone, Debug, Default)]
pub struct MainNamemaps {
    pub ids: Vec<IdEntry>,
    pub libraries: Vec<LibraryHandle>,
    name_map: Option<UniqueNameMap>,
    name_map_global: Option<UniqueNameMap>,
    library_name_maps: HashMap<LibraryHandle, UniqueNameMap>,
}

impl MainNamemaps {
    pub fn new() -> Self {
        Self::default()
    }

    fn populate(map: &mut UniqueNameMap, ids: &[IdEntry], library: Option<LibraryHandle>, ignore: Option<IdHandle>) {
        map.type_maps.clear();
        for id in ids {
            if Some(id.handle) == ignore {
                continue;
            }
            let is_global = map.is_global;
            if !is_global && id.library != library {
                continue;
            }
            let type_map = map.type_map(id.id_type);
            if is_global {
                let count = type_map.full_names.entry(id.name.clone()).or_insert(0);
                *count += 1;
                if *count > 1 {
                    continue;
                }
            } else if type_map.full_names.contains_key(&id.name) {
                // Duplicates are expected when validating/fixing; skip.
                continue;
            } else {
                type_map.full_names.insert(id.name.clone(), 1);
            }
            let (base, number) = split_name_number(&id.name);
            let base = base.to_string();
            type_map
                .base_name_to_num_suffix
                .entry(base)
                .or_default()
                .mark_used(number);
        }
    }

    fn global_map(&mut self, ignore: Option<IdHandle>, ensure: bool) -> Option<&mut UniqueNameMap> {
        if ensure && self.name_map_global.is_none() {
            let mut map = UniqueNameMap::new(true);
            Self::populate(&mut map, &self.ids, None, ignore);
            self.name_map_global = Some(map);
        }
        self.name_map_global.as_mut()
    }

    fn local_map(
        &mut self,
        library: Option<LibraryHandle>,
        ignore: Option<IdHandle>,
        ensure: bool,
    ) -> Option<&mut UniqueNameMap> {
        match library {
            Some(lib) => {
                if ensure && !self.library_name_maps.contains_key(&lib) {
                    let mut map = UniqueNameMap::new(false);
                    Self::populate(&mut map, &self.ids, Some(lib), ignore);
                    self.library_name_maps.insert(lib, map);
                }
                self.library_name_maps.get_mut(&lib)
            }
            None => {
                if ensure && self.name_map.is_none() {
                    let mut map = UniqueNameMap::new(false);
                    Self::populate(&mut map, &self.ids, None, ignore);
                    self.name_map = Some(map);
                }
                self.name_map.as_mut()
            }
        }
    }

    /// `BKE_main_namemap_clear`: drop every map (local, global, libraries).
    pub fn clear(&mut self) {
        self.name_map = None;
        self.name_map_global = None;
        self.library_name_maps.clear();
    }

    /// `BKE_main_global_namemap_contain_name`.
    pub fn global_contain_name(&mut self, id_type: u16, name: &str) -> bool {
        debug_assert!(name.len() < MAX_NAME_LEN);
        self.global_map(None, true)
            .map(|map| map.contains(id_type, name))
            .unwrap_or(false)
    }

    /// `BKE_main_namemap_contain_name`.
    pub fn contain_name(&mut self, library: Option<LibraryHandle>, id_type: u16, name: &str) -> bool {
        debug_assert!(name.len() < MAX_NAME_LEN);
        self.local_map(library, None, true)
            .map(|map| map.contains(id_type, name))
            .unwrap_or(false)
    }

    /// Core of `namemap_get_name`. Registers the resulting name in the
    /// primary map and, when it already exists, in the other scope's map.
    /// Returns (final name, whether it changed from the request).
    fn get_name(
        &mut self,
        id_type: u16,
        library: Option<LibraryHandle>,
        ignore: Option<IdHandle>,
        requested: &str,
        do_unique_in_bmain: bool,
    ) -> (String, bool) {
        debug_assert!(requested.len() < MAX_NAME_LEN);
        // Ensure the primary map exists (populated without the ignored ID);
        // the other map is only updated if it already exists.
        if do_unique_in_bmain {
            self.global_map(ignore, true);
        } else {
            self.local_map(library, ignore, true);
        }

        let mut name_full = requested.to_string();
        let mut is_name_changed = false;
        loop {
            let (name_base, number) = {
                let (base, number) = split_name_number(&name_full);
                (base.to_string(), number)
            };
            // Work on the primary map, remembering what to mirror.
            let (taken, number_to_use) = {
                let map = if do_unique_in_bmain {
                    self.name_map_global.as_mut().unwrap()
                } else {
                    match library {
                        Some(lib) => self.library_name_maps.get_mut(&lib).unwrap(),
                        None => self.name_map.as_mut().unwrap(),
                    }
                };
                let type_map = map.type_map(id_type);
                let taken = type_map.full_names.contains_key(&name_full);
                let number_to_use = if taken {
                    type_map
                        .base_name_to_num_suffix
                        .entry(name_base.clone())
                        .or_default()
                        .get_smallest_unused()
                } else {
                    number
                };
                (taken, number_to_use)
            };

            if !taken {
                self.register_name(id_type, library, do_unique_in_bmain, &name_full, &name_base, number);
                return (name_full, is_name_changed);
            }

            is_name_changed = true;
            match id_name_final_build(self, id_type, library, do_unique_in_bmain, &name_base, number_to_use) {
                Ok(final_name) => {
                    self.register_name(
                        id_type,
                        library,
                        do_unique_in_bmain,
                        &final_name,
                        &name_base,
                        number_to_use,
                    );
                    return (final_name, is_name_changed);
                }
                Err(edited_base) => {
                    // Base name was edited; retry with the new base.
                    name_full = edited_base;
                    continue;
                }
            }
        }
    }

    fn register_name(
        &mut self,
        id_type: u16,
        library: Option<LibraryHandle>,
        primary_is_global: bool,
        name_full: &str,
        name_base: &str,
        number: i32,
    ) {
        if primary_is_global {
            if let Some(map) = &mut self.name_map_global {
                map.add_name(id_type, name_full, name_base, number);
            }
            // Mirror into the local/library map only if it exists.
            match library {
                Some(lib) => {
                    if let Some(map) = self.library_name_maps.get_mut(&lib) {
                        map.add_name(id_type, name_full, name_base, number);
                    }
                }
                None => {
                    if let Some(map) = &mut self.name_map {
                        map.add_name(id_type, name_full, name_base, number);
                    }
                }
            }
        } else {
            match library {
                Some(lib) => {
                    if let Some(map) = self.library_name_maps.get_mut(&lib) {
                        map.add_name(id_type, name_full, name_base, number);
                    }
                }
                None => {
                    if let Some(map) = &mut self.name_map {
                        map.add_name(id_type, name_full, name_base, number);
                    }
                }
            }
            if let Some(map) = &mut self.name_map_global {
                map.add_name(id_type, name_full, name_base, number);
            }
        }
    }

    /// `BKE_main_namemap_get_unique_name`: unique within the ID's own
    /// scope (local or its library).
    pub fn get_unique_name(
        &mut self,
        id_type: u16,
        library: Option<LibraryHandle>,
        ignore: Option<IdHandle>,
        requested: &str,
    ) -> (String, bool) {
        self.get_name(id_type, library, ignore, requested, false)
    }

    /// `BKE_main_global_namemap_get_unique_name`: unique across all IDs.
    pub fn get_global_unique_name(
        &mut self,
        id_type: u16,
        library: Option<LibraryHandle>,
        ignore: Option<IdHandle>,
        requested: &str,
    ) -> (String, bool) {
        self.get_name(id_type, library, ignore, requested, true)
    }

    /// `BKE_main_namemap_remove_id`: unregister from whichever maps exist.
    pub fn remove_id(&mut self, id: &IdEntry) {
        if id.name.is_empty() {
            return;
        }
        match id.library {
            Some(lib) => {
                if let Some(map) = self.library_name_maps.get_mut(&lib) {
                    map.remove_full_name(id.id_type, &id.name);
                }
            }
            None => {
                if let Some(map) = &mut self.name_map {
                    map.remove_full_name(id.id_type, &id.name);
                }
            }
        }
        if let Some(map) = &mut self.name_map_global {
            map.remove_full_name(id.id_type, &id.name);
        }
    }

    /// `BKE_main_namemap_validate`: no duplicate (type, name, library)
    /// and existing maps agree with the ID list.
    pub fn validate(&self) -> bool {
        self.validate_inner().0
    }

    fn validate_inner(&self) -> (bool, Vec<usize>) {
        let mut is_valid = true;
        let mut duplicate_indices = Vec::new();
        let mut seen: Vec<(u16, &str, Option<LibraryHandle>)> = Vec::new();
        for (i, id) in self.ids.iter().enumerate() {
            let key = (id.id_type, id.name.as_str(), id.library);
            if seen.contains(&key) {
                is_valid = false;
                duplicate_indices.push(i);
            } else {
                seen.push(key);
            }
        }
        // Map contents must match the IDs in their scope.
        let check_map = |map: &UniqueNameMap, library: Option<LibraryHandle>| -> bool {
            for id in &self.ids {
                if !map.is_global && id.library != library {
                    continue;
                }
                if !map.contains(id.id_type, &id.name) {
                    return false;
                }
            }
            for (id_type, type_map) in &map.type_maps {
                for name in type_map.full_names.keys() {
                    let exists = self.ids.iter().any(|id| {
                        id.id_type == *id_type
                            && &id.name == name
                            && (map.is_global || id.library == library)
                    });
                    if !exists {
                        return false;
                    }
                }
            }
            true
        };
        if let Some(map) = &self.name_map {
            is_valid &= check_map(map, None);
        }
        for (lib, map) in &self.library_name_maps {
            is_valid &= check_map(map, Some(*lib));
        }
        (is_valid, duplicate_indices)
    }

    /// `BKE_main_namemap_validate_and_fix`: rename duplicates to unique
    /// names, then clear all maps so they rebuild consistently. Returns
    /// whether the Main was already valid.
    pub fn validate_and_fix(&mut self) -> bool {
        let (is_valid, duplicates) = self.validate_inner();
        if is_valid {
            return true;
        }
        for index in duplicates {
            let id = self.ids[index].clone();
            // Fresh maps without this ID, then allocate a unique name.
            self.clear();
            let (new_name, _) =
                self.get_unique_name(id.id_type, id.library, Some(id.handle), &id.name);
            self.ids[index].name = new_name;
        }
        self.clear();
        debug_assert!(self.validate());
        false
    }
}

/// Build `base.NNN`; on failure (no number available, or the result would
/// exceed the name limit) edit the base name — shorten it, or extend a
/// short one — and return it as `Err` for the retry loop.
fn id_name_final_build(
    main: &mut MainNamemaps,
    id_type: u16,
    library: Option<LibraryHandle>,
    primary_is_global: bool,
    base_name: &str,
    number: i32,
) -> Result<String, String> {
    if number != NO_AVAILABLE_NUMBER {
        debug_assert!((0..=MAX_NUMBER).contains(&number));
        let final_name = format!("{base_name}.{number:03}");
        if final_name.len() < MAX_NAME_LEN {
            return Ok(final_name);
        }
    }

    let base_has_room = |main: &MainNamemaps, candidate: &str| -> bool {
        let map = if primary_is_global {
            main.name_map_global.as_ref()
        } else {
            match library {
                Some(lib) => main.library_name_maps.get(&lib),
                None => main.name_map.as_ref(),
            }
        };
        match map.and_then(|m| m.type_maps.get(&id_type)) {
            Some(type_map) => match type_map.base_name_to_num_suffix.get(candidate) {
                Some(value) => value.max_value_in_use.unwrap_or(0) < MAX_NUMBER,
                None => true,
            },
            None => true,
        }
    };

    // Long base: shorten by one UTF-8 char at a time.
    let mut candidate = base_name.to_string();
    while candidate.len() > 8 {
        candidate.pop();
        if base_has_room(main, &candidate) {
            return Err(candidate);
        }
    }
    // Short base: extend with an increasing `_NNN` suffix instead.
    let short_base = candidate.clone();
    let mut suffix: u64 = 1;
    loop {
        candidate = format!("{short_base}_{suffix:03}");
        if candidate.len() >= MAX_NAME_LEN - 12 {
            break;
        }
        if base_has_room(main, &candidate) {
            return Err(candidate);
        }
        suffix += 1;
    }
    // Last resort (theoretical upstream too): hash-extend until free.
    loop {
        let hash = simple_hash(&candidate);
        candidate = format!("{short_base}_{hash}");
        if base_has_room(main, &candidate) {
            return Err(candidate);
        }
    }
}

fn simple_hash(s: &str) -> u32 {
    // FNV-1a; only used by the unreachable-in-practice fallback above.
    let mut hash: u32 = 0x811c_9dc5;
    for byte in s.bytes() {
        hash ^= byte as u32;
        hash = hash.wrapping_mul(0x0100_0193);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID_OB: u16 = ((b'B' as u16) << 8) | (b'O' as u16);
    const ID_GR: u16 = ((b'R' as u16) << 8) | (b'G' as u16);

    fn id(handle: u64, id_type: u16, name: &str, library: Option<u64>) -> IdEntry {
        IdEntry { handle, id_type, name: name.to_string(), library }
    }

    #[test]
    fn split_name_number_cases() {
        assert_eq!(split_name_number("Cube"), ("Cube", 0));
        assert_eq!(split_name_number("Cube.001"), ("Cube", 1));
        assert_eq!(split_name_number("Cube.1"), ("Cube", 1));
        assert_eq!(split_name_number("Cube."), ("Cube.", 0));
        assert_eq!(split_name_number("Cube.abc"), ("Cube.abc", 0));
        assert_eq!(split_name_number("a.b.042"), ("a.b", 42));
        assert_eq!(split_name_number("Cube.9999999999"), ("Cube.9999999999", 0));
    }

    #[test]
    fn unique_names_fill_smallest_gap() {
        let mut main = MainNamemaps::new();
        main.ids = vec![
            id(1, ID_OB, "Cube", None),
            id(2, ID_OB, "Cube.001", None),
            id(3, ID_OB, "Cube.003", None),
        ];
        let (name, changed) = main.get_unique_name(ID_OB, None, None, "Cube");
        assert_eq!(name, "Cube.002");
        assert!(changed);
        // The allocated name is registered, so the next one moves on.
        let (name, _) = main.get_unique_name(ID_OB, None, None, "Cube");
        assert_eq!(name, "Cube.004");
        // Free names pass through unchanged; other types are independent.
        let (name, changed) = main.get_unique_name(ID_OB, None, None, "Sphere");
        assert_eq!((name.as_str(), changed), ("Sphere", false));
        let (name, changed) = main.get_unique_name(ID_GR, None, None, "Cube");
        assert_eq!((name.as_str(), changed), ("Cube", false));
    }

    #[test]
    fn numbered_request_collision_never_yields_bare_name() {
        let mut main = MainNamemaps::new();
        main.ids = vec![id(1, ID_OB, "Cube.001", None)];
        let (name, _) = main.get_unique_name(ID_OB, None, None, "Cube.001");
        assert_eq!(name, "Cube.002");
    }

    #[test]
    fn library_scopes_are_independent_global_is_not() {
        let mut main = MainNamemaps::new();
        main.libraries = vec![10, 20];
        main.ids = vec![
            id(1, ID_OB, "IDName", None),
            id(2, ID_OB, "IDName", Some(10)),
            id(3, ID_OB, "IDName", Some(20)),
            id(4, ID_OB, "IDName.001", Some(20)),
            id(5, ID_OB, "IDName.003", Some(20)),
        ];
        assert!(main.contain_name(Some(10), ID_OB, "IDName"));
        assert!(!main.contain_name(Some(10), ID_OB, "IDName.001"));
        // Local scope: second local IDName gets .001.
        let (name, _) = main.get_unique_name(ID_OB, None, None, "IDName");
        assert_eq!(name, "IDName.001");
        // Global scope sees every library: .001 and .003 taken (and the
        // just-registered local .001), so .002 is next... then .004.
        let (name, _) = main.get_global_unique_name(ID_OB, Some(10), Some(2), "IDName");
        assert_eq!(name, "IDName.002");
        let (name, _) = main.get_global_unique_name(ID_OB, Some(10), None, "IDName");
        assert_eq!(name, "IDName.004");
    }

    #[test]
    fn remove_id_frees_suffix() {
        let mut main = MainNamemaps::new();
        main.ids = vec![id(1, ID_OB, "Cube", None), id(2, ID_OB, "Cube.001", None)];
        let (name, _) = main.get_unique_name(ID_OB, None, None, "Cube");
        assert_eq!(name, "Cube.002");
        main.remove_id(&id(2, ID_OB, "Cube.001", None));
        let (name, _) = main.get_unique_name(ID_OB, None, None, "Cube");
        assert_eq!(name, "Cube.001");
    }

    #[test]
    fn same_suffix_different_spelling_tracked() {
        // `Foo.1` and `Foo.001` share suffix value 1; removing one must
        // not free the suffix for the other.
        let mut main = MainNamemaps::new();
        main.ids = vec![
            id(1, ID_OB, "Foo", None),
            id(2, ID_OB, "Foo.1", None),
            id(3, ID_OB, "Foo.001", None),
        ];
        main.get_unique_name(ID_OB, None, None, "Bar"); // build the map
        main.remove_id(&id(2, ID_OB, "Foo.1", None));
        let (name, _) = main.get_unique_name(ID_OB, None, None, "Foo");
        assert_eq!(name, "Foo.002");
    }

    #[test]
    fn long_names_are_shortened_to_fit_suffix() {
        // Upstream `id_name_final_build` shortens the base by one char and
        // `namemap_get_name` retries with it; if that shortened name is
        // itself unused it is taken as-is, with no `.NNN` suffix forced.
        // (The previous `.001` expectation was provably wrong vs upstream:
        // shortening stops at the first base with a free suffix slot, it
        // does not shorten enough to fit the suffix.)
        let mut main = MainNamemaps::new();
        let long = "A".repeat(MAX_NAME_LEN - 1);
        main.ids = vec![id(1, ID_OB, &long, None)];
        let (name, changed) = main.get_unique_name(ID_OB, None, None, &long);
        assert!(changed);
        assert_eq!(name, "A".repeat(MAX_NAME_LEN - 2));
        assert!(name.len() < MAX_NAME_LEN);
    }

    #[test]
    fn validate_and_fix_duplicates() {
        let mut main = MainNamemaps::new();
        main.ids = vec![
            id(1, ID_OB, "Cube", None),
            id(2, ID_OB, "Cube", None),
            id(3, ID_OB, "Cube", Some(10)),
        ];
        assert!(!main.validate());
        assert!(!main.validate_and_fix());
        assert!(main.validate());
        assert_eq!(main.ids[1].name, "Cube.001");
        // Same name in a library is not a duplicate.
        assert_eq!(main.ids[2].name, "Cube");
        assert!(main.validate_and_fix());
    }
}
