//! Implementation of the batched strip-widget draw data producer.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_strips_batch.cc";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written-partial: GPU shader/uniform-buffer creation and instanced draw replaced by recorded flush commands";
pub const GPU_SEQ_STRIP_DRAW_DATA_LEN: usize = 256;
pub const GPU_SEQ_FLAG_SINGLE_IMAGE: u32 = 1 << 1;
#[derive(Debug, Clone, Copy, Default, PartialEq)] pub struct Float2 { pub x: f32, pub y: f32 }
#[derive(Debug, Clone, Copy, Default, PartialEq)] pub struct RectI { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
#[derive(Debug, Clone, Copy, Default, PartialEq)] pub struct RectF { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
#[derive(Debug, Clone, Copy, Default, PartialEq)] pub struct View2d { pub mask: RectI, pub cur: RectF }
#[derive(Debug, Clone, Copy, Default, PartialEq)] pub struct SeqContextDrawData { pub round_radius: f32, pub pixelsize: f32, pub col_back: u32 }
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SeqStripDrawData { pub content_start: f32, pub content_end: f32, pub top: f32, pub bottom: f32, pub strip_content_top: f32, pub left_handle: f32, pub right_handle: f32, pub handle_width: f32, pub flags: u32, pub col_content: u32, pub col_outline: u32 }
pub fn color_pack(rgba: [u8; 4]) -> u32 { rgba[0] as u32 | (rgba[1] as u32) << 8 | (rgba[2] as u32) << 16 | (rgba[3] as u32) << 24 }
pub fn calc_strip_round_radius(pixely: f32) -> f32 { let h = 1.0 / pixely; if h < 16.0 { 0.0 } else if h < 64.0 { 4.0 } else if h < 128.0 { 6.0 } else { 8.0 } }
#[derive(Debug, Clone, PartialEq)]
pub struct FlushCommand { pub instance_count: usize, pub strips: Vec<SeqStripDrawData>, pub context: SeqContextDrawData }
#[derive(Debug, Clone, PartialEq)]
pub struct StripsDrawBatch {
    pub context: SeqContextDrawData, strips: Vec<SeqStripDrawData>, pub strips_count: usize,
    pub view_mask_min: Float2, pub view_mask_size: Float2, pub view_cur_min: Float2, pub view_cur_inv_size: Float2,
    pub flushed: Vec<FlushCommand>,
}
impl StripsDrawBatch {
    pub fn new(v2d: &View2d, pixelsize: f32, back_color: [u8; 4]) -> Self {
        let mask_size = Float2 { x: (v2d.mask.xmax - v2d.mask.xmin + 1) as f32, y: (v2d.mask.ymax - v2d.mask.ymin + 1) as f32 };
        let cur_size = Float2 { x: v2d.cur.xmax - v2d.cur.xmin, y: v2d.cur.ymax - v2d.cur.ymin };
        let pixely = cur_size.y / mask_size.y;
        let mut col = back_color; col[3] = 255;
        Self { context: SeqContextDrawData { round_radius: calc_strip_round_radius(pixely), pixelsize, col_back: color_pack(col) },
            strips: vec![SeqStripDrawData::default(); GPU_SEQ_STRIP_DRAW_DATA_LEN], strips_count: 0,
            view_mask_min: Float2 { x: v2d.mask.xmin as f32, y: v2d.mask.ymin as f32 }, view_mask_size: mask_size,
            view_cur_min: Float2 { x: v2d.cur.xmin, y: v2d.cur.ymin },
            view_cur_inv_size: Float2 { x: 1.0 / cur_size.x, y: 1.0 / cur_size.y }, flushed: Vec::new() }
    }
    pub fn pos_to_pixel_space_x(&self, x: f32) -> f32 { (self.view_mask_min.x + (x - self.view_cur_min.x) * self.view_cur_inv_size.x) * self.view_mask_size.x }
    pub fn pos_to_pixel_space_y(&self, y: f32) -> f32 { (self.view_mask_min.y + (y - self.view_cur_min.y) * self.view_cur_inv_size.y) * self.view_mask_size.y }
    pub fn size_to_pixel_space_x(&self, x: f32) -> f32 { x * self.view_cur_inv_size.x * self.view_mask_size.x }
    #[allow(clippy::too_many_arguments)]
    pub fn add_strip(&mut self, content_start: f32, content_end: f32, top: f32, bottom: f32, content_top: f32, left_handle: f32, right_handle: f32, handle_width: f32, single_image: bool) -> &mut SeqStripDrawData {
        if self.strips_count == GPU_SEQ_STRIP_DRAW_DATA_LEN { self.flush_batch(); }
        let idx = self.strips_count; self.strips_count += 1;
        let data = SeqStripDrawData { content_start: self.pos_to_pixel_space_x(content_start), content_end: self.pos_to_pixel_space_x(content_end),
            top: self.pos_to_pixel_space_y(top), bottom: self.pos_to_pixel_space_y(bottom),
            strip_content_top: self.pos_to_pixel_space_y(content_top), left_handle: self.pos_to_pixel_space_x(left_handle),
            right_handle: self.pos_to_pixel_space_x(right_handle), handle_width: self.size_to_pixel_space_x(handle_width),
            flags: if single_image { GPU_SEQ_FLAG_SINGLE_IMAGE } else { 0 }, ..Default::default() };
        self.strips[idx] = data; &mut self.strips[idx]
    }
    pub fn flush_batch(&mut self) {
        if self.strips_count == 0 { return; }
        let strips = self.strips[..self.strips_count].to_vec();
        self.flushed.push(FlushCommand { instance_count: self.strips_count, strips, context: self.context });
        self.strips_count = 0;
    }
    pub fn finish(mut self) -> Vec<FlushCommand> { self.flush_batch(); self.flushed }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn batch_flushes_at_capacity() {
    let v = View2d { mask: RectI{xmin:0,xmax:999,ymin:0,ymax:99}, cur: RectF{xmin:0.0,xmax:100.0,ymin:0.0,ymax:10.0} };
    let mut b = StripsDrawBatch::new(&v, 1.0, [10,20,30,0]);
    for _ in 0..=GPU_SEQ_STRIP_DRAW_DATA_LEN { b.add_strip(0.0,10.0,2.0,1.0,2.0,0.0,10.0,1.0,true); }
    assert_eq!(b.flushed.len(), 1); assert_eq!(b.flushed[0].instance_count, GPU_SEQ_STRIP_DRAW_DATA_LEN);
    assert_eq!(b.finish().len(), 2);
} }
