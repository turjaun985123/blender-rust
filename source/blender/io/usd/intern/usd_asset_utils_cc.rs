//! USD asset utilities: UDIM tile copying, resolver-backed copy/import with collision modes, export textures dir, import heuristics, source-path property, relative-path computation and path absolutizing.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_asset_utils.cc";
pub const ORIGINAL_LINES: u32 = 652;
pub const STATUS: &str = "written-partial: ArResolver modeled over the filesystem; UDIM range, messages and heuristics preserved";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TexNameCollisionMode { Overwrite, UseExisting, Rename }

#[derive(Debug, Clone, Default)]
pub struct IdRecord {
    pub name: String,
    pub properties: std::collections::HashMap<String, String>,
}

use std::path::{Component, Path, PathBuf};

pub const UDIM_PATTERN: &str = "<UDIM>";
pub const UDIM_PATTERN2: &str = "%3CUDIM%3E";
pub const UDIM_START_TILE: i32 = 1001;
pub const UDIM_END_TILE: i32 = 1100;
pub const USD_SOURCE_PATH_PROP: &str = "usd_source_path";
pub const FILE_MAX: usize = 1024;

pub fn split_udim_pattern(path: &str) -> Option<(String, String)> {
    for pattern in [UDIM_PATTERN, UDIM_PATTERN2] {
        if let Some(pos) = path.find(pattern) {
            return Some((path[..pos].to_string(),
                         path[pos + pattern.len()..].to_string()));
        }
    }
    None
}

pub fn is_udim_path(path: &str) -> bool {
    path.contains(UDIM_PATTERN) || path.contains(UDIM_PATTERN2)
}

pub fn is_package_relative_path(path: &str) -> bool {
    // Package-relative paths address a member inside an archive, e.g.
    // "archive.usdz[textures/foo.png]".
    path.contains('[') && path.ends_with(']')
}

fn split_package_relative_inner(path: &str) -> (String, String) {
    match path.find('[') {
        Some(open) => (path[..open].to_string(),
                       path[open + 1..path.len() - 1].to_string()),
        None => (path.to_string(), String::new()),
    }
}

fn base_name(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}

pub fn get_asset_base_name(src_path: &str, reports: &mut Vec<String>) -> String {
    if is_package_relative_path(src_path) {
        let (_, inner) = split_package_relative_inner(src_path);
        if inner.is_empty() {
            reports.push(format!(
                "get_asset_base_name: Couldn't determine package-relative file name from path {src_path}"));
            return src_path.to_string();
        }
        return base_name(&inner);
    }
    base_name(src_path)
}

pub fn asset_exists(path: &str) -> bool {
    if is_package_relative_path(path) {
        let (archive, _) = split_package_relative_inner(path);
        return Path::new(&archive).is_file();
    }
    Path::new(path).exists()
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => { out.pop(); }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

pub fn copy_asset(
    src: &str, dst: &str, mode: TexNameCollisionMode, reports: &mut Vec<String>,
) -> bool {
    if mode != TexNameCollisionMode::Overwrite && asset_exists(dst) {
        reports.push(format!("copy_asset: Will not overwrite existing asset {dst}"));
        return true;
    }
    if !asset_exists(src) {
        reports.push(format!("copy_asset: Cannot resolve path {src}"));
        return false;
    }
    if Path::new(dst).parent().map(|p| !p.as_os_str().is_empty() && !p.exists())
        .unwrap_or(false) {
        reports.push(format!("copy_asset: Cannot resolve path {dst} for writing"));
        return false;
    }
    if normalize_path(Path::new(src)) == normalize_path(Path::new(dst)) {
        reports.push(format!(
            "copy_asset: Cannot copy {src}. The source and destination paths are the same"));
        return false;
    }
    let Ok(data) = std::fs::read(src) else {
        reports.push(format!("copy_asset: Cannot open source asset {src}"));
        return false;
    };
    if data.is_empty() {
        reports.push(format!("copy_asset: Will not copy zero size source asset {src}"));
        return false;
    }
    match std::fs::write(dst, &data) {
        Ok(()) => true,
        Err(_) => {
            reports.push(format!(
                "copy_asset: Cannot open destination asset {dst} for writing"));
            false
        }
    }
}

fn copy_asset_to_directory(
    src_path: &str, dest_dir: &str, mode: TexNameCollisionMode,
    reports: &mut Vec<String>,
) -> String {
    let dest = normalize_path(&Path::new(dest_dir)
        .join(get_asset_base_name(src_path, reports)));
    let dest_str = dest.to_string_lossy().into_owned();
    if mode == TexNameCollisionMode::UseExisting && dest.is_file() {
        return dest_str;
    }
    if !copy_asset(src_path, &dest_str, mode, reports) {
        reports.push(format!(
            "copy_asset_to_directory: Couldn't copy file {src_path} to {dest_str}"));
        return src_path.to_string();
    }
    dest_str
}

fn copy_udim_asset_to_directory(
    src_path: &str, dest_dir: &str, mode: TexNameCollisionMode,
    reports: &mut Vec<String>,
) -> String {
    let Some((prefix, suffix)) = split_udim_pattern(src_path) else {
        reports.push(format!(
            "copy_udim_asset_to_directory: Couldn't split UDIM pattern {src_path}"));
        return src_path.to_string();
    };
    if prefix.is_empty() || suffix.is_empty() {
        reports.push(format!(
            "copy_udim_asset_to_directory: Couldn't split UDIM pattern {src_path}"));
        return src_path.to_string();
    }
    // Brute-force the allowed tile range; copy tiles that exist.
    for tile in UDIM_START_TILE..=UDIM_END_TILE {
        let src_udim = format!("{prefix}{tile}{suffix}");
        if asset_exists(&src_udim) {
            copy_asset_to_directory(&src_udim, dest_dir, mode, reports);
        }
    }
    let ret = format!("{dest_dir}/{}", get_asset_base_name(src_path, reports));
    let Some((ret_prefix, ret_suffix)) = split_udim_pattern(&ret) else {
        reports.push(format!(
            "copy_udim_asset_to_directory: Couldn't split UDIM pattern {ret}"));
        return ret;
    };
    if ret_prefix.is_empty() || ret_suffix.is_empty() {
        reports.push(format!(
            "copy_udim_asset_to_directory: Couldn't split UDIM pattern {ret}"));
        return ret;
    }
    // Blender only recognizes <UDIM>, not the encoded form.
    format!("{ret_prefix}{UDIM_PATTERN}{ret_suffix}")
}

fn is_blender_relative(path: &str) -> bool { path.starts_with("//") }

pub fn import_asset(
    src: &str,
    import_dir: &str,
    mode: TexNameCollisionMode,
    blendfile_path: &str,
    reports: &mut Vec<String>,
) -> String {
    if import_dir.is_empty() {
        reports.push(format!(
            "import_asset: Texture import directory path empty, couldn't import {src}"));
        return src.to_string();
    }
    let mut dest_dir = import_dir.to_string();
    if is_blender_relative(import_dir) || !Path::new(import_dir).is_absolute() {
        if blendfile_path.is_empty() {
            reports.push(format!(
                "import_asset: import directory is relative but the blend file path is empty. \
                 Please save the blend file before importing the USD or provide an absolute \
                 import directory path. Cannot import {src}"));
            return src.to_string();
        }
        let base_dir = Path::new(blendfile_path).parent()
            .map(|p| p.to_path_buf()).unwrap_or_default();
        let relative = import_dir.trim_start_matches("//");
        dest_dir = normalize_path(&base_dir.join(relative))
            .to_string_lossy().into_owned();
    }
    if std::fs::create_dir_all(&dest_dir).is_err() {
        reports.push(format!(
            "import_asset: Couldn't create texture import directory {dest_dir}"));
        return src.to_string();
    }
    if is_udim_path(src) {
        return copy_udim_asset_to_directory(src, &dest_dir, mode, reports);
    }
    copy_asset_to_directory(src, &dest_dir, mode, reports)
}

fn parent_dir_exists(path: &str) -> bool {
    Path::new(path).parent().map(|p| p.is_dir()).unwrap_or(false)
}

pub fn get_export_textures_dir(
    stage_root_layer: Option<&str>, reports: &mut Vec<String>,
) -> String {
    let Some(stage_path) = stage_root_layer else {
        reports.push(
            "get_export_textures_dir: Cannot generate a textures directory path for anonymous stage"
                .into());
        return String::new();
    };
    if stage_path.is_empty() {
        reports.push(
            "get_export_textures_dir: Cannot get resolved path for stage".into());
        return String::new();
    }
    let parent = Path::new(stage_path).parent()
        .map(|p| p.to_path_buf()).unwrap_or_default();
    let textures_dir = parent.join("textures");
    if parent.is_dir() {
        let _ = std::fs::create_dir_all(&textures_dir);
    }
    textures_dir.to_string_lossy().into_owned()
}

pub fn should_import_asset(path: &str) -> bool {
    if path.is_empty() { return false; }
    if is_blender_relative(path) { return false; }
    if is_package_relative_path(path) { return true; }
    if is_udim_path(path) && parent_dir_exists(path) { return false; }
    !Path::new(path).is_file() && asset_exists(path)
}

pub fn paths_equal(path1: &str, path2: &str) -> bool {
    debug_assert!(!is_blender_relative(path1) && !is_blender_relative(path2),
                  "Paths arguments must be absolute");
    normalize_path(Path::new(path1)) == normalize_path(Path::new(path2))
}

pub fn temp_textures_dir(session_temp_dir: &str) -> String {
    format!("{session_temp_dir}/usd_textures_tmp/")
}

pub fn write_to_path(data: &[u8], path: &str, reports: &mut Vec<String>) -> bool {
    if data.is_empty() { return false; }
    if Path::new(path).parent().map(|p| !p.as_os_str().is_empty() && !p.exists())
        .unwrap_or(false) {
        reports.push(format!("Cannot resolve path {path} for writing"));
        return false;
    }
    match std::fs::write(path, data) {
        Ok(()) => true,
        Err(_) => {
            reports.push(format!(
                "Cannot open destination asset {path} for writing"));
            false
        }
    }
}

pub fn ensure_usd_source_path_prop(path: &str, id: &mut IdRecord) {
    if path.is_empty() { return; }
    if is_package_relative_path(path) { return; }
    id.properties.entry(USD_SOURCE_PATH_PROP.to_string())
        .or_insert_with(|| path.to_string());
}

pub fn get_usd_source_path(id: &IdRecord) -> String {
    id.properties.get(USD_SOURCE_PATH_PROP).cloned().unwrap_or_default()
}

fn relative_to(path: &Path, anchor_dir: &Path) -> Option<String> {
    let path_parts: Vec<String> = normalize_path(path).components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    let anchor_parts: Vec<String> = normalize_path(anchor_dir).components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    let mut common = 0;
    while common < path_parts.len() && common < anchor_parts.len()
        && path_parts[common] == anchor_parts[common] {
        common += 1;
    }
    if common == 0 { return None; }
    let mut parts: Vec<String> = vec!["..".to_string();
                                      anchor_parts.len() - common];
    parts.extend(path_parts[common..].iter().cloned());
    Some(parts.join("/"))
}

pub fn get_relative_path(path: &str, anchor: &str) -> String {
    if path.is_empty() || anchor.is_empty() || path == anchor {
        return path.to_string();
    }
    if is_blender_relative(path) || is_package_relative_path(path) {
        return path.to_string();
    }
    let anchor_dir = Path::new(anchor).parent()
        .map(|p| p.to_path_buf()).unwrap_or_default();
    if anchor_dir.as_os_str().is_empty() {
        return path.to_string();
    }
    // URI-ish paths: strip the common prefix up to its last slash and
    // compute the relative path under a fake root.
    if path.contains("://") || anchor.contains("://") {
        let prefix_len = path.bytes().zip(anchor.bytes())
            .take_while(|(a, b)| a == b).count();
        let prefix = &path[..prefix_len];
        let Some(last_slash) = prefix.rfind('/') else {
            return path.to_string();
        };
        let resolved_path = format!("/root{}", &path[last_slash..]);
        let resolved_anchor = format!("/root{}", &anchor[last_slash..]);
        let resolved_anchor_dir = Path::new(&resolved_anchor).parent()
            .map(|p| p.to_path_buf()).unwrap_or_default();
        if resolved_anchor_dir.as_os_str().is_empty() {
            return path.to_string();
        }
        return relative_to(Path::new(&resolved_path), &resolved_anchor_dir)
            .unwrap_or_else(|| path.to_string());
    }
    relative_to(Path::new(path), &anchor_dir)
        .unwrap_or_else(|| path.to_string())
}

pub fn usd_path_abs(path: &str, basepath: &str, for_import: bool,
                    reports: &mut Vec<String>) -> String {
    if !is_blender_relative(path) && Path::new(path).is_absolute() {
        let resolved = normalize_path(Path::new(path))
            .to_string_lossy().into_owned();
        if resolved.len() < FILE_MAX {
            return resolved;
        }
        reports.push(format!(
            "USD_path_abs: resolved path {resolved} exceeds path buffer length."));
    }
    let _ = for_import;
    let relative = path.trim_start_matches("//");
    let base_dir = Path::new(basepath).parent()
        .map(|p| p.to_path_buf()).unwrap_or_default();
    normalize_path(&base_dir.join(relative)).to_string_lossy().into_owned()
}
