//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_cross.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_cross.cc";
pub const ORIGINAL_LINES: u32 = 136;
pub const STATUS: &str = "written";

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
pub enum EarlyOut { DoEffect, UseInput1, UseInput2 }
pub fn early_out_fade(fac: f32) -> EarlyOut {
    if fac == 0.0 { EarlyOut::UseInput1 }
    else if fac == 1.0 { EarlyOut::UseInput2 }
    else { EarlyOut::DoEffect }
}

#[derive(Clone, Copy, Debug)]
pub struct CrossEffectOp { pub factor: f32 }
impl CrossEffectOp {
    pub fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]) {
        let ifac = (256.0 * self.factor) as i32;
        let imfac = 256 - ifac;
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            for c in 0..4 {
                d[c] = ((imfac * a[c] as i32 + ifac * b[c] as i32) >> 8) as u8;
            }
        }
    }
    pub fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]) {
        let fac = self.factor;
        let mfac = 1.0 - fac;
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            for c in 0..4 { d[c] = mfac * a[c] + fac * b[c]; }
        }
    }
}

/// Signed square: gamma expansion that keeps negative (HDR) values signed.
pub fn gamma_correct(c: f32) -> f32 {
    if c < 0.0 { -(c * c) } else { c * c }
}
/// Signed square root, inverse of `gamma_correct`.
pub fn inv_gamma_correct(c: f32) -> f32 {
    c.abs().sqrt().copysign(c)
}

fn load_premul_byte(ptr: &[u8]) -> [f32; 4] {
    let a = ptr[3] as f32 / 255.0;
    [ptr[0] as f32 / 255.0 * a, ptr[1] as f32 / 255.0 * a,
     ptr[2] as f32 / 255.0 * a, a]
}
fn store_premul_byte(pix: [f32; 4], dst: &mut [u8]) {
    let a = pix[3].clamp(0.0, 1.0);
    for c in 0..3 {
        let v = if a > 0.0 { pix[c] / a } else { 0.0 };
        dst[c] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
    dst[3] = (a * 255.0 + 0.5) as u8;
}

#[derive(Clone, Copy, Debug)]
pub struct GammaCrossEffectOp { pub factor: f32 }
impl GammaCrossEffectOp {
    fn blend(&self, col1: [f32; 4], col2: [f32; 4]) -> [f32; 4] {
        let fac = self.factor;
        let mfac = 1.0 - fac;
        let mut col = [0.0; 4];
        for c in 0..4 {
            col[c] = gamma_correct(mfac * inv_gamma_correct(col1[c])
                + fac * inv_gamma_correct(col2[c]));
        }
        col
    }
    pub fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]) {
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            let col = self.blend(load_premul_byte(a), load_premul_byte(b));
            store_premul_byte(col, d);
        }
    }
    pub fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]) {
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            let col = self.blend([a[0], a[1], a[2], a[3]], [b[0], b[1], b[2], b[3]]);
            d.copy_from_slice(&col);
        }
    }
}

fn run(context: &RenderData, src1: &SeqResult, src2: &SeqResult,
       byte: impl Fn(&[u8], &[u8], &mut [u8]),
       float: impl Fn(&[f32], &[f32], &mut [f32])) -> SeqResult {
    let float_out = src1.image.as_ref().is_some_and(|i| i.is_float())
        || src2.image.as_ref().is_some_and(|i| i.is_float());
    let mut dst_image = if float_out {
        ImBuf::new_float(context.rectx, context.recty)
    } else {
        ImBuf::new_byte(context.rectx, context.recty)
    };
    if let (Some(a), Some(b)) = (&src1.image, &src2.image) {
        match (&a.data, &b.data, &mut dst_image.data) {
            (ImageData::Byte(x), ImageData::Byte(y), ImageData::Byte(d)) => byte(x, y, d),
            (ImageData::Float(x), ImageData::Float(y), ImageData::Float(d)) => float(x, y, d),
            _ => {}
        }
    }
    let opaque = src1.image.as_ref().is_some_and(|i| !i.can_contain_alpha())
        && src2.image.as_ref().is_some_and(|i| !i.can_contain_alpha());
    SeqResult { image: Some(dst_image), is_opaque_before_transform: opaque, translation: [0.0, 0.0] }
}

pub fn do_cross_effect(context: &RenderData, fac: f32, src1: &SeqResult, src2: &SeqResult) -> SeqResult {
    let op = CrossEffectOp { factor: fac };
    run(context, src1, src2, |a, b, d| op.apply_byte(a, b, d), |a, b, d| op.apply_float(a, b, d))
}
pub fn do_gammacross_effect(context: &RenderData, fac: f32, src1: &SeqResult, src2: &SeqResult) -> SeqResult {
    let op = GammaCrossEffectOp { factor: fac };
    run(context, src1, src2, |a, b, d| op.apply_byte(a, b, d), |a, b, d| op.apply_float(a, b, d))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleKind { Cross, GammaCross }
pub fn cross_effect_get_handle() -> (HandleKind, fn(f32) -> EarlyOut) {
    (HandleKind::Cross, early_out_fade)
}
pub fn gamma_cross_effect_get_handle() -> (HandleKind, fn(f32) -> EarlyOut) {
    (HandleKind::GammaCross, early_out_fade)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cross_midpoint() {
        let op = CrossEffectOp { factor: 0.5 };
        let mut dst = [0u8; 4];
        op.apply_byte(&[0, 100, 200, 255], &[100, 100, 0, 255], &mut dst);
        assert_eq!(dst, [50, 100, 100, 255]);
    }
    #[test]
    fn gamma_round_trip_signed() {
        for v in [-0.25f32, 0.0, 0.5, 2.0] {
            assert!((inv_gamma_correct(gamma_correct(v)) - v).abs() < 1e-6);
        }
        // Gamma cross of black/white at 0.5 is brighter than linear 0.5.
        let op = GammaCrossEffectOp { factor: 0.5 };
        let mut dst = [0.0f32; 4];
        op.apply_float(&[0.0, 0.0, 0.0, 1.0], &[1.0, 1.0, 1.0, 1.0], &mut dst);
        assert_eq!(dst[0], 0.25);
    }
}
