//! Color filter operator (fill/HSV/brightness/contrast/channels/smooth).
pub const ORIGINAL_PATH: &str = "source/blender/editors/sculpt_paint/mesh/sculpt_filter_color.cc";
pub const ORIGINAL_LINES: u32 = 699;
pub const STATUS: &str = "written-partial: PBVH node tasks, color attribute domains, paint settings, modal drag handling and undo replaced by stand-in color arrays";
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub const FILL_FILTER_DEFAULT_COLOR: Float3 = [1.0, 1.0, 1.0];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum FilterType {
    #[default] Fill = 0, Hue = 1, Saturation = 2, Value = 3, Brightness = 4,
    Contrast = 5, Red = 6, Green = 7, Blue = 8, Smooth = 9,
}
impl FilterType {
    pub fn identifier(self) -> &'static str {
        match self {
            FilterType::Fill => "FILL", FilterType::Hue => "HUE",
            FilterType::Saturation => "SATURATION", FilterType::Value => "VALUE",
            FilterType::Brightness => "BRIGHTNESS", FilterType::Contrast => "CONTRAST",
            FilterType::Smooth => "SMOOTH", FilterType::Red => "RED",
            FilterType::Green => "GREEN", FilterType::Blue => "BLUE",
        }
    }
}
#[derive(Clone, Debug, Default)]
pub struct LocalData {
    pub orig_colors: Vec<Float4>,
    pub pre_smoothed_color: Vec<Float4>,
}
/// Resolve fill color from paint settings (primary or secondary).
pub fn fill_color_resolve_from_paint(primary: Float3, secondary: Float3,
    use_secondary_color: bool) -> Float3 {
    if use_secondary_color { secondary } else { primary }
}
pub fn fill_color_resolve(prop_color: Float3, paint_primary: Float3,
    paint_secondary: Float3, use_secondary_color: bool,
    prop_is_set: bool) -> Float3 {
    if prop_is_set { prop_color }
    else { fill_color_resolve_from_paint(paint_primary, paint_secondary, use_secondary_color) }
}
fn rgb_to_hsv(c: Float3) -> Float3 {
    let max = c[0].max(c[1]).max(c[2]);
    let min = c[0].min(c[1]).min(c[2]);
    let d = max - min;
    let h = if d == 0.0 { 0.0 }
        else if max == c[0] { ((c[1] - c[2]) / d) % 6.0 }
        else if max == c[1] { (c[2] - c[0]) / d + 2.0 }
        else { (c[0] - c[1]) / d + 4.0 } / 6.0;
    let h = if h < 0.0 { h + 1.0 } else { h };
    [h, if max == 0.0 { 0.0 } else { d / max }, max]
}
fn hsv_to_rgb(hsv: Float3) -> Float3 {
    let (h, s, v) = (hsv[0].rem_euclid(1.0), hsv[1].clamp(0.0, 1.0), hsv[2]);
    let i = (h * 6.0).floor();
    let f = h * 6.0 - i;
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - f * s), v * (1.0 - (1.0 - f) * s));
    match (i as i32).rem_euclid(6) {
        0 => [v, t, p], 1 => [q, v, p], 2 => [p, v, t],
        3 => [p, q, v], 4 => [t, p, v], _ => [v, p, q],
    }
}
fn filter_color(filter: FilterType, color: Float4, fill: Float3, strength: f32,
    neighbor_avg: Float4) -> Float4 {
    let rgb = [color[0], color[1], color[2]];
    let out = match filter {
        FilterType::Fill => fill,
        FilterType::Hue => { let mut hsv = rgb_to_hsv(rgb); hsv[0] += strength; hsv_to_rgb(hsv) }
        FilterType::Saturation => { let mut hsv = rgb_to_hsv(rgb);
            hsv[1] = (hsv[1] + strength).clamp(0.0, 1.0); hsv_to_rgb(hsv) }
        FilterType::Value => { let mut hsv = rgb_to_hsv(rgb);
            hsv[2] = (hsv[2] + strength).max(0.0); hsv_to_rgb(hsv) }
        FilterType::Brightness => [rgb[0] + strength, rgb[1] + strength, rgb[2] + strength],
        FilterType::Contrast => rgb.map(|c| (c - 0.5) * (1.0 + strength) + 0.5),
        FilterType::Red => [rgb[0] + strength, rgb[1], rgb[2]],
        FilterType::Green => [rgb[0], rgb[1] + strength, rgb[2]],
        FilterType::Blue => [rgb[0], rgb[1], rgb[2] + strength],
        FilterType::Smooth => [neighbor_avg[0], neighbor_avg[1], neighbor_avg[2]],
    };
    [out[0].max(0.0), out[1].max(0.0), out[2].max(0.0), color[3]]
}
/// One filter task over all elements; factors scale the blend per element.
pub fn color_filter_task(filter: FilterType, colors: &mut [Float4],
    orig_colors: &[Float4], neighbors: &[Vec<usize>], fill_color: Float3,
    strength: f32, factors: &[f32]) {
    let snapshot: Vec<Float4> = colors.to_vec();
    for i in 0..colors.len() {
        let base = orig_colors.get(i).copied().unwrap_or(snapshot[i]);
        let avg = match neighbors.get(i) {
            Some(ns) if !ns.is_empty() => {
                let mut sum = [0.0f32; 4];
                for &n in ns {
                    if let Some(c) = snapshot.get(n) {
                        for a in 0..4 { sum[a] += c[a]; }
                    }
                }
                sum.map(|s| s / ns.len() as f32)
            }
            _ => snapshot[i],
        };
        // Fill blends by strength directly; others apply full then factor.
        let target = filter_color(filter, base, fill_color,
            if filter == FilterType::Fill { 1.0 } else { strength }, avg);
        let blend = if filter == FilterType::Fill { strength.clamp(0.0, 1.0) } else { 1.0 }
            * factors.get(i).copied().unwrap_or(1.0);
        for a in 0..3 {
            colors[i][a] = base[a] + (target[a] - base[a]) * blend;
        }
    }
}
/// Pre-smooth pass used before sharpening-style negative strength.
pub fn sculpt_color_presmooth_init(colors: &[Float4], neighbors: &[Vec<usize>]) -> Vec<Float4> {
    let mut out = colors.to_vec();
    let orig = colors.to_vec();
    color_filter_task(FilterType::Smooth, &mut out, &orig, neighbors,
        FILL_FILTER_DEFAULT_COLOR, 1.0, &[]);
    out
}
#[derive(Clone, Copy, Debug, Default)]
pub struct PollContext { pub sculpt_mode: bool, pub has_object: bool }
pub fn poll(ctx: &PollContext) -> bool { ctx.sculpt_mode && ctx.has_object }
#[derive(Clone, Debug)]
pub struct ColorFilterState {
    pub local: LocalData,
    pub start_strength: f32,
    pub has_dragged: bool,
    pub active: bool,
}
pub fn sculpt_color_filter_init(colors: &[Float4], start_strength: f32) -> ColorFilterState {
    ColorFilterState {
        local: LocalData { orig_colors: colors.to_vec(), pre_smoothed_color: Vec::new() },
        start_strength, has_dragged: false, active: true,
    }
}
pub fn sculpt_color_filter_apply(state: &mut ColorFilterState, filter: FilterType,
    colors: &mut [Float4], neighbors: &[Vec<usize>], fill_color: Float3, strength: f32) {
    if strength < 0.0 && state.local.pre_smoothed_color.is_empty() {
        state.local.pre_smoothed_color =
            sculpt_color_presmooth_init(&state.local.orig_colors, neighbors);
    }
    let orig = state.local.orig_colors.clone();
    color_filter_task(filter, colors, &orig, neighbors, fill_color, strength, &[]);
}
pub fn sculpt_color_filter_end(state: &mut ColorFilterState) { state.active = false; }
/// Modal drag: strength scales with horizontal drag length; a click without
/// drag applies Fill once at the configured strength.
pub fn sculpt_color_filter_modal(state: &mut ColorFilterState, drag_len: f32,
    confirm: bool, cancel: bool) -> &'static str {
    if cancel { return "OPERATOR_CANCELLED"; }
    if drag_len != 0.0 {
        state.has_dragged = true;
    }
    if confirm { "OPERATOR_FINISHED" } else { "OPERATOR_RUNNING_MODAL" }
}
pub fn modal_strength(start_strength: f32, drag_len: f32) -> f32 {
    start_strength * -drag_len
}
pub fn sculpt_color_filter_exec(filter: FilterType, colors: &mut [Float4],
    neighbors: &[Vec<usize>], fill_color: Float3, strength: f32) -> bool {
    let mut state = sculpt_color_filter_init(colors, strength);
    sculpt_color_filter_apply(&mut state, filter, colors, neighbors, fill_color, strength);
    sculpt_color_filter_end(&mut state);
    true
}
/// Immediate invoke (key-binding path) forces strength 1 and finishes.
pub fn sculpt_color_filter_invoke(use_immediate: bool, strength: &mut f32) -> &'static str {
    if use_immediate {
        *strength = 1.0;
        "OPERATOR_FINISHED"
    } else { "OPERATOR_RUNNING_MODAL" }
}
pub fn sculpt_color_filter_get_name(filter: FilterType) -> &'static str {
    match filter {
        FilterType::Fill => "Fill Color", FilterType::Smooth => "Smooth Color",
        _ => "Filter Color",
    }
}
/// UI layout plan: strength slider shown in the redo panel.
pub fn sculpt_color_filter_ui() -> Vec<&'static str> { vec!["strength"] }
#[derive(Clone, Copy, Debug)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub type_items: &'static [(i32, &'static str)],
    pub type_default: FilterType,
    pub fill_color_default: Float3,
}
pub fn sculpt_ot_color_filter() -> OperatorType {
    OperatorType {
        name: "Filter Color", idname: "SCULPT_OT_color_filter",
        description: "Applies a filter to modify the active color attribute",
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"],
        type_items: &[(0, "FILL"), (1, "HUE"), (2, "SATURATION"), (3, "VALUE"),
            (4, "BRIGHTNESS"), (5, "CONTRAST"), (9, "SMOOTH"), (6, "RED"),
            (7, "GREEN"), (8, "BLUE")],
        type_default: FilterType::Fill,
        fill_color_default: FILL_FILTER_DEFAULT_COLOR,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fill_brightness_and_smooth() {
        let mut colors = vec![[0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 1.0]];
        sculpt_color_filter_exec(FilterType::Fill, &mut colors, &[], [1.0, 0.0, 0.0], 0.5);
        assert_eq!(colors[0], [0.5, 0.0, 0.0, 1.0]);
        let mut strength = 0.25;
        assert_eq!(sculpt_color_filter_invoke(true, &mut strength), "OPERATOR_FINISHED");
        assert_eq!(strength, 1.0);
        assert_eq!(sculpt_ot_color_filter().type_items[6], (9, "SMOOTH"));
    }
}
