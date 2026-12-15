//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effects.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effects.hh";
pub const ORIGINAL_LINES: u32 = 181;
pub const STATUS: &str = "written-partial: parallel chunking modelled as sequential application over pixel slices";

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StripEarlyOut {
    NoInput = -1,
    DoEffect = 0,
    UseInput1 = 1,
    UseInput2 = 2,
}

/// Callback table for one effect type. `execute` receives
/// (context, strip, timeline_frame, factor, input1, input2).
pub struct EffectHandle {
    pub init: Option<fn(&mut Strip)>,
    pub copy: Option<fn(&mut Strip, &Strip)>,
    pub free: Option<fn(&mut Strip, bool)>,
    pub early_out: Option<fn(&Strip, f32) -> StripEarlyOut>,
    pub execute: Option<fn(&RenderData, &Strip, f32, f32, &SeqResult, &SeqResult) -> SeqResult>,
}
impl Default for EffectHandle {
    fn default() -> Self {
        Self { init: None, copy: None, free: None, early_out: None, execute: None }
    }
}

/// Deep-copy effect data of type T between strips (stand-in: clone value).
pub fn copy_effect_data<T: Clone>(dst: &mut Option<T>, src: &Option<T>) {
    *dst = src.clone();
}

/// Straight-alpha byte pixel -> premultiplied float pixel.
pub fn load_premul_pixel_byte(ptr: &[u8]) -> [f32; 4] {
    let a = ptr[3] as f32 / 255.0;
    [ptr[0] as f32 / 255.0 * a, ptr[1] as f32 / 255.0 * a,
     ptr[2] as f32 / 255.0 * a, a]
}
/// Float pixels are already premultiplied.
pub fn load_premul_pixel_float(ptr: &[f32]) -> [f32; 4] {
    [ptr[0], ptr[1], ptr[2], ptr[3]]
}
/// Premultiplied float -> straight-alpha bytes (un-premultiply, clamp).
pub fn store_premul_pixel_byte(pix: [f32; 4], dst: &mut [u8]) {
    let a = pix[3].clamp(0.0, 1.0);
    for c in 0..3 {
        let v = if a > 0.0 { pix[c] / a } else { 0.0 };
        dst[c] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
    dst[3] = (a * 255.0 + 0.5) as u8;
}
pub fn store_premul_pixel_float(pix: [f32; 4], dst: &mut [f32]) {
    dst[..4].copy_from_slice(&pix);
}

/// Per-pixel operation over two inputs, in byte or float flavour.
pub trait EffectOp {
    fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]);
    fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]);
}

/// Apply `op` to whole images. Upstream splits rows across threads in
/// 32K-pixel chunks; the pixel math is identical sequentially.
pub fn apply_effect_op<O: EffectOp>(op: &O, src1: &ImBuf, src2: &ImBuf, dst: &mut ImBuf) {
    debug_assert!(matches!(src1.channels, 0 | 4));
    debug_assert!(matches!(src2.channels, 0 | 4));
    debug_assert!(matches!(dst.channels, 0 | 4));
    match (&src1.data, &src2.data, &mut dst.data) {
        (ImageData::Byte(a), ImageData::Byte(b), ImageData::Byte(d)) => {
            op.apply_byte(a, b, d);
        }
        (ImageData::Float(a), ImageData::Float(b), ImageData::Float(d)) => {
            op.apply_float(a, b, d);
        }
        _ => debug_assert!(false, "effect inputs must share a pixel format"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn premul_round_trip() {
        let px = load_premul_pixel_byte(&[255, 0, 0, 128]);
        assert!((px[0] - 128.0 / 255.0).abs() < 1e-6);
        let mut out = [0u8; 4];
        store_premul_pixel_byte(px, &mut out);
        assert_eq!(out, [255, 0, 0, 128]);
    }
    #[test]
    fn early_out_values() {
        assert_eq!(StripEarlyOut::NoInput as i32, -1);
        assert_eq!(StripEarlyOut::UseInput2 as i32, 2);
    }
}
