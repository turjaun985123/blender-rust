//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/modifier.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/modifier.hh";
pub const ORIGINAL_LINES: u32 = 353;
pub const STATUS: &str = "written-partial: row-parallel dispatch modelled sequentially; bilinear border sampling reimplemented locally";

/// RGBA image stand-in: either byte (straight alpha) or float (premultiplied).
#[derive(Clone, Debug, PartialEq)]
pub enum ImageData { Byte(Vec<u8>), Float(Vec<f32>) }
#[derive(Clone, Debug, PartialEq)]
pub struct ImBuf {
    pub x: i32,
    pub y: i32,
    pub channels: i32,
    pub data: ImageData,
    pub colorspace: String,
    pub has_metadata: bool,
}
impl ImBuf {
    pub fn new_byte(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Byte(vec![0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn new_float(x: i32, y: i32) -> Self {
        Self { x, y, channels: 4, data: ImageData::Float(vec![0.0; (x * y * 4).max(0) as usize]),
               colorspace: String::new(), has_metadata: false }
    }
    pub fn is_float(&self) -> bool { matches!(self.data, ImageData::Float(_)) }
    pub fn pixel_count(&self) -> usize { (self.x.max(0) * self.y.max(0)) as usize }
    pub fn can_contain_alpha(&self) -> bool {
        match &self.data {
            ImageData::Byte(px) => px.iter().skip(3).step_by(4).any(|a| *a != 255),
            ImageData::Float(px) => px.iter().skip(3).step_by(4).any(|a| *a < 1.0),
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SeqResult {
    pub image: Option<ImBuf>,
    pub is_opaque_before_transform: bool,
    pub translation: [f32; 2],
}
impl SeqResult {
    pub fn is_valid(&self) -> bool { self.image.is_some() }
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub name: String,
    pub sequencer_colorspace: String,
    pub current_frame: f32,
}
#[derive(Clone, Debug, Default)]
pub struct RenderData {
    pub scene: Scene,
    pub rectx: i32,
    pub recty: i32,
    pub render: bool,
}
#[derive(Clone, Debug, Default)]
pub struct SeqRenderState {
    pub strips_in_progress: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct Strip {
    pub name: String,
    pub strip_type: u32,
    pub blend_mode: u32,
    pub channel: i32,
    pub effect_fader: f32,
    pub has_effect_data: bool,
}

/// 3x3 transform (column-major axes + translation), float3x3 stand-in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub x_axis: [f32; 2],
    pub y_axis: [f32; 2],
    pub location: [f32; 2],
}
impl Default for Transform {
    fn default() -> Self {
        Self { x_axis: [1.0, 0.0], y_axis: [0.0, 1.0], location: [0.0, 0.0] }
    }
}
impl Transform {
    pub fn is_identity(&self) -> bool {
        *self == Transform::default()
    }
}

#[derive(Clone, Debug)]
pub struct ModifierApplyContext {
    pub render: bool,
    pub strip_name: String,
    /// Strip-local pixels -> full render area (mask sampling).
    pub transform: Transform,
    /// Transform for compositor-modifier mask sampling.
    pub transform_comp_result: Transform,
    pub timeline_frame: f32,
    pub result: SeqResult,
}

pub trait MaskSampler {
    fn begin_row(&mut self, y: i64);
    fn apply_mask(&mut self, input: [f32; 4], result: &mut [f32; 4]);
    fn load_mask_min(&mut self) -> f32;
}

fn interpolate_mask(input: [f32; 4], result: &mut [f32; 4], m: [f32; 3]) {
    for c in 0..3 {
        result[c] = input[c] + (result[c] - input[c]) * m[c];
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MaskSamplerNone;
impl MaskSampler for MaskSamplerNone {
    fn begin_row(&mut self, _y: i64) {}
    fn apply_mask(&mut self, _input: [f32; 4], _result: &mut [f32; 4]) {}
    fn load_mask_min(&mut self) -> f32 { 0.0 }
}

pub struct MaskSamplerDirectFloat<'a> {
    pub mask: &'a ImBuf,
    pub index: usize,
}
impl<'a> MaskSamplerDirectFloat<'a> {
    pub fn new(mask: &'a ImBuf) -> Self {
        debug_assert!(mask.is_float());
        Self { mask, index: 0 }
    }
    fn next_pixel(&mut self) -> [f32; 4] {
        let px = match &self.mask.data {
            ImageData::Float(px) => {
                let p = &px[self.index * 4..self.index * 4 + 4];
                [p[0], p[1], p[2], p[3]]
            }
            _ => [0.0; 4],
        };
        self.index += 1;
        px
    }
}
impl MaskSampler for MaskSamplerDirectFloat<'_> {
    fn begin_row(&mut self, y: i64) {
        debug_assert!(y >= 0 && y < self.mask.y as i64);
        self.index = (y * self.mask.x as i64) as usize;
    }
    fn apply_mask(&mut self, input: [f32; 4], result: &mut [f32; 4]) {
        let m = self.next_pixel();
        interpolate_mask(input, result, [m[0], m[1], m[2]]);
    }
    fn load_mask_min(&mut self) -> f32 {
        let m = self.next_pixel();
        m[0].min(m[1]).min(m[2])
    }
}

pub struct MaskSamplerDirectByte<'a> {
    pub mask: &'a ImBuf,
    pub index: usize,
}
impl<'a> MaskSamplerDirectByte<'a> {
    pub fn new(mask: &'a ImBuf) -> Self {
        debug_assert!(!mask.is_float());
        Self { mask, index: 0 }
    }
    fn next_pixel(&mut self) -> [f32; 3] {
        let px = match &self.mask.data {
            ImageData::Byte(px) => {
                let p = &px[self.index * 4..self.index * 4 + 4];
                [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0]
            }
            _ => [0.0; 3],
        };
        self.index += 1;
        px
    }
}
impl MaskSampler for MaskSamplerDirectByte<'_> {
    fn begin_row(&mut self, y: i64) {
        debug_assert!(y >= 0 && y < self.mask.y as i64);
        self.index = (y * self.mask.x as i64) as usize;
    }
    fn apply_mask(&mut self, input: [f32; 4], result: &mut [f32; 4]) {
        let m = self.next_pixel();
        interpolate_mask(input, result, m);
    }
    fn load_mask_min(&mut self) -> f32 {
        let m = self.next_pixel();
        m[0].min(m[1]).min(m[2])
    }
}

/// Bilinear sample with border clamping, float mask.
fn bilinear_border_float(mask: &ImBuf, u: f32, v: f32) -> [f32; 4] {
    let (w, h) = (mask.x, mask.y);
    if w <= 0 || h <= 0 { return [0.0; 4]; }
    let x0 = u.floor() as i32;
    let y0 = v.floor() as i32;
    let fx = u - x0 as f32;
    let fy = v - y0 as f32;
    let sample = |x: i32, y: i32| -> [f32; 4] {
        let x = x.clamp(0, w - 1);
        let y = y.clamp(0, h - 1);
        match &mask.data {
            ImageData::Float(px) => {
                let i = ((y * w + x) * 4) as usize;
                [px[i], px[i + 1], px[i + 2], px[i + 3]]
            }
            ImageData::Byte(px) => {
                let i = ((y * w + x) * 4) as usize;
                [px[i] as f32 / 255.0, px[i + 1] as f32 / 255.0,
                 px[i + 2] as f32 / 255.0, px[i + 3] as f32 / 255.0]
            }
        }
    };
    let mut out = [0.0; 4];
    for c in 0..4 {
        let top = sample(x0, y0)[c] * (1.0 - fx) + sample(x0 + 1, y0)[c] * fx;
        let bottom = sample(x0, y0 + 1)[c] * (1.0 - fx) + sample(x0 + 1, y0 + 1)[c] * fx;
        out[c] = top * (1.0 - fy) + bottom * fy;
    }
    out
}

pub struct MaskSamplerTransformed<'a> {
    pub mask: &'a ImBuf,
    pub transform: Transform,
    pub start_uv: [f32; 2],
    pub add_x: [f32; 2],
    pub add_y: [f32; 2],
    pub cur_x: i64,
    pub cur_y: i64,
    pub cur_uv_row: [f32; 2],
}
impl<'a> MaskSamplerTransformed<'a> {
    pub fn new(mask: &'a ImBuf, transform: Transform) -> Self {
        Self {
            mask,
            start_uv: transform.location,
            add_x: transform.x_axis,
            add_y: transform.y_axis,
            transform,
            cur_x: 0,
            cur_y: 0,
            cur_uv_row: [0.0, 0.0],
        }
    }
    fn next_uv(&mut self) -> [f32; 2] {
        let uv = [
            self.cur_uv_row[0] + self.cur_x as f32 * self.add_x[0] - 0.5,
            self.cur_uv_row[1] + self.cur_x as f32 * self.add_x[1] - 0.5,
        ];
        self.cur_x += 1;
        uv
    }
}
impl MaskSampler for MaskSamplerTransformed<'_> {
    fn begin_row(&mut self, y: i64) {
        self.cur_y = y;
        self.cur_x = 0;
        // Sample at pixel centers.
        self.cur_uv_row = [
            self.start_uv[0] + (y as f32 + 0.5) * self.add_y[0] + 0.5 * self.add_x[0],
            self.start_uv[1] + (y as f32 + 0.5) * self.add_y[1] + 0.5 * self.add_x[1],
        ];
    }
    fn apply_mask(&mut self, input: [f32; 4], result: &mut [f32; 4]) {
        let uv = self.next_uv();
        let m = bilinear_border_float(self.mask, uv[0], uv[1]);
        interpolate_mask(input, result, [m[0], m[1], m[2]]);
    }
    fn load_mask_min(&mut self) -> f32 {
        let uv = self.next_uv();
        let m = bilinear_border_float(self.mask, uv[0], uv[1]);
        m[0].min(m[1]).min(m[2])
    }
}
/// Byte-mask flavour of the transformed sampler (same sampling math).
pub type MaskSamplerTransformedByte<'a> = MaskSamplerTransformed<'a>;
pub type MaskSamplerTransformedFloat<'a> = MaskSamplerTransformed<'a>;

/// Per-pixel modifier operation receiving the mask sampler.
pub trait ModifierOp {
    fn apply_pixel<S: MaskSampler>(
        &self, input: [f32; 4], sampler: &mut S,
    ) -> [f32; 4];
}

/// Dispatch to direct/transformed/no mask sampling based on sizes and
/// transform, then apply `op` to every pixel of `image` in place.
/// Byte images convert through raw values here; ops that need
/// premultiplied conversion handle it in their own pixel function via
/// the `premul` flag choice made by callers of the concrete ops.
pub fn apply_modifier_op<O: ModifierOp>(
    op: &O, image: &mut ImBuf, mask: Option<&ImBuf>, mask_transform: Transform,
    premul: bool,
) {
    debug_assert!(matches!(image.channels, 0 | 4));
    let direct = mask.is_none_or(|m| {
        m.x == image.x && m.y == image.y && mask_transform.is_identity()
    });
    let width = image.x;
    let height = image.y;
    // Collect transformed inputs first to keep borrows simple.
    let mut pixels: Vec<[f32; 4]> = match &image.data {
        ImageData::Float(px) => px.chunks_exact(4)
            .map(|p| [p[0], p[1], p[2], p[3]]).collect(),
        ImageData::Byte(px) => px.chunks_exact(4).map(|p| {
            if premul {
                let a = p[3] as f32 / 255.0;
                [p[0] as f32 / 255.0 * a, p[1] as f32 / 255.0 * a,
                 p[2] as f32 / 255.0 * a, a]
            } else {
                [p[0] as f32 / 255.0, p[1] as f32 / 255.0,
                 p[2] as f32 / 255.0, p[3] as f32 / 255.0]
            }
        }).collect(),
    };
    match mask {
        None => {
            let mut sampler = MaskSamplerNone;
            run_rows(op, &mut pixels, width, height, &mut sampler);
        }
        Some(m) if direct && m.is_float() => {
            let mut sampler = MaskSamplerDirectFloat::new(m);
            run_rows(op, &mut pixels, width, height, &mut sampler);
        }
        Some(m) if direct => {
            let mut sampler = MaskSamplerDirectByte::new(m);
            run_rows(op, &mut pixels, width, height, &mut sampler);
        }
        Some(m) => {
            let mut sampler = MaskSamplerTransformed::new(m, mask_transform);
            run_rows(op, &mut pixels, width, height, &mut sampler);
        }
    }
    match &mut image.data {
        ImageData::Float(px) => {
            for (dst, src) in px.chunks_exact_mut(4).zip(pixels.iter()) {
                dst.copy_from_slice(src);
            }
        }
        ImageData::Byte(px) => {
            for (dst, src) in px.chunks_exact_mut(4).zip(pixels.iter()) {
                if premul {
                    let a = src[3].clamp(0.0, 1.0);
                    for c in 0..3 {
                        let v = if a > 0.0 { src[c] / a } else { 0.0 };
                        dst[c] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    }
                    dst[3] = (a * 255.0 + 0.5) as u8;
                } else {
                    for c in 0..4 {
                        dst[c] = (src[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    }
                }
            }
        }
    }
}

fn run_rows<O: ModifierOp, S: MaskSampler>(
    op: &O, pixels: &mut [[f32; 4]], width: i32, height: i32, sampler: &mut S,
) {
    for y in 0..height {
        sampler.begin_row(y as i64);
        for x in 0..width {
            let i = (y * width + x) as usize;
            pixels[i] = op.apply_pixel(pixels[i], sampler);
        }
    }
}

/// Declarations mirrored from the header.
pub const MODIFIER_HH_DECLS: [&str; 6] = [
    "modifier_apply_stack",
    "modifier_render_mask_input",
    "modifier_persistent_uids_are_valid",
    "draw_mask_input_type_settings",
    "modifier_ui_poll",
    "modifier_panel_register",
];

#[cfg(test)]
mod tests {
    use super::*;
    struct Invert;
    impl ModifierOp for Invert {
        fn apply_pixel<S: MaskSampler>(&self, input: [f32; 4], sampler: &mut S) -> [f32; 4] {
            let mut result = [1.0 - input[0], 1.0 - input[1], 1.0 - input[2], input[3]];
            sampler.apply_mask(input, &mut result);
            result
        }
    }
    #[test]
    fn mask_limits_effect() {
        let mut image = ImBuf::new_float(2, 1);
        if let ImageData::Float(px) = &mut image.data {
            px.copy_from_slice(&[0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        }
        let mut mask = ImBuf::new_float(2, 1);
        if let ImageData::Float(px) = &mut mask.data {
            px.copy_from_slice(&[1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        }
        apply_modifier_op(&Invert, &mut image, Some(&mask), Transform::default(), true);
        match &image.data {
            ImageData::Float(px) => {
                assert_eq!(px[0], 1.0);
                assert_eq!(px[4], 0.0);
            }
            _ => panic!("float expected"),
        }
    }
    #[test]
    fn none_sampler_min_is_zero() {
        assert_eq!(MaskSamplerNone.load_mask_min(), 0.0);
    }
}
