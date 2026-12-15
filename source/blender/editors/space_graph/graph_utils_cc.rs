//! Graph editor utilities: drivers setup, active curve, polls.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_utils.cc";
pub const ORIGINAL_LINES: u32 = 309;
pub const STATUS: &str = "written-partial: ANIM context/filter and region system omitted; local stand-in context used";

pub const SPACE_GRAPH: i32 = 8;
pub const SPACE_ACTION: i32 = 9;
pub const SIPO_MODE_DRIVERS: i32 = 1;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_UI: i32 = 5;
pub const RGN_FLAG_HIDDEN: u32 = 1 << 3;

pub mod anim_filter {
    pub const DATA_VISIBLE: u32 = 1 << 0;
    pub const CURVE_VISIBLE: u32 = 1 << 1;
    pub const FCURVES_ONLY: u32 = 1 << 2;
    pub const FOR_EDIT: u32 = 1 << 3;
    pub const ACTIVE: u32 = 1 << 4;
    pub const SEL: u32 = 1 << 5;
}
use anim_filter as af;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimType { FCurve, NlaCurve, Object, Other }
#[derive(Clone, Debug, Default)]
pub struct FCurve {
    pub has_bezier_keys: bool, pub has_samples: bool, pub visible: bool,
    pub selected: bool, pub active: bool, pub editable: bool,
    pub keyframes_usable: bool, pub keyframable: bool,
}
#[derive(Clone, Debug)]
pub struct AnimListElem {
    pub kind: AnimType, pub curve: Option<FCurve>, pub data_visible: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Region {
    pub region_type: i32, pub flag: u32, pub panel_category: Option<String>,
    pub v2d_tot: [f32; 4], pub v2d_cur: [f32; 4], pub visibility_updates: u32,
}
#[derive(Clone, Debug, Default)]
pub struct SpaceGraph { pub mode: i32, pub cursor_time: f32, pub cursor_value: f32 }
#[derive(Clone, Debug, Default)]
pub struct Area { pub space_type: i32, pub space: SpaceGraph, pub regions: Vec<Region> }
#[derive(Clone, Debug, Default)]
pub struct Context {
    pub area: Option<Area>, pub has_anim_context: bool,
    pub channels: Vec<AnimListElem>,
    pub active_editable_fcurve_in_context: bool,
    pub poll_message: Option<String>,
}

fn filter_channels<'a>(ctx: &'a Context, filter: u32) -> Vec<&'a AnimListElem> {
    ctx.channels.iter().filter(|ale| {
        if filter & af::DATA_VISIBLE != 0 && !ale.data_visible { return false; }
        if filter & af::FCURVES_ONLY != 0
            && !matches!(ale.kind, AnimType::FCurve | AnimType::NlaCurve) { return false; }
        match &ale.curve {
            Some(f) => {
                if filter & af::CURVE_VISIBLE != 0 && !f.visible { return false; }
                if filter & af::FOR_EDIT != 0 && !f.editable { return false; }
                if filter & af::ACTIVE != 0 && !f.active { return false; }
                if filter & af::SEL != 0 && !f.selected { return false; }
                true
            }
            None => filter & (af::CURVE_VISIBLE | af::ACTIVE | af::SEL | af::FOR_EDIT) == 0,
        }
    }).collect()
}

/// Drivers mode, reveal properties region, frame main region on [-2,2]^2.
pub fn ed_drivers_editor_init(area: &mut Area) -> bool {
    area.space.mode = SIPO_MODE_DRIVERS;
    let mut found = false;
    for region in &mut area.regions {
        if region.region_type == RGN_TYPE_UI {
            region.panel_category = Some("Drivers".into());
            region.flag &= !RGN_FLAG_HIDDEN;
            region.visibility_updates += 1;
            found = true;
        }
        if region.region_type == RGN_TYPE_WINDOW {
            region.v2d_tot = [-2.0, -2.0, 2.0, 2.0];
            region.v2d_cur = region.v2d_tot;
        }
    }
    found
}

pub fn get_active_fcurve_channel(ctx: &Context) -> Option<AnimListElem> {
    let f = af::DATA_VISIBLE | af::FOR_EDIT | af::ACTIVE | af::FCURVES_ONLY;
    filter_channels(ctx, f).first().map(|a| (*a).clone())
}
fn in_space(ctx: &Context, types: &[i32]) -> bool {
    ctx.has_anim_context
        && ctx.area.as_ref().is_some_and(|a| types.contains(&a.space_type))
}
pub fn graphop_visible_keyframes_poll(ctx: &Context) -> bool {
    if !in_space(ctx, &[SPACE_GRAPH]) { return false; }
    let f = af::DATA_VISIBLE | af::CURVE_VISIBLE | af::FCURVES_ONLY;
    filter_channels(ctx, f).iter().any(|ale| {
        ale.curve.as_ref().is_some_and(|c| c.has_bezier_keys && c.keyframes_usable)
    })
}
pub fn graphop_editable_keyframes_poll(ctx: &mut Context) -> bool {
    if !in_space(ctx, &[SPACE_GRAPH, SPACE_ACTION]) { return false; }
    let f = af::DATA_VISIBLE | af::FOR_EDIT | af::CURVE_VISIBLE | af::FCURVES_ONLY;
    let items = filter_channels(ctx, f);
    if items.is_empty() {
        ctx.poll_message = Some("There is no animation data to operate on".into());
        return false;
    }
    items.iter().any(|ale| ale.curve.as_ref().is_some_and(|c| {
        !(!c.has_bezier_keys && c.has_samples) && c.keyframable
    }))
}
pub fn graphop_active_fcurve_poll(ctx: &Context) -> bool {
    if !in_space(ctx, &[SPACE_GRAPH]) { return false; }
    match get_active_fcurve_channel(ctx) {
        Some(ale) => matches!(ale.kind, AnimType::FCurve | AnimType::NlaCurve)
            && ale.curve.as_ref().is_some_and(|c| c.visible),
        None => false,
    }
}
pub fn graphop_active_editable_fcurve_ctx_poll(ctx: &Context) -> bool {
    ctx.active_editable_fcurve_in_context
}
pub fn graphop_selected_fcurve_poll(ctx: &Context) -> bool {
    if !in_space(ctx, &[SPACE_GRAPH]) { return false; }
    let f = af::DATA_VISIBLE | af::SEL | af::FOR_EDIT | af::FCURVES_ONLY;
    !filter_channels(ctx, f).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn good() -> FCurve {
        FCurve { has_bezier_keys: true, visible: true, selected: true, active: true,
                 editable: true, keyframes_usable: true, keyframable: true,
                 has_samples: false }
    }
    fn ctx(curve: FCurve) -> Context {
        Context { area: Some(Area { space_type: SPACE_GRAPH, ..Default::default() }),
            has_anim_context: true,
            channels: vec![AnimListElem { kind: AnimType::FCurve,
                curve: Some(curve), data_visible: true }], ..Default::default() }
    }
    #[test] fn polls() {
        let mut c = ctx(good());
        assert!(graphop_visible_keyframes_poll(&c));
        assert!(graphop_editable_keyframes_poll(&mut c));
        assert!(graphop_active_fcurve_poll(&c));
        assert!(graphop_selected_fcurve_poll(&c));
        let mut baked = good(); baked.has_bezier_keys = false; baked.has_samples = true;
        assert!(!graphop_editable_keyframes_poll(&mut ctx(baked)));
        let mut wrong = ctx(good());
        wrong.area.as_mut().unwrap().space_type = 1;
        assert!(!graphop_visible_keyframes_poll(&wrong));
    }
    #[test] fn drivers_init() {
        let mut area = Area { space_type: SPACE_GRAPH, regions: vec![
            Region { region_type: RGN_TYPE_UI, flag: RGN_FLAG_HIDDEN, ..Default::default() },
            Region { region_type: RGN_TYPE_WINDOW, ..Default::default() }],
            ..Default::default() };
        assert!(ed_drivers_editor_init(&mut area));
        assert_eq!(area.space.mode, SIPO_MODE_DRIVERS);
        assert_eq!(area.regions[1].v2d_cur, [-2.0, -2.0, 2.0, 2.0]);
        assert_eq!(area.regions[0].flag & RGN_FLAG_HIDDEN, 0);
    }
}
