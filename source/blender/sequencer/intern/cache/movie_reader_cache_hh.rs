//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/movie_reader_cache.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: MovieReader/ImBuf as records; implementation in movie_reader_cache_cc port.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/movie_reader_cache.hh";
pub const ORIGINAL_LINES: u32 = 89;
pub const STATUS: &str = "written-partial";

pub const IMB_PROXY_NONE: i32 = 0;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImBuf { pub width: i32, pub height: i32, pub frame_index: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovieReader {
    pub filepath: String,
    pub initialized: bool,
    pub valid: bool,
    pub frame_index: i32,
    pub multiview_suffix: String,
    pub proxy_dir: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MovieReaderAccessor {
    pub entry_index: Option<usize>,
    pub reader: Option<MovieReader>,
    pub uses_multiview: bool,
}
impl MovieReaderAccessor {
    pub fn is_valid(&self) -> bool { self.reader.is_some() }
    pub fn uses_multiview_filepath(&self) -> bool { self.uses_multiview }
    pub fn reader(&self) -> Option<&MovieReader> { self.reader.as_ref() }
}
pub trait MovieReaderCacheApi {
    fn acquire(&mut self, filepath: &str, frame_index: i32) -> MovieReaderAccessor;
    fn acquire_view(&mut self, filepath: &str, view_id: i32, frame_index: i32)
        -> MovieReaderAccessor;
    fn acquire_any(&mut self, filepath: &str) -> MovieReaderAccessor;
    fn can_produce_frames(&mut self, filepath: &str) -> bool;
    fn invalidate(&mut self, filepath: &str);
    fn clear(&mut self);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accessor_validity() {
        assert!(!MovieReaderAccessor::default().is_valid());
    }
}
