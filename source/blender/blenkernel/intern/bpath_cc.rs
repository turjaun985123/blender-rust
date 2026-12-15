//! Rust mirror of upstream `bpath.cc` (commit 7d892b4e): generic file-path
//! traversal over data-blocks and the operations built on it (missing-file
//! check/find, relative rebase, relative/absolute conversion, path
//! backup/restore).
//!
//! Self-contained model: a `Main` is a list of `Id`s, each owning the paths
//! its ID-type `foreach_path` would visit. Omitted (named): per-ID-type
//! path enumeration in DNA, depsgraph tagging of modified IDs, packed-file
//! and token/UDIM expansion handling behind the flags (flags are carried
//! and honoured where this file itself checks them).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/bpath.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 810;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: DNA per-ID-type path enumeration and depsgraph tagging omitted";

use std::path::{Path, PathBuf};

/// `eBPathForeachFlag`.
pub mod flag {
    pub const ABSOLUTE: u32 = 1 << 0;
    pub const SKIP_LINKED: u32 = 1 << 1;
    pub const SKIP_PACKED: u32 = 1 << 2;
    pub const RESOLVE_TOKEN: u32 = 1 << 3;
    pub const SKIP_WEAK_REFERENCES: u32 = 1 << 5;
    pub const SKIP_MULTIFILE: u32 = 1 << 8;
    pub const RELOAD_EDITED: u32 = 1 << 9;
    pub const EXPAND_TOKENS: u32 = 1 << 10;
    pub const EXPAND_SEQUENCES: u32 = 1 << 11;
    pub const EXPAND_CACHES: u32 = 1 << 12;
}

/// One path owned by a data-block, as visited by `foreach_path`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IdPath {
    pub path: String,
    /// Packed into the blend file (`SKIP_PACKED`).
    pub is_packed: bool,
    /// Read-only visit (expanded/token/cache paths cannot be edited).
    pub is_readonly: bool,
    /// Directory+file split paths are visited joined; kept for dirfile API.
    pub is_dirfile: bool,
}

/// A data-block (`ID`) reduced to what bpath traversal needs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    /// Two-letter type code plus name, e.g. `"IMtexture.png"`.
    pub name: String,
    pub type_name: String,
    /// Library filepath when linked, `None` for local data.
    pub library_filepath: Option<String>,
    /// Weak-reference library filepath, visited unless skipped by flag.
    pub library_weak_reference: Option<String>,
    pub paths: Vec<IdPath>,
    /// Set when traversal modified a path (upstream tags the depsgraph).
    pub is_path_modified: bool,
}

impl Id {
    pub fn is_linked(&self) -> bool {
        self.library_filepath.is_some()
    }
}

/// `Main` reduced to its data-blocks and blend-file path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Main {
    pub filepath: String,
    pub ids: Vec<Id>,
}

/// `BPathSummary`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPathSummary {
    pub count_total: i32,
    pub count_changed: i32,
    pub count_failed: i32,
}

/// Report sink (`ReportList`): (is_warning, message) pairs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportList {
    pub reports: Vec<(bool, String)>,
}

impl ReportList {
    pub fn warning(&mut self, message: String) {
        self.reports.push((true, message));
    }
    pub fn info(&mut self, message: String) {
        self.reports.push((false, message));
    }
    pub fn is_empty(&self) -> bool {
        self.reports.is_empty()
    }
}

/// `BKE_bpath_summary_report`.
pub fn bke_bpath_summary_report(summary: &BPathSummary, reports: &mut ReportList) {
    let message = format!(
        "Total files {} | Changed {} | Failed {}",
        summary.count_total, summary.count_changed, summary.count_failed
    );
    if summary.count_failed != 0 {
        reports.warning(message);
    } else {
        reports.info(message);
    }
}

/* ------------------------------------------------------------------ */
/* Path helpers (BLI_path_* equivalents for `//` blend-relative).      */

pub fn path_is_rel(path: &str) -> bool {
    path.starts_with("//")
}

/// Directory a `//` path is relative to: `base` itself when it names a
/// directory (trailing slash), otherwise the directory containing the
/// blend file `base`.
fn base_directory(base: &str) -> String {
    if base.ends_with('/') {
        base.trim_end_matches('/').to_owned()
    } else {
        match base.rfind('/') {
            Some(index) => base[..index].to_owned(),
            None => String::new(),
        }
    }
}

/// Make a `//`-relative path absolute against the blend-file path.
/// Returns false when it cannot be made absolute.
pub fn path_abs(path: &mut String, base: &str) -> bool {
    if !path_is_rel(path) {
        return true;
    }
    if base.is_empty() {
        return false;
    }
    let base_dir = base_directory(base);
    let joined = Path::new(&base_dir).join(&path[2..]);
    *path = normalize_path(&joined.to_string_lossy());
    true
}

/// Make an absolute path `//`-relative to the blend-file path. Leaves the
/// path unchanged (still absolute) when no relative form exists.
pub fn path_rel(path: &mut String, base: &str) {
    if path_is_rel(path) || base.is_empty() || !path.starts_with('/') {
        return;
    }
    let base_dir = base_directory(base);
    let base_parts: Vec<&str> = base_dir.split('/').filter(|p| !p.is_empty()).collect();
    let path_owned = normalize_path(path);
    let path_parts: Vec<&str> = path_owned.split('/').filter(|p| !p.is_empty()).collect();
    let mut common = 0;
    while common < base_parts.len()
        && common < path_parts.len()
        && base_parts[common] == path_parts[common]
    {
        common += 1;
    }
    let mut relative = String::from("//");
    for _ in common..base_parts.len() {
        relative.push_str("../");
    }
    relative.push_str(&path_parts[common..].join("/"));
    *path = relative;
}

/// Lexically resolve `.` and `..` components (`BLI_path_normalize`).
pub fn normalize_path(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") {
                    parts.pop();
                } else if !absolute {
                    parts.push("..");
                }
            }
            other => parts.push(other),
        }
    }
    let joined = parts.join("/");
    if absolute {
        format!("/{joined}")
    } else if joined.is_empty() {
        ".".to_owned()
    } else {
        joined
    }
}

pub fn path_basename(path: &str) -> &str {
    path.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(path)
}

/* ------------------------------------------------------------------ */
/* Traversal.                                                          */

/// Context passed to path callbacks (`BPathForeachPathData` minus user
/// data, which the closure captures).
#[derive(Clone, Debug, Default)]
pub struct BPathForeachPathData {
    pub flag: u32,
    pub absolute_base_path: Option<String>,
    /// Index of the owning ID in `Main::ids`, when known.
    pub owner_id: Option<usize>,
    pub is_path_modified: bool,
    pub is_expanded: bool,
    pub is_cache: bool,
    pub is_readonly: bool,
}

/// Callback signature: receives the context, a mutable destination path
/// (initialised to the current path) and the source path (made absolute
/// when the ABSOLUTE flag is set). Return true when `path_dst` changed.
pub type BPathCallback<'a> =
    &'a mut dyn FnMut(&mut BPathForeachPathData, &mut String, &str) -> bool;

/// `BKE_bpath_foreach_path_fixed_process`.
pub fn bke_bpath_foreach_path_fixed_process(
    data: &mut BPathForeachPathData,
    path: &mut String,
    callback: BPathCallback,
) -> bool {
    let mut path_src = path.clone();
    if let Some(base) = &data.absolute_base_path {
        let base = base.clone();
        path_abs(&mut path_src, &base);
    }
    let mut path_dst = path.clone();
    if callback(data, &mut path_dst, &path_src) {
        *path = path_dst;
        data.is_path_modified = true;
        return true;
    }
    false
}

/// `BKE_bpath_foreach_path_readonly_process`: edits are discarded.
pub fn bke_bpath_foreach_path_readonly_process(
    data: &mut BPathForeachPathData,
    path: &str,
    callback: BPathCallback,
) {
    let mut path_src = path.to_owned();
    if let Some(base) = &data.absolute_base_path {
        let base = base.clone();
        path_abs(&mut path_src, &base);
    }
    let mut path_dst = path_src.clone();
    data.is_readonly = true;
    let changed = callback(data, &mut path_dst, &path_src);
    data.is_readonly = false;
    debug_assert!(!changed, "Read-only path edited in bpath foreach");
}

/// `BKE_bpath_foreach_path_dirfile_fixed_process`.
pub fn bke_bpath_foreach_path_dirfile_fixed_process(
    data: &mut BPathForeachPathData,
    path_dir: &mut String,
    path_file: &mut String,
    callback: BPathCallback,
) -> bool {
    let joined = if path_dir.is_empty() || path_dir.ends_with('/') {
        format!("{path_dir}{path_file}")
    } else {
        format!("{path_dir}/{path_file}")
    };
    let mut path_src = joined.clone();
    if let Some(base) = &data.absolute_base_path {
        let base = base.clone();
        path_abs(&mut path_src, &base);
    }
    let mut path_dst = joined;
    if callback(data, &mut path_dst, &path_src) {
        match path_dst.rfind('/') {
            Some(index) => {
                *path_dir = path_dst[..=index].to_owned();
                *path_file = path_dst[index + 1..].to_owned();
            }
            None => {
                path_dir.clear();
                *path_file = path_dst;
            }
        }
        data.is_path_modified = true;
        return true;
    }
    false
}

/// `BKE_bpath_foreach_path_allocated_process` (heap-allocated path string).
pub fn bke_bpath_foreach_path_allocated_process(
    data: &mut BPathForeachPathData,
    path: &mut Option<String>,
    callback: BPathCallback,
) -> bool {
    let Some(current) = path.clone() else {
        return false;
    };
    let mut owned = current;
    let changed = bke_bpath_foreach_path_fixed_process(data, &mut owned, callback);
    if changed {
        *path = Some(owned);
    }
    changed
}

/// `BKE_bpath_foreach_path_id`.
pub fn bke_bpath_foreach_path_id(
    main: &mut Main,
    id_index: usize,
    data: &mut BPathForeachPathData,
    callback: BPathCallback,
) {
    let (is_linked, weak_reference, blend_path) = {
        let id = &main.ids[id_index];
        (
            id.is_linked(),
            id.library_weak_reference.clone(),
            if data.flag & flag::ABSOLUTE != 0 {
                Some(
                    id.library_filepath
                        .clone()
                        .unwrap_or_else(|| main.filepath.clone()),
                )
            } else {
                None
            },
        )
    };
    data.absolute_base_path = blend_path;
    data.owner_id = Some(id_index);
    data.is_path_modified = false;
    data.is_expanded = false;
    data.is_cache = false;
    data.is_readonly = false;

    if data.flag & flag::SKIP_LINKED != 0 && is_linked {
        return;
    }

    if let Some(weak) = weak_reference {
        if data.flag & flag::SKIP_WEAK_REFERENCES == 0 {
            let mut weak_path = weak;
            bke_bpath_foreach_path_fixed_process(data, &mut weak_path, callback);
            main.ids[id_index].library_weak_reference = Some(weak_path);
        }
    }

    let path_count = main.ids[id_index].paths.len();
    for path_index in 0..path_count {
        let (is_packed, is_readonly) = {
            let entry = &main.ids[id_index].paths[path_index];
            (entry.is_packed, entry.is_readonly)
        };
        if is_packed && data.flag & flag::SKIP_PACKED != 0 {
            continue;
        }
        if is_readonly {
            let path = main.ids[id_index].paths[path_index].path.clone();
            bke_bpath_foreach_path_readonly_process(data, &path, callback);
        } else {
            let mut path = main.ids[id_index].paths[path_index].path.clone();
            if bke_bpath_foreach_path_fixed_process(data, &mut path, callback) {
                main.ids[id_index].paths[path_index].path = path;
            }
        }
    }

    if data.is_path_modified {
        main.ids[id_index].is_path_modified = true;
    }
}

/// `BKE_bpath_foreach_path_main`.
pub fn bke_bpath_foreach_path_main(
    main: &mut Main,
    data: &mut BPathForeachPathData,
    callback: BPathCallback,
) {
    for id_index in 0..main.ids.len() {
        bke_bpath_foreach_path_id(main, id_index, data, callback);
    }
}

/// `BKE_bpath_sequence_filepaths_foreach`: invoke `callback` for every
/// existing file matching `<head><digits><tail>` in the same directory, or
/// once for the file itself when it is not a numbered sequence.
pub fn bke_bpath_sequence_filepaths_foreach(
    abs_filepath: &str,
    callback: &mut dyn FnMut(&str),
) {
    let path = Path::new(abs_filepath);
    let (Some(dir), Some(filename)) = (path.parent(), path.file_name()) else {
        return;
    };
    let filename = filename.to_string_lossy();
    let (head, digits_len, tail) = sequence_decode(&filename);
    if digits_len == 0 {
        if path.is_file() {
            callback(abs_filepath);
        }
        return;
    }
    let expected_len = head.len() + digits_len + tail.len();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut matches: Vec<PathBuf> = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.len() != expected_len
            || !name.starts_with(&head)
            || !name.ends_with(&tail)
            || !entry.path().is_file()
        {
            continue;
        }
        let digits = &name[head.len()..head.len() + digits_len];
        if digits.bytes().all(|b| b.is_ascii_digit()) {
            matches.push(entry.path());
        }
    }
    matches.sort();
    for found in matches {
        callback(&found.to_string_lossy());
    }
}

/// Split a filename into head / digit-run length / tail
/// (`BLI_path_sequence_decode`): the last digit run before the extension.
fn sequence_decode(filename: &str) -> (String, usize, String) {
    let bytes = filename.as_bytes();
    // Find the extension dot, if any.
    let stem_end = filename.rfind('.').unwrap_or(filename.len());
    let mut digits_start = stem_end;
    while digits_start > 0 && bytes[digits_start - 1].is_ascii_digit() {
        digits_start -= 1;
    }
    let digits_len = stem_end - digits_start;
    if digits_len == 0 {
        return (filename.to_owned(), 0, String::new());
    }
    (
        filename[..digits_start].to_owned(),
        digits_len,
        filename[stem_end..].to_owned(),
    )
}

/* ------------------------------------------------------------------ */
/* Check missing files.                                                */

/// `BKE_bpath_missing_files_check`.
pub fn bke_bpath_missing_files_check(main: &mut Main, reports: &mut ReportList) {
    // Snapshot owner descriptions so the callback can report them.
    let owners: Vec<(String, Option<String>)> = main
        .ids
        .iter()
        .map(|id| (id.name.clone(), id.library_filepath.clone()))
        .collect();
    let mut collected: Vec<String> = Vec::new();
    let mut data = BPathForeachPathData {
        flag: flag::ABSOLUTE
            | flag::SKIP_PACKED
            | flag::RESOLVE_TOKEN
            | flag::SKIP_WEAK_REFERENCES,
        ..Default::default()
    };
    bke_bpath_foreach_path_main(
        main,
        &mut data,
        &mut |data, _path_dst, path_src| {
            if !Path::new(path_src).exists() {
                let message = match data.owner_id.and_then(|i| owners.get(i)) {
                    Some((name, Some(library))) => format!(
                        "Path '{path_src}' not found, from linked data-block '{name}' \
                         (from library '{library}')"
                    ),
                    Some((name, None)) => format!(
                        "Path '{path_src}' not found, from local data-block '{name}'"
                    ),
                    None => format!(
                        "Path '{path_src}' not found (no known owner data-block)"
                    ),
                };
                collected.push(message);
            }
            false
        },
    );
    for message in collected {
        reports.warning(message);
    }
    if reports.is_empty() {
        reports.info("No missing files".to_owned());
    }
}

/* ------------------------------------------------------------------ */
/* Find missing files.                                                 */

const MAX_DIR_RECURSE: i32 = 16;
const FILESIZE_INVALID_DIRECTORY: i64 = -1;

/// Recursive search for `filename_src`, keeping the biggest match so
/// thumbnails are not picked by mistake. Returns whether a match was found;
/// `filesize` stays `FILESIZE_INVALID_DIRECTORY` when the search directory
/// could not be opened.
fn missing_files_find_recursive(
    search_directory: &Path,
    filename_src: &str,
    filepath_new: &mut String,
    filesize: &mut i64,
    recurse_depth: &mut i32,
) -> bool {
    let Ok(entries) = std::fs::read_dir(search_directory) else {
        return false;
    };
    if *filesize == FILESIZE_INVALID_DIRECTORY {
        *filesize = 0;
    }
    let mut found = false;
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if metadata.is_file() {
            if entry.file_name().to_string_lossy() == filename_src {
                let size = metadata.len() as i64;
                if size > 0 && size > *filesize {
                    *filesize = size;
                    *filepath_new = path.to_string_lossy().into_owned();
                    found = true;
                }
            }
        } else if metadata.is_dir() && *recurse_depth <= MAX_DIR_RECURSE {
            *recurse_depth += 1;
            found |= missing_files_find_recursive(
                &path,
                filename_src,
                filepath_new,
                filesize,
                recurse_depth,
            );
            *recurse_depth -= 1;
        }
    }
    found
}

/// `BKE_bpath_missing_files_find`.
pub fn bke_bpath_missing_files_find(
    main: &mut Main,
    searchpath: &str,
    reports: &mut ReportList,
    find_all: bool,
) -> BPathSummary {
    let basedir = main.filepath.clone();
    let searchdir = searchpath.to_owned();
    let mut summary = BPathSummary::default();
    let mut messages: Vec<String> = Vec::new();
    let mut data = BPathForeachPathData {
        flag: flag::ABSOLUTE
            | flag::RELOAD_EDITED
            | flag::RESOLVE_TOKEN
            | flag::SKIP_WEAK_REFERENCES,
        ..Default::default()
    };
    bke_bpath_foreach_path_main(
        main,
        &mut data,
        &mut |_data, path_dst, path_src| {
            if !find_all && Path::new(path_src).exists() {
                return false;
            }
            summary.count_total += 1;
            let mut filepath_new = String::new();
            let mut filesize = FILESIZE_INVALID_DIRECTORY;
            let mut recurse_depth = 0;
            let is_found = missing_files_find_recursive(
                Path::new(&searchdir),
                path_basename(path_src),
                &mut filepath_new,
                &mut filesize,
                &mut recurse_depth,
            );
            if filesize == FILESIZE_INVALID_DIRECTORY {
                messages.push(format!(
                    "Could not open the directory '{}'",
                    path_basename(&searchdir)
                ));
                summary.count_failed += 1;
                return false;
            }
            if !is_found {
                messages.push(format!(
                    "Could not find '{}' in '{}'",
                    path_basename(path_src),
                    searchdir
                ));
                summary.count_failed += 1;
                return false;
            }
            // Keep the path relative if the previous one was relative.
            if path_is_rel(path_dst) {
                path_rel(&mut filepath_new, &basedir);
            }
            *path_dst = filepath_new;
            summary.count_changed += 1;
            true
        },
    );
    for message in messages {
        reports.warning(message);
    }
    summary
}

/* ------------------------------------------------------------------ */
/* Rebase relative paths.                                              */

/// `BKE_bpath_relative_rebase`.
pub fn bke_bpath_relative_rebase(
    main: &mut Main,
    basedir_src: &str,
    basedir_dst: &str,
    reports: &mut ReportList,
) -> BPathSummary {
    debug_assert!(!basedir_src.is_empty() && !basedir_dst.is_empty());
    let src = basedir_src.to_owned();
    let dst = basedir_dst.to_owned();
    let mut summary = BPathSummary::default();
    let mut messages: Vec<String> = Vec::new();
    let mut data = BPathForeachPathData {
        flag: flag::SKIP_LINKED | flag::SKIP_MULTIFILE,
        ..Default::default()
    };
    bke_bpath_foreach_path_main(
        main,
        &mut data,
        &mut |_data, path_dst, path_src| {
            summary.count_total += 1;
            if !path_is_rel(path_src) {
                return false; // Absolute, leave as-is.
            }
            let mut filepath = path_src.to_owned();
            if !path_abs(&mut filepath, &src) {
                messages.push(format!("Path '{path_src}' cannot be made absolute"));
                summary.count_failed += 1;
                return false;
            }
            filepath = normalize_path(&filepath);
            // May fail; leaving it absolute is still valid then.
            path_rel(&mut filepath, &dst);
            *path_dst = filepath;
            summary.count_changed += 1;
            true
        },
    );
    for message in messages {
        reports.warning(message);
    }
    summary
}

/* ------------------------------------------------------------------ */
/* Make paths relative or absolute.                                    */

fn bpath_absolute_relative_convert(
    main: &mut Main,
    basedir: &str,
    reports: &mut ReportList,
    make_relative: bool,
) -> BPathSummary {
    let mut summary = BPathSummary::default();
    if basedir.is_empty() {
        return summary;
    }
    let basedir_owned = basedir.to_owned();
    let owners: Vec<(String, String)> = main
        .ids
        .iter()
        .map(|id| (id.type_name.clone(), id.name.clone()))
        .collect();
    let mut messages: Vec<String> = Vec::new();
    let mut data = BPathForeachPathData {
        flag: flag::SKIP_LINKED,
        ..Default::default()
    };
    bke_bpath_foreach_path_main(
        main,
        &mut data,
        &mut |data, path_dst, path_src| {
            summary.count_total += 1;
            if make_relative {
                if path_src.is_empty() || path_is_rel(path_src) {
                    return false;
                }
                let mut path_test = path_src.to_owned();
                path_rel(&mut path_test, &basedir_owned);
                if !path_is_rel(&path_test) {
                    let (type_name, id_name) = owner_names(&owners, data.owner_id);
                    messages.push(format!(
                        "Path '{path_src}' cannot be made relative for {type_name} '{id_name}'"
                    ));
                    summary.count_failed += 1;
                    return false;
                }
                *path_dst = path_test;
            } else {
                if !path_is_rel(path_src) {
                    return false; // Already absolute.
                }
                let mut path_test = path_src.to_owned();
                path_abs(&mut path_test, &basedir_owned);
                if path_is_rel(&path_test) {
                    let (type_name, id_name) = owner_names(&owners, data.owner_id);
                    messages.push(format!(
                        "Path '{path_src}' cannot be made absolute for {type_name} '{id_name}'"
                    ));
                    summary.count_failed += 1;
                    return false;
                }
                *path_dst = path_test;
            }
            summary.count_changed += 1;
            true
        },
    );
    for message in messages {
        reports.warning(message);
    }
    summary
}

fn owner_names(owners: &[(String, String)], owner_id: Option<usize>) -> (String, String) {
    match owner_id.and_then(|i| owners.get(i)) {
        // ID names carry a two-letter type prefix upstream.
        Some((type_name, name)) => (
            type_name.clone(),
            name.get(2..).unwrap_or(name).to_owned(),
        ),
        None => (String::new(), String::new()),
    }
}

/// `BKE_bpath_relative_convert`.
pub fn bke_bpath_relative_convert(
    main: &mut Main,
    basedir: &str,
    reports: &mut ReportList,
) -> BPathSummary {
    bpath_absolute_relative_convert(main, basedir, reports, true)
}

/// `BKE_bpath_absolute_convert`.
pub fn bke_bpath_absolute_convert(
    main: &mut Main,
    basedir: &str,
    reports: &mut ReportList,
) -> BPathSummary {
    bpath_absolute_relative_convert(main, basedir, reports, false)
}

/* ------------------------------------------------------------------ */
/* Backup / restore / free path list.                                  */

/// `PathStore` list handle: paths in traversal order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathStore {
    pub filepaths: Vec<String>,
}

impl PathStore {
    pub fn count(&self) -> usize {
        self.filepaths.len()
    }
    pub fn is_empty(&self) -> bool {
        self.filepaths.is_empty()
    }
}

/// `BKE_bpath_list_backup`.
pub fn bke_bpath_list_backup(main: &mut Main, flag: u32) -> PathStore {
    let mut store = PathStore::default();
    let mut data = BPathForeachPathData {
        flag,
        ..Default::default()
    };
    bke_bpath_foreach_path_main(main, &mut data, &mut |_data, _dst, path_src| {
        store.filepaths.push(path_src.to_owned());
        false
    });
    store
}

/// `BKE_bpath_list_restore`: consumes the stored paths in order; the number
/// of paths must not have changed since backup.
pub fn bke_bpath_list_restore(main: &mut Main, flag: u32, store: &mut PathStore) {
    let mut index = 0usize;
    let stored = std::mem::take(&mut store.filepaths);
    let mut data = BPathForeachPathData {
        flag,
        ..Default::default()
    };
    bke_bpath_foreach_path_main(main, &mut data, &mut |_data, path_dst, path_src| {
        debug_assert!(index < stored.len(), "path count changed since backup");
        let Some(filepath) = stored.get(index) else {
            return false;
        };
        index += 1;
        if path_src != filepath {
            *path_dst = filepath.clone();
            return true;
        }
        false
    });
    // Upstream frees each entry as it is consumed; the list ends empty.
    store.filepaths.clear();
}

/// `BKE_bpath_list_free`: the list should have been consumed by restore.
pub fn bke_bpath_list_free(store: PathStore) {
    debug_assert!(store.is_empty());
    drop(store);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn main_with_paths() -> Main {
        Main {
            filepath: "/blendfiles/bpath.blend".into(),
            ids: vec![
                Id {
                    name: "TXtext.txt".into(),
                    type_name: "Text".into(),
                    paths: vec![IdPath {
                        path: "//texts/text.txt".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
                Id {
                    name: "MCmovieclip.avi".into(),
                    type_name: "MovieClip".into(),
                    paths: vec![IdPath {
                        path: "/movieclips/movieclip.avi".into(),
                        ..Default::default()
                    }],
                    ..Default::default()
                },
            ],
        }
    }

    #[test]
    fn rebase_relative_only() {
        let mut main = main_with_paths();
        let mut reports = ReportList::default();
        let summary = bke_bpath_relative_rebase(
            &mut main,
            "/blendfiles/",
            "/blendfiles/rebase/",
            &mut reports,
        );
        assert_eq!(main.ids[0].paths[0].path, "//../texts/text.txt");
        assert_eq!(main.ids[1].paths[0].path, "/movieclips/movieclip.avi");
        assert_eq!(summary.count_changed, 1);
    }

    #[test]
    fn convert_relative_and_absolute() {
        let mut main = main_with_paths();
        let mut reports = ReportList::default();
        bke_bpath_relative_convert(&mut main, "/blendfiles/", &mut reports);
        assert_eq!(main.ids[0].paths[0].path, "//texts/text.txt");
        assert_eq!(main.ids[1].paths[0].path, "//../movieclips/movieclip.avi");

        let mut main = main_with_paths();
        bke_bpath_absolute_convert(&mut main, "/blendfiles/", &mut reports);
        assert_eq!(main.ids[0].paths[0].path, "/blendfiles/texts/text.txt");
        assert_eq!(main.ids[1].paths[0].path, "/movieclips/movieclip.avi");
    }

    #[test]
    fn backup_restore() {
        let mut main = main_with_paths();
        let mut store = bke_bpath_list_backup(&mut main, 0);
        assert_eq!(store.count(), 2);
        main.ids[0].paths[0].path = "/texts/text.txt".into();
        main.ids[1].paths[0].path = "//movieclips/movieclip.avi".into();
        bke_bpath_list_restore(&mut main, 0, &mut store);
        assert_eq!(main.ids[0].paths[0].path, "//texts/text.txt");
        assert_eq!(main.ids[1].paths[0].path, "/movieclips/movieclip.avi");
        assert_eq!(store.count(), 0);
        bke_bpath_list_free(store);
    }

    #[test]
    fn summary_report() {
        let mut reports = ReportList::default();
        bke_bpath_summary_report(
            &BPathSummary {
                count_total: 3,
                count_changed: 2,
                count_failed: 1,
            },
            &mut reports,
        );
        assert_eq!(reports.reports[0].1, "Total files 3 | Changed 2 | Failed 1");
        assert!(reports.reports[0].0);
    }
}
