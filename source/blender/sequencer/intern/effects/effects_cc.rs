//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effects.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effects.cc";
pub const ORIGINAL_LINES: u32 = 391;
pub const STATUS: &str = "written-partial: colorspace conversion of inputs modelled as colorspace-name tagging; fcurve evaluation modelled as caller-supplied samples";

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
#[repr(i32)]
pub enum StripEarlyOut { NoInput = -1, DoEffect = 0, UseInput1 = 1, UseInput2 = 2 }

pub const STRIP_TYPE_CROSS: u32 = 8;
pub const STRIP_TYPE_ADD: u32 = 9;
pub const STRIP_TYPE_SUB: u32 = 10;
pub const STRIP_TYPE_ALPHAOVER: u32 = 11;
pub const STRIP_TYPE_ALPHAUNDER: u32 = 12;
pub const STRIP_TYPE_GAMCROSS: u32 = 13;
pub const STRIP_TYPE_MUL: u32 = 14;
pub const STRIP_TYPE_COMPOSITOR: u32 = 16;
pub const STRIP_TYPE_WIPE: u32 = 25;
pub const STRIP_TYPE_GLOW: u32 = 26;
pub const STRIP_TYPE_COLOR: u32 = 28;
pub const STRIP_TYPE_SPEED: u32 = 29;
pub const STRIP_TYPE_MULTICAM: u32 = 30;
pub const STRIP_TYPE_ADJUSTMENT: u32 = 31;
pub const STRIP_TYPE_GAUSSIAN_BLUR: u32 = 40;
pub const STRIP_TYPE_TEXT: u32 = 41;
pub const STRIP_TYPE_COLORMIX: u32 = 42;
pub const STRIP_BLEND_REPLACE: u32 = 0;
pub const SEQ_USE_EFFECT_DEFAULT_FADE: u32 = 1 << 22;

/// Which named effect implementation a handle dispatches to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    None, Cross, GammaCross, Compositor, Add, Sub, Mul, ColorMix,
    AlphaOver, AlphaUnder, BlendMode, Wipe, Glow, Speed, SolidColor,
    MultiCamera, Adjustment, GaussianBlur, Text,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectHandle {
    pub kind: EffectKind,
    pub has_init: bool,
    pub has_free: bool,
    pub has_copy: bool,
    pub early_out: EarlyOutKind,
    pub has_execute: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlyOutKind { Noop, Fade, MulInput1, MulInput2, Custom }

impl EffectHandle {
    fn base() -> Self {
        Self { kind: EffectKind::None, has_init: true, has_free: false,
               has_copy: true, early_out: EarlyOutKind::Noop, has_execute: false }
    }
    fn of(kind: EffectKind, early_out: EarlyOutKind, data: bool) -> Self {
        Self { kind, has_init: true, has_free: data, has_copy: true,
               early_out, has_execute: true }
    }
}

/// Allocate the effect output, choosing float when either input is float
/// or in a different colorspace than the sequencer working space.
pub fn prepare_effect_imbufs(
    context: &RenderData, ibuf1: &SeqResult, ibuf2: &SeqResult,
    _uninitialized_pixels: bool,
) -> SeqResult {
    let seq_space = &context.scene.sequencer_colorspace;
    let needs_float = [ibuf1, ibuf2].iter().any(|r| {
        r.image.as_ref().is_some_and(|im| {
            im.is_float() || (!im.colorspace.is_empty() && &im.colorspace != seq_space)
        })
    });
    let mut image = if needs_float {
        ImBuf::new_float(context.rectx, context.recty)
    } else {
        ImBuf::new_byte(context.rectx, context.recty)
    };
    image.colorspace = seq_space.clone();
    // Single-channel effects forward metadata from the shared input.
    if let (Some(a), Some(b)) = (&ibuf1.image, &ibuf2.image) {
        if std::ptr::eq(a, b) { image.has_metadata = a.has_metadata; }
    }
    SeqResult { image: Some(image), is_opaque_before_transform: false, translation: [0.0, 0.0] }
}

/// Normalized Gaussian kernel of length 2*size+1. Upstream samples the
/// Gauss filter kernel at i/rad; exp(-2*(i/rad)^2) is that kernel shape.
pub fn make_gaussian_blur_kernel(rad: f32, size: i32) -> Vec<f32> {
    let n = (2 * size + 1).max(1) as usize;
    let fac = if rad > 0.0 { 1.0 / rad } else { 0.0 };
    let mut kernel: Vec<f32> = (-size..=size)
        .map(|i| {
            let t = i as f32 * fac;
            (-2.0 * t * t).exp()
        })
        .collect();
    debug_assert_eq!(kernel.len(), n);
    let sum: f32 = kernel.iter().sum();
    if sum > 0.0 {
        for v in &mut kernel { *v /= sum; }
    }
    kernel
}

pub fn early_out_noop(_fac: f32) -> StripEarlyOut { StripEarlyOut::DoEffect }
pub fn early_out_fade(fac: f32) -> StripEarlyOut {
    if fac == 0.0 { StripEarlyOut::UseInput1 }
    else if fac == 1.0 { StripEarlyOut::UseInput2 }
    else { StripEarlyOut::DoEffect }
}
pub fn early_out_mul_input2(fac: f32) -> StripEarlyOut {
    if fac == 0.0 { StripEarlyOut::UseInput1 } else { StripEarlyOut::DoEffect }
}
pub fn early_out_mul_input1(fac: f32) -> StripEarlyOut {
    if fac == 0.0 { StripEarlyOut::UseInput2 } else { StripEarlyOut::DoEffect }
}

pub fn effect_ensure_initialized(strip: &mut Strip) {
    if !strip.has_effect_data {
        let handle = strip_effect_handle_get(strip);
        if handle.has_init && handle.kind != EffectKind::None {
            strip.has_effect_data = true;
        }
    }
}
pub fn effect_free(strip: &mut Strip) {
    let handle = strip_effect_handle_get(strip);
    if handle.has_free {
        strip.has_effect_data = false;
    }
}

pub fn effect_handle_get(strip_type: u32) -> EffectHandle {
    use EarlyOutKind::*;
    use EffectKind as K;
    match strip_type {
        STRIP_TYPE_CROSS => EffectHandle::of(K::Cross, Fade, false),
        STRIP_TYPE_GAMCROSS => EffectHandle::of(K::GammaCross, Fade, false),
        STRIP_TYPE_COMPOSITOR => EffectHandle::of(K::Compositor, Custom, true),
        STRIP_TYPE_ADD => EffectHandle::of(K::Add, MulInput2, false),
        STRIP_TYPE_SUB => EffectHandle::of(K::Sub, MulInput2, false),
        STRIP_TYPE_MUL => EffectHandle::of(K::Mul, MulInput2, false),
        STRIP_TYPE_COLORMIX => EffectHandle::of(K::ColorMix, MulInput2, true),
        STRIP_TYPE_ALPHAOVER => EffectHandle::of(K::AlphaOver, MulInput1, false),
        STRIP_TYPE_ALPHAUNDER => EffectHandle::of(K::AlphaUnder, Noop, false),
        STRIP_TYPE_WIPE => EffectHandle::of(K::Wipe, Noop, true),
        STRIP_TYPE_GLOW => EffectHandle::of(K::Glow, Noop, true),
        STRIP_TYPE_SPEED => EffectHandle::of(K::Speed, Custom, true),
        STRIP_TYPE_COLOR => EffectHandle::of(K::SolidColor, Custom, true),
        STRIP_TYPE_MULTICAM => EffectHandle::of(K::MultiCamera, Custom, false),
        STRIP_TYPE_ADJUSTMENT => EffectHandle::of(K::Adjustment, Custom, false),
        STRIP_TYPE_GAUSSIAN_BLUR => EffectHandle::of(K::GaussianBlur, Custom, true),
        STRIP_TYPE_TEXT => EffectHandle::of(K::Text, Custom, true),
        _ => EffectHandle::base(),
    }
}

fn effect_handle_for_blend_mode_get(blend: u32) -> EffectHandle {
    // Blend modes share values with effect types for 8..=14; the
    // screen..exclusion range (43..=60) uses the generic blend-mode op.
    match blend {
        STRIP_TYPE_CROSS | STRIP_TYPE_ADD | STRIP_TYPE_SUB | STRIP_TYPE_ALPHAOVER
        | STRIP_TYPE_ALPHAUNDER | STRIP_TYPE_GAMCROSS | STRIP_TYPE_MUL => {
            effect_handle_get(blend)
        }
        43..=60 => {
            let mut h = EffectHandle::of(EffectKind::BlendMode, EarlyOutKind::MulInput2, false);
            h.has_copy = false;
            h
        }
        _ => {
            let mut h = EffectHandle::base();
            h.has_copy = false;
            h
        }
    }
}

pub fn strip_type_is_effect(strip_type: u32) -> bool {
    (STRIP_TYPE_CROSS..=STRIP_TYPE_COMPOSITOR).contains(&strip_type)
        || (STRIP_TYPE_WIPE..=STRIP_TYPE_ADJUSTMENT).contains(&strip_type)
        || (STRIP_TYPE_GAUSSIAN_BLUR..=STRIP_TYPE_COLORMIX).contains(&strip_type)
}

pub fn strip_effect_handle_get(strip: &Strip) -> EffectHandle {
    if strip_type_is_effect(strip.strip_type) {
        effect_handle_get(strip.strip_type)
    } else {
        EffectHandle { kind: EffectKind::None, has_init: false, has_free: false,
                       has_copy: false, early_out: EarlyOutKind::Noop, has_execute: false }
    }
}

pub fn strip_blend_mode_handle_get(strip: &Strip) -> EffectHandle {
    if strip.blend_mode != STRIP_BLEND_REPLACE {
        effect_handle_for_blend_mode_get(strip.blend_mode)
    } else {
        EffectHandle { kind: EffectKind::None, has_init: false, has_free: false,
                       has_copy: false, early_out: EarlyOutKind::Noop, has_execute: false }
    }
}

pub fn effect_is_transition(strip_type: u32) -> bool {
    matches!(strip_type, STRIP_TYPE_CROSS | STRIP_TYPE_GAMCROSS
        | STRIP_TYPE_WIPE | STRIP_TYPE_COMPOSITOR)
}

fn transition_fader_calc(strip: &Strip, timeline_frame: f32, left_handle: f32,
                         content_duration: f32, disp_duration: f32) -> f32 {
    let mut fac = timeline_frame - left_handle;
    // Compositor strips may have stale length; use displayed duration.
    if strip.strip_type == STRIP_TYPE_COMPOSITOR {
        fac /= disp_duration;
    } else {
        fac /= content_duration;
    }
    fac.clamp(0.0, 1.0)
}

/// Fader value: default fade for transitions, animated curve sample when
/// present (with the interactive-edit override at the current frame),
/// else the strip's stored value.
pub fn effect_fader_calc(
    strip: &Strip,
    strip_flag: u32,
    timeline_frame: f32,
    left_handle: f32,
    content_duration: f32,
    disp_duration: f32,
    fcurve_at_timeline: Option<f32>,
    fcurve_at_current: Option<f32>,
    is_current_frame: bool,
) -> f32 {
    if strip_flag & SEQ_USE_EFFECT_DEFAULT_FADE != 0 {
        if effect_is_transition(strip.strip_type) {
            return transition_fader_calc(strip, timeline_frame, left_handle,
                                         content_duration, disp_duration);
        }
        return 1.0;
    }
    if let Some(curve_value) = fcurve_at_timeline {
        if is_current_frame {
            if let Some(current) = fcurve_at_current {
                if strip.effect_fader != current {
                    return strip.effect_fader;
                }
            }
        }
        return curve_value;
    }
    strip.effect_fader
}

pub fn effect_type_get_min_num_inputs(strip_type: u32) -> i32 {
    if !strip_type_is_effect(strip_type) { return 0; }
    if matches!(strip_type, STRIP_TYPE_ADJUSTMENT | STRIP_TYPE_MULTICAM
        | STRIP_TYPE_COLOR | STRIP_TYPE_TEXT | STRIP_TYPE_COMPOSITOR) {
        return 0;
    }
    if matches!(strip_type, STRIP_TYPE_GAUSSIAN_BLUR | STRIP_TYPE_GLOW | STRIP_TYPE_SPEED) {
        return 1;
    }
    2
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kernel_normalized_and_symmetric() {
        let k = make_gaussian_blur_kernel(2.0, 4);
        assert_eq!(k.len(), 9);
        assert!((k.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!((k[0] - k[8]).abs() < 1e-9);
        assert!(k[4] > k[0]);
    }
    #[test]
    fn handles_and_inputs() {
        assert_eq!(effect_handle_get(STRIP_TYPE_CROSS).kind, EffectKind::Cross);
        assert_eq!(effect_type_get_min_num_inputs(STRIP_TYPE_TEXT), 0);
        assert_eq!(effect_type_get_min_num_inputs(STRIP_TYPE_GLOW), 1);
        assert_eq!(effect_type_get_min_num_inputs(STRIP_TYPE_WIPE), 2);
        assert!(!strip_type_is_effect(3)); // movie
        assert!(effect_is_transition(STRIP_TYPE_WIPE));
    }
    #[test]
    fn default_fade_transition() {
        let strip = Strip { strip_type: STRIP_TYPE_CROSS, effect_fader: 0.25, ..Default::default() };
        let fac = effect_fader_calc(&strip, SEQ_USE_EFFECT_DEFAULT_FADE, 15.0, 10.0, 20.0, 20.0,
                                    None, None, false);
        assert_eq!(fac, 0.25);
    }
}
