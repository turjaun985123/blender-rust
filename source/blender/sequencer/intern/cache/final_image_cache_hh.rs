//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/final_image_cache.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: ImBuf as record; implementation in final_image_cache_cc port.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/final_image_cache.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImBuf {
    pub width: i32,
    pub height: i32,
    pub memory_bytes: usize,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FinalImageKey {
    pub timeline_frame: i32,
    pub view_id: i32,
    pub display_channel: i32,
    pub image_size: [i32; 2],
}
pub trait FinalImageCacheApi {
    fn put(&mut self, timeline_frame: f32, view_id: i32, display_channel: i32,
           image_size: [i32; 2], is_render: bool, image: ImBuf);
    fn get(&self, timeline_frame: f32, view_id: i32, display_channel: i32,
           image_size: [i32; 2], is_render: bool) -> Option<&ImBuf>;
    fn invalidate_frame_range(&mut self, start: f32, end: f32);
    fn clear(&mut self);
    fn destroy(&mut self);
    fn evict(&mut self, cur_frame: i32, prefetch_range: (i32, i32),
             timeline: (i32, i32)) -> bool;
    fn image_count(&self) -> usize;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_shape() {
        let k = FinalImageKey { timeline_frame: 5, view_id: 0, display_channel: 1,
                                image_size: [64, 64] };
        assert_eq!(k.timeline_frame, 5);
    }
}
