//! Paths scanned by `autopep8_clean`. Converted from upstream Blender
//! `tools/utils/autopep8_clean_config.py` (GPL-2.0-or-later).

use std::path::{Path, PathBuf};

pub const ORIGINAL_PATH: &str = "tools/utils/autopep8_clean_config.py";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written";

/// Source-tree relative directories to clean (original `PATHS` before
/// being joined onto `SOURCE_DIR`).
pub const PATHS_RELATIVE: &[&str] = &[
    "build_files",
    "doc",
    "release/datafiles",
    "release/lts",
    "scripts/freestyle",
    "scripts/modules",
    "scripts/presets",
    "scripts/startup",
    "scripts/templates_py",
    "source/blender",
    "tools",
    "tests",
];

/// Files excluded from cleaning, relative to the source root. The
/// original set listed `rev_to_sha1.py` twice; a set deduplicates it.
pub const PATHS_EXCLUDE_RELATIVE: &[&str] = &[
    "tools/svn_rev_map/sha1_to_rev.py",
    "tools/svn_rev_map/rev_to_sha1.py",
    "scripts/modules/_rna_manual_reference.py",
];

/// Join a `/`-separated relative path onto `source_dir` using the host
/// separator (original: `os.path.join(SOURCE_DIR, p.replace("/", os.sep))`).
pub fn join_relative(source_dir: &Path, relative: &str) -> PathBuf {
    let mut path = source_dir.to_path_buf();
    for part in relative.split('/') {
        if !part.is_empty() {
            path.push(part);
        }
    }
    path
}

/// Absolute `PATHS` for a given source root (two levels above
/// `tools/utils/` in the original layout).
pub fn paths(source_dir: &Path) -> Vec<PathBuf> {
    PATHS_RELATIVE
        .iter()
        .map(|p| join_relative(source_dir, p))
        .collect()
}

/// Absolute `PATHS_EXCLUDE` set for a given source root.
pub fn paths_exclude(source_dir: &Path) -> Vec<PathBuf> {
    PATHS_EXCLUDE_RELATIVE
        .iter()
        .map(|p| join_relative(source_dir, p))
        .collect()
}

/// Source root derived from this file's directory:
/// `normpath(abspath(join(dirname(__file__), "..", "..")))`, expressed
/// lexically (`.`/`..` resolved without touching the filesystem).
pub fn source_dir_from(file_dir: &Path) -> PathBuf {
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    for component in file_dir.components() {
        match component {
            std::path::Component::ParentDir => {
                parts.pop();
            }
            std::path::Component::CurDir => {}
            other => parts.push(other.as_os_str().to_os_string()),
        }
    }
    // Apply the two ".." steps.
    parts.pop();
    parts.pop();
    let mut out = PathBuf::new();
    if file_dir.is_absolute() {
        out.push("/");
    }
    for part in parts {
        out.push(part);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_join_onto_source() {
        let root = Path::new("/src/blender");
        let all = paths(root);
        assert_eq!(all.len(), 12);
        assert_eq!(all[0], PathBuf::from("/src/blender/build_files"));
        assert!(paths_exclude(root)
            .contains(&PathBuf::from("/src/blender/tools/svn_rev_map/sha1_to_rev.py")));
    }

    #[test]
    fn source_dir_two_levels_up() {
        assert_eq!(
            source_dir_from(Path::new("/src/blender/tools/utils")),
            PathBuf::from("/src/blender")
        );
    }
}
