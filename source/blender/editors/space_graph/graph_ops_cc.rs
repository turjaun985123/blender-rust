//! Graph editor cursor / hide / reveal operators and registration.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_graph/graph_ops.cc";
pub const ORIGINAL_LINES: u32 = 567;
pub const STATUS: &str = "written-partial: notifiers, scrubbing state, channel-setting flush and keymap system omitted; local stand-ins used";

pub const SIPO_MODE_ANIMATION: i32 = 0;
pub const SIPO_MODE_DRIVERS: i32 = 1;
pub const SPACE_GRAPH: i32 = 8;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const MIN_FRAME: i32 = 0;

pub mod optype {
    pub const REGISTER: u32 = 1 << 0;
    pub const UNDO: u32 = 1 << 1;
    pub const BLOCKING: u32 = 1 << 2;
    pub const GRAB_CURSOR_X: u32 = 1 << 3;
    pub const DEPENDS_ON_CURSOR: u32 = 1 << 4;
    pub const UNDO_GROUPED: u32 = 1 << 5;
}

#[derive(Clone, Copy, Debug)]
pub struct PropDef {
    pub name: &'static str, pub kind: &'static str,
    pub label: &'static str, pub default: &'static str,
}
#[derive(Clone, Copy, Debug)]
pub struct OperatorDef {
    pub name: &'static str, pub idname: &'static str,
    pub description: &'static str, pub flag: u32,
    pub poll: &'static str, pub props: &'static [PropDef],
}
const fn p(name: &'static str, kind: &'static str, label: &'static str,
           default: &'static str) -> PropDef {
    PropDef { name, kind, label, default }
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { name: "Set Cursor", idname: "GRAPH_OT_cursor_set",
        description: "Interactively set the current frame and value cursor",
        flag: optype::BLOCKING | optype::GRAB_CURSOR_X | optype::UNDO,
        poll: "graphview_cursor_poll",
        props: &[p("frame", "float", "Frame", "0"),
                 p("value", "float", "Value", "0")] },
    OperatorDef { name: "Hide Curves", idname: "GRAPH_OT_hide",
        description: "Hide selected curves from Graph Editor view",
        flag: optype::REGISTER | optype::UNDO,
        poll: "ED_operator_graphedit_active",
        props: &[p("unselected", "bool", "Unselected", "false")] },
    OperatorDef { name: "Reveal Curves", idname: "GRAPH_OT_reveal",
        description: "Make previously hidden curves visible again in Graph Editor view",
        flag: optype::REGISTER | optype::UNDO,
        poll: "ED_operator_graphedit_active",
        props: &[p("select", "bool", "Select", "true")] },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpStatus { Finished, Cancelled, RunningModal }

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub current_frame: i32, pub subframe: f32,
    pub lock_frame_selection: bool,
    pub playback_start: i32, pub playback_end: i32,
    pub frame_change_tags: u32,
}
#[derive(Clone, Debug, Default)]
pub struct SpaceGraph { pub mode: i32, pub cursor_time: f32, pub cursor_value: f32 }
#[derive(Clone, Debug, Default)]
pub struct Context {
    pub scene: Scene, pub space: SpaceGraph,
    pub graphedit_active: bool, pub is_rendering: bool,
    pub notifiers: Vec<&'static str>,
}

pub fn graphview_cursor_poll(ctx: &Context) -> bool {
    !ctx.is_rendering && ctx.graphedit_active
}

/// Apply frame/value: drivers mode moves the time cursor; animation mode
/// rounds and clamps the scene frame (preview range when locked).
pub fn graphview_cursor_apply(ctx: &mut Context, frame: f32, value: f32) {
    if ctx.space.mode == SIPO_MODE_DRIVERS {
        ctx.space.cursor_time = frame;
    } else {
        let mut cfra = frame.round() as i32;
        if ctx.scene.lock_frame_selection {
            cfra = cfra.clamp(ctx.scene.playback_start, ctx.scene.playback_end);
        } else if cfra < MIN_FRAME {
            cfra = MIN_FRAME;
        }
        ctx.scene.current_frame = cfra;
        ctx.scene.subframe = 0.0;
        ctx.scene.frame_change_tags += 1;
    }
    ctx.space.cursor_value = value;
    ctx.notifiers.push("NC_SCENE|ND_FRAME");
}
pub fn graphview_cursor_exec(ctx: &mut Context, frame: f32, value: f32) -> OpStatus {
    graphview_cursor_apply(ctx, frame, value);
    OpStatus::Finished
}
/// Region pixel -> view coordinates (linear View2D stand-in).
pub fn graphview_cursor_setprops(view_tot: [f32; 4], region_size: [f32; 2],
                                mouse: [f32; 2]) -> (f32, f32) {
    let fx = if region_size[0] > 0.0 { mouse[0] / region_size[0] } else { 0.0 };
    let fy = if region_size[1] > 0.0 { mouse[1] / region_size[1] } else { 0.0 };
    (view_tot[0] + fx * (view_tot[2] - view_tot[0]),
     view_tot[1] + fy * (view_tot[3] - view_tot[1]))
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorEvent { MouseMove, Escape, MouseRelease, Other }
pub fn graphview_cursor_invoke(ctx: &mut Context, frame: f32, value: f32) -> OpStatus {
    graphview_cursor_apply(ctx, frame, value);
    OpStatus::RunningModal
}
pub fn graphview_cursor_modal(ctx: &mut Context, event: CursorEvent,
                             frame: f32, value: f32) -> OpStatus {
    match event {
        CursorEvent::MouseMove => {
            graphview_cursor_apply(ctx, frame, value);
            OpStatus::RunningModal
        }
        CursorEvent::Other => OpStatus::RunningModal,
        CursorEvent::Escape | CursorEvent::MouseRelease => {
            ctx.notifiers.push("NC_SCENE|ND_FRAME");
            OpStatus::Finished
        }
    }
}

#[derive(Clone, Debug)]
pub struct Channel {
    pub is_object: bool, pub visible: bool, pub selected: bool,
    pub parent: Option<usize>,
}
fn flush(channels: &mut [Channel], idx: usize, visible: bool) {
    // Flush visibility up the parent chain (stand-in for channel flushing).
    let mut cur = channels[idx].parent;
    while let Some(i) = cur {
        if visible { channels[i].visible = true; }
        cur = channels[i].parent;
    }
}

/// Hide selected (or unselected) curves; in unselected mode, re-show and
/// re-select the selected ones afterwards, as upstream does.
pub fn graphview_curves_hide_exec(ctx: &mut Context, channels: &mut [Channel],
                                  unselected: bool) -> OpStatus {
    if !ctx.graphedit_active { return OpStatus::Cancelled; }
    for i in 0..channels.len() {
        if channels[i].is_object || !channels[i].visible { continue; }
        if channels[i].selected != unselected {
            channels[i].visible = false;
            channels[i].selected = false;
            flush(channels, i, false);
        }
    }
    if unselected {
        for i in 0..channels.len() {
            if channels[i].is_object { continue; }
            if channels[i].selected {
                channels[i].visible = true;
                flush(channels, i, true);
            }
        }
    }
    ctx.notifiers.push("NC_ANIMATION|ND_ANIMCHAN|NA_EDITED");
    OpStatus::Finished
}

/// Reveal all curves; previously hidden ones get selection per `select`.
pub fn graphview_curves_reveal_exec(ctx: &mut Context, channels: &mut [Channel],
                                    select: bool) -> OpStatus {
    if !ctx.graphedit_active { return OpStatus::Cancelled; }
    for i in 0..channels.len() {
        if channels[i].is_object { continue; }
        if !channels[i].visible { channels[i].selected = select; }
        channels[i].visible = true;
        flush(channels, i, true);
    }
    ctx.notifiers.push("NC_ANIMATION|ND_ANIMCHAN|NA_EDITED");
    OpStatus::Finished
}

/// Registration order of all graph operator types.
pub fn graphedit_operatortypes() -> &'static [&'static str] {
    &[
        "GRAPH_OT_cursor_set", "GRAPH_OT_previewrange_set", "GRAPH_OT_view_all",
        "GRAPH_OT_view_selected", "GRAPH_OT_view_frame",
        "GRAPH_OT_ghost_curves_create", "GRAPH_OT_ghost_curves_clear",
        "GRAPH_OT_hide", "GRAPH_OT_reveal", "GRAPH_OT_local_view",
        "GRAPH_OT_clickselect", "GRAPH_OT_select_all", "GRAPH_OT_select_box",
        "GRAPH_OT_select_lasso", "GRAPH_OT_select_circle", "GRAPH_OT_select_column",
        "GRAPH_OT_select_linked", "GRAPH_OT_select_more", "GRAPH_OT_select_less",
        "GRAPH_OT_select_leftright", "GRAPH_OT_select_key_handles",
        "GRAPH_OT_snap", "GRAPH_OT_equalize_handles", "GRAPH_OT_mirror",
        "GRAPH_OT_frame_jump", "GRAPH_OT_keyframe_jump", "GRAPH_OT_snap_cursor_value",
        "GRAPH_OT_handle_type", "GRAPH_OT_interpolation_type",
        "GRAPH_OT_extrapolation_type", "GRAPH_OT_easing_type", "GRAPH_OT_bake_keys",
        "GRAPH_OT_keys_to_samples", "GRAPH_OT_samples_to_keys",
        "GRAPH_OT_sound_to_samples", "GRAPH_OT_smooth", "GRAPH_OT_clean",
        "GRAPH_OT_decimate", "GRAPH_OT_blend_to_neighbor", "GRAPH_OT_breakdown",
        "GRAPH_OT_ease", "GRAPH_OT_shear", "GRAPH_OT_scale_average",
        "GRAPH_OT_scale_from_neighbor", "GRAPH_OT_blend_offset",
        "GRAPH_OT_blend_to_ease", "GRAPH_OT_match_slope", "GRAPH_OT_time_offset",
        "GRAPH_OT_blend_to_default", "GRAPH_OT_push_pull",
        "GRAPH_OT_gaussian_smooth", "GRAPH_OT_butterworth_smooth",
        "GRAPH_OT_euler_filter", "GRAPH_OT_delete", "GRAPH_OT_duplicate",
        "GRAPH_OT_copy", "GRAPH_OT_paste", "GRAPH_OT_keyframe_insert",
        "GRAPH_OT_click_insert", "GRAPH_OT_fmodifier_add",
        "GRAPH_OT_fmodifier_delete", "GRAPH_OT_fmodifier_copy",
        "GRAPH_OT_fmodifier_paste", "GRAPH_OT_driver_variables_copy",
        "GRAPH_OT_driver_variables_paste", "GRAPH_OT_driver_delete_invalid",
    ]
}

#[derive(Clone, Copy, Debug)]
pub struct MacroDef {
    pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub flag: u32,
    pub steps: &'static [(&'static str, &'static [(&'static str, bool)])],
}
pub fn ed_operatormacros_graph() -> MacroDef {
    MacroDef {
        idname: "GRAPH_OT_duplicate_move", name: "Duplicate",
        description: "Make a copy of all selected keyframes and move them",
        flag: optype::UNDO | optype::REGISTER,
        steps: &[("GRAPH_OT_duplicate", &[]),
                 ("TRANSFORM_OT_translate",
                  &[("use_duplicated_keyframes", true),
                    ("use_proportional_edit", false)])],
    }
}

#[derive(Clone, Copy, Debug)]
pub struct KeymapDef { pub name: &'static str, pub space: i32, pub region: i32 }
pub fn graphedit_keymap() -> [KeymapDef; 2] {
    [KeymapDef { name: "Graph Editor Generic", space: SPACE_GRAPH, region: RGN_TYPE_WINDOW },
     KeymapDef { name: "Graph Editor", space: SPACE_GRAPH, region: RGN_TYPE_WINDOW }]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cursor_clamps() {
        let mut ctx = Context { graphedit_active: true, ..Default::default() };
        ctx.scene.lock_frame_selection = true;
        ctx.scene.playback_start = 10; ctx.scene.playback_end = 20;
        graphview_cursor_apply(&mut ctx, 25.4, 1.5);
        assert_eq!(ctx.scene.current_frame, 20);
        assert_eq!(ctx.space.cursor_value, 1.5);
        ctx.space.mode = SIPO_MODE_DRIVERS;
        graphview_cursor_apply(&mut ctx, -3.25, 0.0);
        assert_eq!(ctx.space.cursor_time, -3.25);
        assert!(!graphview_cursor_poll(&Context { is_rendering: true,
            graphedit_active: true, ..Default::default() }));
    }
    #[test] fn hide_reveal() {
        let mut ctx = Context { graphedit_active: true, ..Default::default() };
        let mut chans = vec![
            Channel { is_object: false, visible: true, selected: true, parent: None },
            Channel { is_object: false, visible: true, selected: false, parent: None },
            Channel { is_object: true, visible: true, selected: true, parent: None },
        ];
        graphview_curves_hide_exec(&mut ctx, &mut chans, false);
        assert!(!chans[0].visible && chans[1].visible && chans[2].visible);
        graphview_curves_reveal_exec(&mut ctx, &mut chans, true);
        assert!(chans.iter().all(|c| c.visible));
        assert!(chans[0].selected);
    }
    #[test] fn registration() {
        let ops = graphedit_operatortypes();
        assert_eq!(ops.len(), 65);
        assert_eq!(ed_operatormacros_graph().steps.len(), 2);
        assert_eq!(graphedit_keymap()[0].name, "Graph Editor Generic");
    }
}
