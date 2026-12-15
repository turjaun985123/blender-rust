//! Rust port of `source/blender/blenkernel/intern/cachefile.cc`.
//! Cache-file datablock: layers, sequence frame remapping, filepath
//! resolution. Omitted (named): Alembic/USD native handle + reader
//! open/free (external libraries), depsgraph tagging, blend-file IO.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/cachefile.cc";
pub const ORIGINAL_LINES: u32 = 446;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheFileType { Invalid, Alembic, Usd }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VelocityUnit { Frame, Second }

#[derive(Clone, Debug, PartialEq)]
pub struct CacheFileLayer { pub filepath: String }
#[derive(Clone, Debug, PartialEq)]
pub struct CacheObjectPath { pub path: String }

#[derive(Clone, Debug)]
pub struct CacheFile {
    pub name: String,
    pub filepath: String,
    pub is_sequence: bool,
    pub override_frame: bool,
    pub frame: f32,
    pub frame_offset: i32,
    pub scale: f32,
    pub velocity_unit: VelocityUnit,
    pub velocity_name: String,
    pub object_paths: Vec<CacheObjectPath>,
    pub layers: Vec<CacheFileLayer>,
    /// 1-based, 0 = none (upstream `active_layer` char).
    pub active_layer: i32,
    pub file_type: CacheFileType,
    /// Path the (omitted) native handle was opened for; empty = no handle.
    pub handle_filepath: String,
    pub handle_open: bool,
    /// Reader slot ids registered against the handle.
    pub handle_readers: Vec<u64>,
    pub reload_tagged: bool,
}

impl CacheFile {
    /// `cache_file_init_data` + DNA defaults.
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), filepath: String::new(), is_sequence: false,
            override_frame: false, frame: 0.0, frame_offset: 0, scale: 1.0,
            velocity_unit: VelocityUnit::Second,
            velocity_name: ".velocities".into(), object_paths: Vec::new(),
            layers: Vec::new(), active_layer: 0,
            file_type: CacheFileType::Invalid, handle_filepath: String::new(),
            handle_open: false, handle_readers: Vec::new(), reload_tagged: false }
    }
    /// `cache_file_copy_data`: handle/readers never copied.
    pub fn copy_data(&self, name: &str) -> Self {
        let mut c = self.clone();
        c.name = name.into(); c.handle_open = false;
        c.handle_filepath.clear(); c.handle_readers.clear(); c
    }
    pub fn free_data(&mut self) {
        self.handle_free(); self.object_paths.clear(); self.layers.clear();
    }
    pub fn foreach_path(&self) -> &str { &self.filepath }
    /// Blend-write cleanup: runtime state cleared, layers kept.
    pub fn blend_write_prepare(&mut self) {
        self.object_paths.clear(); self.handle_open = false;
        self.handle_filepath.clear(); self.handle_readers.clear();
    }
    pub fn blend_read_prepare(&mut self) { self.blend_write_prepare(); }

    fn handle_free(&mut self) {
        self.handle_readers.clear();
        self.handle_open = false;
        self.handle_filepath.clear();
    }
    /// Reader registration half of `BKE_cachefile_reader_open`; the native
    /// reader creation itself is omitted. No-op without an open handle.
    pub fn reader_open(&mut self, reader_slot: u64) -> bool {
        if !self.handle_open { return false; }
        if !self.handle_readers.contains(&reader_slot) {
            self.handle_readers.push(reader_slot);
        }
        true
    }
    pub fn reader_free(&mut self, reader_slot: u64) {
        self.handle_readers.retain(|&r| r != reader_slot);
    }
    /// `BKE_cachefile_reload`: drop handle, tag for re-eval.
    pub fn reload(&mut self) { self.handle_free(); self.reload_tagged = true; }

    /// Type from extension, as in `BKE_cachefile_eval`.
    pub fn detect_type(filepath: &str) -> CacheFileType {
        let lower = filepath.to_ascii_lowercase();
        if lower.ends_with(".abc") { CacheFileType::Alembic }
        else if [".usd", ".usda", ".usdc", ".usdz"].iter().any(|e| lower.ends_with(e)) {
            CacheFileType::Usd
        } else { CacheFileType::Invalid }
    }
    /// `BKE_cachefile_eval` minus native handle creation: resolves the
    /// filepath, keeps the handle if unchanged, else reopens (records
    /// type/path; object_paths would be filled by the native library).
    /// Returns true if a (re)open happened.
    pub fn eval(&mut self, blend_dir: &str, ctime: f64, fps: f64,
                exists: impl Fn(&str) -> bool) -> bool {
        let Some(filepath) = self.filepath_get(blend_dir, ctime, fps, &exists)
            else { return false };
        if self.handle_filepath == filepath && self.handle_open { return false; }
        self.handle_free();
        self.object_paths.clear();
        self.file_type = Self::detect_type(&filepath);
        if self.file_type != CacheFileType::Invalid {
            self.handle_open = true;
            self.handle_filepath = filepath;
        }
        self.reload_tagged = false;
        true
    }

    /// `BKE_cachefile_filepath_get`: absolutize against blend dir, then
    /// substitute the sequence frame number (keeping digit width).
    /// Sequence files must exist (upstream returns existence).
    pub fn filepath_get(&self, blend_dir: &str, ctime: f64, fps: f64,
                        exists: impl Fn(&str) -> bool) -> Option<String> {
        let mut path = absolutize(&self.filepath, blend_dir);
        if self.is_sequence {
            if let Some((start, len, _frame)) = frame_span(&path) {
                let frame = self.time_offset(ctime, fps) as i64;
                let digits = format!("{:0width$}", frame, width = len);
                path.replace_range(start..start + len, &digits);
                return if exists(&path) { Some(path) } else { None };
            }
        }
        Some(path)
    }
    /// `BKE_cachefile_time_offset`.
    pub fn time_offset(&self, time: f64, fps: f64) -> f64 {
        let frame = if self.override_frame { self.frame as f64 } else { time };
        if self.is_sequence { frame }
        else { frame / fps - self.frame_offset as f64 / fps }
    }
    /// `BKE_cachefile_frame_offset`.
    pub fn frame_offset_at(&self, time: f64) -> f64 {
        let frame = if self.override_frame { self.frame as f64 } else { time };
        if self.is_sequence { frame } else { frame - self.frame_offset as f64 }
    }

    /// `BKE_cachefile_add_layer`: duplicate path rejected; new layer
    /// becomes active (1-based count before insertion + 1).
    pub fn add_layer(&mut self, filepath: &str) -> Option<usize> {
        if self.layers.iter().any(|l| l.filepath == filepath) { return None; }
        let idx = self.layers.len();
        self.layers.push(CacheFileLayer { filepath: filepath.into() });
        self.active_layer = idx as i32 + 1;
        Some(idx)
    }
    pub fn get_active_layer(&self) -> Option<&CacheFileLayer> {
        if self.active_layer <= 0 { return None; }
        self.layers.get((self.active_layer - 1) as usize)
    }
    /// `BKE_cachefile_remove_layer`: active reset to 0.
    pub fn remove_layer(&mut self, index: usize) -> bool {
        if index >= self.layers.len() { return false; }
        self.active_layer = 0;
        self.layers.remove(index);
        true
    }
}

pub fn bke_cachefile_add(name: &str) -> CacheFile { CacheFile::new(name) }

fn absolutize(path: &str, blend_dir: &str) -> String {
    // Blender relative paths start with "//".
    let p = path.strip_prefix("//").unwrap_or(path);
    if p.starts_with('/') || blend_dir.is_empty() { return p.to_owned(); }
    format!("{}/{}", blend_dir.trim_end_matches('/'), p)
}
/// Find trailing digit run in the filename stem: (start, len, value).
pub fn frame_span(path: &str) -> Option<(usize, usize, i64)> {
    let bytes = path.as_bytes();
    let stem_end = path.rfind('.').filter(|&d| d > path.rfind('/').map_or(0, |s| s + 1))
        .unwrap_or(path.len());
    let mut end = stem_end;
    while end > 0 && !bytes[end - 1].is_ascii_digit() { end -= 1; }
    if end == 0 { return None; }
    let mut start = end;
    while start > 0 && bytes[start - 1].is_ascii_digit() { start -= 1; }
    if start == end { return None; }
    // Digits must be at the end of the stem (allow nothing after them).
    if end != stem_end { return None; }
    Some((start, end - start, path[start..end].parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layers() {
        let mut cf = bke_cachefile_add("cf");
        assert_eq!(cf.scale, 1.0);
        assert_eq!(cf.velocity_name, ".velocities");
        assert_eq!(cf.add_layer("a.abc"), Some(0));
        assert_eq!(cf.add_layer("a.abc"), None);
        assert_eq!(cf.add_layer("b.abc"), Some(1));
        assert_eq!(cf.get_active_layer().unwrap().filepath, "b.abc");
        assert!(cf.remove_layer(0));
        assert_eq!(cf.active_layer, 0);
        assert!(cf.get_active_layer().is_none());
    }
    #[test]
    fn offsets() {
        let mut cf = CacheFile::new("x");
        cf.frame_offset = 24;
        assert!((cf.time_offset(48.0, 24.0) - 1.0).abs() < 1e-9);
        assert_eq!(cf.frame_offset_at(48.0), 24.0);
        cf.is_sequence = true;
        assert_eq!(cf.time_offset(48.0, 24.0), 48.0);
        cf.override_frame = true; cf.frame = 7.0;
        assert_eq!(cf.frame_offset_at(48.0), 7.0);
    }
    #[test]
    fn sequence_filepath_and_eval() {
        let mut cf = CacheFile::new("x");
        cf.filepath = "//cache/sim_0001.abc".into();
        cf.is_sequence = true;
        let p = cf.filepath_get("/proj", 12.0, 24.0, |_| true).unwrap();
        assert_eq!(p, "/proj/cache/sim_0012.abc");
        assert!(cf.filepath_get("/proj", 12.0, 24.0, |_| false).is_none());
        assert!(cf.eval("/proj", 12.0, 24.0, |_| true));
        assert_eq!(cf.file_type, CacheFileType::Alembic);
        assert!(!cf.eval("/proj", 12.0, 24.0, |_| true)); // unchanged
        assert!(cf.reader_open(3));
        cf.reload();
        assert!(!cf.handle_open && cf.handle_readers.is_empty());
    }
    #[test]
    fn type_detection() {
        assert_eq!(CacheFile::detect_type("a.USDZ"), CacheFileType::Usd);
        assert_eq!(CacheFile::detect_type("a.txt"), CacheFileType::Invalid);
    }
}
