//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_hue_correct.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_hue_correct.cc";
pub const ORIGINAL_LINES: u32 = 182;
pub const STATUS: &str = "written-partial: CurveMapping spline evaluation modelled as piecewise-linear points; panel modelled as plan; blend IO modelled as record plan";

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

/// Mask blending: interpolate input->result per channel by mask RGB.
/// `mask` is premultiplied float pixels, or None for no mask.
pub fn apply_mask(input: [f32; 4], result: &mut [f32; 4], mask: Option<[f32; 4]>) {
    if let Some(m) = mask {
        for c in 0..3 {
            result[c] = input[c] + (result[c] - input[c]) * m[c];
        }
    }
}
pub fn load_premul_byte(ptr: &[u8]) -> [f32; 4] {
    let a = ptr[3] as f32 / 255.0;
    [ptr[0] as f32 / 255.0 * a, ptr[1] as f32 / 255.0 * a,
     ptr[2] as f32 / 255.0 * a, a]
}
pub fn store_premul_byte(pix: [f32; 4], dst: &mut [u8]) {
    let a = pix[3].clamp(0.0, 1.0);
    for c in 0..3 {
        let v = if a > 0.0 { pix[c] / a } else { 0.0 };
        dst[c] = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
    dst[3] = (a * 255.0 + 0.5) as u8;
}
pub fn load_raw_byte(ptr: &[u8]) -> [f32; 4] {
    [ptr[0] as f32 / 255.0, ptr[1] as f32 / 255.0,
     ptr[2] as f32 / 255.0, ptr[3] as f32 / 255.0]
}
pub fn store_raw_byte(pix: [f32; 4], dst: &mut [u8]) {
    for c in 0..4 {
        dst[c] = (pix[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
}
/// Mask pixel at index i from an optional mask image (float or byte).
pub fn mask_pixel(mask: Option<&ImBuf>, i: usize) -> Option<[f32; 4]> {
    let mask = mask?;
    match &mask.data {
        ImageData::Float(px) => {
            let p = &px[i * 4..i * 4 + 4];
            Some([p[0], p[1], p[2], p[3]])
        }
        ImageData::Byte(px) => Some(load_raw_byte(&px[i * 4..i * 4 + 4])),
    }
}
/// Apply a per-pixel float transform to an image in place, with mask.
/// `premul` selects premultiplied vs raw byte conversion.
pub fn apply_pixel_op<F: Fn([f32; 4]) -> [f32; 4]>(
    image: &mut ImBuf, mask: Option<&ImBuf>, premul: bool, op: F,
) {
    match &mut image.data {
        ImageData::Float(px) => {
            for (i, p) in px.chunks_exact_mut(4).enumerate() {
                let input = [p[0], p[1], p[2], p[3]];
                let mut result = op(input);
                apply_mask(input, &mut result, mask_pixel(mask, i));
                p.copy_from_slice(&result);
            }
        }
        ImageData::Byte(px) => {
            for (i, p) in px.chunks_exact_mut(4).enumerate() {
                let input = if premul { load_premul_byte(p) } else { load_raw_byte(p) };
                let mut result = op(input);
                apply_mask(input, &mut result, mask_pixel(mask, i));
                if premul { store_premul_byte(result, p); } else { store_raw_byte(result, p); }
            }
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypeInfo {
    pub idname: &'static str, pub name: &'static str, pub struct_name: &'static str,
    pub has_init_data: bool, pub has_free_data: bool, pub has_copy_data: bool,
    pub has_apply: bool, pub has_panel_register: bool,
    pub has_blend_write: bool, pub has_blend_read: bool,
}

/// Curve mapping stand-in: per-channel control points, piecewise linear.
/// Channel 3 (combined) is applied first for RGB curves, as upstream
/// evaluates the combined curve then per-channel curves.
#[derive(Clone, Debug, PartialEq)]
pub struct CurveMapping {
    pub channels: Vec<Vec<(f32, f32)>>,
    pub clip_min: [f32; 2],
    pub clip_max: [f32; 2],
    pub preset_mid8: bool,
    pub use_wrapping: bool,
    pub cur: i32,
    pub black: [f32; 3],
    pub white: [f32; 3],
}
impl CurveMapping {
    pub fn new_defaults(num_channels: usize) -> Self {
        Self {
            channels: vec![vec![(0.0, 0.0), (1.0, 1.0)]; num_channels],
            clip_min: [0.0, 0.0],
            clip_max: [1.0, 1.0],
            preset_mid8: false,
            use_wrapping: false,
            cur: 0,
            black: [0.0; 3],
            white: [1.0; 3],
        }
    }
    pub fn evaluate(&self, channel: usize, x: f32) -> f32 {
        let Some(points) = self.channels.get(channel) else { return x };
        if points.is_empty() { return x; }
        let x = if self.use_wrapping { x.rem_euclid(1.0) } else { x };
        if x <= points[0].0 { return points[0].1; }
        for pair in points.windows(2) {
            let (x0, y0) = pair[0];
            let (x1, y1) = pair[1];
            if x <= x1 {
                if (x1 - x0).abs() < 1e-9 { return y1; }
                return y0 + (y1 - y0) * (x - x0) / (x1 - x0);
            }
        }
        points[points.len() - 1].1
    }
    /// Evaluate premultiplied RGB: un-premultiply, apply combined (ch 3)
    /// then per-channel curves with black/white points, re-premultiply.
    pub fn evaluate_premul_rgb(&self, input: [f32; 4]) -> [f32; 4] {
        let a = input[3];
        let mut result = [0.0; 4];
        result[3] = a;
        for c in 0..3 {
            let straight = if a > 0.0 { input[c] / a } else { input[c] };
            let range = self.white[c] - self.black[c];
            let normalized = if range.abs() > 1e-9 {
                (straight - self.black[c]) / range
            } else {
                straight
            };
            let mut v = normalized;
            if self.channels.len() > 3 {
                v = self.evaluate(3, v);
            }
            v = self.evaluate(c, v);
            result[c] = (self.black[c] + v * range) * a;
        }
        result
    }
}

pub const SEQ_MODIFIER_TYPE_HUE_CORRECT: u32 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct HueCorrectModifierData {
    pub curve_mapping: CurveMapping,
}
pub fn hue_correct_init_data() -> HueCorrectModifierData {
    let mut mapping = CurveMapping::new_defaults(3);
    mapping.preset_mid8 = true;
    // MID8 preset: flat 0.5 curves (neutral correction).
    for channel in &mut mapping.channels {
        *channel = (0..=8).map(|i| (i as f32 / 8.0, 0.5)).collect();
    }
    mapping.use_wrapping = true;
    mapping.cur = 1; // default to showing Saturation
    HueCorrectModifierData { curve_mapping: mapping }
}
pub fn hue_correct_free_data(data: &mut HueCorrectModifierData) {
    data.curve_mapping.channels.clear();
}
pub fn hue_correct_copy_data(target: &mut HueCorrectModifierData, src: &HueCorrectModifierData) {
    target.curve_mapping = src.curve_mapping.clone();
}

pub fn rgb_to_hsv(r: f32, g: f32, b: f32) -> [f32; 3] {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d.abs() < 1e-9 {
        0.0
    } else if max == r {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if max == g {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    let s = if max.abs() < 1e-9 { 0.0 } else { d / max };
    [h, s, max]
}
pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h = h.rem_euclid(1.0) * 6.0;
    let i = h.floor() as i32;
    let f = h - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i.rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

#[derive(Clone, Debug)]
pub struct HueCorrectApplyOp {
    pub curve_mapping: CurveMapping,
}
impl HueCorrectApplyOp {
    pub fn apply_pixel(&self, input: [f32; 4]) -> [f32; 4] {
        // Raw values, matching upstream.
        let mut hsv = rgb_to_hsv(input[0], input[1], input[2]);
        let f = self.curve_mapping.evaluate(0, hsv[0]);
        hsv[0] += f - 0.5;
        let f = self.curve_mapping.evaluate(1, hsv[0]);
        hsv[1] *= f * 2.0;
        let f = self.curve_mapping.evaluate(2, hsv[0]);
        hsv[2] *= f * 2.0;
        hsv[0] -= hsv[0].floor();
        hsv[1] = hsv[1].clamp(0.0, 1.0);
        let rgb = hsv_to_rgb(hsv[0], hsv[1], hsv[2]);
        [rgb[0], rgb[1], rgb[2], input[3]]
    }
}

pub fn hue_correct_apply(
    data: &HueCorrectModifierData, image: &mut ImBuf, mask: Option<&ImBuf>,
) {
    let op = HueCorrectApplyOp { curve_mapping: data.curve_mapping.clone() };
    apply_pixel_op(image, mask, false, |px| op.apply_pixel(px));
}

pub fn hue_correct_panel_draw() -> Vec<&'static str> {
    vec!["curve_mapping", "open_mask_input_panel"]
}
pub fn hue_correct_register() -> u32 { SEQ_MODIFIER_TYPE_HUE_CORRECT }
pub fn hue_correct_write() -> Vec<&'static str> { vec!["CurveMapping"] }
pub fn hue_correct_read(records: &[&str]) -> HueCorrectModifierData {
    debug_assert_eq!(records, ["CurveMapping"]);
    hue_correct_init_data()
}

pub const SEQ_MODIFIER_TYPE_HUE_CORRECT_INFO: TypeInfo = TypeInfo {
    idname: "HueCorrect", name: "Hue Correct",
    struct_name: "HueCorrectModifierData",
    has_init_data: true, has_free_data: true, has_copy_data: true,
    has_apply: true, has_panel_register: true,
    has_blend_write: true, has_blend_read: true,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_curves_identity() {
        let data = hue_correct_init_data();
        let op = HueCorrectApplyOp { curve_mapping: data.curve_mapping.clone() };
        let out = op.apply_pixel([1.0, 0.0, 0.0, 1.0]);
        assert!((out[0] - 1.0).abs() < 1e-6 && out[1].abs() < 1e-6);
        assert_eq!(data.curve_mapping.cur, 1);
        assert!(data.curve_mapping.use_wrapping);
    }
    #[test]
    fn hsv_round_trip() {
        let hsv = rgb_to_hsv(0.2, 0.4, 0.6);
        let rgb = hsv_to_rgb(hsv[0], hsv[1], hsv[2]);
        for c in 0..3 {
            assert!((rgb[c] - [0.2, 0.4, 0.6][c]).abs() < 1e-6);
        }
    }
}
