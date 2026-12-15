//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/intra_frame_cache.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: SeqResult as record; implementation in intra_frame_cache_cc port.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/intra_frame_cache.hh";
pub const ORIGINAL_LINES: u32 = 45;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image_id: Option<u64>,
    pub width: i32,
    pub height: i32,
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image_id.is_some() }
}
pub trait IntraFrameCacheApi {
    fn get_preprocessed(&self, strip_id: u64) -> SeqResult;
    fn get_composite(&self, strip_id: u64) -> SeqResult;
    fn put_preprocessed(&mut self, strip_id: u64, channel: i32, result: SeqResult);
    fn put_composite(&mut self, strip_id: u64, channel: i32, result: SeqResult);
    fn destroy(&mut self);
    fn invalidate_strip(&mut self, strip_id: u64, channel: i32);
    fn invalidate_all(&mut self);
    fn set_cur_frame(&mut self, frame: f32, view_id: i32, width: i32, height: i32,
                     is_render: bool);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validity() {
        assert!(!SeqResult::default().is_valid());
        assert!(SeqResult { image_id: Some(1), ..Default::default() }.is_valid());
    }
}
