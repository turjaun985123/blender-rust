//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_multi_camera.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_multi_camera.cc";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: seqbase rendering modelled as a render plan (source channel) instead of recursive image compositing";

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

/// A strip in the seqbase being composited below an effect strip.
#[derive(Clone, Debug, Default)]
pub struct SeqStrip {
    pub name: String,
    pub channel: i32,
    pub is_meta: bool,
    pub children: Vec<SeqStrip>,
    pub channels: Vec<i32>,
}
#[derive(Clone, Debug, Default)]
pub struct Editing {
    pub seqbase: Vec<SeqStrip>,
    pub channels: Vec<i32>,
    pub current_meta_name: Option<String>,
}
fn find_strip<'a>(strips: &'a [SeqStrip], name: &str) -> Option<&'a SeqStrip> {
    for s in strips {
        if s.name == name { return Some(s); }
        if let Some(f) = find_strip(&s.children, name) { return Some(f); }
    }
    None
}
fn parent_of<'a>(strips: &'a [SeqStrip], name: &str) -> Option<&'a SeqStrip> {
    for s in strips {
        if s.children.iter().any(|c| c.name == name) { return Some(s); }
        if let Some(p) = parent_of(&s.children, name) { return Some(p); }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EarlyOut { NoInput, DoEffect }
pub fn early_out_multicam() -> EarlyOut { EarlyOut::NoInput }

#[derive(Clone, Debug, PartialEq)]
pub struct MulticamPlan {
    pub timeline_frame: f32,
    pub source_channel: i32,
    pub seqbase_owner: Option<String>,
    pub is_opaque_before_transform: bool,
}

pub fn do_multicam(
    ed: Option<&Editing>,
    state: &mut SeqRenderState,
    strip_name: &str,
    strip_channel: i32,
    multicam_source: i32,
    timeline_frame: f32,
    source_is_opaque: bool,
) -> Option<MulticamPlan> {
    if multicam_source == 0 || multicam_source >= strip_channel {
        return None;
    }
    let ed = ed?;
    if state.strips_in_progress.iter().any(|n| n == strip_name) {
        return None;
    }
    // The seqbase owning the strip must exist.
    let owner = parent_of(&ed.seqbase, strip_name);
    if owner.is_none() && find_strip(&ed.seqbase, strip_name).is_none() {
        return None;
    }
    state.strips_in_progress.push(strip_name.to_owned());
    let plan = MulticamPlan {
        timeline_frame,
        source_channel: multicam_source,
        seqbase_owner: owner.map(|o| o.name.clone()),
        is_opaque_before_transform: source_is_opaque,
    };
    state.strips_in_progress.retain(|n| n != strip_name);
    Some(plan)
}

pub fn multi_camera_effect_get_handle() -> (EarlyOut, &'static str) {
    (early_out_multicam(), "multi_camera")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_must_be_below_strip() {
        let ed = Editing {
            seqbase: vec![SeqStrip { name: "mc".into(), channel: 3, ..Default::default() }],
            ..Default::default()
        };
        let mut state = SeqRenderState::default();
        assert!(do_multicam(Some(&ed), &mut state, "mc", 3, 0, 10.0, true).is_none());
        assert!(do_multicam(Some(&ed), &mut state, "mc", 3, 3, 10.0, true).is_none());
        let plan = do_multicam(Some(&ed), &mut state, "mc", 3, 2, 10.0, true).unwrap();
        assert_eq!(plan.source_channel, 2);
        assert!(plan.is_opaque_before_transform);
    }
}
