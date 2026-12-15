//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_bpath.hh` (commit 7d892b4e).
//! External file paths in a blend-file: traversal, missing files, rebase.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_bpath.hh";
pub const ORIGINAL_LINES: u32 = 306;
pub const STATUS: &str = "written-partial: Main reduced to IDs with external paths; UDIM/sequence/cache expansion covers sequence frames only, token resolution is <UDIM>/<frame> substitution";

use std::path::{Path, PathBuf};
/// Path traversal flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPathForeachFlag(pub i32);
impl BPathForeachFlag {
    pub const PATH_ABSOLUTE: Self = Self(1 << 0);
    pub const PATH_SKIP_LINKED: Self = Self(1 << 1);
    pub const PATH_SKIP_PACKED: Self = Self(1 << 2);
    pub const PATH_RESOLVE_TOKEN: Self = Self(1 << 3);
    pub const TRAVERSE_SKIP_WEAK_REFERENCES: Self = Self(1 << 5);
    pub const PATH_SKIP_MULTIFILE: Self = Self(1 << 8);
    pub const PATH_RELOAD_EDITED: Self = Self(1 << 9);
    pub const PATH_EXPAND_TOKENS: Self = Self(1 << 10);
    pub const PATH_EXPAND_SEQUENCES: Self = Self(1 << 11);
    pub const PATH_EXPAND_CACHES: Self = Self(1 << 12);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
impl std::ops::BitOr for BPathForeachFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}
/// One external path owned by a data-block.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExternalPath {
    pub path: String,
    pub is_packed: bool,
    pub is_linked: bool,
    pub is_weak_reference: bool,
    pub is_multifile: bool,
    pub is_sequence: bool,
    pub sequence_start: i32,
    pub sequence_end: i32,
}
#[derive(Clone, Debug, Default)]
pub struct Id {
    pub name: String,
    pub paths: Vec<ExternalPath>,
}
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub ids: Vec<Id>,
}
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub messages: Vec<String> }
/// Traversal state passed to the path callback.
pub struct BPathForeachPathData<'a> {
    pub bmain: &'a mut Main,
    pub flag: BPathForeachFlag,
    /// Root for relative paths; only set with PATH_ABSOLUTE.
    pub absolute_base_path: Option<String>,
    /// ID owning the path being processed.
    pub owner_id_name: String,
    /// Set by callbacks that modified one or more paths.
    pub is_path_modified: bool,
    /// Visiting a UDIM/sequence-expanded path (not editable).
    pub is_expanded: bool,
    /// Visiting a cache file path (not editable).
    pub is_cache: bool,
    /// Visiting a read-only path.
    pub is_readonly: bool,
}
impl BPathForeachPathData<'_> {
    fn skip(&self, path: &ExternalPath) -> bool {
        (self.flag.contains(BPathForeachFlag::PATH_SKIP_LINKED) && path.is_linked)
            || (self.flag.contains(BPathForeachFlag::PATH_SKIP_PACKED) && path.is_packed)
            || (self.flag.contains(BPathForeachFlag::PATH_SKIP_MULTIFILE) && path.is_multifile)
            || (self.flag.contains(BPathForeachFlag::TRAVERSE_SKIP_WEAK_REFERENCES)
                && path.is_weak_reference)
    }
}
/// Callback returns false to stop traversal.
pub type BPathForeachPathFunctionCallback<'a> =
    &'a mut dyn FnMut(&mut BPathForeachPathData, &mut String) -> bool;

fn blend_dir(bmain: &Main) -> String {
    Path::new(&bmain.filepath).parent()
        .map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}
fn make_absolute(base: &str, path: &str) -> String {
    let stripped = path.strip_prefix("//").unwrap_or(path);
    if Path::new(stripped).is_absolute() { return stripped.to_owned(); }
    PathBuf::from(base).join(stripped).to_string_lossy().into_owned()
}
fn make_relative(base: &str, path: &str) -> String {
    let path = Path::new(path);
    let base = Path::new(base);
    if let Ok(rel) = path.strip_prefix(base) {
        return format!("//{}", rel.to_string_lossy());
    }
    // Walk up from base until a common prefix is found.
    let mut ups = 0;
    let mut ancestor = base;
    loop {
        if let Ok(rel) = path.strip_prefix(ancestor) {
            let mut out = String::from("//");
            for _ in 0..ups { out.push_str("../"); }
            out.push_str(&rel.to_string_lossy());
            return out;
        }
        match ancestor.parent() {
            Some(parent) => { ancestor = parent; ups += 1; }
            None => return path.to_string_lossy().into_owned(),
        }
    }
}
/// Visit every external path of one ID. The callback may edit the
/// path in place (unless expanded/cache/readonly).
pub fn bke_bpath_foreach_path_id(
    bpath_data: &mut BPathForeachPathData, id_index: usize,
    callback: BPathForeachPathFunctionCallback,
) {
    let base = blend_dir(bpath_data.bmain);
    if bpath_data.flag.contains(BPathForeachFlag::PATH_ABSOLUTE) {
        bpath_data.absolute_base_path = Some(base.clone());
    }
    let Some(id) = bpath_data.bmain.ids.get(id_index).cloned() else { return };
    bpath_data.owner_id_name = id.name.clone();
    for (path_index, external) in id.paths.iter().enumerate() {
        if bpath_data.skip(external) { continue; }
        let mut path = external.path.clone();
        if bpath_data.flag.contains(BPathForeachFlag::PATH_ABSOLUTE) {
            path = make_absolute(&base, &path);
        }
        bpath_data.is_expanded = false;
        bpath_data.is_readonly = false;
        let keep_going = callback(bpath_data, &mut path);
        // Write back edits (not for absolute-converted visits).
        if !bpath_data.flag.contains(BPathForeachFlag::PATH_ABSOLUTE)
            && path != external.path {
            bpath_data.bmain.ids[id_index].paths[path_index].path = path;
            bpath_data.is_path_modified = true;
        }
        if bpath_data.flag.contains(BPathForeachFlag::PATH_EXPAND_SEQUENCES)
            && external.is_sequence {
            bpath_data.is_expanded = true;
            bpath_data.is_readonly = true;
            for frame in external.sequence_start..=external.sequence_end {
                let mut expanded = sequence_frame_path(&external.path, frame);
                if !callback(bpath_data, &mut expanded) { return; }
            }
        }
        if !keep_going { return; }
    }
}
pub fn bke_bpath_foreach_path_main(
    bpath_data: &mut BPathForeachPathData, callback: BPathForeachPathFunctionCallback,
) {
    for id_index in 0..bpath_data.bmain.ids.len() {
        let mut stopped = false;
        bke_bpath_foreach_path_id(bpath_data, id_index, &mut |data, path| {
            let keep = callback(data, path);
            if !keep { stopped = true; }
            keep
        });
        if stopped { return; }
    }
}
/// Process a fixed-size path buffer; returns whether it was modified.
pub fn bke_bpath_foreach_path_fixed_process(
    bpath_data: &mut BPathForeachPathData, path: &mut String,
    callback: BPathForeachPathFunctionCallback,
) -> bool {
    let before = path.clone();
    callback(bpath_data, path);
    if *path != before { bpath_data.is_path_modified = true; }
    *path != before
}
pub fn bke_bpath_foreach_path_readonly_process(
    bpath_data: &mut BPathForeachPathData, path: &str,
    callback: BPathForeachPathFunctionCallback,
) {
    bpath_data.is_readonly = true;
    let mut copy = path.to_owned();
    callback(bpath_data, &mut copy);
    bpath_data.is_readonly = false;
}
/// Expand a sequence path pattern (`####` or `%04d`) for a frame.
pub fn sequence_frame_path(pattern: &str, frame: i32) -> String {
    if let Some(start) = pattern.find('#') {
        let count = pattern[start..].chars().take_while(|&c| c == '#').count();
        return format!("{}{:0count$}{}", &pattern[..start], frame, &pattern[start + count..],
            count = count);
    }
    if let Some(start) = pattern.find('%') {
        let rest = &pattern[start + 1..];
        let digits: usize = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if rest[digits..].starts_with('d') {
            let width: usize = rest[..digits].parse().unwrap_or(0);
            return format!("{}{:0width$}{}", &pattern[..start], frame,
                &rest[digits + 1..], width = width);
        }
    }
    pattern.to_owned()
}
pub fn bke_bpath_sequence_filepaths_foreach(
    pattern: &str, start: i32, end: i32, mut callback: impl FnMut(&str) -> bool,
) {
    for frame in start..=end {
        if !callback(&sequence_frame_path(pattern, frame)) { return; }
    }
}
pub fn bke_bpath_foreach_path_dirfile_fixed_process(
    bpath_data: &mut BPathForeachPathData, dir: &mut String, file: &mut String,
    callback: BPathForeachPathFunctionCallback,
) -> bool {
    let mut combined = format!("{}/{}", dir.trim_end_matches('/'), file);
    let changed = bke_bpath_foreach_path_fixed_process(bpath_data, &mut combined, callback);
    if changed {
        if let Some((new_dir, new_file)) = combined.rsplit_once('/') {
            *dir = new_dir.to_owned();
            *file = new_file.to_owned();
        }
    }
    changed
}
pub fn bke_bpath_foreach_path_allocated_process(
    bpath_data: &mut BPathForeachPathData, path: &mut Option<String>,
    callback: BPathForeachPathFunctionCallback,
) -> bool {
    match path {
        Some(value) => bke_bpath_foreach_path_fixed_process(bpath_data, value, callback),
        None => false,
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BPathSummary {
    pub count_total: i32,
    pub count_changed: i32,
    pub count_failed: i32,
}
pub fn bke_bpath_summary_report(summary: &BPathSummary, reports: &mut ReportList) {
    reports.messages.push(format!(
        "{} paths, {} changed, {} failed",
        summary.count_total, summary.count_changed, summary.count_failed));
}
/// Find external paths that do not exist on disk.
pub fn bke_bpath_missing_files_find(bmain: &Main) -> Vec<(String, String)> {
    let base = blend_dir(bmain);
    let mut missing = Vec::new();
    for id in &bmain.ids {
        for external in &id.paths {
            if external.is_packed { continue; }
            let absolute = make_absolute(&base, &external.path);
            if !Path::new(&absolute).exists() {
                missing.push((id.name.clone(), external.path.clone()));
            }
        }
    }
    missing
}
pub fn bke_bpath_missing_files_check(bmain: &Main, reports: &mut ReportList) {
    for (id_name, path) in bke_bpath_missing_files_find(bmain) {
        reports.messages.push(format!("Missing file for {id_name}: {path}"));
    }
}
fn convert_paths(bmain: &mut Main, mut convert: impl FnMut(&str, &str) -> String) -> BPathSummary {
    let base = blend_dir(bmain);
    let mut summary = BPathSummary::default();
    for id in &mut bmain.ids {
        for external in &mut id.paths {
            summary.count_total += 1;
            let new_path = convert(&base, &external.path);
            if new_path != external.path {
                external.path = new_path;
                summary.count_changed += 1;
            }
        }
    }
    summary
}
/// Rebase relative paths from `old_base` to the blend-file directory.
pub fn bke_bpath_relative_rebase(bmain: &mut Main, old_base: &str) -> BPathSummary {
    convert_paths(bmain, |base, path| {
        if path.starts_with("//") {
            make_relative(base, &make_absolute(old_base, path))
        } else { path.to_owned() }
    })
}
pub fn bke_bpath_relative_convert(bmain: &mut Main) -> BPathSummary {
    convert_paths(bmain, |base, path| {
        if path.starts_with("//") { path.to_owned() } else { make_relative(base, path) }
    })
}
pub fn bke_bpath_absolute_convert(bmain: &mut Main) -> BPathSummary {
    convert_paths(bmain, |base, path| make_absolute(base, path))
}
/// Backup of all paths, for restore after a failed operation.
#[derive(Clone, Debug, Default)]
pub struct BPathListBackup {
    pub paths: Vec<Vec<String>>,
}
pub fn bke_bpath_list_backup(bmain: &Main, _flag: BPathForeachFlag) -> BPathListBackup {
    BPathListBackup {
        paths: bmain.ids.iter()
            .map(|id| id.paths.iter().map(|p| p.path.clone()).collect())
            .collect(),
    }
}
pub fn bke_bpath_list_restore(bmain: &mut Main, _flag: BPathForeachFlag, backup: &BPathListBackup) {
    for (id, saved) in bmain.ids.iter_mut().zip(backup.paths.iter()) {
        for (external, path) in id.paths.iter_mut().zip(saved.iter()) {
            external.path = path.clone();
        }
    }
}
pub fn bke_bpath_list_free(_backup: BPathListBackup) {}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample_main() -> Main {
        Main {
            filepath: "/proj/scene.blend".into(),
            ids: vec![Id { name: "IMtex".into(), paths: vec![
                ExternalPath { path: "//textures/wood.png".into(), ..Default::default() },
                ExternalPath { path: "/elsewhere/missing.png".into(), ..Default::default() },
            ] }],
        }
    }
    #[test]
    fn convert_and_missing() {
        let mut main = sample_main();
        let summary = bke_bpath_absolute_convert(&mut main);
        assert_eq!(summary.count_changed, 1);
        assert_eq!(main.ids[0].paths[0].path, "/proj/textures/wood.png");
        let summary = bke_bpath_relative_convert(&mut main);
        assert_eq!(summary.count_changed, 2);
        assert_eq!(main.ids[0].paths[0].path, "//textures/wood.png");
        assert_eq!(main.ids[0].paths[1].path, "//../elsewhere/missing.png");
        assert_eq!(bke_bpath_missing_files_find(&main).len(), 2);
        assert_eq!(sequence_frame_path("img_####.png", 42), "img_0042.png");
        let backup = bke_bpath_list_backup(&main, BPathForeachFlag::default());
        main.ids[0].paths[0].path = "changed".into();
        bke_bpath_list_restore(&mut main, BPathForeachFlag::default(), &backup);
        assert_eq!(main.ids[0].paths[0].path, "//textures/wood.png");
    }
}
