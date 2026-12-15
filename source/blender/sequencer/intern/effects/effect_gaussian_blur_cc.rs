//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_gaussian_blur.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_gaussian_blur.cc";
pub const ORIGINAL_LINES: u32 = 233;
pub const STATUS: &str = "written-partial: row-parallel execution modelled sequentially";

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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GaussianBlurVars {
    pub size_x: f32,
    pub size_y: f32,
}
impl Default for GaussianBlurVars {
    fn default() -> Self { Self { size_x: 9.0, size_y: 9.0 } }
}

#[derive(Clone, Debug, Default)]
pub struct BlurStrip {
    pub effectdata: Option<GaussianBlurVars>,
}
pub fn init_gaussian_blur_effect(strip: &mut BlurStrip) {
    strip.effectdata = Some(GaussianBlurVars::default());
}
pub fn free_gaussian_blur_effect(strip: &mut BlurStrip) {
    strip.effectdata = None;
}
pub fn copy_gaussian_blur_effect(dst: &mut BlurStrip, src: &BlurStrip) {
    dst.effectdata = src.effectdata;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlyOut { DoEffect, UseInput1 }
pub fn early_out_gaussian_blur(strip: &BlurStrip) -> EarlyOut {
    let data = strip.effectdata.unwrap_or_default();
    if data.size_x == 0.0 && data.size_y == 0.0 {
        EarlyOut::UseInput1
    } else {
        EarlyOut::DoEffect
    }
}

pub fn make_gaussian_blur_kernel(rad: f32, size: i32) -> Vec<f32> {
    let fac = if rad > 0.0 { 1.0 / rad } else { 0.0 };
    let mut kernel: Vec<f32> = (-size..=size)
        .map(|i| { let t = i as f32 * fac; (-2.0 * t * t).exp() })
        .collect();
    let sum: f32 = kernel.iter().sum();
    if sum > 0.0 {
        for v in &mut kernel { *v /= sum; }
    }
    kernel
}

/// Horizontal pass over rows [start_line, start_line+height).
/// Edge pixels renormalize by the weight actually sampled.
pub fn gaussian_blur_x_float(
    gaussian: &[f32], half_size: i32, start_line: i32,
    width: i32, height: i32, rect: &[f32], dst: &mut [f32],
) {
    for y in start_line..start_line + height {
        for x in 0..width {
            let mut accum = [0.0f32; 4];
            let mut accum_weight = 0.0f32;
            let xmin = (x - half_size).max(0);
            let xmax = (x + half_size).min(width - 1);
            for nx in xmin..=xmax {
                let weight = gaussian[(nx - x + half_size) as usize];
                let offset = ((y * width + nx) * 4) as usize;
                for c in 0..4 { accum[c] += rect[offset + c] * weight; }
                accum_weight += weight;
            }
            let dst_offset = ((y * width + x) * 4) as usize;
            for c in 0..4 { dst[dst_offset + c] = accum[c] / accum_weight; }
        }
    }
}
pub fn gaussian_blur_y_float(
    gaussian: &[f32], half_size: i32, start_line: i32,
    width: i32, height: i32, frame_height: i32, rect: &[f32], dst: &mut [f32],
) {
    for y in start_line..start_line + height {
        for x in 0..width {
            let mut accum = [0.0f32; 4];
            let mut accum_weight = 0.0f32;
            let ymin = (y - half_size).max(0);
            let ymax = (y + half_size).min(frame_height - 1);
            for ny in ymin..=ymax {
                let weight = gaussian[(ny - y + half_size) as usize];
                let offset = ((ny * width + x) * 4) as usize;
                for c in 0..4 { accum[c] += rect[offset + c] * weight; }
                accum_weight += weight;
            }
            let dst_offset = ((y * width + x) * 4) as usize;
            for c in 0..4 { dst[dst_offset + c] = accum[c] / accum_weight; }
        }
    }
}
pub fn gaussian_blur_x_byte(
    gaussian: &[f32], half_size: i32, start_line: i32,
    width: i32, height: i32, rect: &[u8], dst: &mut [u8],
) {
    for y in start_line..start_line + height {
        for x in 0..width {
            let mut accum = [0.0f32; 4];
            let mut accum_weight = 0.0f32;
            let xmin = (x - half_size).max(0);
            let xmax = (x + half_size).min(width - 1);
            for nx in xmin..=xmax {
                let weight = gaussian[(nx - x + half_size) as usize];
                let offset = ((y * width + nx) * 4) as usize;
                for c in 0..4 { accum[c] += rect[offset + c] as f32 * weight; }
                accum_weight += weight;
            }
            let dst_offset = ((y * width + x) * 4) as usize;
            for c in 0..4 {
                dst[dst_offset + c] = (accum[c] / accum_weight + 0.5) as u8;
            }
        }
    }
}
pub fn gaussian_blur_y_byte(
    gaussian: &[f32], half_size: i32, start_line: i32,
    width: i32, height: i32, frame_height: i32, rect: &[u8], dst: &mut [u8],
) {
    for y in start_line..start_line + height {
        for x in 0..width {
            let mut accum = [0.0f32; 4];
            let mut accum_weight = 0.0f32;
            let ymin = (y - half_size).max(0);
            let ymax = (y + half_size).min(frame_height - 1);
            for ny in ymin..=ymax {
                let weight = gaussian[(ny - y + half_size) as usize];
                let offset = ((ny * width + x) * 4) as usize;
                for c in 0..4 { accum[c] += rect[offset + c] as f32 * weight; }
                accum_weight += weight;
            }
            let dst_offset = ((y * width + x) * 4) as usize;
            for c in 0..4 {
                dst[dst_offset + c] = (accum[c] / accum_weight + 0.5) as u8;
            }
        }
    }
}

/// Two separable passes, sizes scaled by the render scale factor.
pub fn do_gaussian_blur_effect(
    context: &RenderData, strip: &BlurStrip, render_scale: f32, ibuf1: &SeqResult,
) -> SeqResult {
    let data = strip.effectdata.unwrap_or_default();
    let size_x = data.size_x * render_scale;
    let size_y = data.size_y * render_scale;
    let half_x = (size_x + 0.5) as i32;
    let half_y = (size_y + 0.5) as i32;
    let kernel_x = make_gaussian_blur_kernel(size_x, half_x);
    let kernel_y = make_gaussian_blur_kernel(size_y, half_y);
    let (width, height) = (context.rectx, context.recty);
    let Some(input) = &ibuf1.image else { return SeqResult::default() };
    let mut out = if input.is_float() {
        ImBuf::new_float(width, height)
    } else {
        ImBuf::new_byte(width, height)
    };
    match (&input.data, &mut out.data) {
        (ImageData::Float(src), ImageData::Float(dst)) => {
            let mut tmp = vec![0.0f32; dst.len()];
            gaussian_blur_x_float(&kernel_x, half_x, 0, width, height, src, &mut tmp);
            gaussian_blur_y_float(&kernel_y, half_y, 0, width, height, height, &tmp, dst);
        }
        (ImageData::Byte(src), ImageData::Byte(dst)) => {
            let mut tmp = vec![0u8; dst.len()];
            gaussian_blur_x_byte(&kernel_x, half_x, 0, width, height, src, &mut tmp);
            gaussian_blur_y_byte(&kernel_y, half_y, 0, width, height, height, &tmp, dst);
        }
        _ => {}
    }
    SeqResult { image: Some(out),
                is_opaque_before_transform: !input.can_contain_alpha(),
                translation: [0.0, 0.0] }
}

pub fn gaussian_blur_effect_get_handle() -> &'static str { "gaussian_blur" }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uniform_image_unchanged() {
        let context = RenderData { rectx: 4, recty: 4, ..Default::default() };
        let mut strip = BlurStrip::default();
        init_gaussian_blur_effect(&mut strip);
        let mut image = ImBuf::new_float(4, 4);
        if let ImageData::Float(px) = &mut image.data {
            for p in px.chunks_exact_mut(4) { p.copy_from_slice(&[0.25, 0.5, 0.75, 1.0]); }
        }
        let input = SeqResult { image: Some(image), ..Default::default() };
        let out = do_gaussian_blur_effect(&context, &strip, 1.0, &input);
        match &out.image.unwrap().data {
            ImageData::Float(px) => {
                assert!((px[0] - 0.25).abs() < 1e-6);
                assert!((px[2] - 0.75).abs() < 1e-6);
            }
            _ => panic!("float expected"),
        }
    }
    #[test]
    fn zero_size_early_out() {
        let mut strip = BlurStrip::default();
        init_gaussian_blur_effect(&mut strip);
        strip.effectdata.as_mut().unwrap().size_x = 0.0;
        strip.effectdata.as_mut().unwrap().size_y = 0.0;
        assert_eq!(early_out_gaussian_blur(&strip), EarlyOut::UseInput1);
    }
}
