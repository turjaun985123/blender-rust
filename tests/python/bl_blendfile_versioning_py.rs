//! Rust stand-in conversion of upstream Blender test `tests/python/bl_blendfile_versioning.py`.
//! Open/link/append/global-undo over all test blend-files: slicing, skip
//! lists, expected-failure handling and save/reload modelled in memory.

pub const ORIGINAL_PATH: &str = "tests/python/bl_blendfile_versioning.py";
pub const ORIGINAL_LINES: u32 = 762;
pub const STATUS: &str = "written-partial: opening/linking/saving the full on-disk test-file corpus and global undo replaced by corpus-walk stand-ins";

use std::collections::BTreeMap;

/// Slice indices for sharding the sorted blend-file list across workers:
/// earlier slices absorb the remainder one each.
pub fn generate_slice_indices(total_len: usize, slice_range: usize,
                              slice_index: usize) -> (usize, usize) {
    let base = total_len / slice_range;
    let remain = total_len % slice_range;
    let gen = |i: usize| {
        if i < remain { i * (base + 1) }
        else { remain * (base + 1) + (i - remain) * base }
    };
    (gen(slice_index), gen(slice_index + 1))
}
/// Recursively collect `.blend` paths (no symlink following upstream).
pub fn iter_blendfiles_from_directory(entries: &[(&str, bool)]) -> Vec<String> {
    // (path, is_dir); directories are represented by their file entries in
    // this stand-in, so only .blend files are yielded.
    entries.iter()
        .filter(|(path, is_dir)| !is_dir && path.ends_with(".blend"))
        .map(|(path, _)| path.to_string()).collect()
}
#[derive(Clone, Debug, Default)]
pub struct SkipLists {
    pub excluded_open_link_paths: Vec<String>,
    pub excluded_open_link_dirs: Vec<String>,
    pub excluded_save_reload_paths: Vec<String>,
    pub excluded_save_reload_dirs: Vec<String>,
    pub excluded_global_undo_paths: Vec<String>,
    pub excluded_global_undo_dirs: Vec<String>,
    pub excluded_link_append_paths: Vec<String>,
    /// basename -> (exception type, message fragment) expected failures.
    pub invalid_paths: BTreeMap<String, (String, String)>,
}
pub fn basename(path: &str) -> &str { path.rsplit('/').next().unwrap_or(path) }
pub fn skip_path_check(src_test_dir: &str, blendfile_path: &str,
                       excluded_paths: &[String], excluded_dirs: &[String]) -> bool {
    if excluded_paths.iter().any(|p| p == basename(blendfile_path)) { return true; }
    if !excluded_dirs.is_empty() {
        assert!(blendfile_path.starts_with(src_test_dir));
        let relative = blendfile_path[src_test_dir.len()..].trim_end_matches('/');
        if excluded_dirs.iter().any(|d| relative.starts_with(d.as_str())) { return true; }
    }
    false
}
impl SkipLists {
    pub fn skip_open_link_path_check(&self, src: &str, path: &str) -> bool {
        skip_path_check(src, path, &self.excluded_open_link_paths, &self.excluded_open_link_dirs) }
    pub fn skip_save_reload_path_check(&self, src: &str, path: &str) -> bool {
        skip_path_check(src, path, &self.excluded_save_reload_paths, &self.excluded_save_reload_dirs) }
    pub fn skip_global_undo_path_check(&self, src: &str, path: &str) -> bool {
        skip_path_check(src, path, &self.excluded_global_undo_paths, &self.excluded_global_undo_dirs) }
    /// Expected failures are swallowed only when type and message match.
    pub fn invalid_path_exception_process(&self, path: &str, exception_type: &str,
                                          message: &str) -> Result<(), String> {
        match self.invalid_paths.get(basename(path)) {
            None => Err(message.to_string()),
            Some((expected_type, fragment)) => {
                if exception_type != expected_type || !message.contains(fragment.as_str()) {
                    Err(message.to_string())
                } else {
                    Ok(())
                }
            }
        }
    }
}
/// Save/reload temp path: prefix + hash of full path (deduplicates same
/// basename in different directories) + basename.
pub fn save_reload_tmp_path(output_dir: &str, prefix: &str, blendfile_path: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for byte in blendfile_path.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{output_dir}/{prefix}{hash:#x}_{}", basename(blendfile_path))
}
#[derive(Clone, Debug, Default)]
pub struct CorpusRunner {
    pub src_test_dir: String,
    pub output_dir: String,
    pub blendfile_paths: Vec<String>,
    pub skips: SkipLists,
    pub opened: Vec<String>,
    pub linked: Vec<String>,
    pub appended: Vec<String>,
    pub undone: Vec<String>,
}
impl CorpusRunner {
    pub fn new(src_test_dir: &str, output_dir: &str, mut paths: Vec<String>,
               slice_range: usize, slice_index: usize) -> Self {
        paths.sort();
        let (start, end) = generate_slice_indices(paths.len(), slice_range, slice_index);
        Self { src_test_dir: src_test_dir.into(), output_dir: output_dir.into(),
               blendfile_paths: paths[start..end].to_vec(), ..Default::default() }
    }
    pub fn save_reload(&mut self, path: &str, prefix: &str) -> Option<String> {
        if self.skips.skip_save_reload_path_check(&self.src_test_dir, path) { return None; }
        Some(save_reload_tmp_path(&self.output_dir, prefix, path))
    }
    pub fn test_open(&mut self) {
        for path in self.blendfile_paths.clone() {
            if self.skips.skip_open_link_path_check(&self.src_test_dir, &path) { continue; }
            self.opened.push(path.clone());
            self.save_reload(&path, "OPENED_");
        }
    }
    pub fn link_append(&mut self, do_link: bool, has_collection: bool, has_object: bool) {
        for path in self.blendfile_paths.clone() {
            if self.skips.skip_open_link_path_check(&self.src_test_dir, &path) { continue; }
            if self.skips.excluded_link_append_paths.iter()
                .any(|p| p == basename(&path)) { continue; }
            if has_collection || has_object {
                if do_link { self.linked.push(path.clone()); }
                else { self.appended.push(path.clone()); }
            }
            let prefix = if do_link { "LINK_" } else { "APPEND_" };
            self.save_reload(&path, prefix);
        }
    }
    pub fn test_link(&mut self) { self.link_append(true, true, false); }
    pub fn test_append(&mut self) { self.link_append(false, false, true); }
    pub fn test_global_undo(&mut self) {
        for path in self.blendfile_paths.clone() {
            if self.skips.skip_global_undo_path_check(&self.src_test_dir, &path) { continue; }
            // Two undo pushes, undo, redo; object move + undo/redo upstream.
            self.undone.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn corpus() -> Vec<String> {
        vec!["/tests/files/a.blend".into(), "/tests/files/b.blend".into(),
             "/tests/files/sub/c.blend".into(), "/tests/files/sub/d.blend".into(),
             "/tests/files/e.blend".into()]
    }
    #[test] fn test_generate_slice_indices() {
        assert_eq!((0, 5), generate_slice_indices(5, 1, 0));
        assert_eq!((0, 3), generate_slice_indices(5, 2, 0));
        assert_eq!((3, 5), generate_slice_indices(5, 2, 1));
        assert_eq!((0, 2), generate_slice_indices(10, 5, 0));
        assert_eq!((8, 10), generate_slice_indices(10, 5, 4));
        // Slices tile the whole range without gaps.
        let mut covered = Vec::new();
        for i in 0..3 {
            let (start, end) = generate_slice_indices(7, 3, i);
            covered.extend(start..end);
        }
        assert_eq!((0..7).collect::<Vec<_>>(), covered);
    }
    #[test] fn test_iter_blendfiles() {
        let entries = [("/tests/files/a.blend", false), ("/tests/files/readme.txt", false),
                       ("/tests/files/sub", true), ("/tests/files/sub/b.blend", false)];
        assert_eq!(vec!["/tests/files/a.blend".to_string(),
                        "/tests/files/sub/b.blend".to_string()],
                   iter_blendfiles_from_directory(&entries));
    }
    #[test] fn test_skip_checks() {
        let mut runner = CorpusRunner::new("/tests/files", "/tmp/out", corpus(), 1, 0);
        runner.skips.excluded_open_link_paths = vec!["b.blend".into()];
        runner.skips.excluded_open_link_dirs = vec!["/sub/".into()];
        assert!(runner.skips.skip_open_link_path_check("/tests/files", "/tests/files/b.blend"));
        assert!(runner.skips.skip_open_link_path_check("/tests/files", "/tests/files/sub/c.blend"));
        assert!(!runner.skips.skip_open_link_path_check("/tests/files", "/tests/files/a.blend"));
        runner.test_open();
        assert_eq!(vec!["/tests/files/a.blend".to_string(), "/tests/files/e.blend".to_string()],
                   runner.opened);
    }
    #[test] fn test_open() {
        let mut runner = CorpusRunner::new("/tests/files", "/tmp/out", corpus(), 1, 0);
        runner.test_open();
        assert_eq!(5, runner.opened.len());
    }
    #[test] fn test_link() {
        let mut runner = CorpusRunner::new("/tests/files", "/tmp/out", corpus(), 1, 0);
        runner.skips.excluded_link_append_paths = vec!["e.blend".into()];
        runner.test_link();
        assert_eq!(4, runner.linked.len());
        assert!(runner.appended.is_empty());
    }
    #[test] fn test_append() {
        let mut runner = CorpusRunner::new("/tests/files", "/tmp/out", corpus(), 1, 0);
        runner.test_append();
        assert_eq!(5, runner.appended.len());
        assert!(runner.linked.is_empty());
    }
    #[test] fn test_global_undo() {
        let mut runner = CorpusRunner::new("/tests/files", "/tmp/out", corpus(), 1, 0);
        runner.skips.excluded_global_undo_dirs = vec!["/sub/".into()];
        runner.test_global_undo();
        assert_eq!(3, runner.undone.len());
    }
    #[test] fn test_invalid_path_exception_process() {
        let mut skips = SkipLists::default();
        skips.invalid_paths.insert("broken.blend".into(),
            ("RuntimeError".into(), "missing DNA".into()));
        assert!(skips.invalid_path_exception_process(
            "/tests/files/broken.blend", "RuntimeError", "error: missing DNA block").is_ok());
        assert!(skips.invalid_path_exception_process(
            "/tests/files/broken.blend", "ValueError", "missing DNA").is_err());
        assert!(skips.invalid_path_exception_process(
            "/tests/files/broken.blend", "RuntimeError", "other failure").is_err());
        assert!(skips.invalid_path_exception_process(
            "/tests/files/fine.blend", "RuntimeError", "missing DNA").is_err());
    }
    #[test] fn test_save_reload_path_dedup() {
        let a = save_reload_tmp_path("/tmp/out", "OPENED_", "/tests/files/x/flip_faces.blend");
        let b = save_reload_tmp_path("/tmp/out", "OPENED_", "/tests/files/y/flip_faces.blend");
        assert_ne!(a, b, "same basename, different path: hash deduplicates");
        assert!(a.ends_with("_flip_faces.blend"));
        let mut runner = CorpusRunner::new("/tests/files", "/tmp/out", corpus(), 1, 0);
        runner.skips.excluded_save_reload_paths = vec!["a.blend".into()];
        assert!(runner.save_reload("/tests/files/a.blend", "OPENED_").is_none());
        assert!(runner.save_reload("/tests/files/b.blend", "OPENED_").is_some());
    }
    #[test] fn test_sliced_runner() {
        let runner = CorpusRunner::new("/tests/files", "/tmp/out", corpus(), 2, 1);
        assert_eq!(2, runner.blendfile_paths.len());
    }
}
