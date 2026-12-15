// Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_add_sub_mul.cc` (commit 7d892b4e).
// Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_add_sub_mul.cc";
pub const ORIGINAL_LINES: u32 = 181;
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
pub enum EarlyOut { DoEffect, UseInput1 }
/// Add/sub/mul all early-out to input1 at factor 0.
pub fn early_out_mul_input2(fac: f32) -> EarlyOut {
    if fac == 0.0 { EarlyOut::UseInput1 } else { EarlyOut::DoEffect }
}

#[derive(Clone, Copy, Debug)]
pub struct AddEffectOp { pub factor: f32 }
impl AddEffectOp {
    pub fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]) {
        let ifac = (256.0 * self.factor) as i32;
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            let f = ifac * b[3] as i32;
            for c in 0..3 {
                d[c] = (a[c] as i32 + ((f * b[c] as i32) >> 16)).min(255) as u8;
            }
            d[3] = a[3];
        }
    }
    pub fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]) {
        let fac = self.factor;
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            let f = (1.0 - a[3] * (1.0 - fac)) * b[3];
            for c in 0..3 { d[c] = a[c] + f * b[c]; }
            d[3] = a[3];
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SubEffectOp { pub factor: f32 }
impl SubEffectOp {
    pub fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]) {
        let ifac = (256.0 * self.factor) as i32;
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            let f = ifac * b[3] as i32;
            for c in 0..3 {
                d[c] = (a[c] as i32 - ((f * b[c] as i32) >> 16)).max(0) as u8;
            }
            d[3] = a[3];
        }
    }
    pub fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]) {
        let fac = self.factor;
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            let f = (1.0 - a[3] * (1.0 - fac)) * b[3];
            for c in 0..3 { d[c] = (a[c] - f * b[c]).max(0.0); }
            d[3] = a[3];
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MulEffectOp { pub factor: f32 }
impl MulEffectOp {
    pub fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]) {
        // fac*(a*b) + (1-fac)*a, in fixed point over all four channels.
        let ifac = (256.0 * self.factor) as i32;
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            for c in 0..4 {
                d[c] = (a[c] as i32 + ((ifac * a[c] as i32 * (b[c] as i32 - 255)) >> 16)) as u8;
            }
        }
    }
    pub fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]) {
        let fac = self.factor;
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            for c in 0..4 { d[c] = a[c] + fac * a[c] * (b[c] - 1.0); }
        }
    }
}

fn run<O>(context: &RenderData, src1: &SeqResult, src2: &SeqResult,
          byte: impl Fn(&O, &[u8], &[u8], &mut [u8]),
          float: impl Fn(&O, &[f32], &[f32], &mut [f32]), op: O,
          alpha_from_src1: bool) -> SeqResult {
    let float_out = src1.image.as_ref().is_some_and(|i| i.is_float())
        || src2.image.as_ref().is_some_and(|i| i.is_float());
    let mut dst_image = if float_out {
        ImBuf::new_float(context.rectx, context.recty)
    } else {
        ImBuf::new_byte(context.rectx, context.recty)
    };
    if let (Some(a), Some(b)) = (&src1.image, &src2.image) {
        match (&a.data, &b.data, &mut dst_image.data) {
            (ImageData::Byte(x), ImageData::Byte(y), ImageData::Byte(d)) => byte(&op, x, y, d),
            (ImageData::Float(x), ImageData::Float(y), ImageData::Float(d)) => float(&op, x, y, d),
            _ => {}
        }
    }
    let opaque = if alpha_from_src1 {
        src1.image.as_ref().is_some_and(|i| !i.can_contain_alpha())
    } else {
        !dst_image.can_contain_alpha()
    };
    SeqResult { image: Some(dst_image), is_opaque_before_transform: opaque, translation: [0.0, 0.0] }
}

pub fn do_add_effect(context: &RenderData, fac: f32, src1: &SeqResult, src2: &SeqResult) -> SeqResult {
    run(context, src1, src2, |op, a, b, d| op.apply_byte(a, b, d),
        |op, a, b, d| op.apply_float(a, b, d), AddEffectOp { factor: fac }, true)
}
pub fn do_sub_effect(context: &RenderData, fac: f32, src1: &SeqResult, src2: &SeqResult) -> SeqResult {
    run(context, src1, src2, |op, a, b, d| op.apply_byte(a, b, d),
        |op, a, b, d| op.apply_float(a, b, d), SubEffectOp { factor: fac }, true)
}
pub fn do_mul_effect(context: &RenderData, fac: f32, src1: &SeqResult, src2: &SeqResult) -> SeqResult {
    run(context, src1, src2, |op, a, b, d| op.apply_byte(a, b, d),
        |op, a, b, d| op.apply_float(a, b, d), MulEffectOp { factor: fac }, false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleKind { Add, Sub, Mul }
pub fn add_effect_get_handle() -> (HandleKind, fn(f32) -> EarlyOut) {
    (HandleKind::Add, early_out_mul_input2)
}
pub fn sub_effect_get_handle() -> (HandleKind, fn(f32) -> EarlyOut) {
    (HandleKind::Sub, early_out_mul_input2)
}
pub fn mul_effect_get_handle() -> (HandleKind, fn(f32) -> EarlyOut) {
    (HandleKind::Mul, early_out_mul_input2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_add_clamps_and_keeps_alpha() {
        let op = AddEffectOp { factor: 1.0 };
        let mut dst = [0u8; 4];
        op.apply_byte(&[200, 10, 0, 77], &[200, 10, 0, 255], &mut dst);
        // Upstream integer math truncates: (256*255*10)>>16 = 9, so 10+9 = 19.
        assert_eq!(dst, [255, 19, 0, 77]);
    }
    #[test]
    fn float_mul_identity_at_white() {
        let op = MulEffectOp { factor: 1.0 };
        let mut dst = [0.0f32; 4];
        op.apply_float(&[0.5, 0.25, 1.0, 1.0], &[1.0, 1.0, 0.5, 1.0], &mut dst);
        assert_eq!(dst, [0.5, 0.25, 0.5, 1.0]);
    }
    #[test]
    fn sub_floors_at_zero() {
        let op = SubEffectOp { factor: 1.0 };
        let mut dst = [0.0f32; 4];
        op.apply_float(&[0.1, 0.0, 0.0, 1.0], &[1.0, 0.0, 0.0, 1.0], &mut dst);
        assert_eq!(dst[0], 0.0);
    }
}
