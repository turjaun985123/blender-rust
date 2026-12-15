//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_tonemap.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_tonemap.cc";
pub const ORIGINAL_LINES: u32 = 369;
pub const STATUS: &str = "written-partial: OCIO scene-linear conversion modelled as identity over float records (byte path via premul scaling); panel modelled as plan";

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

pub const SEQ_MODIFIER_TYPE_TONEMAP: u32 = 7;
pub const SEQ_TONEMAP_RH_SIMPLE: u32 = 0;
pub const SEQ_TONEMAP_RD_PHOTORECEPTOR: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SequencerTonemapModifierData {
    pub key: f32,
    pub offset: f32,
    pub gamma: f32,
    pub intensity: f32,
    pub contrast: f32,
    pub adaptation: f32,
    pub correction: f32,
    pub tonemap_type: u32,
}
impl Default for SequencerTonemapModifierData {
    fn default() -> Self {
        Self { key: 0.18, offset: 1.0, gamma: 1.0, intensity: 0.0,
               contrast: 0.0, adaptation: 1.0, correction: 0.0,
               tonemap_type: SEQ_TONEMAP_RD_PHOTORECEPTOR }
    }
}
pub fn tonemapmodifier_init_data() -> SequencerTonemapModifierData {
    SequencerTonemapModifierData::default()
}

/// Average-luminance statistics derived from the input image.
#[derive(Clone, Copy, Debug, Default)]
pub struct AvgLogLum {
    pub al: f32,
    pub auto_key: f32,
    pub lav: f32,
    pub cav: [f32; 3],
    pub igm: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct AreaLuminance {
    pub pixel_count: i64,
    pub sum: f64,
    pub color_sum: [f32; 3],
    pub log_sum: f64,
    pub min: f32,
    pub max: f32,
}
impl Default for AreaLuminance {
    fn default() -> Self {
        Self { pixel_count: 0, sum: 0.0, color_sum: [0.0; 3],
               log_sum: 0.0, min: f32::MAX, max: -f32::MAX }
    }
}
impl AreaLuminance {
    pub fn merge(&self, other: &Self) -> Self {
        Self {
            pixel_count: self.pixel_count + other.pixel_count,
            sum: self.sum + other.sum,
            color_sum: [self.color_sum[0] + other.color_sum[0],
                        self.color_sum[1] + other.color_sum[1],
                        self.color_sum[2] + other.color_sum[2]],
            log_sum: self.log_sum + other.log_sum,
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }
}

/// Rec.709 luminance, as the color-management luminance upstream.
pub fn luminance(rgb: [f32; 3]) -> f32 {
    0.2126 * rgb[0] + 0.7152 * rgb[1] + 0.0722 * rgb[2]
}

pub fn pixels_to_scene_linear_float(pixels: &mut [[f32; 4]]) {
    // Identity in this port: float records are already scene-linear.
    let _ = pixels;
}
pub fn pixels_to_scene_linear_byte(pixels: &[u8]) -> Vec<[f32; 4]> {
    pixels.chunks_exact(4).map(|p| load_premul_byte(p)).collect()
}
pub fn scene_linear_to_image_chunk_byte(src: &[[f32; 4]], dst: &mut [u8]) {
    for (px, d) in src.iter().zip(dst.chunks_exact_mut(4)) {
        store_premul_byte(*px, d);
    }
}
pub fn scene_linear_to_image_chunk_float(pixels: &mut [[f32; 4]]) {
    let _ = pixels;
}

pub fn tonemap_calc_chunk_luminance(
    scene_linear: &[[f32; 4]], lum: &mut AreaLuminance,
) {
    for pixel in scene_linear {
        lum.pixel_count += 1;
        let l = luminance([pixel[0], pixel[1], pixel[2]]);
        lum.sum += l as f64;
        lum.color_sum[0] += pixel[0];
        lum.color_sum[1] += pixel[1];
        lum.color_sum[2] += pixel[2];
        lum.log_sum += (l.max(0.0) + 1e-5).ln() as f64;
        lum.max = lum.max.max(l);
        lum.min = lum.min.min(l);
    }
}

pub fn tonemap_calc_input_luminance(image: &ImBuf) -> AreaLuminance {
    let mut lum = AreaLuminance::default();
    match &image.data {
        ImageData::Float(px) => {
            let pixels: Vec<[f32; 4]> = px.chunks_exact(4)
                .map(|p| [p[0], p[1], p[2], p[3]]).collect();
            tonemap_calc_chunk_luminance(&pixels, &mut lum);
        }
        ImageData::Byte(px) => {
            let pixels = pixels_to_scene_linear_byte(px);
            tonemap_calc_chunk_luminance(&pixels, &mut lum);
        }
    }
    lum
}

pub fn tonemap_simple_pixel(
    input: [f32; 4], data: &SequencerTonemapModifierData, avg: &AvgLogLum,
) -> [f32; 4] {
    let mut pixel = [input[0] * avg.al, input[1] * avg.al, input[2] * avg.al];
    for c in 0..3 {
        let d = pixel[c] + data.offset;
        pixel[c] /= if d == 0.0 { 1.0 } else { d };
    }
    if avg.igm != 0.0 {
        for c in 0..3 {
            pixel[c] = pixel[c].max(0.0).powf(avg.igm);
        }
    }
    [pixel[0], pixel[1], pixel[2], input[3]]
}

pub fn tonemap_rd_photoreceptor_pixel(
    input: [f32; 4], data: &SequencerTonemapModifierData, avg: &AvgLogLum,
) -> [f32; 4] {
    let f = (-data.intensity).exp();
    let m = if data.contrast > 0.0 {
        data.contrast
    } else {
        0.3 + 0.7 * avg.auto_key.powf(1.4)
    };
    let ic = 1.0 - data.correction;
    let ia = 1.0 - data.adaptation;
    let l = luminance([input[0], input[1], input[2]]);
    let mut pixel = [input[0], input[1], input[2]];
    for c in 0..3 {
        let i_l = pixel[c] + ic * (l - pixel[c]);
        let i_g = avg.cav[c] + ic * (avg.lav - avg.cav[c]);
        let i_a = i_l + ia * (i_g - i_l);
        pixel[c] /= (pixel[c] + (f * i_a).powf(m)).max(1.0e-30);
    }
    [pixel[0], pixel[1], pixel[2], input[3]]
}

pub struct TonemapApplyOp {
    pub lum: AreaLuminance,
    pub data: AvgLogLum,
    pub tonemap_type: u32,
    pub params: SequencerTonemapModifierData,
}
impl TonemapApplyOp {
    pub fn apply_pixel(&self, input: [f32; 4]) -> [f32; 4] {
        if self.tonemap_type == SEQ_TONEMAP_RD_PHOTORECEPTOR {
            tonemap_rd_photoreceptor_pixel(input, &self.params, &self.data)
        } else {
            tonemap_simple_pixel(input, &self.params, &self.data)
        }
    }
}

pub fn tonemapmodifier_apply(
    data: &SequencerTonemapModifierData, image: &mut ImBuf, mask: Option<&ImBuf>,
) {
    let lum = tonemap_calc_input_luminance(image);
    if lum.pixel_count == 0 {
        return;
    }
    let count = lum.pixel_count as f32;
    let maxl = (lum.max as f64 + 1e-5).ln();
    let minl = (lum.min as f64 + 1e-5).ln();
    let avl = lum.log_sum / lum.pixel_count as f64;
    let auto_key = if maxl > minl {
        ((maxl - avl) / (maxl - minl)) as f32
    } else {
        1.0
    };
    let al_exp = avl.exp() as f32;
    let avg = AvgLogLum {
        al: if al_exp == 0.0 { 0.0 } else { data.key / al_exp },
        auto_key,
        lav: (lum.sum / lum.pixel_count as f64) as f32,
        cav: [lum.color_sum[0] / count, lum.color_sum[1] / count,
              lum.color_sum[2] / count],
        igm: if data.gamma == 0.0 { 1.0 } else { 1.0 / data.gamma },
    };
    let op = TonemapApplyOp { lum, data: avg, tonemap_type: data.tonemap_type,
                              params: *data };
    apply_pixel_op(image, mask, true, |px| op.apply_pixel(px));
}

pub fn tonemapmodifier_panel_draw(tonemap_type: u32) -> Vec<&'static str> {
    let mut rows = vec!["tonemap_type"];
    if tonemap_type == SEQ_TONEMAP_RD_PHOTORECEPTOR {
        rows.extend(["intensity", "contrast", "adaptation", "correction"]);
    } else {
        rows.extend(["key", "offset", "gamma"]);
    }
    rows.push("open_mask_input_panel");
    rows
}
pub fn tonemapmodifier_register() -> u32 { SEQ_MODIFIER_TYPE_TONEMAP }

pub const SEQ_MODIFIER_TYPE_TONEMAP_INFO: TypeInfo = TypeInfo {
    idname: "Tonemap", name: "Tonemap",
    struct_name: "SequencerTonemapModifierData",
    has_init_data: true, has_free_data: false, has_copy_data: false,
    has_apply: true, has_panel_register: true,
    has_blend_write: false, has_blend_read: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn luminance_stats() {
        let mut image = ImBuf::new_float(2, 1);
        if let ImageData::Float(px) = &mut image.data {
            px.copy_from_slice(&[1.0, 1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
        }
        let lum = tonemap_calc_input_luminance(&image);
        assert_eq!(lum.pixel_count, 2);
        assert!((lum.max - 1.0).abs() < 1e-6);
        assert_eq!(lum.min, 0.0);
    }
    #[test]
    fn simple_tonemap_compresses_highlights() {
        let mut data = tonemapmodifier_init_data();
        data.tonemap_type = SEQ_TONEMAP_RH_SIMPLE;
        let mut image = ImBuf::new_float(1, 1);
        if let ImageData::Float(px) = &mut image.data {
            px.copy_from_slice(&[4.0, 4.0, 4.0, 1.0]);
        }
        tonemapmodifier_apply(&data, &mut image, None);
        match &image.data {
            ImageData::Float(px) => assert!(px[0] < 1.0 && px[0] > 0.0),
            _ => panic!("float expected"),
        }
    }
    #[test]
    fn photoreceptor_output_bounded() {
        let data = tonemapmodifier_init_data();
        let mut image = ImBuf::new_float(1, 1);
        if let ImageData::Float(px) = &mut image.data {
            px.copy_from_slice(&[2.0, 1.0, 0.5, 1.0]);
        }
        tonemapmodifier_apply(&data, &mut image, None);
        match &image.data {
            ImageData::Float(px) => {
                assert!(px[0] > 0.0 && px[0] < 2.0);
                assert_eq!(px[3], 1.0);
            }
            _ => panic!("float expected"),
        }
    }
}
