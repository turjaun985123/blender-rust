//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_mask.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_mask.cc";
pub const ORIGINAL_LINES: u32 = 104;
pub const STATUS: &str = "written-partial: panel drawing modelled as a property plan; mask rendering modelled as caller-supplied mask image";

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

pub const SEQ_MODIFIER_TYPE_MASK: u32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SequencerMaskModifierData;

#[derive(Clone, Copy, Debug, Default)]
pub struct MaskApplyOp;
impl MaskApplyOp {
    /// Byte buffers are straight alpha: only alpha is scaled.
    pub fn apply_byte_pixel(&self, pixel: &mut [u8], mask_min: f32) {
        pixel[3] = (pixel[3] as f32 * mask_min) as u8;
    }
    /// Float buffers are premultiplied: color scales with alpha.
    pub fn apply_float_pixel(&self, pixel: &mut [f32], mask_min: f32) {
        for c in 0..4 {
            pixel[c] *= mask_min;
        }
    }
}

fn mask_min_at(mask: &ImBuf, i: usize) -> f32 {
    match &mask.data {
        ImageData::Float(px) => {
            let p = &px[i * 4..i * 4 + 4];
            p[0].min(p[1]).min(p[2])
        }
        ImageData::Byte(px) => {
            let p = &px[i * 4..i * 4 + 4];
            p[0].min(p[1]).min(p[2]) as f32 / 255.0
        }
    }
}

/// Returns true when a mask was applied (image gained transparency).
pub fn maskmodifier_apply(image: &mut ImBuf, mask: Option<&ImBuf>) -> bool {
    let Some(mask) = mask else { return false };
    let op = MaskApplyOp;
    match &mut image.data {
        ImageData::Byte(px) => {
            for (i, p) in px.chunks_exact_mut(4).enumerate() {
                op.apply_byte_pixel(p, mask_min_at(mask, i));
            }
        }
        ImageData::Float(px) => {
            for (i, p) in px.chunks_exact_mut(4).enumerate() {
                op.apply_float_pixel(p, mask_min_at(mask, i));
            }
        }
    }
    true
}

pub fn maskmodifier_panel_draw() -> Vec<&'static str> {
    vec!["input_mask_type", "input_mask_strip", "input_mask_id", "mask_time"]
}
pub fn maskmodifier_register() -> u32 { SEQ_MODIFIER_TYPE_MASK }

pub const SEQ_MODIFIER_TYPE_MASK_INFO: TypeInfo = TypeInfo {
    idname: "Mask", name: "Mask", struct_name: "SequencerMaskModifierData",
    has_init_data: false, has_free_data: false, has_copy_data: false,
    has_apply: true, has_panel_register: true,
    has_blend_write: false, has_blend_read: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn byte_only_alpha_scales() {
        let mut image = ImBuf::new_byte(1, 1);
        if let ImageData::Byte(px) = &mut image.data {
            px.copy_from_slice(&[200, 100, 50, 255]);
        }
        let mut mask = ImBuf::new_byte(1, 1);
        if let ImageData::Byte(px) = &mut mask.data {
            px.copy_from_slice(&[128, 255, 255, 255]);
        }
        assert!(maskmodifier_apply(&mut image, Some(&mask)));
        match &image.data {
            ImageData::Byte(px) => assert_eq!(px, &[200, 100, 50, 128]),
            _ => panic!("byte expected"),
        }
        assert!(!maskmodifier_apply(&mut image, None));
    }
}
