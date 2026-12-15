//! Rust port of `main_test.cc`: all-IDs iterator ordering and the
//! Main merge scenarios (basics, linked data, packed archive
//! libraries), run against a self-contained model of Main/merge (the
//! full implementation lives in the `main_cc` port).

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/main_test.cc";
pub const ORIGINAL_LINES: usize = 502;
pub const STATUS: &str = "written-partial: gtest harness and real BKE_id_new/collection/archive creation replaced by a local model; iterator and merge scenarios with their assertions are ported";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdType {
    Library,
    Collection,
    Object,
}

/// Dependency-first type order subset (libraries before objects before
/// collections), as in `ID_INDEX_ORDER`.
fn type_index(id_type: IdType) -> usize {
    match id_type {
        IdType::Library => 0,
        IdType::Object => 31,
        IdType::Collection => 32,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Id {
    pub handle: u64,
    pub id_type: IdType,
    pub name: String,
    pub library: Option<u64>,
    // Library-only fields.
    pub filepath: String,
    pub filepath_abs: String,
    pub is_archive: bool,
    pub archive_parent: Option<u64>,
    // Packed/linked state.
    pub deep_hash: u64,
    pub linked_and_packed: bool,
    /// Collection member object handles.
    pub members: Vec<u64>,
}

impl Id {
    fn new(handle: u64, id_type: IdType, name: &str, library: Option<u64>) -> Self {
        Id {
            handle,
            id_type,
            name: name.to_string(),
            library,
            filepath: String::new(),
            filepath_abs: String::new(),
            is_archive: false,
            archive_parent: None,
            deep_hash: 0,
            linked_and_packed: false,
            members: Vec::new(),
        }
    }
    pub fn is_packed(&self) -> bool {
        self.linked_and_packed
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Main {
    pub filepath: String,
    pub ids: Vec<Id>,
}

fn next_handle() -> u64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    COUNTER.fetch_add(1, Ordering::Relaxed) + 1
}

impl Main {
    pub fn new() -> Self {
        Main::default()
    }

    pub fn count(&self, id_type: IdType) -> usize {
        self.ids.iter().filter(|id| id.id_type == id_type).count()
    }

    pub fn get(&self, handle: u64) -> Option<&Id> {
        self.ids.iter().find(|id| id.handle == handle)
    }
    pub fn get_mut(&mut self, handle: u64) -> Option<&mut Id> {
        self.ids.iter_mut().find(|id| id.handle == handle)
    }
    pub fn of_type(&self, id_type: IdType) -> Vec<&Id> {
        self.ids.iter().filter(|id| id.id_type == id_type).collect()
    }

    fn uniquify(&self, id_type: IdType, library: Option<u64>, name: &str) -> String {
        let taken = |candidate: &str| {
            self.ids.iter().any(|id| {
                id.id_type == id_type && id.library == library && id.name == candidate
            })
        };
        if !taken(name) {
            return name.to_string();
        }
        for n in 1.. {
            let candidate = format!("{name}.{n:03}");
            if !taken(&candidate) {
                return candidate;
            }
        }
        unreachable!()
    }

    /// Insert honouring library grouping: name-sorted within the
    /// library group, new linked group at the tail of the type list,
    /// new local group at its head.
    fn insert_sorted(&mut self, id: Id) {
        let type_positions: Vec<usize> = self
            .ids
            .iter()
            .enumerate()
            .filter(|(_, other)| other.id_type == id.id_type)
            .map(|(i, _)| i)
            .collect();
        if type_positions.is_empty() {
            self.ids.push(id);
            return;
        }
        let group: Vec<usize> = type_positions
            .iter()
            .copied()
            .filter(|&i| self.ids[i].library == id.library)
            .collect();
        let insert_at = if group.is_empty() {
            if id.library.is_none() {
                type_positions[0]
            } else {
                type_positions[type_positions.len() - 1] + 1
            }
        } else {
            let mut at = group[group.len() - 1] + 1;
            for &i in &group {
                if self.ids[i].name.to_lowercase() > id.name.to_lowercase() {
                    at = i;
                    break;
                }
            }
            at
        };
        self.ids.insert(insert_at, id);
    }

    pub fn id_new(&mut self, id_type: IdType, name: &str) -> u64 {
        self.id_new_in_lib(id_type, None, name)
    }

    pub fn id_new_in_lib(
        &mut self,
        id_type: IdType,
        library: Option<u64>,
        name: &str,
    ) -> u64 {
        let handle = next_handle();
        let unique = self.uniquify(id_type, library, name);
        self.insert_sorted(Id::new(handle, id_type, &unique, library));
        handle
    }

    pub fn library_filepath_set(&mut self, library: u64, filepath: &str) {
        let abs = if let Some(rest) = filepath.strip_prefix("//") {
            let dir = self.filepath.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
            format!("{dir}/{rest}")
        } else {
            filepath.to_string()
        };
        let lib = self.get_mut(library).expect("library exists");
        lib.filepath = filepath.to_string();
        lib.filepath_abs = abs;
    }

    pub fn collection_object_add(&mut self, collection: u64, object: u64) {
        self.get_mut(collection).expect("collection").members.push(object);
    }

    /// All IDs user-first (descending type index) or dependency-first.
    pub fn iter_all(&self, dependency_first: bool) -> Vec<u64> {
        let mut types = [IdType::Library, IdType::Object, IdType::Collection];
        types.sort_by_key(|t| type_index(*t));
        if !dependency_first {
            types.reverse();
        }
        let mut out = Vec::new();
        for id_type in types {
            out.extend(self.of_type(id_type).iter().map(|id| id.handle));
        }
        out
    }

    /// Ensure an archive library for a packed ID: first archive of the
    /// parent without a same type+name member, else a new one appended
    /// after the existing libraries. Returns (handle, is_new).
    pub fn ensure_archive_library(
        &mut self,
        parent: u64,
        id_type: IdType,
        name: &str,
    ) -> (u64, bool) {
        for lib in self.of_type(IdType::Library) {
            if lib.is_archive && lib.archive_parent == Some(parent) {
                let collision = self.ids.iter().any(|id| {
                    id.library == Some(lib.handle)
                        && id.id_type == id_type
                        && id.name == name
                });
                if !collision {
                    return (lib.handle, false);
                }
            }
        }
        let handle = next_handle();
        let mut archive = Id::new(handle, IdType::Library, "Archive", None);
        archive.is_archive = true;
        archive.archive_parent = Some(parent);
        // Archives append after the last library, bypassing name sort.
        let insert_at = self
            .ids
            .iter()
            .rposition(|id| id.id_type == IdType::Library)
            .map(|i| i + 1)
            .unwrap_or(self.ids.len());
        self.ids.insert(insert_at, archive);
        (handle, true)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MergeReport {
    pub num_merged_ids: usize,
    pub num_unknown_ids: usize,
    pub num_remapped_ids: usize,
    pub num_remapped_libraries: usize,
}

/// Merge `src` into `dst`; `forced` handles always move. Mirrors the
/// matching rules exercised by the scenarios: libraries by absolute
/// path, packed IDs by deep hash, others by name within the same
/// library scope; IDs linked from the destination file itself are
/// remapped or unknown.
pub fn main_merge(dst: &mut Main, src: Main, forced: &[u64]) -> MergeReport {
    let mut report = MergeReport::default();
    // src handle -> dst handle (None = remapped to nothing/local).
    let mut remap: HashMap<u64, Option<u64>> = HashMap::new();

    // Libraries first.
    for lib in src.of_type(IdType::Library) {
        if lib.is_archive {
            continue;
        }
        if lib.filepath_abs == dst.filepath {
            remap.insert(lib.handle, None);
            report.num_remapped_libraries += 1;
            continue;
        }
        let existing = dst
            .of_type(IdType::Library)
            .iter()
            .find(|other| !other.is_archive && other.filepath_abs == lib.filepath_abs)
            .map(|other| other.handle);
        match existing {
            Some(handle) => {
                remap.insert(lib.handle, Some(handle));
                report.num_remapped_libraries += 1;
            }
            None => {
                let mut moved = (*lib).clone();
                if moved.filepath.starts_with("//") {
                    // Rebase relative path onto the destination file.
                    moved.filepath = relative_path(&moved.filepath_abs, &dst.filepath);
                }
                let handle = moved.handle;
                dst.insert_sorted(moved);
                remap.insert(handle, Some(handle));
                report.num_merged_ids += 1;
            }
        }
    }

    // Non-library IDs in dependency order.
    let mut ordered: Vec<&Id> = src
        .ids
        .iter()
        .filter(|id| id.id_type != IdType::Library)
        .collect();
    ordered.sort_by_key(|id| type_index(id.id_type));
    for id in ordered {
        let src_library = id.library.and_then(|h| src.get(h));
        let packed = id.linked_and_packed
            || src_library.map(|lib| lib.is_archive).unwrap_or(false);
        let parent_library = if packed {
            src_library
                .and_then(|lib| lib.archive_parent)
                .and_then(|parent| remap.get(&parent).copied().flatten())
        } else {
            id.library.and_then(|h| remap.get(&h).copied().flatten())
        };
        let from_dst_file = id
            .library
            .map(|h| remap.get(&h) == Some(&None))
            .unwrap_or(false);

        let matched = if forced.contains(&id.handle) {
            None
        } else if packed {
            dst.ids
                .iter()
                .find(|other| {
                    other.id_type == id.id_type
                        && other.name == id.name
                        && other.deep_hash == id.deep_hash
                        && other.linked_and_packed
                })
                .map(|other| other.handle)
        } else {
            dst.ids
                .iter()
                .find(|other| {
                    other.id_type == id.id_type
                        && other.name == id.name
                        && (other.library == parent_library
                            || (from_dst_file && other.library.is_none()))
                })
                .map(|other| other.handle)
        };

        match matched {
            Some(handle) => {
                remap.insert(id.handle, Some(handle));
                report.num_remapped_ids += 1;
            }
            None if from_dst_file && !forced.contains(&id.handle) => {
                remap.insert(id.handle, None);
                report.num_unknown_ids += 1;
            }
            None => {
                let mut moved = (*id).clone();
                if packed {
                    let parent = parent_library.expect("packed parent library");
                    let (archive, _) =
                        dst.ensure_archive_library(parent, id.id_type, &id.name);
                    moved.library = Some(archive);
                    moved.linked_and_packed = true;
                } else {
                    moved.library = parent_library;
                    moved.name = dst.uniquify(id.id_type, parent_library, &id.name);
                }
                let handle = moved.handle;
                dst.insert_sorted(moved);
                remap.insert(handle, Some(handle));
                report.num_merged_ids += 1;
            }
        }
    }

    // Remap collection members of moved IDs.
    for id in &mut dst.ids {
        if id.members.is_empty() {
            continue;
        }
        id.members = id
            .members
            .iter()
            .filter_map(|member| match remap.get(member) {
                Some(mapped) => *mapped,
                None => Some(*member),
            })
            .collect();
    }
    report
}

/// `//`-relative path from `abs` to the directory of `base_file`.
fn relative_path(abs: &str, base_file: &str) -> String {
    let base_dir = base_file.rsplit_once('/').map(|(d, _)| d).unwrap_or("");
    let abs_parts: Vec<&str> = abs.split('/').filter(|p| !p.is_empty()).collect();
    let base_parts: Vec<&str> = base_dir.split('/').filter(|p| !p.is_empty()).collect();
    let mut common = 0;
    while common < abs_parts.len()
        && common < base_parts.len()
        && abs_parts[common] == base_parts[common]
    {
        common += 1;
    }
    let mut out = String::from("//");
    for _ in common..base_parts.len() {
        out.push_str("../");
    }
    out.push_str(&abs_parts[common..].join("/"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DST_PATH: &str = "/tmp/dst/dst.blend";
    const SRC_PATH: &str = "/tmp/src/src.blend";
    const LIB_PATH: &str = "/tmp/lib/lib.blend";

    #[test]
    fn iterator_basics() {
        let empty = Main::new();
        assert!(empty.iter_all(false).is_empty());
        assert!(empty.iter_all(true).is_empty());

        let mut bmain = Main::new();
        let lib = bmain.id_new(IdType::Library, LIB_PATH);
        let coll = bmain.id_new(IdType::Collection, "Coll");
        let ob = bmain.id_new(IdType::Object, "Ob");
        let ob_linked = bmain.id_new_in_lib(IdType::Object, Some(lib), "Ob_linked");
        assert_eq!(bmain.count(IdType::Library), 1);
        assert_eq!(bmain.count(IdType::Collection), 1);
        assert_eq!(bmain.count(IdType::Object), 2);
        assert_eq!(bmain.iter_all(false), vec![coll, ob, ob_linked, lib]);
        assert_eq!(bmain.iter_all(true), vec![lib, ob, ob_linked, coll]);
        let mut reversed = bmain.iter_all(false);
        reversed.reverse();
        assert_eq!(reversed, vec![lib, ob_linked, ob, coll]);
    }

    #[test]
    fn merge_basics() {
        let mut dst = Main::new();
        dst.id_new(IdType::Collection, "Coll_dst");
        let mut src = Main::new();
        let coll_src = src.id_new(IdType::Collection, "Coll_src");
        let ob_src = src.id_new(IdType::Object, "Ob_src");
        src.collection_object_add(coll_src, ob_src);
        let report = main_merge(&mut dst, src, &[]);
        assert_eq!(dst.count(IdType::Collection), 2);
        assert_eq!(dst.count(IdType::Object), 1);
        assert_eq!(report.num_merged_ids, 2);
        assert_eq!(report.num_unknown_ids, 0);
        assert_eq!(report.num_remapped_ids, 0);
        assert_eq!(report.num_remapped_libraries, 0);

        // Same object again: remapped to the existing one.
        let mut src = Main::new();
        let coll_2 = src.id_new(IdType::Collection, "Coll_src_2");
        let ob_again = src.id_new(IdType::Object, "Ob_src");
        src.collection_object_add(coll_2, ob_again);
        let report = main_merge(&mut dst, src, &[]);
        assert_eq!(dst.count(IdType::Collection), 3);
        assert_eq!(dst.count(IdType::Object), 1);
        assert_eq!(report.num_merged_ids, 1);
        assert_eq!(report.num_remapped_ids, 1);
        assert_eq!(dst.get(coll_2).unwrap().members, vec![ob_src]);

        // Forced merge duplicates the object under a uniquified name.
        let mut src = Main::new();
        let coll_2b = src.id_new(IdType::Collection, "Coll_src_2");
        let ob_forced = src.id_new(IdType::Object, "Ob_src");
        src.collection_object_add(coll_2b, ob_forced);
        let report = main_merge(&mut dst, src, &[ob_forced]);
        assert_eq!(dst.count(IdType::Collection), 3);
        assert_eq!(dst.count(IdType::Object), 2);
        assert_eq!(report.num_merged_ids, 1);
        assert_eq!(report.num_remapped_ids, 1);
        assert_eq!(dst.get(ob_forced).unwrap().name, "Ob_src.001");
        assert_eq!(dst.get(coll_2).unwrap().members, vec![ob_src]);
    }

    #[test]
    fn merge_linked_data() {
        let mut dst = Main::new();
        dst.filepath = DST_PATH.to_string();
        dst.id_new(IdType::Collection, "Coll_dst");

        let mut src = Main::new();
        src.filepath = SRC_PATH.to_string();
        let coll_1 = src.id_new(IdType::Collection, "Coll_src");
        let lib_1 = src.id_new(IdType::Library, LIB_PATH);
        src.library_filepath_set(lib_1, LIB_PATH);
        let ob_1 = src.id_new_in_lib(IdType::Object, Some(lib_1), "Ob_src");
        src.collection_object_add(coll_1, ob_1);
        let report = main_merge(&mut dst, src, &[]);
        assert_eq!(dst.count(IdType::Collection), 2);
        assert_eq!(dst.count(IdType::Object), 1);
        assert_eq!(dst.count(IdType::Library), 1);
        assert_eq!(dst.of_type(IdType::Object)[0].handle, ob_1);
        assert_eq!(dst.of_type(IdType::Library)[0].handle, lib_1);
        assert_eq!(dst.get(ob_1).unwrap().library, Some(lib_1));
        assert_eq!(report.num_merged_ids, 3);
        assert_eq!(report.num_remapped_libraries, 0);

        // Same library path again: library skipped, objects relinked.
        let mut src = Main::new();
        src.filepath = SRC_PATH.to_string();
        let coll_2 = src.id_new(IdType::Collection, "Coll_src_2");
        let lib_2 = src.id_new(IdType::Library, LIB_PATH);
        src.library_filepath_set(lib_2, LIB_PATH);
        let ob_2 = src.id_new_in_lib(IdType::Object, Some(lib_2), "Ob_src_2");
        src.collection_object_add(coll_2, ob_2);
        let ob_2_2 = src.id_new_in_lib(IdType::Object, Some(lib_2), "Ob_src_2_2");
        src.collection_object_add(coll_2, ob_2_2);
        let report = main_merge(&mut dst, src, &[]);
        assert_eq!(dst.count(IdType::Collection), 3);
        assert_eq!(dst.count(IdType::Object), 3);
        assert_eq!(dst.count(IdType::Library), 1);
        assert_eq!(dst.of_type(IdType::Object)[0].handle, ob_1);
        assert_eq!(dst.of_type(IdType::Object)[2].handle, ob_2_2);
        for ob in [ob_1, ob_2, ob_2_2] {
            assert_eq!(dst.get(ob).unwrap().library, Some(lib_1));
        }
        assert_eq!(report.num_merged_ids, 3);
        assert_eq!(report.num_remapped_libraries, 1);

        // Relative library path: different library, path rebased.
        let mut src = Main::new();
        src.filepath = SRC_PATH.to_string();
        let coll_3 = src.id_new(IdType::Collection, "Coll_src_3");
        let lib_3 = src.id_new(IdType::Library, "//lib/lib.blend");
        src.library_filepath_set(lib_3, "//lib/lib.blend");
        assert_eq!(src.get(lib_3).unwrap().filepath_abs, "/tmp/src/lib/lib.blend");
        let ob_3 = src.id_new_in_lib(IdType::Object, Some(lib_3), "Ob_src");
        src.collection_object_add(coll_3, ob_3);
        let report = main_merge(&mut dst, src, &[]);
        assert_eq!(dst.count(IdType::Collection), 4);
        assert_eq!(dst.count(IdType::Object), 4);
        assert_eq!(dst.count(IdType::Library), 2);
        assert_eq!(dst.of_type(IdType::Object)[0].handle, ob_1);
        assert_eq!(dst.of_type(IdType::Object)[3].handle, ob_3);
        assert_eq!(dst.of_type(IdType::Library)[0].handle, lib_3);
        assert_eq!(dst.of_type(IdType::Library)[1].handle, lib_1);
        assert_eq!(dst.get(ob_3).unwrap().library, Some(lib_3));
        assert_ne!(dst.get(lib_3).unwrap().filepath, "//lib/lib.blend");
        assert_eq!(dst.get(lib_3).unwrap().filepath_abs, "/tmp/src/lib/lib.blend");
        assert_eq!(report.num_merged_ids, 3);
        assert_eq!(report.num_remapped_libraries, 0);

        // Library pointing at the destination file: linked IDs are
        // remapped (collection) or unknown (object), dst unchanged.
        let mut src = Main::new();
        src.filepath = SRC_PATH.to_string();
        let lib_4 = src.id_new(IdType::Library, DST_PATH);
        src.library_filepath_set(lib_4, DST_PATH);
        let coll_4 = src.id_new_in_lib(IdType::Collection, Some(lib_4), "Coll_src");
        let ob_4 = src.id_new_in_lib(IdType::Object, Some(lib_4), "Ob_src_4");
        src.collection_object_add(coll_4, ob_4);
        let report = main_merge(&mut dst, src, &[]);
        assert_eq!(dst.count(IdType::Collection), 4);
        assert_eq!(dst.count(IdType::Object), 4);
        assert_eq!(dst.count(IdType::Library), 2);
        assert_eq!(report.num_merged_ids, 0);
        assert_eq!(report.num_unknown_ids, 1);
        assert_eq!(report.num_remapped_ids, 1);
        assert_eq!(report.num_remapped_libraries, 1);
    }

    fn create_packed_object(
        main: &mut Main,
        owner_lib: u64,
        name: &str,
        deep_hash: u64,
    ) -> (u64, bool) {
        let ob = main.id_new_in_lib(IdType::Object, Some(owner_lib), name);
        main.get_mut(ob).unwrap().deep_hash = deep_hash;
        let (archive, is_new) = main.ensure_archive_library(owner_lib, IdType::Object, name);
        let object = main.get_mut(ob).unwrap();
        object.library = Some(archive);
        object.linked_and_packed = true;
        // Name re-uniquified within the archive scope (upstream removes
        // and re-registers it in the name map).
        object.name = name.to_string();
        (ob, is_new)
    }

    #[test]
    fn merge_link_lib_packed() {
        let mut src = Main::new();
        let lib_src = src.id_new(IdType::Library, LIB_PATH);
        src.library_filepath_set(lib_src, LIB_PATH);
        let ob_src_linked = src.id_new_in_lib(IdType::Object, Some(lib_src), "Ob_linked");
        let (_ob_src_packed, is_new) = create_packed_object(&mut src, lib_src, "Ob_packed", 1);
        assert!(is_new);
        let (ob_src_packed_same_name, is_new) =
            create_packed_object(&mut src, lib_src, "Ob_packed", 2);
        assert!(is_new);
        let (ob_src_packed_diff_name, is_new) =
            create_packed_object(&mut src, lib_src, "Ob_packed_second_name", 3);
        assert!(!is_new);

        let mut dst = Main::new();
        let lib_dst = dst.id_new(IdType::Library, LIB_PATH);
        dst.library_filepath_set(lib_dst, LIB_PATH);
        let (ob_dst_packed, is_new) = create_packed_object(&mut dst, lib_dst, "Ob_packed", 1);
        assert!(is_new);
        let (ob_dst_packed_same_name, is_new) =
            create_packed_object(&mut dst, lib_dst, "Ob_packed", 4);
        assert!(is_new);

        main_merge(&mut dst, src, &[]);

        let libraries = dst.of_type(IdType::Library);
        assert_eq!(libraries.len(), 4);
        assert!(!libraries[0].is_archive);
        assert_eq!(libraries[0].handle, lib_dst);
        for archive in &libraries[1..] {
            assert!(archive.is_archive);
            assert_eq!(archive.archive_parent, Some(lib_dst));
        }
        let objects = dst.of_type(IdType::Object);
        assert_eq!(objects.len(), 5);
        // Identical packed object discarded; order as upstream.
        assert_eq!(objects[0].handle, ob_dst_packed);
        assert!(objects[0].is_packed());
        assert_eq!(objects[1].handle, ob_src_packed_diff_name);
        assert_eq!(objects[1].library, objects[0].library);
        assert!(objects[1].is_packed());
        assert_eq!(objects[2].handle, ob_dst_packed_same_name);
        assert!(objects[2].is_packed());
        assert_eq!(objects[3].handle, ob_src_linked);
        assert_eq!(objects[3].library, Some(lib_dst));
        assert!(!objects[3].is_packed());
        assert_eq!(objects[4].handle, ob_src_packed_same_name);
        assert_eq!(objects[4].library, Some(libraries[3].handle));
        assert!(objects[4].is_packed());
    }
}
