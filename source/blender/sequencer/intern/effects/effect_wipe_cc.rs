// Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_wipe.cc` (commit 7d892b4e).
// Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_wipe.cc";
pub const ORIGINAL_LINES: u32 = 254;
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

pub const SEQ_WIPE_SINGLE: u16 = 0;
pub const SEQ_WIPE_DOUBLE: u16 = 1;
pub const SEQ_WIPE_IRIS: u16 = 2;
pub const SEQ_WIPE_CLOCK: u16 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WipeVars {
    pub edge_width: f32,
    pub angle: f32,
    pub forward: i16,
    pub wipetype: u16,
}
impl Default for WipeVars {
    fn default() -> Self {
        Self { edge_width: 0.0, angle: 0.0, forward: 0, wipetype: SEQ_WIPE_SINGLE }
    }
}

#[derive(Clone, Debug, Default)]
pub struct WipeStrip {
    pub effectdata: Option<WipeVars>,
}
pub fn init_wipe_effect(strip: &mut WipeStrip) {
    strip.effectdata = Some(WipeVars::default());
}
pub fn free_wipe_effect(strip: &mut WipeStrip) {
    strip.effectdata = None;
}
pub fn copy_wipe_effect(dst: &mut WipeStrip, src: &WipeStrip) {
    dst.effectdata = src.effectdata;
}

fn safe_rcp(x: f32) -> f32 {
    if x == 0.0 { 0.0 } else { 1.0 / x }
}

/// Precomputed wipe geometry for one factor value.
#[derive(Clone, Copy, Debug)]
pub struct WipeData {
    pub size: [f32; 2],
    pub pos: [f32; 2],
    pub normal: [f32; 2],
    pub blend_width_inv: f32,
    pub iris_dist: f32,
    pub clock_angles: [f32; 2],
    pub clock_angle_inv_dif: f32,
    pub wipetype: u16,
    pub forward: bool,
}
impl WipeData {
    pub fn new(wipe: &WipeVars, width: i32, height: i32, fac: f32) -> Self {
        let size = [width as f32, height as f32];
        let forward = wipe.forward != 0;
        let mut pos = [0.0, 0.0];
        if wipe.wipetype == SEQ_WIPE_SINGLE {
            let t = if forward { fac } else { 1.0 - fac };
            pos = [size[0] * t, size[1] * t];
            if wipe.angle < 0.0 {
                pos[0] = size[0] - pos[0];
            }
        }
        if wipe.wipetype == SEQ_WIPE_DOUBLE {
            let t = if forward { 1.0 - fac } else { fac } * 0.5;
            let mut offset = [size[0] * t, size[1] * t];
            if wipe.angle < 0.0 {
                offset[0] = -offset[0];
            }
            pos = [size[0] * 0.5 + offset[0], size[1] * 0.5 + offset[1]];
        }
        // Angle negated to match historical behaviour.
        let normal = [-(-wipe.angle).sin(), (-wipe.angle).cos()];
        let mut blend_width = wipe.edge_width * ((width + height) as f32 / 2.0);
        if matches!(wipe.wipetype, SEQ_WIPE_DOUBLE | SEQ_WIPE_IRIS) {
            blend_width *= 0.5;
        }
        if matches!(wipe.wipetype, SEQ_WIPE_SINGLE | SEQ_WIPE_DOUBLE) {
            blend_width = blend_width.min(fac * size[1]);
            blend_width = blend_width.min(size[1] - fac * size[1]);
        }
        let iris_dist = if wipe.wipetype == SEQ_WIPE_IRIS {
            let t = if forward { 1.0 - fac } else { fac };
            let iris = [size[0] * 0.5 * t, size[1] * 0.5 * t];
            (iris[0] * iris[0] + iris[1] * iris[1]).sqrt()
        } else {
            0.0
        };
        let (mut clock_angles, mut clock_angle_inv_dif) = ([0.0, 0.0], 0.0);
        if wipe.wipetype == SEQ_WIPE_CLOCK {
            let tau = 2.0 * std::f32::consts::PI;
            let angle_cur = tau * if forward { 1.0 - fac } else { fac };
            let angle_width = wipe.edge_width * std::f32::consts::PI;
            let delta_neg = angle_width * if forward { fac } else { 1.0 - fac };
            let delta_pos = angle_width * if forward { 1.0 - fac } else { fac };
            clock_angles = [(angle_cur - delta_neg).max(0.0),
                            (angle_cur + delta_pos).min(tau)];
            clock_angle_inv_dif = safe_rcp(clock_angles[1] - clock_angles[0]);
        }
        Self { size, pos, normal, blend_width_inv: safe_rcp(blend_width),
               iris_dist, clock_angles, clock_angle_inv_dif,
               wipetype: wipe.wipetype, forward }
    }
}

pub fn calc_wipe_band(dist: f32, inv_width: f32) -> f32 {
    if inv_width == 0.0 {
        if dist < 0.0 { 0.0 } else { 1.0 }
    } else {
        dist * inv_width + 0.5
    }
}

fn dot(a: [f32; 2], b: [f32; 2]) -> f32 { a[0] * b[0] + a[1] * b[1] }

/// Blend factor at a pixel: 1 = input1, 0 = input2.
pub fn calc_wipe_blend(data: &WipeData, x: i32, y: i32) -> f32 {
    let p = [x as f32, y as f32];
    let mut output = match data.wipetype {
        SEQ_WIPE_SINGLE => {
            let dist = dot([p[0] - data.pos[0], p[1] - data.pos[1]], data.normal);
            calc_wipe_band(dist, data.blend_width_inv)
        }
        SEQ_WIPE_DOUBLE => {
            let pos2 = [data.size[0] - data.pos[0], data.size[1] - data.pos[1]];
            let dist1 = dot([p[0] - data.pos[0], p[1] - data.pos[1]],
                            [-data.normal[0], -data.normal[1]]);
            let dist2 = dot([p[0] - pos2[0], p[1] - pos2[1]], data.normal);
            calc_wipe_band(dist1.min(dist2), data.blend_width_inv)
        }
        SEQ_WIPE_CLOCK => {
            let offset = [p[0] - data.size[0] * 0.5, p[1] - data.size[1] * 0.5];
            if dot(offset, offset) < 1.0e-3 {
                0.0
            } else {
                let mut angle = offset[1].atan2(offset[0]);
                if angle < 0.0 {
                    angle += 2.0 * std::f32::consts::PI;
                }
                if angle < data.clock_angles[0] {
                    1.0
                } else if angle > data.clock_angles[1] {
                    0.0
                } else {
                    (data.clock_angles[1] - angle) * data.clock_angle_inv_dif
                }
            }
        }
        SEQ_WIPE_IRIS => {
            let c = [data.size[0] * 0.5, data.size[1] * 0.5];
            let dist = ((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sqrt();
            calc_wipe_band(data.iris_dist - dist, data.blend_width_inv)
        }
        _ => 0.0,
    };
    if !data.forward {
        output = 1.0 - output;
    }
    output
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

pub fn do_wipe_effect_byte(
    strip: &WipeStrip, fac: f32, width: i32, height: i32,
    rect1: &[u8], rect2: &[u8], out: &mut [u8],
) {
    let wipe = strip.effectdata.unwrap_or_default();
    let data = WipeData::new(&wipe, width, height, fac);
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let blend = calc_wipe_blend(&data, x, y);
            if blend <= 0.0 {
                out[idx..idx + 4].copy_from_slice(&rect2[idx..idx + 4]);
            } else if blend >= 1.0 {
                out[idx..idx + 4].copy_from_slice(&rect1[idx..idx + 4]);
            } else {
                let col1 = load_premul_byte(&rect1[idx..idx + 4]);
                let col2 = load_premul_byte(&rect2[idx..idx + 4]);
                let mut col = [0.0; 4];
                for c in 0..4 { col[c] = col1[c] * blend + col2[c] * (1.0 - blend); }
                store_premul_byte(col, &mut out[idx..idx + 4]);
            }
        }
    }
}

pub fn do_wipe_effect_float(
    strip: &WipeStrip, fac: f32, width: i32, height: i32,
    rect1: &[f32], rect2: &[f32], out: &mut [f32],
) {
    let wipe = strip.effectdata.unwrap_or_default();
    let data = WipeData::new(&wipe, width, height, fac);
    for y in 0..height {
        for x in 0..width {
            let idx = ((y * width + x) * 4) as usize;
            let blend = calc_wipe_blend(&data, x, y);
            if blend <= 0.0 {
                out[idx..idx + 4].copy_from_slice(&rect2[idx..idx + 4]);
            } else if blend >= 1.0 {
                out[idx..idx + 4].copy_from_slice(&rect1[idx..idx + 4]);
            } else {
                for c in 0..4 {
                    out[idx + c] = rect1[idx + c] * blend + rect2[idx + c] * (1.0 - blend);
                }
            }
        }
    }
}

pub fn wipe_effect_get_handle() -> &'static str { "wipe" }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn single_wipe_sides() {
        let wipe = WipeVars { forward: 1, ..Default::default() };
        let data = WipeData::new(&wipe, 100, 100, 0.5);
        // Angle 0: normal is +y, line through center; below line = input2 side.
        assert_eq!(calc_wipe_blend(&data, 50, 10), 0.0);
        assert_eq!(calc_wipe_blend(&data, 50, 90), 1.0);
    }
    #[test]
    fn iris_center_vs_corner() {
        let wipe = WipeVars { forward: 1, wipetype: SEQ_WIPE_IRIS, ..Default::default() };
        // fac 0: iris radius = |(50,50)|, corner lies exactly on the circle
        // and calc_wipe_band(0, 0) = 1 upstream; fac 0.5 shrinks the radius
        // to |(25,25)| so the corner is outside.
        let data = WipeData::new(&wipe, 100, 100, 0.0);
        assert_eq!(calc_wipe_blend(&data, 50, 50), 1.0);
        assert_eq!(calc_wipe_blend(&data, 0, 0), 1.0);
        let data = WipeData::new(&wipe, 100, 100, 0.5);
        assert_eq!(calc_wipe_blend(&data, 50, 50), 1.0);
        assert_eq!(calc_wipe_blend(&data, 0, 0), 0.0);
    }
}
