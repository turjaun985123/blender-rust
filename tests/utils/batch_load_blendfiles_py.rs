//! Batch blend-file loader: recursive discovery, sorting, range
//! selection and sequential loading through a callback.

pub const ORIGINAL_PATH: &str = "tests/utils/batch_load_blendfiles.py";
pub const ORIGINAL_LINES: u32 = 197;
pub const STATUS: &str = "written-partial: bpy open_mainfile and timer scheduling replaced by loader callback; discovery, sorting, range and argument logic preserved";

use std::path::{Path, PathBuf};

pub fn source_dir() -> PathBuf {
    Path::new(file!()).parent().and_then(|p| p.parent()).map(|p| p.to_path_buf()).unwrap_or_default()
}
pub fn lib_dir() -> PathBuf { source_dir().join("lib") }

pub fn blend_list(path: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if !name.starts_with('.') { walk(&path, out); }
            } else if name.to_lowercase().ends_with(".blend") {
                out.push(path);
            }
        }
    }
    walk(path, &mut out);
    out
}

pub fn print_load_message(filepath: &Path, index: usize, total: usize) -> String {
    let message = format!("({}): {}", index, filepath.display());
    let rule = "=".repeat(message.len());
    let _ = total;
    format!("{}\n{}\n{}", rule, message, rule)
}

pub fn load_blend_file<F: FnMut(&Path)>(filepath: &Path, loader: &mut F) { loader(filepath); }

pub fn load_files_immediately<F: FnMut(&Path)>(blend_files: &[PathBuf], offset: usize, loader: &mut F) -> Vec<String> {
    let mut messages = Vec::new();
    for (index, filepath) in blend_files.iter().enumerate() {
        messages.push(print_load_message(filepath, index + offset, blend_files.len()));
        load_blend_file(filepath, loader);
    }
    messages
}

pub fn load_files_with_wait<F: FnMut(&Path)>(
    blend_files: &[PathBuf], offset: usize, wait: f64, loader: &mut F,
) -> Vec<String> {
    // The upstream version registers a timer per file; the stand-in walks
    // the same sequence, sleeping between loads when a wait is requested.
    let mut messages = Vec::new();
    for (index, filepath) in blend_files.iter().enumerate() {
        messages.push(print_load_message(filepath, index + offset, blend_files.len()));
        load_blend_file(filepath, loader);
        if wait > 0.0 && index + 1 < blend_files.len() {
            std::thread::sleep(std::time::Duration::from_secs_f64(wait));
        }
    }
    messages
}

pub fn argparse_handle_int_range(value: &str) -> Result<(i64, i64), String> {
    let (first, rest) = value.split_once(':').ok_or_else(|| "Expected a \":\" separator!".to_string())?;
    let parse = |s: &str| s.trim().parse::<i64>().map_err(|_| format!("Expected two integers: {:?}", value));
    Ok((parse(first)?, parse(rest)?))
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SortBy { Path, Size }
pub fn sort_files(files: &mut [PathBuf], sort_by: SortBy) {
    match sort_by {
        SortBy::Path => files.sort(),
        SortBy::Size => files.sort_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    pub blend_dir: String,
    pub files_range: Option<(i64, i64)>,
    pub files_sort_by: SortBy,
    pub wait: f64,
}
impl Default for Args {
    fn default() -> Self { Self { blend_dir: String::new(), files_range: None, files_sort_by: SortBy::Path, wait: 0.0 } }
}
pub fn argparse_create(argv: &[String]) -> Result<Args, String> {
    let mut args = Args::default();
    let mut i = 0;
    while i < argv.len() {
        match argv[i].as_str() {
            "--blend-dir" => { i += 1; args.blend_dir = argv.get(i).cloned().ok_or("missing --blend-dir value")?; }
            "--range" => { i += 1; args.files_range = Some(argparse_handle_int_range(argv.get(i).ok_or("missing --range value")?)?); }
            "--sort-by" => {
                i += 1;
                args.files_sort_by = match argv.get(i).map(|s| s.as_str()) {
                    Some("PATH") => SortBy::Path,
                    Some("SIZE") => SortBy::Size,
                    other => return Err(format!("invalid sort method {:?}", other)),
                };
            }
            "--wait" => { i += 1; args.wait = argv.get(i).and_then(|v| v.parse().ok()).ok_or("invalid --wait value")?; }
            other => return Err(format!("unknown argument {}", other)),
        }
        i += 1;
    }
    if args.blend_dir.is_empty() { return Err("--blend-dir is required".into()); }
    Ok(args)
}

pub fn select_range(files: Vec<PathBuf>, range: Option<(i64, i64)>) -> (Vec<PathBuf>, usize) {
    match range {
        None => (files, 0),
        Some((start, end)) => {
            let start = start.max(0) as usize;
            let end = (end.max(0) as usize).min(files.len());
            if start >= end { (Vec::new(), start) } else { (files[start..end].to_vec(), start) }
        }
    }
}

pub fn main_with<F: FnMut(&Path)>(argv: &[String], loader: &mut F) -> i32 {
    let args = match argparse_create(argv) { Ok(a) => a, Err(e) => { eprintln!("{}", e); return 2; } };
    let blend_dir = Path::new(&args.blend_dir);
    if !blend_dir.exists() {
        eprintln!("Path {:?} not found!", args.blend_dir);
        return 1;
    }
    let mut blend_files = blend_list(blend_dir);
    if blend_files.is_empty() {
        eprintln!("No blend files in {:?}!", args.blend_dir);
        return 1;
    }
    println!("Found {} files within {:?}", blend_files.len(), args.blend_dir);
    sort_files(&mut blend_files, args.files_sort_by);
    let (blend_files, offset) = select_range(blend_files, args.files_range);
    if args.files_range.is_some() {
        println!("Using a sub-range of {}", blend_files.len());
    }
    if args.wait > 0.0 {
        load_files_with_wait(&blend_files, offset, args.wait, loader);
    } else {
        load_files_immediately(&blend_files, offset, loader);
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn int_range_parsing() {
        assert_eq!(argparse_handle_int_range("2:5"), Ok((2, 5)));
        assert!(argparse_handle_int_range("2").is_err());
        assert!(argparse_handle_int_range("a:b").is_err());
    }
    #[test]
    fn range_selection_offsets() {
        let files: Vec<PathBuf> = (0..5).map(|i| PathBuf::from(format!("{}.blend", i))).collect();
        let (selected, offset) = select_range(files, Some((1, 3)));
        assert_eq!(offset, 1);
        assert_eq!(selected.len(), 2);
    }
    #[test]
    fn load_sequence_reports_and_loads() {
        let files = vec![PathBuf::from("a.blend"), PathBuf::from("b.blend")];
        let mut loaded = Vec::new();
        let messages = load_files_immediately(&files, 0, &mut |p| loaded.push(p.to_path_buf()));
        assert_eq!(loaded.len(), 2);
        assert!(messages[0].contains("a.blend"));
    }
}
