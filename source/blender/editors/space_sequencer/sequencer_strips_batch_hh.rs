//! Batched strip-widget drawing: strip data is encoded for a dedicated
//! shader in pixel space to avoid precision loss at large frame numbers.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_strips_batch.hh";
pub const ORIGINAL_LINES: u32 = 91;
pub const STATUS: &str = "written-partial: GPU shader/uniform-buffer/batch handles are opaque ids, no GPU submission";
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl RectI { pub fn size_x(&self) -> i32 { self.xmax - self.xmin } pub fn size_y(&self) -> i32 { self.ymax - self.ymin } }
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl RectF { pub fn size_x(&self) -> f32 { self.xmax - self.xmin } pub fn size_y(&self) -> f32 { self.ymax - self.ymin } }
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct View2d { pub mask: RectI, pub cur: RectF }
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GpuHandle(pub u64);
pub type Shader = GpuHandle; pub type UniformBuf = GpuHandle; pub type Batch = GpuHandle;
pub const GPU_SEQ_FLAG_SINGLE_IMAGE: u32 = 1 << 1;
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SeqContextDrawData { pub round_radius: f32, pub pixelsize: f32, pub col_back: u32 }
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SeqStripDrawData {
    pub content_start: f32, pub content_end: f32, pub top: f32, pub bottom: f32,
    pub strip_content_top: f32, pub left_handle: f32, pub right_handle: f32,
    pub handle_width: f32, pub flags: u32, pub col_content: u32, pub col_outline: u32,
}
#[derive(Debug, Clone, PartialEq)]
pub struct StripsDrawBatch {
    pub context: SeqContextDrawData, pub strips: Vec<SeqStripDrawData>,
    pub ubo_context: Option<UniformBuf>, pub ubo_strips: Option<UniformBuf>,
    pub shader: Option<Shader>, pub batch: Option<Batch>,
    pub binding_context: i32, pub binding_strips: i32, pub strips_count: usize,
    pub view_mask_min: Float2, pub view_mask_size: Float2,
    pub view_cur_min: Float2, pub view_cur_inv_size: Float2,
}
impl StripsDrawBatch {
    pub fn pos_to_pixel_space_x(&self, x: f32) -> f32 { (self.view_mask_min.x + (x - self.view_cur_min.x) * self.view_cur_inv_size.x) * self.view_mask_size.x }
    pub fn pos_to_pixel_space_y(&self, y: f32) -> f32 { (self.view_mask_min.y + (y - self.view_cur_min.y) * self.view_cur_inv_size.y) * self.view_mask_size.y }
    pub fn size_to_pixel_space_x(&self, x: f32) -> f32 { x * self.view_cur_inv_size.x * self.view_mask_size.x }
    pub fn get_ubo_context(&self) -> Option<UniformBuf> { self.ubo_context }
}
pub fn color_pack(rgba: [u8; 4]) -> u32 { rgba[0] as u32 | (rgba[1] as u32) << 8 | (rgba[2] as u32) << 16 | (rgba[3] as u32) << 24 }
pub fn calc_strip_round_radius(pixely: f32) -> f32 {
    let h = 1.0 / pixely;
    if h < 16.0 { 0.0 } else if h < 64.0 { 4.0 } else if h < 128.0 { 6.0 } else { 8.0 }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn pack_radius() { assert_eq!(color_pack([1,2,3,4]), 0x04030201); assert_eq!(calc_strip_round_radius(1.0/100.0), 6.0); } }
