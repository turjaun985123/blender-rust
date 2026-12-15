// Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_blend.cc` (commit 7d892b4e).
// Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_blend.cc";
pub const ORIGINAL_LINES: u32 = 415;
pub const STATUS: &str = "written-partial: blenlib blend_color_* helpers reimplemented with standard formulas in premultiplied float / straight byte space";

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

pub const STRIP_BLEND_ADD: u32 = 9;
pub const STRIP_BLEND_SUB: u32 = 10;
pub const STRIP_BLEND_ALPHAOVER: u32 = 11;
pub const STRIP_BLEND_ALPHAUNDER: u32 = 12;
pub const STRIP_BLEND_MUL: u32 = 14;
pub const STRIP_BLEND_SCREEN: u32 = 43;
pub const STRIP_BLEND_LIGHTEN: u32 = 44;
pub const STRIP_BLEND_DODGE: u32 = 45;
pub const STRIP_BLEND_DARKEN: u32 = 46;
pub const STRIP_BLEND_COLOR_BURN: u32 = 47;
pub const STRIP_BLEND_LINEAR_BURN: u32 = 48;
pub const STRIP_BLEND_OVERLAY: u32 = 49;
pub const STRIP_BLEND_HARD_LIGHT: u32 = 50;
pub const STRIP_BLEND_SOFT_LIGHT: u32 = 51;
pub const STRIP_BLEND_PIN_LIGHT: u32 = 52;
pub const STRIP_BLEND_LIN_LIGHT: u32 = 53;
pub const STRIP_BLEND_VIVID_LIGHT: u32 = 54;
pub const STRIP_BLEND_HUE: u32 = 55;
pub const STRIP_BLEND_SATURATION: u32 = 56;
pub const STRIP_BLEND_VALUE: u32 = 57;
pub const STRIP_BLEND_BLEND_COLOR: u32 = 58;
pub const STRIP_BLEND_DIFFERENCE: u32 = 59;
pub const STRIP_BLEND_EXCLUSION: u32 = 60;
pub const STRIP_BLEND_OVERLAY_DEFAULT: u32 = STRIP_BLEND_OVERLAY;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorMixVars {
    pub blend_effect: u32,
    pub factor: f32,
}
impl Default for ColorMixVars {
    fn default() -> Self { Self { blend_effect: STRIP_BLEND_OVERLAY, factor: 1.0 } }
}

/// Alpha-over/under swap inputs at init so input1 is the foreground.
pub fn init_alpha_over_or_under(input1: &mut Option<String>, input2: &mut Option<String>) {
    std::mem::swap(input1, input2);
}

pub fn alpha_opaque_byte(alpha: u8) -> bool { alpha == 255 }
pub fn alpha_opaque_float(alpha: f32) -> bool { alpha >= 1.0 }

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
pub struct AlphaOverEffectOp { pub factor: f32 }
impl AlphaOverEffectOp {
    pub fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]) {
        if self.factor <= 0.0 {
            dst.copy_from_slice(&src2[..dst.len()]);
            return;
        }
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            if a[3] == 0 {
                d.copy_from_slice(b);
            } else if self.factor == 1.0 && alpha_opaque_byte(a[3]) {
                d.copy_from_slice(a);
            } else {
                let col1 = load_premul_byte(a);
                let mfac = 1.0 - self.factor * col1[3];
                let col2 = load_premul_byte(b);
                let mut col = [0.0; 4];
                for c in 0..4 { col[c] = self.factor * col1[c] + mfac * col2[c]; }
                store_premul_byte(col, d);
            }
        }
    }
    pub fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]) {
        if self.factor <= 0.0 {
            dst.copy_from_slice(&src2[..dst.len()]);
            return;
        }
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            if self.factor == 1.0 && alpha_opaque_float(a[3]) {
                d.copy_from_slice(a);
            } else {
                let mfac = 1.0 - self.factor * a[3];
                for c in 0..4 { d[c] = self.factor * a[c] + mfac * b[c]; }
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AlphaUnderEffectOp { pub factor: f32 }
impl AlphaUnderEffectOp {
    pub fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]) {
        if self.factor <= 0.0 {
            dst.copy_from_slice(&src2[..dst.len()]);
            return;
        }
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            if b[3] == 0 && self.factor >= 1.0 {
                d.copy_from_slice(a);
            } else if alpha_opaque_byte(b[3]) {
                d.copy_from_slice(b);
            } else {
                let col2 = load_premul_byte(b);
                let mfac = self.factor * (1.0 - col2[3]);
                let col1 = load_premul_byte(a);
                let mut col = [0.0; 4];
                for c in 0..4 { col[c] = mfac * col1[c] + col2[c]; }
                store_premul_byte(col, d);
            }
        }
    }
    pub fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]) {
        if self.factor <= 0.0 {
            dst.copy_from_slice(&src2[..dst.len()]);
            return;
        }
        for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
            if alpha_opaque_float(b[3]) {
                d.copy_from_slice(b);
            } else {
                let mfac = self.factor * (1.0 - b[3]);
                for c in 0..4 { d[c] = mfac * a[c] + b[c]; }
            }
        }
    }
}

// --- Blend-mode formulas (standard separable modes plus HSL modes) ---

fn blend_channel(mode: u32, a: f32, b: f32) -> f32 {
    match mode {
        STRIP_BLEND_ADD => a + b,
        STRIP_BLEND_SUB => (a - b).max(0.0),
        STRIP_BLEND_MUL => a * b,
        STRIP_BLEND_SCREEN => 1.0 - (1.0 - a) * (1.0 - b),
        STRIP_BLEND_LIGHTEN => a.max(b),
        STRIP_BLEND_DARKEN => a.min(b),
        STRIP_BLEND_DODGE => if b >= 1.0 { 1.0 } else { (a / (1.0 - b)).min(1.0) },
        STRIP_BLEND_COLOR_BURN => if b <= 0.0 { 0.0 } else { (1.0 - (1.0 - a) / b).max(0.0) },
        STRIP_BLEND_LINEAR_BURN => (a + b - 1.0).max(0.0),
        STRIP_BLEND_OVERLAY => {
            if a < 0.5 { 2.0 * a * b } else { 1.0 - 2.0 * (1.0 - a) * (1.0 - b) }
        }
        STRIP_BLEND_HARD_LIGHT => {
            if b < 0.5 { 2.0 * a * b } else { 1.0 - 2.0 * (1.0 - a) * (1.0 - b) }
        }
        STRIP_BLEND_SOFT_LIGHT => {
            if b < 0.5 {
                a - (1.0 - 2.0 * b) * a * (1.0 - a)
            } else {
                let d = if a < 0.25 {
                    ((16.0 * a - 12.0) * a + 4.0) * a
                } else {
                    a.sqrt()
                };
                a + (2.0 * b - 1.0) * (d - a)
            }
        }
        STRIP_BLEND_PIN_LIGHT => {
            if b < 0.5 { a.min(2.0 * b) } else { a.max(2.0 * b - 1.0) }
        }
        STRIP_BLEND_LIN_LIGHT => (a + 2.0 * b - 1.0).clamp(0.0, 1.0),
        STRIP_BLEND_VIVID_LIGHT => {
            if b < 0.5 {
                blend_channel(STRIP_BLEND_COLOR_BURN, a, 2.0 * b)
            } else {
                blend_channel(STRIP_BLEND_DODGE, a, 2.0 * b - 1.0)
            }
        }
        STRIP_BLEND_DIFFERENCE => (a - b).abs(),
        STRIP_BLEND_EXCLUSION => a + b - 2.0 * a * b,
        _ => a,
    }
}

fn rgb_to_hsl(rgb: [f32; 3]) -> [f32; 3] {
    let max = rgb[0].max(rgb[1]).max(rgb[2]);
    let min = rgb[0].min(rgb[1]).min(rgb[2]);
    let l = (max + min) * 0.5;
    if (max - min).abs() < 1e-9 {
        return [0.0, 0.0, l];
    }
    let d = max - min;
    let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
    let h = if max == rgb[0] {
        ((rgb[1] - rgb[2]) / d).rem_euclid(6.0)
    } else if max == rgb[1] {
        (rgb[2] - rgb[0]) / d + 2.0
    } else {
        (rgb[0] - rgb[1]) / d + 4.0
    } / 6.0;
    [h, s, l]
}
fn hsl_to_rgb(hsl: [f32; 3]) -> [f32; 3] {
    let (h, s, l) = (hsl[0].rem_euclid(1.0), hsl[1], hsl[2]);
    if s.abs() < 1e-9 {
        return [l, l, l];
    }
    let q = if l < 0.5 { l * (1.0 + s) } else { l + s - l * s };
    let p = 2.0 * l - q;
    let conv = |mut t: f32| {
        t = t.rem_euclid(1.0);
        if t < 1.0 / 6.0 { p + (q - p) * 6.0 * t }
        else if t < 0.5 { q }
        else if t < 2.0 / 3.0 { p + (q - p) * (2.0 / 3.0 - t) * 6.0 }
        else { p }
    };
    [conv(h + 1.0 / 3.0), conv(h), conv(h - 1.0 / 3.0)]
}

/// Blend one premultiplied float pixel; result alpha is src1's alpha and
/// the blend amount is src2's alpha scaled by the effect factor.
fn blend_pixel_float(mode: u32, src1: [f32; 4], src2: [f32; 4], fac: f32) -> [f32; 4] {
    let t = (src2[3] * fac).clamp(0.0, 1.0);
    if t == 0.0 {
        return src1;
    }
    // Work on straight colors, then re-premultiply by src1 alpha.
    let unpremul = |px: [f32; 4]| -> [f32; 3] {
        if px[3] > 0.0 { [px[0] / px[3], px[1] / px[3], px[2] / px[3]] }
        else { [0.0, 0.0, 0.0] }
    };
    let a = unpremul(src1);
    let b = unpremul(src2);
    let blended = match mode {
        STRIP_BLEND_HUE => {
            let (ha, hb) = (rgb_to_hsl(a), rgb_to_hsl(b));
            hsl_to_rgb([hb[0], ha[1], ha[2]])
        }
        STRIP_BLEND_SATURATION => {
            let (ha, hb) = (rgb_to_hsl(a), rgb_to_hsl(b));
            hsl_to_rgb([ha[0], hb[1], ha[2]])
        }
        STRIP_BLEND_VALUE => {
            let (ha, hb) = (rgb_to_hsl(a), rgb_to_hsl(b));
            hsl_to_rgb([ha[0], ha[1], hb[2]])
        }
        STRIP_BLEND_BLEND_COLOR => {
            let (ha, hb) = (rgb_to_hsl(a), rgb_to_hsl(b));
            hsl_to_rgb([hb[0], hb[1], ha[2]])
        }
        _ => [blend_channel(mode, a[0], b[0]),
              blend_channel(mode, a[1], b[1]),
              blend_channel(mode, a[2], b[2])],
    };
    let mut out = [0.0; 4];
    for c in 0..3 {
        out[c] = ((1.0 - t) * a[c] + t * blended[c]) * src1[3];
    }
    out[3] = src1[3];
    out
}

/// Upstream temporarily scales src2 alpha by fac inside the blend call;
/// modelled here by passing fac through.
pub fn apply_blend_function_float(
    fac: f32, mode: u32, src1: &[f32], src2: &[f32], dst: &mut [f32],
) {
    for ((a, b), d) in src1.chunks_exact(4).zip(src2.chunks_exact(4)).zip(dst.chunks_exact_mut(4)) {
        let out = blend_pixel_float(mode, [a[0], a[1], a[2], a[3]],
                                    [b[0], b[1], b[2], b[3]], fac);
        d.copy_from_slice(&out);
        d[3] = a[3];
    }
}
pub fn do_blend_effect_float(fac: f32, mode: u32, rect1: &[f32], rect2: &[f32], out: &mut [f32]) {
    apply_blend_function_float(fac, mode, rect1, rect2, out);
}
pub fn do_blend_effect_byte(fac: f32, mode: u32, rect1: &[u8], rect2: &[u8], out: &mut [u8]) {
    for ((a, b), d) in rect1.chunks_exact(4).zip(rect2.chunks_exact(4)).zip(out.chunks_exact_mut(4)) {
        let pa = load_premul_byte(a);
        let pb = load_premul_byte(b);
        let blended = blend_pixel_float(mode, pa, pb, fac);
        store_premul_byte(blended, d);
        d[3] = a[3];
    }
}

#[derive(Clone, Copy, Debug)]
pub struct BlendModeEffectOp {
    pub blend_mode: u32,
    pub factor: f32,
}
impl BlendModeEffectOp {
    pub fn apply_byte(&self, src1: &[u8], src2: &[u8], dst: &mut [u8]) {
        do_blend_effect_byte(self.factor, self.blend_mode, src1, src2, dst);
    }
    pub fn apply_float(&self, src1: &[f32], src2: &[f32], dst: &mut [f32]) {
        do_blend_effect_float(self.factor, self.blend_mode, src1, src2, dst);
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
    let is_opaque_before_transform = !dst_image.can_contain_alpha();
    SeqResult { image: Some(dst_image),
                is_opaque_before_transform,
                translation: [0.0, 0.0] }
}

pub fn do_alphaover_effect(context: &RenderData, fac: f32, src1: &SeqResult, src2: &SeqResult) -> SeqResult {
    let op = AlphaOverEffectOp { factor: fac };
    run(context, src1, src2, |a, b, d| op.apply_byte(a, b, d), |a, b, d| op.apply_float(a, b, d))
}
pub fn do_alphaunder_effect(context: &RenderData, fac: f32, src1: &SeqResult, src2: &SeqResult) -> SeqResult {
    let op = AlphaUnderEffectOp { factor: fac };
    run(context, src1, src2, |a, b, d| op.apply_byte(a, b, d), |a, b, d| op.apply_float(a, b, d))
}
pub fn do_blend_mode_effect(
    context: &RenderData, strip_blend_mode: u32, fac: f32,
    src1: &SeqResult, src2: &SeqResult,
) -> SeqResult {
    let op = BlendModeEffectOp { blend_mode: strip_blend_mode, factor: fac };
    run(context, src1, src2, |a, b, d| op.apply_byte(a, b, d), |a, b, d| op.apply_float(a, b, d))
}

#[derive(Clone, Debug, Default)]
pub struct ColorMixStrip {
    pub effectdata: Option<ColorMixVars>,
}
pub fn init_colormix_effect(strip: &mut ColorMixStrip) {
    strip.effectdata = Some(ColorMixVars::default());
}
pub fn free_colormix_effect(strip: &mut ColorMixStrip) {
    strip.effectdata = None;
}
pub fn copy_colormix_effect(dst: &mut ColorMixStrip, src: &ColorMixStrip) {
    dst.effectdata = src.effectdata;
}
pub fn do_colormix_effect(
    context: &RenderData, strip: &ColorMixStrip,
    src1: &SeqResult, src2: &SeqResult,
) -> SeqResult {
    let data = strip.effectdata.unwrap_or_default();
    let op = BlendModeEffectOp { blend_mode: data.blend_effect, factor: data.factor };
    run(context, src1, src2, |a, b, d| op.apply_byte(a, b, d), |a, b, d| op.apply_float(a, b, d))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlyOut { Noop, MulInput1, MulInput2 }
pub fn blend_mode_effect_get_handle() -> (&'static str, EarlyOut) {
    ("blend_mode", EarlyOut::MulInput2)
}
pub fn color_mix_effect_get_handle() -> (&'static str, EarlyOut) {
    ("color_mix", EarlyOut::MulInput2)
}
pub fn alpha_over_effect_get_handle() -> (&'static str, EarlyOut) {
    ("alpha_over", EarlyOut::MulInput1)
}
pub fn alpha_under_effect_get_handle() -> (&'static str, EarlyOut) {
    ("alpha_under", EarlyOut::Noop)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alpha_over_opaque_foreground_wins() {
        let op = AlphaOverEffectOp { factor: 1.0 };
        let mut dst = [0.0f32; 4];
        op.apply_float(&[1.0, 0.0, 0.0, 1.0], &[0.0, 0.0, 1.0, 1.0], &mut dst);
        assert_eq!(dst, [1.0, 0.0, 0.0, 1.0]);
    }
    #[test]
    fn alpha_under_fills_transparent_background() {
        let op = AlphaUnderEffectOp { factor: 1.0 };
        let mut dst = [0.0f32; 4];
        // src1 is foreground (red, half alpha premul), src2 background blue.
        op.apply_float(&[0.5, 0.0, 0.0, 0.5], &[0.0, 0.0, 0.0, 0.0], &mut dst);
        assert_eq!(dst, [0.5, 0.0, 0.0, 0.5]);
    }
    #[test]
    fn screen_and_overlay_channels() {
        assert_eq!(blend_channel(STRIP_BLEND_SCREEN, 0.0, 0.5), 0.5);
        assert_eq!(blend_channel(STRIP_BLEND_OVERLAY, 0.5, 0.25), 0.25);
        assert_eq!(blend_channel(STRIP_BLEND_DIFFERENCE, 0.75, 0.25), 0.5);
    }
    #[test]
    fn blend_keeps_src1_alpha() {
        let mut dst = [0.0f32; 4];
        do_blend_effect_float(1.0, STRIP_BLEND_SCREEN,
                              &[0.0, 0.0, 0.0, 0.5], &[1.0, 1.0, 1.0, 1.0], &mut dst);
        assert_eq!(dst[3], 0.5);
        assert_eq!(dst[0], 0.5); // straight white, premultiplied by 0.5
    }
}
