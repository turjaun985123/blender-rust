//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_speed.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_speed.cc";
pub const ORIGINAL_LINES: u32 = 208;
pub const STATUS: &str = "written-partial: fcurve evaluation modelled as caller-supplied speed-factor samples; cross-fade interpolation reuses local lerp";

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

pub const SEQ_SPEED_NONE: u32 = 0;
pub const SEQ_SPEED_USE_INTERPOLATION: u32 = 1 << 3;
pub const SEQ_SPEED_STRETCH: u32 = 0;
pub const SEQ_SPEED_MULTIPLY: u32 = 1;
pub const SEQ_SPEED_LENGTH: u32 = 2;
pub const SEQ_SPEED_FRAME_NUMBER: u32 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct SpeedControlVars {
    pub frame_map: Option<Vec<f32>>,
    pub flags: u32,
    pub speed_control_type: u32,
    pub speed_fader: f32,
    pub speed_fader_length: f32,
    pub speed_fader_frame_number: f32,
}
impl Default for SpeedControlVars {
    fn default() -> Self {
        Self { frame_map: None, flags: SEQ_SPEED_NONE,
               speed_control_type: SEQ_SPEED_STRETCH, speed_fader: 1.0,
               speed_fader_length: 0.0, speed_fader_frame_number: 0.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct SpeedStrip {
    pub effectdata: Option<SpeedControlVars>,
    pub has_input1: bool,
    pub left_handle: f32,
    pub right_handle: f32,
    pub start: f32,
    /// Source strip content duration and its start offset.
    pub source_content_duration: f32,
    pub source_startofs: f32,
}
pub fn init_speed_effect(strip: &mut SpeedStrip) {
    strip.effectdata = Some(SpeedControlVars::default());
}
pub fn free_speed_effect(strip: &mut SpeedStrip) {
    strip.effectdata = None;
}
pub fn copy_speed_effect(dst: &mut SpeedStrip, src: &SpeedStrip) {
    dst.effectdata = src.effectdata.clone();
    if let Some(vars) = &mut dst.effectdata {
        vars.frame_map = None; // rebuilt lazily, never copied
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlyOut { DoEffect }
pub fn early_out_speed() -> EarlyOut { EarlyOut::DoEffect }

/// Rebuild the integrated frame map for animated multiply mode.
/// `speed_factor_at` samples the speed_factor fcurve at a timeline frame.
pub fn strip_effect_speed_rebuild_map(
    strip: &mut SpeedStrip,
    speed_factor_at: Option<&dyn Fn(f32) -> f32>,
) {
    let length = (strip.right_handle - strip.left_handle) as i32;
    if !strip.has_input1 || length < 1 { return; }
    let Some(sample) = speed_factor_at else { return };
    let mut map = vec![0.0f32; length as usize];
    let mut target_frame = 0.0f32;
    for frame_index in 1..length {
        target_frame += sample(strip.left_handle + frame_index as f32);
        target_frame = target_frame.clamp(0.0, strip.source_content_duration);
        map[frame_index as usize] = target_frame;
    }
    if let Some(vars) = &mut strip.effectdata {
        vars.frame_map = Some(map);
    }
}

fn strip_effect_speed_frame_map_ensure(
    strip: &mut SpeedStrip,
    speed_factor_at: Option<&dyn Fn(f32) -> f32>,
) {
    let has_map = strip.effectdata.as_ref().is_some_and(|v| v.frame_map.is_some());
    if !has_map {
        strip_effect_speed_rebuild_map(strip, speed_factor_at);
    }
}

/// Frame of the source strip to show at `timeline_frame`.
/// `frame_index` is the strip-local frame index (give_frame_index upstream);
/// `input` selects current (0) or next (1) frame under interpolation.
pub fn strip_speed_effect_target_frame_get(
    strip: &mut SpeedStrip,
    frame_index: f32,
    input: i32,
    speed_factor_at: Option<&dyn Fn(f32) -> f32>,
) -> f32 {
    if !strip.has_input1 { return 0.0; }
    let frame_index = frame_index.round() as i32;
    let vars = strip.effectdata.clone().unwrap_or_default();
    let duration = strip.source_content_duration;
    let mut target_frame = match vars.speed_control_type {
        SEQ_SPEED_STRETCH => {
            let target_length = duration - strip.source_startofs;
            let effect_length = strip.right_handle - strip.left_handle;
            target_length * (frame_index as f32 / effect_length)
        }
        SEQ_SPEED_MULTIPLY => {
            if speed_factor_at.is_some() {
                strip_effect_speed_frame_map_ensure(strip, speed_factor_at);
                strip.effectdata.as_ref()
                    .and_then(|v| v.frame_map.as_ref())
                    .and_then(|m| m.get(frame_index.max(0) as usize).copied())
                    .unwrap_or(0.0)
            } else {
                let mut t = frame_index as f32 * vars.speed_fader;
                if vars.speed_fader < 0.0 {
                    // Negative speed counts back from the last frame.
                    t += duration;
                }
                t
            }
        }
        SEQ_SPEED_LENGTH => duration * (vars.speed_fader_length / 100.0),
        SEQ_SPEED_FRAME_NUMBER => vars.speed_fader_frame_number,
        _ => 0.0,
    };
    target_frame = target_frame.clamp(0.0, duration);
    target_frame += strip.start;
    if vars.flags & SEQ_SPEED_USE_INTERPOLATION == 0 {
        return target_frame;
    }
    if input == 0 { target_frame } else { target_frame.ceil() }
}

pub fn speed_effect_interpolation_ratio_get(
    strip: &mut SpeedStrip,
    frame_index: f32,
    speed_factor_at: Option<&dyn Fn(f32) -> f32>,
) -> f32 {
    let target = strip_speed_effect_target_frame_get(strip, frame_index, 0, speed_factor_at);
    target - target.floor()
}

/// With interpolation, cross-fade current/next frames by the fractional
/// target frame; otherwise pass input1 through (duplicated upstream).
pub fn do_speed_effect(
    strip: &mut SpeedStrip,
    frame_index: f32,
    ibuf1: &SeqResult,
    ibuf2: &SeqResult,
    speed_factor_at: Option<&dyn Fn(f32) -> f32>,
) -> SeqResult {
    let vars = strip.effectdata.clone().unwrap_or_default();
    if vars.flags & SEQ_SPEED_USE_INTERPOLATION != 0 {
        let fac = speed_effect_interpolation_ratio_get(strip, frame_index, speed_factor_at);
        return cross_fade(fac, ibuf1, ibuf2);
    }
    SeqResult {
        image: ibuf1.image.clone(),
        is_opaque_before_transform: ibuf1.image.as_ref().is_some_and(|i| !i.can_contain_alpha()),
        translation: ibuf1.translation,
    }
}

fn cross_fade(fac: f32, src1: &SeqResult, src2: &SeqResult) -> SeqResult {
    let (Some(a), Some(b)) = (&src1.image, &src2.image) else {
        return src1.clone();
    };
    let mut image = a.clone();
    match (&a.data, &b.data, &mut image.data) {
        (ImageData::Byte(x), ImageData::Byte(y), ImageData::Byte(d)) => {
            let ifac = (256.0 * fac) as i32;
            let imfac = 256 - ifac;
            for ((p, q), o) in x.chunks_exact(4).zip(y.chunks_exact(4)).zip(d.chunks_exact_mut(4)) {
                for c in 0..4 {
                    o[c] = ((imfac * p[c] as i32 + ifac * q[c] as i32) >> 8) as u8;
                }
            }
        }
        (ImageData::Float(x), ImageData::Float(y), ImageData::Float(d)) => {
            for ((p, q), o) in x.chunks_exact(4).zip(y.chunks_exact(4)).zip(d.chunks_exact_mut(4)) {
                for c in 0..4 { o[c] = (1.0 - fac) * p[c] + fac * q[c]; }
            }
        }
        _ => {}
    }
    SeqResult { image: Some(image),
                is_opaque_before_transform: !a.can_contain_alpha() && !b.can_contain_alpha(),
                translation: [0.0, 0.0] }
}

pub fn speed_effect_get_handle() -> (EarlyOut, &'static str) {
    (early_out_speed(), "speed")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn strip(mode: u32) -> SpeedStrip {
        let mut s = SpeedStrip { has_input1: true, left_handle: 0.0, right_handle: 50.0,
            source_content_duration: 100.0, ..Default::default() };
        init_speed_effect(&mut s);
        s.effectdata.as_mut().unwrap().speed_control_type = mode;
        s
    }
    #[test]
    fn stretch_maps_proportionally() {
        let mut s = strip(SEQ_SPEED_STRETCH);
        assert_eq!(strip_speed_effect_target_frame_get(&mut s, 25.0, 0, None), 50.0);
    }
    #[test]
    fn multiply_negative_counts_from_end() {
        let mut s = strip(SEQ_SPEED_MULTIPLY);
        s.effectdata.as_mut().unwrap().speed_fader = -1.0;
        assert_eq!(strip_speed_effect_target_frame_get(&mut s, 10.0, 0, None), 90.0);
    }
    #[test]
    fn animated_multiply_integrates_curve() {
        let mut s = strip(SEQ_SPEED_MULTIPLY);
        let sample = |_f: f32| 2.0f32;
        assert_eq!(strip_speed_effect_target_frame_get(&mut s, 10.0, 0, Some(&sample)), 20.0);
    }
    #[test]
    fn length_and_frame_number_modes() {
        let mut s = strip(SEQ_SPEED_LENGTH);
        s.effectdata.as_mut().unwrap().speed_fader_length = 25.0;
        assert_eq!(strip_speed_effect_target_frame_get(&mut s, 0.0, 0, None), 25.0);
        let mut s = strip(SEQ_SPEED_FRAME_NUMBER);
        s.effectdata.as_mut().unwrap().speed_fader_frame_number = 42.0;
        assert_eq!(strip_speed_effect_target_frame_get(&mut s, 0.0, 0, None), 42.0);
    }
}
