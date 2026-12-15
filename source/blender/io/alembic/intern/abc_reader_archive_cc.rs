//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_archive.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_archive.cc";
pub const ORIGINAL_LINES: u32 = 173;
pub const STATUS: &str = "written-partial: Alembic Ogawa/layer archive opening behind ArchiveReaderProvider trait; sequence merging, HDF5 detection and version check preserved";

pub const HDF5_HEADER: [u8; 4] = [0x89, b'H', b'D', b'F'];
pub const BLENDER_VERSION_PRIOR_44_THRESHOLD: &str = "v4.4";
#[derive(Clone, Copy, Debug)]
pub struct TimeInfo {
    pub min_time: f64,
    pub max_time: f64,
}
impl Default for TimeInfo {
    fn default() -> Self { Self { min_time: f64::MAX, max_time: -f64::MAX } }
}
impl TimeInfo {
    pub fn is_valid(&self) -> bool {
        self.min_time <= self.max_time && self.min_time != f64::MAX && self.max_time != -f64::MAX
    }
}
#[derive(Clone, Debug, Default)]
pub struct ArchiveMetadata {
    pub application_name: String,
    pub blender_version: String,
}
#[derive(Clone, Debug, Default)]
pub struct OpenedArchive {
    pub top_child_names: Vec<String>,
    pub metadata: ArchiveMetadata,
    pub time_info: TimeInfo,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveOpenError {
    UnableToOpen,
    UnableToRead,
    UnknownFormat,
    ObsoleteHdf5,
}
/// Classify a failed open from the first four file bytes.
pub fn classify_open_failure(header: Option<[u8; 4]>) -> ArchiveOpenError {
    match header {
        None => ArchiveOpenError::UnableToOpen,
        Some(bytes) => {
            if &bytes[1..4] != b"HDF" {
                ArchiveOpenError::UnknownFormat
            } else {
                ArchiveOpenError::ObsoleteHdf5
            }
        }
    }
}
pub trait ArchiveReaderProvider {
    /// Make `filename` absolute relative to the blend file path.
    fn absolute_path(&self, filename: &str) -> String;
    fn open_ogawa_archive(&mut self, filename: &str) -> Result<OpenedArchive, ArchiveOpenError>;
    fn merge_layer_archives(&mut self, archives: Vec<OpenedArchive>) -> OpenedArchive;
    fn report_open_error(&mut self, filename: &str, error: ArchiveOpenError);
}
#[derive(Clone, Debug)]
pub struct ArchiveReader {
    pub archive: Option<OpenedArchive>,
    pub reader_count: usize,
}
impl ArchiveReader {
    fn open_single<P: ArchiveReaderProvider>(provider: &mut P, filename: &str) -> Option<OpenedArchive> {
        let abs = provider.absolute_path(filename);
        match provider.open_ogawa_archive(&abs) {
            Ok(archive) => Some(archive),
            Err(error) => {
                provider.report_open_error(&abs, error);
                None
            }
        }
    }
    /// Open all valid files; one archive is used directly, several are
    /// layered into a single reader. Invalid files are skipped.
    pub fn get<P: ArchiveReaderProvider>(provider: &mut P, filenames: &[&str]) -> Option<Self> {
        let mut archives = Vec::new();
        for filename in filenames {
            if let Some(archive) = Self::open_single(provider, filename) {
                archives.push(archive);
            }
        }
        match archives.len() {
            0 => None,
            1 => Some(Self { archive: archives.into_iter().next(), reader_count: 1 }),
            count => Some(Self { archive: Some(provider.merge_layer_archives(archives)), reader_count: count }),
        }
    }
    pub fn valid(&self) -> bool { self.archive.is_some() }
    pub fn get_top_child_names(&self) -> Vec<String> {
        self.archive.as_ref().map(|a| a.top_child_names.clone()).unwrap_or_default()
    }
    pub fn is_blender_archive_version_prior_44(&self) -> bool {
        match &self.archive {
            Some(archive) if archive.metadata.application_name == "Blender" => {
                archive.metadata.blender_version.as_str() < BLENDER_VERSION_PRIOR_44_THRESHOLD
            }
            _ => false,
        }
    }
    pub fn get_time_info(&self) -> TimeInfo {
        self.archive.as_ref().map(|a| a.time_info).unwrap_or_default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct Fake { errors: u32 }
    impl ArchiveReaderProvider for Fake {
        fn absolute_path(&self, filename: &str) -> String { filename.to_string() }
        fn open_ogawa_archive(&mut self, filename: &str) -> Result<OpenedArchive, ArchiveOpenError> {
            if filename.ends_with(".abc") {
                Ok(OpenedArchive {
                    top_child_names: vec!["Cube".into()],
                    metadata: ArchiveMetadata { application_name: "Blender".into(), blender_version: "v4.2".into() },
                    time_info: TimeInfo { min_time: 0.0, max_time: 1.0 },
                })
            } else {
                Err(ArchiveOpenError::UnknownFormat)
            }
        }
        fn merge_layer_archives(&mut self, archives: Vec<OpenedArchive>) -> OpenedArchive {
            archives.into_iter().next().unwrap()
        }
        fn report_open_error(&mut self, _f: &str, _e: ArchiveOpenError) { self.errors += 1; }
    }
    #[test]
    fn sequence_merging_and_version() {
        let mut provider = Fake::default();
        assert!(ArchiveReader::get(&mut provider, &["x.txt"]).is_none());
        let reader = ArchiveReader::get(&mut provider, &["a.abc", "bad.txt", "b.abc"]).unwrap();
        assert_eq!(reader.reader_count, 2);
        assert!(reader.valid());
        assert!(reader.is_blender_archive_version_prior_44());
        assert!(reader.get_time_info().is_valid());
        assert_eq!(provider.errors, 2);
    }
    #[test]
    fn hdf5_classification() {
        assert_eq!(classify_open_failure(Some(HDF5_HEADER)), ArchiveOpenError::ObsoleteHdf5);
        assert_eq!(classify_open_failure(Some([0, 1, 2, 3])), ArchiveOpenError::UnknownFormat);
        assert_eq!(classify_open_failure(None), ArchiveOpenError::UnableToOpen);
    }
}
