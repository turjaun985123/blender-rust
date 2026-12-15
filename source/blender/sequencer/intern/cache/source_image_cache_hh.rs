//! Rust port of upstream Blender file `source/blender/sequencer/intern/cache/source_image_cache.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: SeqResult/RenderData as records; implementation in source_image_cache_cc port.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/cache/source_image_cache.hh";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image_id: Option<u64>,
    pub width: i32,
    pub height: i32,
    pub memory_bytes: usize,
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image_id.is_some() }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderContextLite {
    pub skip_cache: bool,
    pub view_id: i32,
    pub rectx: i32,
    pub recty: i32,
    pub is_render: bool,
    pub scene_draw_type: i32,
}
pub trait SourceImageCacheApi {
    fn put(&mut self, context: &RenderContextLite, strip_id: u64, strip_start: f32,
           source_frame: f32, timeline_frame: f32, image: SeqResult);
    fn get(&mut self, context: &RenderContextLite, strip_id: u64, source_frame: f32,
           strip_is_effect_or_scene_or_meta: bool) -> SeqResult;
    fn invalidate_strip(&mut self, strip_id: u64);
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
    fn validity() {
        assert!(!SeqResult::default().is_valid());
    }
}
