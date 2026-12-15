//! Rust port of upstream Blender file `source/blender/sequencer/intern/effects/effect_adjustment.cc` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/runtime types; no module wiring.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/intern/effects/effect_adjustment.cc";
pub const ORIGINAL_LINES: u32 = 92;
pub const STATUS: &str = "written-partial: seqbase rendering modelled as a render plan (frame, channel cap, seqbase owner) instead of recursive image compositing";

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
pub fn early_out_adjustment() -> EarlyOut { EarlyOut::NoInput }

/// What the adjustment strip would render: everything below its channel
/// in its seqbase, at the clamped timeline frame.
#[derive(Clone, Debug, PartialEq)]
pub struct AdjustmentPlan {
    pub timeline_frame: f32,
    pub channel_cap: i32,
    /// Name of meta strip owning the seqbase, None for root.
    pub seqbase_owner: Option<String>,
}

fn do_adjustment_impl(
    ed: &Editing, strip_name: &str, timeline_frame: f32,
    left_handle: f32, right_handle: f32,
    rendered_below: &dyn Fn(&AdjustmentPlan) -> bool,
) -> Option<AdjustmentPlan> {
    let strip = find_strip(&ed.seqbase, strip_name)?;
    // Clamp so the strip behaves like a still frame outside its range.
    let frame = timeline_frame.clamp(left_handle, right_handle - 1.0);
    let owner = parent_of(&ed.seqbase, strip_name);
    if strip.channel > 1 {
        let plan = AdjustmentPlan {
            timeline_frame: frame,
            channel_cap: strip.channel - 1,
            seqbase_owner: owner.map(|o| o.name.clone()),
        };
        if rendered_below(&plan) {
            return Some(plan);
        }
    }
    // Nothing below: walk up the meta stack, but not past the level the
    // user is tabbed into.
    if let Some(meta) = owner {
        if ed.current_meta_name.as_deref() != Some(meta.name.as_str()) {
            return do_adjustment_impl(ed, &meta.name.clone(), frame,
                                      left_handle, right_handle, rendered_below);
        }
    }
    None
}

pub fn do_adjustment(
    ed: Option<&Editing>,
    state: &mut SeqRenderState,
    strip_name: &str,
    timeline_frame: f32,
    left_handle: f32,
    right_handle: f32,
    rendered_below: &dyn Fn(&AdjustmentPlan) -> bool,
) -> Option<AdjustmentPlan> {
    let ed = ed?;
    if state.strips_in_progress.iter().any(|n| n == strip_name) {
        return None;
    }
    state.strips_in_progress.push(strip_name.to_owned());
    let out = do_adjustment_impl(ed, strip_name, timeline_frame,
                                 left_handle, right_handle, rendered_below);
    state.strips_in_progress.retain(|n| n != strip_name);
    out
}

pub fn adjustment_effect_get_handle() -> (EarlyOut, &'static str) {
    (early_out_adjustment(), "adjustment")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn renders_below_channel_clamped() {
        let ed = Editing {
            seqbase: vec![SeqStrip { name: "adj".into(), channel: 3, ..Default::default() }],
            ..Default::default()
        };
        let mut state = SeqRenderState::default();
        let plan = do_adjustment(Some(&ed), &mut state, "adj", 500.0, 10.0, 60.0, &|_| true)
            .unwrap();
        assert_eq!(plan.timeline_frame, 59.0);
        assert_eq!(plan.channel_cap, 2);
        assert!(state.strips_in_progress.is_empty());
    }
    #[test]
    fn channel_one_renders_nothing() {
        let ed = Editing {
            seqbase: vec![SeqStrip { name: "adj".into(), channel: 1, ..Default::default() }],
            ..Default::default()
        };
        let mut state = SeqRenderState::default();
        assert!(do_adjustment(Some(&ed), &mut state, "adj", 10.0, 1.0, 60.0, &|_| true).is_none());
    }
}
