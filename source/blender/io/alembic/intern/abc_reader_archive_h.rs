//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_archive.h`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_archive.h";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: Alembic IArchive and file streams behind ArchiveReaderProvider trait; TimeInfo logic preserved";

#[derive(Clone, Copy, Debug)]
pub struct TimeInfo {
    pub min_time: f64,
    pub max_time: f64,
}
impl Default for TimeInfo {
    fn default() -> Self {
        Self { min_time: f64::MAX, max_time: -f64::MAX }
    }
}
impl TimeInfo {
    pub fn is_valid(&self) -> bool {
        self.min_time <= self.max_time && self.min_time != f64::MAX && self.max_time != -f64::MAX
    }
    pub fn extend(&mut self, other: &TimeInfo) {
        if other.is_valid() {
            self.min_time = self.min_time.min(other.min_time);
            self.max_time = self.max_time.max(other.max_time);
        }
    }
}
/// Top object of an opened archive (stand-in IObject).
#[derive(Clone, Debug, Default)]
pub struct AbcTopObject {
    pub path: String,
    pub child_names: Vec<String>,
}
/// External Alembic surface: opening archives (possibly a sequence of
/// files merged into one reader) and querying archive metadata.
pub trait ArchiveReaderProvider {
    fn open_archive(&mut self, filename: &str) -> Option<AbcTopObject>;
    fn archive_version_prior_44(&self, filename: &str) -> bool;
    fn time_info(&self, filename: &str) -> TimeInfo;
}
#[derive(Clone, Debug, Default)]
pub struct ArchiveReader {
    pub filenames: Vec<String>,
    pub top: Option<AbcTopObject>,
    pub valid: bool,
}
impl ArchiveReader {
    /// Open one archive, or merge several sequence files into one reader.
    pub fn get<P: ArchiveReaderProvider>(provider: &mut P, filenames: &[&str]) -> Option<Self> {
        if filenames.is_empty() {
            return None;
        }
        let mut top = None;
        for filename in filenames {
            match provider.open_archive(filename) {
                Some(opened) => {
                    if top.is_none() {
                        top = Some(opened);
                    }
                }
                None => return None,
            }
        }
        Some(Self {
            filenames: filenames.iter().map(|s| s.to_string()).collect(),
            top,
            valid: true,
        })
    }
    pub fn valid(&self) -> bool { self.valid && self.top.is_some() }
    pub fn get_top(&self) -> Option<&AbcTopObject> { self.top.as_ref() }
    pub fn is_blender_archive_version_prior_44<P: ArchiveReaderProvider>(&self, provider: &P) -> bool {
        self.filenames.first().map(|f| provider.archive_version_prior_44(f)).unwrap_or(false)
    }
    pub fn get_time_info<P: ArchiveReaderProvider>(&self, provider: &P) -> TimeInfo {
        let mut info = TimeInfo::default();
        for filename in &self.filenames {
            info.extend(&provider.time_info(filename));
        }
        info
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake;
    impl ArchiveReaderProvider for Fake {
        fn open_archive(&mut self, filename: &str) -> Option<AbcTopObject> {
            if filename.ends_with(".abc") {
                Some(AbcTopObject { path: "/".into(), child_names: vec!["Cube".into()] })
            } else {
                None
            }
        }
        fn archive_version_prior_44(&self, _f: &str) -> bool { false }
        fn time_info(&self, _f: &str) -> TimeInfo { TimeInfo { min_time: 0.0, max_time: 2.0 } }
    }
    #[test]
    fn open_and_time_info() {
        let mut provider = Fake;
        assert!(ArchiveReader::get(&mut provider, &[]).is_none());
        assert!(ArchiveReader::get(&mut provider, &["x.txt"]).is_none());
        let reader = ArchiveReader::get(&mut provider, &["a.abc", "b.abc"]).unwrap();
        assert!(reader.valid());
        assert_eq!(reader.get_top().unwrap().child_names, vec!["Cube".to_string()]);
        let info = reader.get_time_info(&provider);
        assert!(info.is_valid());
        assert_eq!(info.max_time, 2.0);
    }
}
