//! Rust equivalent of upstream Blender file `source/blender/io/common/intern/path_util.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/common/intern/path_util.cc";
pub const ORIGINAL_LINES: u32 = 90;
pub const STATUS: &str = "written-partial: BLI path helpers reimplemented on '/'-separated strings; file copying behind PathCopyProvider trait";

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PathReferenceMode {
    Auto = 0, Absolute = 1, Relative = 2, Match = 3, Strip = 4, Copy = 5,
}
pub type CopySet = BTreeSet<(String, String)>;

fn is_relative(path: &str) -> bool {
    // Blender relative paths start with "//".
    path.starts_with("//") || (!path.starts_with('/') && !path.contains(":/"))
}
fn basename(path: &str) -> &str {
    path.trim_end_matches('/').rsplit('/').next().unwrap_or(path)
}
fn normalize(path: &str) -> String {
    let absolute = path.starts_with('/');
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if parts.last().is_some_and(|p| *p != "..") { parts.pop(); }
                else if !absolute { parts.push(".."); }
            }
            _ => parts.push(part),
        }
    }
    let joined = parts.join("/");
    if absolute { format!("/{joined}") } else if joined.is_empty() { ".".into() } else { joined }
}
fn make_absolute(filepath: &str, base_src: &str) -> String {
    if let Some(rest) = filepath.strip_prefix("//") {
        normalize(&format!("{}/{}", base_src.trim_end_matches('/'), rest))
    } else if filepath.starts_with('/') || filepath.contains(":/") {
        normalize(filepath)
    } else {
        normalize(&format!("{}/{}", base_src.trim_end_matches('/'), filepath))
    }
}
fn path_contains(base: &str, path: &str) -> bool {
    let base = normalize(base);
    path == base || path.starts_with(&format!("{base}/"))
}
/// Relative path from `base_dst` to `path`, walking up with "..".
/// None when one side is absolute and the other is not (other drive).
fn relative_to(path: &str, base_dst: &str) -> Option<String> {
    let base = normalize(base_dst);
    if path.starts_with('/') != base.starts_with('/') { return None; }
    let p: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let b: Vec<&str> = base.split('/').filter(|s| !s.is_empty()).collect();
    let mut common = 0;
    while common < p.len() && common < b.len() && p[common] == b[common] { common += 1; }
    let mut out = vec![".."; b.len() - common];
    out.extend_from_slice(&p[common..]);
    Some(if out.is_empty() { ".".into() } else { out.join("/") })
}

/// Filepath relative to a destination directory, for exporters.
/// Copy mode records (source, destination) in `copy_set` and then
/// behaves as Relative. Equivalent of the Python path_reference.
pub fn path_reference(
    filepath: &str,
    base_src: &str,
    base_dst: &str,
    mode: PathReferenceMode,
    copy_set: Option<&mut CopySet>,
) -> String {
    let relative_input = is_relative(filepath);
    let mut filepath_abs = make_absolute(filepath, base_src);
    let mut mode = mode;
    match mode {
        PathReferenceMode::Match => {
            mode = if relative_input { PathReferenceMode::Relative } else { PathReferenceMode::Absolute };
        }
        PathReferenceMode::Auto => {
            mode = if path_contains(base_dst, &filepath_abs) {
                PathReferenceMode::Relative
            } else {
                PathReferenceMode::Absolute
            };
        }
        PathReferenceMode::Copy => {
            let dst = normalize(&format!("{}/{}", base_dst.trim_end_matches('/'), basename(&filepath_abs)));
            if let Some(set) = copy_set { set.insert((filepath_abs.clone(), dst.clone())); }
            filepath_abs = dst;
            mode = PathReferenceMode::Relative;
        }
        _ => {}
    }
    match mode {
        PathReferenceMode::Absolute => filepath_abs,
        PathReferenceMode::Relative => relative_to(&filepath_abs, base_dst).unwrap_or(filepath_abs),
        PathReferenceMode::Strip => basename(&filepath_abs).to_string(),
        _ => filepath_abs, // Invalid mode: upstream asserts, returns absolute.
    }
}

/// Filesystem operations used by `path_reference_copy`.
pub trait PathCopyProvider {
    fn exists(&self, path: &str) -> bool;
    fn ensure_parent_dir(&mut self, path: &str) -> bool;
    fn copy(&mut self, src: &str, dst: &str) -> bool;
}

/// Execute the copies collected by `path_reference`, warning (into the
/// returned list) and skipping on missing source, same-file, mkdir
/// failure, or copy failure.
pub fn path_reference_copy<P: PathCopyProvider>(copy_set: &CopySet, fs: &mut P) -> Vec<String> {
    let mut warnings = Vec::new();
    for (src, dst) in copy_set {
        if !fs.exists(src) {
            warnings.push(format!("Missing source file '{src}', not copying"));
            continue;
        }
        if normalize(src) == normalize(dst) { continue; }
        if !fs.ensure_parent_dir(dst) {
            warnings.push(format!("Can't make directory for '{dst}', not copying"));
            continue;
        }
        if !fs.copy(src, dst) {
            warnings.push(format!("Can't copy '{src}' to '{dst}'"));
        }
    }
    warnings
}
