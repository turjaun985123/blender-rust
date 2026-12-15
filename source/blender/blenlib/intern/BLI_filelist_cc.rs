//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_filelist.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_filelist.cc";
pub const ORIGINAL_LINES: u32 = 372;
pub const STATUS: &str = "written-partial";

//! Directory listing (`BLI_filelist_dir_contents` and entry
//! formatting). Entries always include `.` and, when a readable
//! parent exists, `..`; sorting puts directories first, then
//! regular files, then other types, `.`/`..` first, then natural
//! case-insensitive name order. Omitted: owner name lookup via
//! passwd database (uid is printed, as upstream's fallback) and
//! exact `BLI_str_format_byte_unit` wording (same units/scale).

use std::cmp::Ordering;
use std::path::PathBuf;

pub const FILELIST_DIRENTRY_SIZE_LEN: usize = 16;
pub const FILELIST_DIRENTRY_MODE_LEN: usize = 4;
pub const FILELIST_DIRENTRY_OWNER_LEN: usize = 16;

const S_IFMT: u32 = 0o170000;
const S_IFDIR: u32 = 0o040000;
const S_IFREG: u32 = 0o100000;

/// Directory entry (`direntry`).
#[derive(Clone, Debug)]
pub struct DirEntry {
    pub type_: u32,
    pub relname: String,
    pub path: PathBuf,
    pub size: u64,
    pub mode: u32,
    pub uid: u32,
    pub mtime: i64,
}

fn mode_of(meta: &std::fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta.mode()
    }
    #[cfg(not(unix))]
    {
        if meta.is_dir() {
            S_IFDIR | 0o755
        } else {
            S_IFREG | 0o644
        }
    }
}
fn uid_of(meta: &std::fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        meta.uid()
    }
    #[cfg(not(unix))]
    {
        let _ = meta;
        0
    }
}

/// Natural case-insensitive compare (`BLI_strcasecmp_natural`):
/// digit runs compare numerically.
pub fn strcasecmp_natural(a: &str, b: &str) -> Ordering {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i].is_ascii_digit() && b[j].is_ascii_digit() {
            let (mut na, mut nb) = (0u64, 0u64);
            while i < a.len() && a[i].is_ascii_digit() {
                na = na.saturating_mul(10).saturating_add((a[i] - b'0') as u64);
                i += 1;
            }
            while j < b.len() && b[j].is_ascii_digit() {
                nb = nb.saturating_mul(10).saturating_add((b[j] - b'0') as u64);
                j += 1;
            }
            match na.cmp(&nb) {
                Ordering::Equal => continue,
                other => return other,
            }
        }
        match a[i].to_ascii_lowercase().cmp(&b[j].to_ascii_lowercase()) {
            Ordering::Equal => {
                i += 1;
                j += 1;
            }
            other => return other,
        }
    }
    (a.len() - i).cmp(&(b.len() - j))
}

/// `direntry_cmp`.
fn direntry_cmp(e1: &DirEntry, e2: &DirEntry) -> Ordering {
    let is_dir = |e: &DirEntry| e.type_ & S_IFMT == S_IFDIR;
    let is_reg = |e: &DirEntry| e.type_ & S_IFMT == S_IFREG;
    match (is_dir(e1), is_dir(e2)) {
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    match (is_reg(e1), is_reg(e2)) {
        (true, false) => return Ordering::Less,
        (false, true) => return Ordering::Greater,
        _ => {}
    }
    match (e1.type_ & S_IFMT).cmp(&(e2.type_ & S_IFMT)) {
        Ordering::Equal => {}
        other => return other,
    }
    for special in [".", ".."] {
        match (e1.relname == special, e2.relname == special) {
            (true, false) => return Ordering::Less,
            (false, true) => return Ordering::Greater,
            _ => {}
        }
    }
    strcasecmp_natural(&e1.relname, &e2.relname)
}

/// `bli_builddir` + `BLI_filelist_dir_contents`.
pub fn bli_filelist_dir_contents(dirname: &str) -> Vec<DirEntry> {
    let dir = PathBuf::from(dirname);
    let mut names: Vec<String> = Vec::new();
    let (mut has_current, mut has_parent) = (false, false);
    match std::fs::read_dir(&dir) {
        Ok(entries) => {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().into_owned();
                has_parent |= name == "..";
                has_current |= name == ".";
                names.push(name);
            }
        }
        Err(e) => {
            eprintln!("Failed to open dir ({e}): {dirname}");
            return Vec::new();
        }
    }
    if !has_parent {
        if let Some(parent) = dir.parent() {
            if std::fs::read_dir(parent).is_ok() {
                names.push("..".to_owned());
            }
        }
    }
    if !has_current {
        names.push(".".to_owned());
    }
    let mut files: Vec<DirEntry> = names
        .into_iter()
        .map(|relname| {
            let path = dir.join(&relname);
            match std::fs::metadata(&path) {
                Ok(meta) => DirEntry {
                    type_: mode_of(&meta),
                    relname,
                    path,
                    size: meta.len(),
                    mode: mode_of(&meta),
                    uid: uid_of(&meta),
                    mtime: meta
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map_or(0, |d| d.as_secs() as i64),
                },
                Err(_) => DirEntry {
                    // UNC `..` hack upstream: curr/parent count as dirs.
                    type_: if relname == "." || relname == ".." { S_IFDIR } else { 0 },
                    relname,
                    path,
                    size: 0,
                    mode: 0,
                    uid: 0,
                    mtime: 0,
                },
            }
        })
        .collect();
    files.sort_by(direntry_cmp);
    files
}

/// `BLI_filelist_entry_size_to_string`.
pub fn bli_filelist_entry_size_to_string(
    entry: Option<&DirEntry>,
    st_size_fallback: u64,
    compact: bool,
) -> String {
    let size = entry.map_or(st_size_fallback, |e| e.size) as f64;
    let base_10 = !cfg!(windows);
    format_byte_unit(size, base_10, compact)
}

fn format_byte_unit(size: f64, base_10: bool, compact: bool) -> String {
    let (div, units): (f64, &[&str]) = if base_10 {
        (1000.0, &["B", "kB", "MB", "GB", "TB", "PB"])
    } else {
        (1024.0, &["B", "KB", "MB", "GB", "TB", "PB"])
    };
    let mut value = size;
    let mut unit = 0;
    while value >= div && unit + 1 < units.len() {
        value /= div;
        unit += 1;
    }
    if compact {
        if unit == 0 {
            format!("{} {}", value as i64, units[unit])
        } else {
            format!("{value:.1} {}", units[unit])
        }
    } else if unit == 0 {
        format!("{} {}", value as i64, units[unit])
    } else {
        format!("{value:.2} {}", units[unit])
    }
}

/// `BLI_filelist_entry_mode_to_string`: (owner, group, other).
pub fn bli_filelist_entry_mode_to_string(entry: &DirEntry) -> (String, String, String) {
    const TYPES: [&str; 8] = ["---", "--x", "-w-", "-wx", "r--", "r-x", "rw-", "rwx"];
    if cfg!(windows) {
        return (TYPES[0].into(), TYPES[0].into(), TYPES[0].into());
    }
    let mode = entry.mode;
    let mut m1: Vec<u8> = TYPES[((mode & 0o700) >> 6) as usize].bytes().collect();
    let mut m2: Vec<u8> = TYPES[((mode & 0o070) >> 3) as usize].bytes().collect();
    let mut m3: Vec<u8> = TYPES[(mode & 0o007) as usize].bytes().collect();
    const S_ISUID: u32 = 0o4000;
    const S_ISGID: u32 = 0o2000;
    const S_ISVTX: u32 = 0o1000;
    if mode & S_ISGID == S_ISGID && m2[2] == b'-' {
        m2[2] = b'l';
    }
    if mode & (S_ISUID | S_ISGID) != 0 {
        m1[2] = if m1[2] == b'x' { b's' } else { b'S' };
        if m2[2] == b'x' {
            m2[2] = b's';
        }
    }
    if mode & S_ISVTX != 0 {
        m3[2] = if m3[2] == b'x' { b't' } else { b'T' };
    }
    (
        String::from_utf8(m1).unwrap(),
        String::from_utf8(m2).unwrap(),
        String::from_utf8(m3).unwrap(),
    )
}

/// `BLI_filelist_entry_owner_to_string`.
pub fn bli_filelist_entry_owner_to_string(entry: &DirEntry) -> String {
    if cfg!(windows) {
        "unknown".to_owned()
    } else {
        // No passwd lookup without libc bindings; upstream falls
        // back to the numeric uid in exactly this situation.
        entry.uid.to_string()
    }
}

/// `BLI_filelist_entry_duplicate` / `BLI_filelist_duplicate`.
pub fn bli_filelist_duplicate(src: &[DirEntry]) -> Vec<DirEntry> {
    src.to_vec()
}
/// `BLI_filelist_entry_free` / `BLI_filelist_free`: ownership drop.
pub fn bli_filelist_free(filelist: Vec<DirEntry>) {
    drop(filelist);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn listing_and_format() {
        let dir = std::env::temp_dir().join("blender-rust-filelist-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("file10.txt"), b"0123456789").unwrap();
        std::fs::write(dir.join("file2.txt"), b"x").unwrap();
        let entries = bli_filelist_dir_contents(dir.to_str().unwrap());
        let names: Vec<&str> = entries.iter().map(|e| e.relname.as_str()).collect();
        assert_eq!(names[0], ".");
        assert!(names.contains(&".."));
        // Directory before files; natural order file2 < file10.
        let pos = |n: &str| names.iter().position(|x| *x == n).unwrap();
        assert!(pos("sub") < pos("file2.txt"));
        assert!(pos("file2.txt") < pos("file10.txt"));
        let f = &entries[pos("file10.txt")];
        assert_eq!(bli_filelist_entry_size_to_string(Some(f), 0, false), "10 B");
        let (m1, _, _) = bli_filelist_entry_mode_to_string(f);
        assert_eq!(m1.len(), 3);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
