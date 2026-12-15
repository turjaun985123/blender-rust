//! Rust equivalent of upstream Blender file `source/blender/io/csv/IO_csv.hh`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/csv/IO_csv.hh";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written-partial: point-cloud/report types replaced by stand-in records (see csv_reader.cc)";

/// `FILE_MAX` from BLI_path_utils.hh.
pub const FILE_MAX: usize = 1024;

#[derive(Clone, Debug, PartialEq)]
pub struct CsvImportParams {
    /// Full path to the source CSV file to import.
    pub filepath: String,
    pub delimiter: char,
    /// Reports sink id, if any.
    pub reports: Option<u64>,
}
impl Default for CsvImportParams {
    fn default() -> Self {
        Self { filepath: String::new(), delimiter: ',', reports: None }
    }
}
impl CsvImportParams {
    pub fn filepath_truncated(&self) -> &str {
        let mut end = self.filepath.len().min(FILE_MAX - 1);
        while end > 0 && !self.filepath.is_char_boundary(end) { end -= 1; }
        &self.filepath[..end]
    }
}
/// `import_csv_as_pointcloud` is defined in csv_reader.cc.
