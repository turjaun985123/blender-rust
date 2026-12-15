//! Rust port of upstream Blender file `source/blender/sequencer/intern/modifiers/MOD_color_balance.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/modifiers/MOD_color_balance.cc";
pub const ORIGINAL_LINES: u32 = 385;
pub const STATUS: &str = "written-partial: panel drawing modelled as a property plan; mask transform sampling modelled as direct mask";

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

pub const SEQ_MODIFIER_TYPE_COLOR_BALANCE: u32 = 1;
pub const SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN: u32 = 0;
pub const SEQ_COLOR_BALANCE_METHOD_SLOPEOFFSETPOWER: u32 = 1;
pub const SEQ_COLOR_BALANCE_INVERSE_NONE: u32 = 0;
pub const SEQ_COLOR_BALANCE_INVERSE_GAIN: u32 = 1 << 0;
pub const SEQ_COLOR_BALANCE_INVERSE_GAMMA: u32 = 1 << 1;
pub const SEQ_COLOR_BALANCE_INVERSE_LIFT: u32 = 1 << 2;
pub const SEQ_COLOR_BALANCE_INVERSE_SLOPE: u32 = 1 << 3;
pub const SEQ_COLOR_BALANCE_INVERSE_OFFSET: u32 = 1 << 4;
pub const SEQ_COLOR_BALANCE_INVERSE_POWER: u32 = 1 << 5;
pub const CB_TABLE_SIZE: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StripColorBalance {
    pub method: u32,
    pub lift: [f32; 3],
    pub gamma: [f32; 3],
    pub gain: [f32; 3],
    pub slope: [f32; 3],
    pub offset: [f32; 3],
    pub power: [f32; 3],
    pub flag: u32,
}
impl Default for StripColorBalance {
    fn default() -> Self {
        Self { method: SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN,
               lift: [1.0; 3], gamma: [1.0; 3], gain: [1.0; 3],
               slope: [1.0; 3], offset: [1.0; 3], power: [1.0; 3],
               flag: SEQ_COLOR_BALANCE_INVERSE_NONE }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorBalanceModifierData {
    pub color_balance: StripColorBalance,
    pub color_multiply: f32,
}
impl Default for ColorBalanceModifierData {
    fn default() -> Self {
        Self { color_balance: StripColorBalance::default(), color_multiply: 1.0 }
    }
}
pub fn color_balance_init_data() -> ColorBalanceModifierData {
    ColorBalanceModifierData::default()
}

pub fn color_balance_lgg(input: f32, lift: f32, gain: f32, gamma: f32, mul: f32) -> f32 {
    let mut x = ((input - 1.0) * lift + 1.0) * gain;
    x = x.max(0.0);
    x = x.powf(gamma) * mul;
    x.clamp(f32::MIN_POSITIVE, f32::MAX)
}
pub fn color_balance_sop(input: f32, slope: f32, offset: f32, power: f32, mul: f32) -> f32 {
    let mut x = input * slope + offset;
    x = x.max(0.0);
    x = x.powf(power) * mul;
    x.clamp(f32::MIN_POSITIVE, f32::MAX)
}

pub fn make_cb_table_lgg(lift: f32, gain: f32, gamma: f32, mul: f32) -> [f32; CB_TABLE_SIZE] {
    let mut table = [0.0; CB_TABLE_SIZE];
    for (i, entry) in table.iter_mut().enumerate() {
        let x = i as f32 / (CB_TABLE_SIZE - 1) as f32;
        *entry = color_balance_lgg(x, lift, gain, gamma, mul);
    }
    table
}
pub fn make_cb_table_sop(slope: f32, offset: f32, power: f32, mul: f32) -> [f32; CB_TABLE_SIZE] {
    let mut table = [0.0; CB_TABLE_SIZE];
    for (i, entry) in table.iter_mut().enumerate() {
        let x = i as f32 / (CB_TABLE_SIZE - 1) as f32;
        *entry = color_balance_sop(x, slope, offset, power, mul);
    }
    table
}

pub struct ColorBalanceApplyOp {
    pub method: u32,
    pub lift: [f32; 3],
    pub gain: [f32; 3],
    pub gamma: [f32; 3],
    pub slope: [f32; 3],
    pub offset: [f32; 3],
    pub power: [f32; 3],
    pub multiplier: f32,
    pub lut: Option<Box<[[f32; CB_TABLE_SIZE]; 3]>>,
}
impl ColorBalanceApplyOp {
    fn init_lgg(&mut self, data: &StripColorBalance) {
        for c in 0..3 {
            self.lift[c] = 2.0 - data.lift[c];
        }
        if data.flag & SEQ_COLOR_BALANCE_INVERSE_LIFT != 0 {
            for c in 0..3 {
                if self.lift[c] > 1.0 {
                    self.lift[c] = (self.lift[c] - 1.0).powi(2) + 1.0;
                }
                self.lift[c] = 2.0 - self.lift[c];
            }
        }
        self.gain = data.gain;
        if data.flag & SEQ_COLOR_BALANCE_INVERSE_GAIN != 0 {
            for c in 0..3 {
                self.gain[c] = 1.0 / self.gain[c].max(1.0e-6);
            }
        }
        self.gamma = data.gamma;
        if data.flag & SEQ_COLOR_BALANCE_INVERSE_GAMMA == 0 {
            for c in 0..3 {
                self.gamma[c] = 1.0 / self.gamma[c].max(1.0e-6);
            }
        }
    }
    fn init_sop(&mut self, data: &StripColorBalance) {
        self.slope = data.slope;
        if data.flag & SEQ_COLOR_BALANCE_INVERSE_SLOPE != 0 {
            for c in 0..3 {
                self.slope[c] = 1.0 / self.slope[c].max(1.0e-6);
            }
        }
        for c in 0..3 {
            self.offset[c] = data.offset[c] - 1.0;
        }
        if data.flag & SEQ_COLOR_BALANCE_INVERSE_OFFSET != 0 {
            for c in 0..3 {
                self.offset[c] = -self.offset[c];
            }
        }
        self.power = data.power;
        if data.flag & SEQ_COLOR_BALANCE_INVERSE_POWER == 0 {
            for c in 0..3 {
                self.power[c] = 1.0 / self.power[c].max(1.0e-6);
            }
        }
    }
    pub fn init(data: &ColorBalanceModifierData, byte_image: bool) -> Self {
        let mut op = Self {
            method: data.color_balance.method,
            lift: [0.0; 3], gain: [0.0; 3], gamma: [0.0; 3],
            slope: [0.0; 3], offset: [0.0; 3], power: [0.0; 3],
            multiplier: data.color_multiply,
            lut: None,
        };
        if op.method == SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN {
            op.init_lgg(&data.color_balance);
            if byte_image {
                op.lut = Some(Box::new([
                    make_cb_table_lgg(op.lift[0], op.gain[0], op.gamma[0], op.multiplier),
                    make_cb_table_lgg(op.lift[1], op.gain[1], op.gamma[1], op.multiplier),
                    make_cb_table_lgg(op.lift[2], op.gain[2], op.gamma[2], op.multiplier),
                ]));
            }
        } else if op.method == SEQ_COLOR_BALANCE_METHOD_SLOPEOFFSETPOWER {
            op.init_sop(&data.color_balance);
            if byte_image {
                op.lut = Some(Box::new([
                    make_cb_table_sop(op.slope[0], op.offset[0], op.power[0], op.multiplier),
                    make_cb_table_sop(op.slope[1], op.offset[1], op.power[1], op.multiplier),
                    make_cb_table_sop(op.slope[2], op.offset[2], op.power[2], op.multiplier),
                ]));
            }
        }
        op
    }
    /// Float path: full math per channel.
    pub fn apply_pixel_float(&self, input: [f32; 4]) -> [f32; 4] {
        let mut result = [0.0; 4];
        result[3] = input[3];
        for c in 0..3 {
            result[c] = if self.method == SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN {
                color_balance_lgg(input[c], self.lift[c], self.gain[c],
                                  self.gamma[c], self.multiplier)
            } else {
                color_balance_sop(input[c], self.slope[c], self.offset[c],
                                  self.power[c], self.multiplier)
            };
        }
        result
    }
    /// Byte path: table lookup on the premultiplied value.
    pub fn apply_pixel_byte_lut(&self, input: [f32; 4]) -> [f32; 4] {
        let mut result = [0.0; 4];
        result[3] = input[3];
        if let Some(lut) = &self.lut {
            for c in 0..3 {
                let p = (input[c] * (CB_TABLE_SIZE - 1) as f32 + 0.5) as i32;
                let p = p.clamp(0, CB_TABLE_SIZE as i32 - 1) as usize;
                result[c] = lut[c][p];
            }
        }
        result
    }
}

pub fn color_balance_apply(
    data: &ColorBalanceModifierData, image: &mut ImBuf, mask: Option<&ImBuf>,
) {
    let byte_image = !image.is_float();
    let op = ColorBalanceApplyOp::init(data, byte_image);
    if byte_image {
        apply_pixel_op(image, mask, true, |px| op.apply_pixel_byte_lut(px));
    } else {
        apply_pixel_op(image, mask, true, |px| op.apply_pixel_float(px));
    }
}

/// Panel plan depends on correction method.
pub fn color_balance_panel_draw(method: u32) -> Vec<&'static str> {
    let mut rows = vec!["color_multiply", "correction_method"];
    if method == SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN {
        rows.extend(["lift", "invert_lift", "gamma", "invert_gamma",
                     "gain", "invert_gain"]);
    } else {
        rows.extend(["offset", "invert_offset", "slope", "invert_slope",
                     "power", "invert_power"]);
    }
    rows.push("open_mask_input_panel");
    rows
}
pub fn color_balance_register() -> u32 { SEQ_MODIFIER_TYPE_COLOR_BALANCE }

pub const SEQ_MODIFIER_TYPE_COLOR_BALANCE_INFO: TypeInfo = TypeInfo {
    idname: "ColorBalance", name: "Color Balance",
    struct_name: "ColorBalanceModifierData",
    has_init_data: true, has_free_data: false, has_copy_data: false,
    has_apply: true, has_panel_register: true,
    has_blend_write: false, has_blend_read: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_defaults_both_methods() {
        for method in [SEQ_COLOR_BALANCE_METHOD_LIFTGAMMAGAIN,
                       SEQ_COLOR_BALANCE_METHOD_SLOPEOFFSETPOWER] {
            let mut data = color_balance_init_data();
            data.color_balance.method = method;
            let op = ColorBalanceApplyOp::init(&data, false);
            let out = op.apply_pixel_float([0.25, 0.5, 0.75, 1.0]);
            for c in 0..3 {
                assert!((out[c] - [0.25, 0.5, 0.75][c]).abs() < 1e-6, "method {method}");
            }
        }
    }
    #[test]
    fn gain_brightens_and_lut_matches() {
        let mut data = color_balance_init_data();
        data.color_balance.gain = [2.0, 2.0, 2.0];
        let op = ColorBalanceApplyOp::init(&data, true);
        assert!((op.apply_pixel_float([0.25, 0.25, 0.25, 1.0])[0] - 0.5).abs() < 1e-6);
        let lut_out = op.apply_pixel_byte_lut([0.25, 0.25, 0.25, 1.0])[0];
        assert!((lut_out - 0.5).abs() < 0.01);
    }
}
