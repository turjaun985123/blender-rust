// The `Library` ID type: runtime data, filepath handling, rebuilding the
// indirectly-linked library hierarchy, archive libraries and packing
// linked ID hierarchies into archive libraries.
//
// Self-contained model: libraries and IDs live in one indexed [`Main`];
// ID usages are explicit links. Blend-file IO, packed-file bytes, deep
// hashing and ID copying are represented by data fields / caller hooks.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/library.cc";
pub const ORIGINAL_LINES: usize = 861;
pub const STATUS: &str = "written-partial: blend write/read of Library and PackedFile, Main name-map, deep-hash computation, generic ID copying (incl. shape-key fake-embedded handling) and relink/invariant passes are modelled as fields/hooks; path absolutisation is lexical";

// Constants verified against DNA_ID.h, DNA_ID_enums.h, BKE_library.hh.
pub const LIBRARY_FLAG_IS_ARCHIVE: u16 = 1 << 0;
pub const LIBRARY_FLAG_IS_EXTERNAL: u16 = 1 << 1;
pub const LIBRARY_TAG_RESYNC_REQUIRED: u16 = 1 << 0;
pub const LIBRARY_ASSET_EDITABLE: u16 = 1 << 1;
pub const LIBRARY_ASSET_FILE_WRITABLE: u16 = 1 << 2;
pub const LIBRARY_IS_ASSET_EDIT_FILE: u16 = 1 << 3;
pub const ID_TAG_EXTERN: i32 = 1 << 0;
pub const ID_TAG_INDIRECT: i32 = 1 << 1;
pub const ID_TAG_EXTRAUSER: i32 = 1 << 4;
pub const ID_TAG_EXTRAUSER_SET: i32 = 1 << 5;
pub const ID_FLAG_LINKED_AND_PACKED: i32 = 1 << 15;
pub const FILE_MAX: usize = 1024;

pub const fn id_code(a: u8, b: u8) -> i16 {
    (a as i16) | ((b as i16) << 8)
}
pub const ID_LI: i16 = id_code(b'L', b'I');
pub const ID_KE: i16 = id_code(b'K', b'E');
pub const ID_SCE: i16 = id_code(b'S', b'C');

pub type IdIndex = usize;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedFile {
    pub data: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct LibraryRuntime {
    pub filepath_abs: String,
    pub parent: Option<IdIndex>,
    pub archived_libraries: Vec<Option<IdIndex>>,
    pub tag: u16,
    pub temp_index: i32,
    pub versionfile: i16,
    pub subversionfile: i16,
    pub is_filedata_owner: bool,
    pub has_filedata: bool,
    pub name_map_present: bool,
    pub unused_ids_on_undo: HashSet<IdIndex>,
}

#[derive(Clone, Debug)]
pub struct Library {
    pub name: String,
    pub filepath: String,
    pub flag: u16,
    pub undo_runtime_tag: u16,
    pub archive_parent_library: Option<IdIndex>,
    pub packedfile: Option<PackedFile>,
    pub runtime: Option<LibraryRuntime>,
    pub users: i32,
    pub tag: i32,
}

impl Library {
    pub fn new(name: &str) -> Self {
        let mut lib = Self {
            name: name.to_string(),
            filepath: String::new(),
            flag: 0,
            undo_runtime_tag: 0,
            archive_parent_library: None,
            packedfile: None,
            runtime: None,
            users: 0,
            tag: 0,
        };
        library_init_data(&mut lib);
        lib
    }
    pub fn is_archive(&self) -> bool {
        self.flag & LIBRARY_FLAG_IS_ARCHIVE != 0
    }
    pub fn runtime(&self) -> &LibraryRuntime {
        self.runtime.as_ref().expect("library runtime not initialised")
    }
    pub fn runtime_mut(&mut self) -> &mut LibraryRuntime {
        self.runtime.as_mut().expect("library runtime not initialised")
    }
}

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
    pub code: i16,
    pub lib: Option<IdIndex>,
    pub flag: i32,
    pub tag: i32,
    pub users: i32,
    pub newid: Option<IdIndex>,
    pub deep_hash: [u8; 16],
    /// IDs this ID references (foreach_id targets, loopbacks excluded by
    /// the caller or flagged in `loopback_links`).
    pub links: Vec<IdIndex>,
    pub loopback_links: HashSet<IdIndex>,
    pub embedded_links: HashSet<IdIndex>,
}

impl Id {
    pub fn new(code: i16, name: &str) -> Self {
        Self {
            name: name.to_string(),
            code,
            lib: None,
            flag: 0,
            tag: 0,
            users: 0,
            newid: None,
            deep_hash: [0; 16],
            links: Vec::new(),
            loopback_links: HashSet::new(),
            embedded_links: HashSet::new(),
        }
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_packed(&self) -> bool {
        self.is_linked() && self.flag & ID_FLAG_LINKED_AND_PACKED != 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub libraries: Vec<Library>,
    pub ids: Vec<Id>,
    pub blendfile_path: String,
    pub versionfile: i16,
    pub subversionfile: i16,
}

impl Main {
    pub fn add_library(&mut self, lib: Library) -> IdIndex {
        self.libraries.push(lib);
        self.libraries.len() - 1
    }
    pub fn add_id(&mut self, id: Id) -> IdIndex {
        self.ids.push(id);
        self.ids.len() - 1
    }
}

// ------------------------------------------------------- IDType hooks -----

pub fn library_init_data(lib: &mut Library) {
    lib.runtime = Some(LibraryRuntime::default());
}

pub fn library_runtime_reset(lib: &mut Library) {
    if let Some(runtime) = &mut lib.runtime {
        runtime.name_map_present = false;
    }
}

pub fn library_free_data(lib: &mut Library) {
    library_runtime_reset(lib);
    lib.runtime = None;
    lib.packedfile = None;
}

/// Copy a library: packed file duplicated, only a subset of runtime data
/// carried over. Libraries are always local IDs.
pub fn library_copy_data(src: &Library) -> Library {
    let mut dst = Library {
        name: src.name.clone(),
        filepath: src.filepath.clone(),
        flag: src.flag,
        undo_runtime_tag: 0,
        archive_parent_library: src.archive_parent_library,
        packedfile: src.packedfile.clone(),
        runtime: Some(LibraryRuntime::default()),
        users: 0,
        tag: src.tag,
    };
    let (abs, parent, tag, version, subversion) = {
        let r = src.runtime();
        (r.filepath_abs.clone(), r.parent, r.tag, r.versionfile, r.subversionfile)
    };
    let runtime = dst.runtime_mut();
    runtime.filepath_abs = abs;
    runtime.parent = parent;
    runtime.tag = tag;
    runtime.versionfile = version;
    runtime.subversionfile = subversion;
    dst
}

/// ID pointers a Library reports to foreach_id: runtime parent (never
/// self, ignored by read/write), archive parent (never null for archives),
/// and archived libraries as internal loopbacks when requested.
pub fn library_foreach_id(
    main: &Main,
    lib: IdIndex,
    do_internal_runtime: bool,
) -> Vec<(Option<IdIndex>, u32)> {
    const NEVER_SELF: u32 = 1 << 1;
    const NEVER_NULL: u32 = 1 << 0;
    const LOOPBACK: u32 = 1 << 6;
    const INTERNAL: u32 = 1 << 9;
    const READFILE_IGNORE: u32 = 1 << 10;
    const WRITEFILE_IGNORE: u32 = 1 << 11;
    let library = &main.libraries[lib];
    let mut out = vec![(
        library.runtime().parent,
        NEVER_SELF | READFILE_IGNORE | WRITEFILE_IGNORE,
    )];
    if library.is_archive() {
        if library.archive_parent_library.is_some() {
            out.push((library.archive_parent_library, NEVER_SELF | NEVER_NULL));
        }
        debug_assert!(library.runtime().archived_libraries.is_empty());
    } else {
        debug_assert!(library.archive_parent_library.is_none());
        out.push((library.archive_parent_library, NEVER_SELF));
    }
    if do_internal_runtime {
        for archived in &library.runtime().archived_libraries {
            out.push((*archived, NEVER_SELF | INTERNAL | LOOPBACK));
        }
    }
    out
}

/// Path slots to visit: packed libraries are skipped entirely.
pub fn library_foreach_path(main: &Main, lib: IdIndex) -> Option<String> {
    let library = &main.libraries[lib];
    if library.packedfile.is_some() {
        None
    } else {
        Some(library.filepath.clone())
    }
}

/// Prepare for blend write: stash runtime tag for undo, drop runtime.
pub fn library_blend_write_prepare(lib: &mut Library, is_undo: bool) {
    lib.undo_runtime_tag = if is_undo { lib.runtime().tag } else { 0 };
    lib.runtime = None;
}

pub fn library_blend_read_data(lib: &mut Library, is_undo: bool) {
    lib.runtime = Some(LibraryRuntime::default());
    if is_undo {
        lib.runtime_mut().tag = lib.undo_runtime_tag;
        lib.undo_runtime_tag = 0;
    }
}

pub fn library_blend_read_after_liblink(main: &mut Main, lib: IdIndex) {
    let parent = if main.libraries[lib].is_archive() {
        main.libraries[lib].archive_parent_library
    } else {
        None
    };
    if let Some(parent) = parent {
        main.libraries[parent].runtime_mut().archived_libraries.push(Some(lib));
    }
}

// ------------------------------------------------------------- filepath ---

fn truncate_path(path: &str) -> String {
    path.chars().take(FILE_MAX - 1).collect()
}

fn path_is_rel(path: &str) -> bool {
    path.starts_with("//")
}

/// Lexical absolutisation of a `//`-relative blend path against the
/// current blend file's directory.
fn path_abs(path: &str, blendfile_path: &str) -> String {
    if !path_is_rel(path) {
        return path.to_string();
    }
    let rel = &path[2..];
    let dir = match blendfile_path.rfind('/') {
        Some(i) => &blendfile_path[..i + 1],
        None => "",
    };
    let mut parts: Vec<&str> = Vec::new();
    let combined = format!("{dir}{rel}");
    for part in combined.split('/') {
        match part {
            "" | "." => {
                if parts.is_empty() && dir.starts_with('/') {
                    parts.push("");
                }
            }
            ".." => {
                if parts.len() > 1 {
                    parts.pop();
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if dir.starts_with('/') && !joined.starts_with('/') {
        format!("/{joined}")
    } else {
        joined
    }
}

/// Set filepath and keep the runtime absolute copy in sync. Relative
/// paths are always resolved against the current main file, never a
/// parent library.
pub fn library_filepath_set(main: &mut Main, lib: IdIndex, filepath: &str) {
    let filepath = truncate_path(filepath);
    main.libraries[lib].filepath = filepath.clone();
    main.libraries[lib].runtime_mut().filepath_abs = filepath.clone();
    if path_is_rel(&filepath) {
        let blend = main.blendfile_path.clone();
        main.libraries[lib].runtime_mut().filepath_abs =
            truncate_path(&path_abs(&filepath, &blend));
    }
}

pub fn search_filepath_abs(main: &Main, filepath_abs: &str) -> Option<IdIndex> {
    main.libraries.iter().position(|lib| {
        !lib.is_archive() && lib.runtime().filepath_abs == filepath_abs
    })
}

// --------------------------------------------------- hierarchy rebuild ----

/// Reverse usage map: for each ID, which IDs reference it.
fn relations_from(main: &Main) -> HashMap<IdIndex, Vec<IdIndex>> {
    let mut map: HashMap<IdIndex, Vec<IdIndex>> = HashMap::new();
    for (from, id) in main.ids.iter().enumerate() {
        for &to in &id.links {
            if !id.loopback_links.contains(&to) {
                map.entry(to).or_default().push(from);
            }
        }
    }
    map
}

fn rebuild_best_parent_find(
    main: &mut Main,
    relations: &HashMap<IdIndex, Vec<IdIndex>>,
    directly_used: &mut HashSet<IdIndex>,
    in_hierarchy: &mut HashSet<IdIndex>,
    lib: IdIndex,
) {
    if in_hierarchy.contains(&lib) {
        return; // dependency loop between libraries
    }
    in_hierarchy.insert(lib);
    let mut best: Option<IdIndex> = None;
    let mut done = false;
    for id_index in 0..main.ids.len() {
        if done {
            break;
        }
        {
            let id = &main.ids[id_index];
            if !id.is_linked() || id.lib != Some(lib) || id.is_packed() {
                continue;
            }
        }
        let Some(from_ids) = relations.get(&id_index) else { continue };
        for &from in from_ids {
            let (from_linked, from_packed, from_lib) = {
                let from_id = &main.ids[from];
                (from_id.is_linked(), from_id.is_packed(), from_id.lib)
            };
            if !from_linked || from_packed {
                continue;
            }
            let Some(from_lib) = from_lib else { continue };
            if from_lib == lib {
                continue;
            }
            if directly_used.contains(&from_lib) {
                best = Some(from_lib);
                done = true;
                break;
            }
            if main.libraries[from_lib].runtime().parent.is_none()
                && !directly_used.contains(&from_lib)
            {
                rebuild_best_parent_find(main, relations, directly_used, in_hierarchy, from_lib);
            }
            let from_index = main.libraries[from_lib].runtime().temp_index;
            let better = match best {
                None => true,
                Some(b) => main.libraries[b].runtime().temp_index > from_index,
            };
            if better {
                best = Some(from_lib);
                if from_index == 0 {
                    if !directly_used.contains(&from_lib) {
                        // Archipelago of unused indirect libraries.
                        main.libraries[from_lib].runtime_mut().temp_index = 1;
                    }
                    done = true;
                    break;
                }
            }
        }
    }
    match best {
        Some(parent) => {
            let parent_index = main.libraries[parent].runtime().temp_index;
            let runtime = main.libraries[lib].runtime_mut();
            runtime.parent = Some(parent);
            runtime.temp_index = parent_index + 1;
        }
        None => {
            let runtime = main.libraries[lib].runtime_mut();
            runtime.parent = None;
            runtime.temp_index = 0;
            directly_used.insert(lib);
        }
    }
    in_hierarchy.remove(&lib);
}

/// Rebuild parent pointers / hierarchy depths of all libraries.
pub fn library_main_rebuild_hierarchy(main: &mut Main) {
    let relations = relations_from(main);
    for lib in &mut main.libraries {
        if lib.is_archive() {
            let parent = lib.archive_parent_library;
            lib.runtime_mut().parent = parent;
            lib.runtime_mut().temp_index = 1;
        } else {
            lib.runtime_mut().temp_index = 0;
        }
    }
    // Directly used: some linked ID of the library is used by local data.
    let mut directly_used: HashSet<IdIndex> = HashSet::new();
    for (i, id) in main.ids.iter().enumerate() {
        if !id.is_linked() || id.is_packed() {
            continue;
        }
        let lib = id.lib.unwrap();
        if directly_used.contains(&lib) {
            continue;
        }
        if let Some(from_ids) = relations.get(&i) {
            if from_ids.iter().any(|&f| !main.ids[f].is_linked()) {
                directly_used.insert(lib);
                main.libraries[lib].runtime_mut().parent = None;
            }
        }
    }
    // Known parents: compute depths, guarding against parent loops.
    for lib in 0..main.libraries.len() {
        if directly_used.contains(&lib)
            || main.libraries[lib].runtime().parent.is_none()
            || main.libraries[lib].runtime().temp_index > 0
        {
            continue;
        }
        let mut chain: Vec<IdIndex> = Vec::new();
        let mut cursor = Some(lib);
        while let Some(cur) = cursor {
            if main.libraries[cur].runtime().temp_index != 0 || chain.contains(&cur) {
                break;
            }
            chain.push(cur);
            cursor = main.libraries[cur].runtime().parent;
        }
        let ancestor = *chain.last().unwrap();
        let mut depth = main.libraries[ancestor]
            .runtime()
            .parent
            .map(|p| main.libraries[p].runtime().temp_index)
            .unwrap_or(0)
            + chain.len() as i32
            - 1;
        for &entry in &chain {
            main.libraries[entry].runtime_mut().temp_index = depth;
            depth -= 1;
        }
    }
    // Indirect libraries without a parent: find the best one.
    for lib in 0..main.libraries.len() {
        if directly_used.contains(&lib) || main.libraries[lib].runtime().parent.is_some() {
            continue;
        }
        debug_assert!(!main.libraries[lib].is_archive());
        let mut in_hierarchy = HashSet::new();
        rebuild_best_parent_find(main, &relations, &mut directly_used, &mut in_hierarchy, lib);
        debug_assert!(in_hierarchy.is_empty());
    }
}

// ------------------------------------------------------ archive libs ------

fn id_us_ensure_real_lib(lib: &mut Library) {
    if lib.tag & ID_TAG_EXTRAUSER_SET == 0 {
        lib.tag |= ID_TAG_EXTRAUSER | ID_TAG_EXTRAUSER_SET;
        lib.users += 1;
    }
}

const ARCHIVE_COPY_TAG: u16 =
    LIBRARY_TAG_RESYNC_REQUIRED | LIBRARY_ASSET_EDITABLE | LIBRARY_IS_ASSET_EDIT_FILE;

fn add_archive_library(main: &mut Main, reference: IdIndex, external: bool) -> IdIndex {
    let (name, filepath, flag, parent, tag) = {
        let r = &main.libraries[reference];
        (
            r.name.clone(),
            r.filepath.clone(),
            r.flag,
            r.runtime().parent,
            r.runtime().tag,
        )
    };
    let mut archive = Library::new(&name);
    id_us_ensure_real_lib(&mut archive);
    archive.archive_parent_library = Some(reference);
    archive.flag = if external {
        (flag & !(LIBRARY_FLAG_IS_ARCHIVE | LIBRARY_FLAG_IS_EXTERNAL))
            | LIBRARY_FLAG_IS_ARCHIVE
            | LIBRARY_FLAG_IS_EXTERNAL
    } else {
        (flag & !LIBRARY_FLAG_IS_ARCHIVE) | LIBRARY_FLAG_IS_ARCHIVE
    };
    archive.runtime_mut().parent = parent;
    archive.runtime_mut().tag = tag & ARCHIVE_COPY_TAG;
    if !external {
        archive.runtime_mut().versionfile = main.versionfile;
        archive.runtime_mut().subversionfile = main.subversionfile;
    }
    let index = main.add_library(archive);
    library_filepath_set(main, index, &filepath);
    main.libraries[reference]
        .runtime_mut()
        .archived_libraries
        .push(Some(index));
    index
}

/// Find an archive library of `reference` without a same type+name ID,
/// creating one if needed. Returns `(archive, is_new)`.
pub fn ensure_archive_library(
    main: &mut Main,
    id: IdIndex,
    reference: IdIndex,
) -> (IdIndex, bool) {
    debug_assert!(main.ids[id].is_linked());
    debug_assert!(!main.libraries[reference].is_archive());
    let (code, name) = (main.ids[id].code, main.ids[id].name.clone());
    let archived: Vec<IdIndex> = main.libraries[reference]
        .runtime()
        .archived_libraries
        .iter()
        .flatten()
        .copied()
        .collect();
    for archive in archived {
        debug_assert!(main.libraries[archive].is_archive());
        debug_assert_eq!(main.libraries[archive].archive_parent_library, Some(reference));
        let clash = main
            .ids
            .iter()
            .any(|other| other.lib == Some(archive) && other.code == code && other.name == name);
        if !clash {
            return (archive, false);
        }
    }
    (add_archive_library(main, reference, false), true)
}

pub fn create_external_archive_library(main: &mut Main, external: IdIndex) -> IdIndex {
    debug_assert!(main.libraries[external].flag & LIBRARY_FLAG_IS_EXTERNAL != 0);
    add_archive_library(main, external, true)
}

/// Compact archived-library lists, dropping null (deleted) entries.
pub fn main_cleanup_parent_archives(main: &mut Main) {
    for lib in &mut main.libraries {
        if lib.is_archive() {
            debug_assert!(lib.runtime().archived_libraries.is_empty());
        } else {
            lib.runtime_mut().archived_libraries.retain(|entry| entry.is_some());
        }
    }
}

// ------------------------------------------------------------ packing -----

pub struct PackReport {
    /// Linked IDs that were packed (sources, not the packed copies).
    pub packed_sources: HashSet<IdIndex>,
    pub errors: Vec<String>,
}

fn pack_one(
    main: &mut Main,
    linked: IdIndex,
    already_packed: &mut HashMap<[u8; 16], IdIndex>,
    report: &mut PackReport,
) {
    let hash = main.ids[linked].deep_hash;
    if let Some(&packed) = already_packed.get(&hash) {
        debug_assert!(main.ids[packed].is_packed());
        main.ids[linked].newid = Some(packed);
        return;
    }
    let reference = main.ids[linked].lib.expect("packed ID must be linked");
    let (archive, _is_new) = ensure_archive_library(main, linked, reference);
    let mut copy = main.ids[linked].clone();
    copy.lib = Some(archive);
    copy.flag |= ID_FLAG_LINKED_AND_PACKED;
    copy.newid = None;
    copy.users = 0;
    if copy.code == ID_SCE {
        copy.users = 1;
        copy.tag |= ID_TAG_EXTRAUSER | ID_TAG_EXTRAUSER_SET;
    }
    // Links are retargeted to packed copies by the caller pass below.
    let packed = main.add_id(copy);
    main.ids[linked].newid = Some(packed);
    already_packed.insert(hash, packed);
    report.packed_sources.insert(linked);
}

/// Pack a linked ID and every linked ID it recursively uses. Packed
/// copies land in archive libraries; each source's `newid` points at its
/// packed copy, and packed copies link to each other's copies.
pub fn pack_linked_id_hierarchy(main: &mut Main, root: IdIndex) -> PackReport {
    debug_assert!(main.ids[root].is_linked() && !main.ids[root].is_packed());
    let mut report = PackReport { packed_sources: HashSet::new(), errors: Vec::new() };
    // Collect the hierarchy (skipping loopbacks, embedded, shape keys and
    // already-packed IDs), like the recursive foreach walk upstream.
    let mut to_pack: Vec<IdIndex> = vec![root];
    let mut seen: HashSet<IdIndex> = HashSet::from([root]);
    let mut cursor = 0;
    while cursor < to_pack.len() {
        let current = to_pack[cursor];
        cursor += 1;
        let links = main.ids[current].links.clone();
        for target in links {
            if main.ids[current].loopback_links.contains(&target)
                || main.ids[current].embedded_links.contains(&target)
            {
                continue;
            }
            let target_id = &main.ids[target];
            if !target_id.is_linked() {
                report.errors.push(format!(
                    "linked ID {} references local ID {}",
                    main.ids[current].name, target_id.name
                ));
                continue;
            }
            if target_id.is_packed() {
                let archive_parent = target_id
                    .lib
                    .and_then(|l| main.libraries[l].archive_parent_library);
                if archive_parent == main.ids[current].lib {
                    report.errors.push(
                        "non-packed ID references packed ID from same library".to_string(),
                    );
                }
                continue;
            }
            if target_id.code == ID_KE {
                continue;
            }
            if seen.insert(target) {
                to_pack.push(target);
            }
        }
    }
    let mut already_packed: HashMap<[u8; 16], IdIndex> = main
        .ids
        .iter()
        .enumerate()
        .filter(|(_, id)| id.is_packed())
        .map(|(i, id)| (id.deep_hash, i))
        .collect();
    for linked in to_pack {
        if main.ids[linked].is_packed() {
            report.errors.push(format!("trying to pack already packed ID {}", main.ids[linked].name));
            continue;
        }
        pack_one(main, linked, &mut already_packed, &mut report);
    }
    // Relink packed copies to packed copies where a mapping exists.
    let packed_indices: Vec<IdIndex> =
        report.packed_sources.iter().filter_map(|&s| main.ids[s].newid).collect();
    for packed in packed_indices {
        for link_index in 0..main.ids[packed].links.len() {
            let link = main.ids[packed].links[link_index];
            if let Some(newid) = main.ids[link].newid {
                main.ids[packed].links[link_index] = newid;
            }
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filepath_set_resolves_relative_against_main() {
        let mut main = Main { blendfile_path: "/home/user/project/main.blend".into(), ..Default::default() };
        let lib = main.add_library(Library::new("Lib"));
        library_filepath_set(&mut main, lib, "//assets/../lib.blend");
        assert_eq!(main.libraries[lib].filepath, "//assets/../lib.blend");
        assert_eq!(main.libraries[lib].runtime().filepath_abs, "/home/user/project/lib.blend");
        assert_eq!(search_filepath_abs(&main, "/home/user/project/lib.blend"), Some(lib));
    }

    #[test]
    fn copy_carries_subset_of_runtime() {
        let mut lib = Library::new("Lib");
        lib.packedfile = Some(PackedFile { data: vec![1, 2, 3] });
        lib.runtime_mut().filepath_abs = "/x/lib.blend".into();
        lib.runtime_mut().tag = LIBRARY_ASSET_FILE_WRITABLE;
        lib.runtime_mut().temp_index = 7;
        let copy = library_copy_data(&lib);
        assert_eq!(copy.packedfile.as_ref().unwrap().data, vec![1, 2, 3]);
        assert_eq!(copy.runtime().filepath_abs, "/x/lib.blend");
        assert_eq!(copy.runtime().temp_index, 0);
    }

    #[test]
    fn blend_write_read_undo_tag_roundtrip() {
        let mut lib = Library::new("Lib");
        lib.runtime_mut().tag = LIBRARY_TAG_RESYNC_REQUIRED;
        library_blend_write_prepare(&mut lib, true);
        assert!(lib.runtime.is_none());
        library_blend_read_data(&mut lib, true);
        assert_eq!(lib.runtime().tag, LIBRARY_TAG_RESYNC_REQUIRED);
        assert_eq!(lib.undo_runtime_tag, 0);
    }

    fn linked_id(main: &mut Main, lib: IdIndex, name: &str, links: Vec<IdIndex>) -> IdIndex {
        let mut id = Id::new(id_code(b'M', b'E'), name);
        id.lib = Some(lib);
        id.links = links;
        main.add_id(id)
    }

    #[test]
    fn rebuild_hierarchy_finds_indirect_parent() {
        let mut main = Main::default();
        let direct = main.add_library(Library::new("Direct"));
        let indirect = main.add_library(Library::new("Indirect"));
        let deep = main.add_library(Library::new("Deep"));
        let deep_id = linked_id(&mut main, deep, "DeepMesh", vec![]);
        let indirect_id = linked_id(&mut main, indirect, "IndirectMesh", vec![deep_id]);
        let direct_id = linked_id(&mut main, direct, "DirectMesh", vec![indirect_id]);
        let mut object = Id::new(id_code(b'O', b'B'), "Object");
        object.links = vec![direct_id];
        main.add_id(object);
        library_main_rebuild_hierarchy(&mut main);
        assert_eq!(main.libraries[direct].runtime().parent, None);
        assert_eq!(main.libraries[direct].runtime().temp_index, 0);
        assert_eq!(main.libraries[indirect].runtime().parent, Some(direct));
        assert_eq!(main.libraries[indirect].runtime().temp_index, 1);
        assert_eq!(main.libraries[deep].runtime().parent, Some(indirect));
        assert_eq!(main.libraries[deep].runtime().temp_index, 2);
    }

    #[test]
    fn archive_library_creation_and_reuse() {
        let mut main = Main { versionfile: 405, subversionfile: 1, ..Default::default() };
        let mut reference = Library::new("Lib");
        reference.runtime_mut().tag =
            LIBRARY_ASSET_FILE_WRITABLE | LIBRARY_TAG_RESYNC_REQUIRED;
        let reference = main.add_library(reference);
        library_filepath_set(&mut main, reference, "/x/lib.blend");
        let mesh = linked_id(&mut main, reference, "Mesh", vec![]);
        let (archive, is_new) = ensure_archive_library(&mut main, mesh, reference);
        assert!(is_new);
        assert!(main.libraries[archive].is_archive());
        assert_eq!(main.libraries[archive].archive_parent_library, Some(reference));
        // Writable tag must not be copied to archives.
        assert_eq!(main.libraries[archive].runtime().tag, LIBRARY_TAG_RESYNC_REQUIRED);
        assert_eq!(main.libraries[archive].runtime().versionfile, 405);
        // Same ID again: archive now contains a Mesh, so a second archive
        // is needed only after the first actually holds one.
        let mut packed = Id::new(id_code(b'M', b'E'), "Mesh");
        packed.lib = Some(archive);
        packed.flag |= ID_FLAG_LINKED_AND_PACKED;
        main.add_id(packed);
        let (archive2, is_new2) = ensure_archive_library(&mut main, mesh, reference);
        assert!(is_new2 && archive2 != archive);
        main_cleanup_parent_archives(&mut main);
        assert_eq!(main.libraries[reference].runtime().archived_libraries.len(), 2);
    }

    #[test]
    fn pack_hierarchy_dedupes_by_deep_hash() {
        let mut main = Main::default();
        let lib = main.add_library(Library::new("Lib"));
        let mut child = Id::new(id_code(b'M', b'A'), "Material");
        child.lib = Some(lib);
        child.deep_hash = [9; 16];
        let child = main.add_id(child);
        let mut root = Id::new(id_code(b'O', b'B'), "Object");
        root.lib = Some(lib);
        root.deep_hash = [7; 16];
        root.links = vec![child];
        let root = main.add_id(root);
        let report = pack_linked_id_hierarchy(&mut main, root);
        assert_eq!(report.packed_sources.len(), 2);
        let packed_root = main.ids[root].newid.unwrap();
        let packed_child = main.ids[child].newid.unwrap();
        assert!(main.ids[packed_root].is_packed());
        assert_eq!(main.ids[packed_root].links, vec![packed_child]);
        // Packing again reuses the same packed copies.
        let report2 = pack_linked_id_hierarchy(&mut main, root);
        assert!(report2.packed_sources.is_empty());
        assert_eq!(main.ids[root].newid, Some(packed_root));
    }
}
