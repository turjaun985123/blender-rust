//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_solid_color.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_solid_color.cc";
pub const ORIGINAL_LINES: u32 = 83;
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidColorVars {
    pub col: [f32; 3],
    pub width: i32,
    pub height: i32,
}
impl Default for SolidColorVars {
    fn default() -> Self { Self { col: [0.5, 0.5, 0.5], width: 1, height: 1 } }
}

#[derive(Clone, Debug, Default)]
pub struct SolidColorStrip {
    pub effectdata: Option<SolidColorVars>,
}
pub fn init_solid_color(strip: &mut SolidColorStrip) {
    strip.effectdata = Some(SolidColorVars::default());
}
pub fn free_solid_color(strip: &mut SolidColorStrip) {
    strip.effectdata = None;
}
pub fn copy_solid_color(dst: &mut SolidColorStrip, src: &SolidColorStrip) {
    dst.effectdata = src.effectdata;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlyOut { NoInput }
pub fn early_out_color() -> EarlyOut { EarlyOut::NoInput }

fn rgb_float_to_uchar(col: [f32; 3]) -> [u8; 4] {
    let mut out = [0u8; 4];
    for c in 0..3 {
        out[c] = (col[c].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    }
    out[3] = 255;
    out
}

pub fn do_solid_color(strip: &SolidColorStrip) -> SeqResult {
    let vars = strip.effectdata.unwrap_or_default();
    let mut image = ImBuf::new_byte(vars.width, vars.height);
    let color = rgb_float_to_uchar(vars.col);
    if let ImageData::Byte(px) = &mut image.data {
        for pixel in px.chunks_exact_mut(4) {
            pixel.copy_from_slice(&color);
        }
    }
    SeqResult { image: Some(image), is_opaque_before_transform: true, translation: [0.0, 0.0] }
}

pub fn solid_color_effect_get_handle() -> (EarlyOut, &'static str) {
    (early_out_color(), "solid_color")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fills_opaque_color() {
        let mut strip = SolidColorStrip::default();
        init_solid_color(&mut strip);
        strip.effectdata.as_mut().unwrap().width = 2;
        strip.effectdata.as_mut().unwrap().height = 2;
        strip.effectdata.as_mut().unwrap().col = [1.0, 0.0, 0.5];
        let out = do_solid_color(&strip);
        assert!(out.is_opaque_before_transform);
        match &out.image.unwrap().data {
            ImageData::Byte(px) => assert_eq!(&px[..4], &[255, 0, 128, 255]),
            _ => panic!("byte image expected"),
        }
        free_solid_color(&mut strip);
        assert!(strip.effectdata.is_none());
    }
}
