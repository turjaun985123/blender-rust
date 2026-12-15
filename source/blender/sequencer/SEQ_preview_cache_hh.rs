//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_preview_cache.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: GPU textures as ids; slot logic in intern/cache/preview_cache port.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_preview_cache.hh";
pub const ORIGINAL_LINES: u32 = 38;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GpuTexture { pub id: u64, pub width: i32, pub height: i32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewCacheKey {
    pub timeline_frame: i32,
    pub view_id: i32,
    pub display_channel: i32,
    pub width: i32,
    pub height: i32,
}
pub trait PreviewCacheApi {
    fn get_gpu_texture(&mut self, key: PreviewCacheKey) -> Option<GpuTexture>;
    fn set_gpu_texture(&mut self, key: PreviewCacheKey, texture: GpuTexture);
    fn get_gpu_scope_texture(&mut self, key: PreviewCacheKey) -> Option<GpuTexture>;
    fn set_gpu_scope_texture(&mut self, key: PreviewCacheKey, texture: GpuTexture);
    fn invalidate(&mut self);
    fn destroy(&mut self);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn key_equality() {
        let k = PreviewCacheKey { timeline_frame: 1, view_id: 0, display_channel: 2,
                                  width: 64, height: 64 };
        assert_eq!(k, k);
    }
}
