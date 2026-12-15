//! Batch-import files matching a pattern, optionally saving .blend files.
//! Rust conversion of upstream Blender `tests/python/batch_import.py` (commit 7d892b4e).
//! Self-contained stand-ins replace bpy/gtest/CMake runtime where noted.

pub const ORIGINAL_PATH: &str = "tests/python/batch_import.py";
pub const ORIGINAL_LINES: u32 = 184;
pub const STATUS: &str = "written-partial: bpy import operators and addon reset hack are injected stand-ins";


use std::path::{Path, PathBuf};
pub fn fnmatch_case(name: &str, pattern: &str) -> bool {
    fn inner(n: &[u8], p: &[u8]) -> bool {
        if p.is_empty() { return n.is_empty(); }
        match p[0] {
            b'*' => (0..=n.len()).any(|i| inner(&n[i..], &p[1..])),
            b'?' => !n.is_empty() && inner(&n[1..], &p[1..]),
            b'[' => {
                if n.is_empty() { return false; }
                let mut i = 1; let negate = i < p.len() && (p[i] == b'!' || p[i] == b'^');
                if negate { i += 1; }
                let start = i;
                while i < p.len() && p[i] != b']' { i += 1; }
                if i >= p.len() { return n[0] == b'[' && inner(&n[1..], &p[1..]); }
                let class = &p[start..i];
                let mut matched = false; let mut j = 0;
                while j < class.len() {
                    if j + 2 < class.len() && class[j+1] == b'-' {
                        if class[j] <= n[0] && n[0] <= class[j+2] { matched = true; }
                        j += 3;
                    } else { if class[j] == n[0] { matched = true; } j += 1; }
                }
                (matched != negate) && inner(&n[1..], &p[i+1..])
            }
            c => !n.is_empty() && n[0] == c && inner(&n[1..], &p[1..]),
        }
    }
    inner(name.as_bytes(), pattern.as_bytes())
}
/// Case-insensitive pattern match (upstream upper-cases both sides).
pub fn pattern_match(filename: &str, match_pattern: &str) -> bool {
    fnmatch_case(&filename.to_uppercase(), &match_pattern.to_uppercase())
}
pub fn file_generator(path: &Path, match_pattern: &str) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for e in entries.flatten() {
                let p = e.path(); let name = e.file_name().to_string_lossy().into_owned();
                if p.is_dir() {
                    if !name.starts_with('.') { stack.push(p); } // skip '.git' etc.
                } else if pattern_match(&name, match_pattern) { out.push(p); }
            }
        }
    }
    out
}
#[derive(Clone, Debug, Default)]
pub struct BatchImportOptions {
    pub operator: String, pub path: String, pub save_path: String,
    pub match_pattern: String, pub start: usize, pub end: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BatchResult { pub done: usize, pub fail: usize, pub found: usize }
pub fn select_files(mut files: Vec<PathBuf>, start: usize, end: usize) -> Vec<PathBuf> {
    files.sort();
    let end = end.min(files.len());
    if start >= end { Vec::new() } else { files[start..end].to_vec() }
}
pub fn save_path_for(save_path: &Path, base: &Path, file: &Path) -> PathBuf {
    let rel = file.strip_prefix(base).unwrap_or(file);
    save_path.join(rel).with_extension("blend")
}
/// `importer` stands in for the bpy operator; returns true on FINISHED.
pub fn batch_import<F: FnMut(&Path) -> bool>(options: &BatchImportOptions, mut importer: F) -> BatchResult {
    let base = PathBuf::from(&options.path);
    let files = file_generator(&base, &options.match_pattern);
    let found = files.len();
    let files = select_files(files, options.start, options.end);
    let mut result = BatchResult { done: 0, fail: 0, found };
    for f in &files {
        if importer(f) { result.done += 1; } else { result.fail += 1; }
        if !options.save_path.is_empty() {
            let fout = save_path_for(Path::new(&options.save_path), &base, f);
            if let Some(dir) = fout.parent() { let _ = std::fs::create_dir_all(dir); }
        }
    }
    result
}
pub fn parse_args(argv: &[String]) -> Result<Option<BatchImportOptions>, String> {
    let after: Vec<String> = match argv.iter().position(|a| a == "--") {
        Some(i) => argv[i+1..].to_vec(), None => Vec::new(),
    };
    if after.is_empty() { return Ok(None); }
    let mut o = BatchImportOptions { end: usize::MAX, ..Default::default() };
    let mut i = 0;
    while i < after.len() {
        let (key, inline) = match after[i].split_once('=') {
            Some((k, v)) => (k.to_string(), Some(v.to_string())),
            None => (after[i].clone(), None),
        };
        let mut value = || -> Result<String, String> {
            if let Some(v) = &inline { Ok(v.clone()) }
            else { i += 1; after.get(i).cloned().ok_or_else(|| format!("missing value for {key}")) }
        };
        match key.as_str() {
            "-o" | "--operator" => o.operator = value()?,
            "-p" | "--path" => o.path = value()?,
            "-m" | "--match" => o.match_pattern = value()?,
            "-s" | "--save_path" => o.save_path = value()?,
            "-S" | "--start" => o.start = value()?.parse().map_err(|_| "invalid --start".to_string())?,
            "-E" | "--end" => o.end = value()?.parse().map_err(|_| "invalid --end".to_string())?,
            other => return Err(format!("unknown option {other}")),
        }
        i += 1;
    }
    if o.operator.is_empty() {
        return Err("Error: --operator=\"some string\" argument not given, aborting.".into());
    }
    Ok(Some(o))
}
pub fn main(argv: &[String]) -> i32 {
    match parse_args(argv) {
        Ok(Some(_)) => 0,
        Ok(None) => { println!("Run blender in background mode with this script"); 0 }
        Err(e) => { eprintln!("{e}"); 1 }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn pattern_case_insensitive() {
        assert!(pattern_match("mesh.OBJ", "*.obj"));
        assert!(!pattern_match("mesh.fbx", "*.obj"));
        assert!(pattern_match("a1.svg", "a?.svg"));
    }
    #[test] fn select_slice_sorted() {
        let files = vec![PathBuf::from("b.obj"), PathBuf::from("a.obj"), PathBuf::from("c.obj")];
        assert_eq!(select_files(files, 1, 10), vec![PathBuf::from("b.obj"), PathBuf::from("c.obj")]);
    }
    #[test] fn parse_options() {
        let argv: Vec<String> = ["blender","--","--operator=bpy.ops.import_scene.obj","--path=/fe/obj",
            "--match=*.obj","--start=0","--end=10"].iter().map(|s| s.to_string()).collect();
        let o = parse_args(&argv).unwrap().unwrap();
        assert_eq!(o.operator, "bpy.ops.import_scene.obj"); assert_eq!(o.end, 10);
        assert!(parse_args(&["blender".into(), "--".into(), "--path=/x".into()]).is_err());
    }
    #[test] fn save_path() {
        assert_eq!(save_path_for(Path::new("/tmp/test"), Path::new("/fe"), Path::new("/fe/sub/m.obj")),
                   PathBuf::from("/tmp/test/sub/m.blend"));
    }
}
