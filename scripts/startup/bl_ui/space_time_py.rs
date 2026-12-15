//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/space_time.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), comparisons and call sequences are preserved as data
//! over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/space_time.py";
pub const ORIGINAL_LINES: u32 = 392;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy scene/screen/tool-settings objects not modelled";

/// One node of a draw/layout tree, in source order. `args` keeps the full
/// argument list of the layout call as written in the source expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
}

/// A declared RNA-style property with its declaration expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static str,
}

/// A function or method: signature, ordered call sequence, layout tree,
/// comparisons, assignments, returns, control-flow constructs, nested
/// function names and every distinct string literal it mentions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub owner: &'static str,
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub nested: &'static [&'static str],
    pub strings: &'static [&'static str],
}

/// Registration record for one declared class. The `bl_*` fields are the
/// effective values after in-file base classes are taken into account;
/// `attrs` keeps the class's own assignments verbatim as expressions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_space_type: &'static str,
    pub bl_region_type: &'static str,
    pub bl_context: &'static str,
    pub bl_category: &'static str,
    pub bl_parent_id: &'static str,
    pub bl_description: &'static str,
    pub bl_translation_context: &'static str,
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub nested_classes: &'static [&'static str],
    pub methods: &'static [MethodDef],
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

/// Panels and menus are usually addressed by class name, which doubles as
/// the idname when no explicit `bl_idname` is declared.
pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| {
        c.name == idname || (!c.bl_idname.is_empty() && c.bl_idname == idname)
    })
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

pub fn classes_with_base(base: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bases.contains(&base)).collect()
}

pub fn child_panels(parent_id: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_parent_id == parent_id).collect()
}

pub fn method_of<'a>(class: &'a ClassDef, name: &str) -> Option<&'a MethodDef> {
    class.methods.iter().find(|m| m.name == name)
}

pub fn function_by_name(name: &str) -> Option<&'static MethodDef> {
    FUNCTIONS.iter().find(|m| m.name == name)
}

/// Every operator idname referenced from any layout tree, in source order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for method in CLASSES.iter().flat_map(|c| c.methods.iter()).chain(FUNCTIONS.iter()) {
        for node in method.layout {
            if node.kind.starts_with("operator") && !node.target.is_empty() {
                out.push(node.target);
            }
        }
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum::<usize>()
        + FUNCTIONS.iter().map(|m| m.layout.len()).sum::<usize>()
}

pub fn is_registered(name: &str) -> bool {
    REGISTERED_CLASSES.contains(&name)
}


/// Which scene a timeline header works on: the sequencer scene inside the
/// sequence editor, the context scene everywhere else.
pub fn scene_source(space_type: &str) -> &'static str {
    if space_type == "SEQUENCE_EDITOR" {
        "sequencer_scene"
    } else {
        "scene"
    }
}

/// Playback is treated as sequencer playback only in the sequencer view of
/// the sequence editor, not in its preview.
pub fn is_sequencer_playback(space_type: &str, view_type: &str) -> bool {
    space_type == "SEQUENCE_EDITOR" && view_type == "SEQUENCER"
}

/// Icon shown on the keyframing popover for a keyframe type.
pub fn keytype_icon(keyframe_type: &str) -> String {
    format!("KEYTYPE_{keyframe_type}_VEC")
}

/// The marker menu switches to a scene-link operator with an invoke context
/// once there are many scenes, and to an enum menu otherwise.
pub fn marker_link_uses_operator(scene_count: usize) -> bool {
    scene_count > 10
}

/// Snap step rows shown for a set of snap elements, in draw order.
pub fn snap_step_properties<'a>(elements: &[&'a str]) -> Vec<&'static str> {
    let mut out = Vec::new();
    if elements.contains(&"FRAME") {
        out.push("snap_playhead_frame_step");
    }
    if elements.contains(&"SECOND") {
        out.push("snap_playhead_second_step");
    }
    out
}

pub const IMPORTS: &[&str] = &[
    "bpy", "bpy.types: Menu, Panel", "bpy.app.translations: pgettext_n as n_, contexts as i18n_contexts",
];
pub const MODULE_ATTRS: &[(&str, &str)] = &[];
pub const REGISTERED_CLASSES: &[&str] = &[
    "TIME_MT_view", "TIME_PT_playback", "TIME_PT_keyframing", "TIME_PT_keyframing_settings",
    "TIME_PT_auto_keyframing", "TIME_PT_playback_options", "TIME_PT_playhead_snapping",
];

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "TIME_PT_playhead_snapping", bases: &["Panel"],
        bl_idname: "",
        bl_label: "Playhead",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_label", "'Playhead'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TIME_PT_playhead_snapping", name: "poll",
                args: &["cls", "context"],
                decorators: &["classmethod"],
                calls: &[],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &["True"],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
            MethodDef {
                owner: "TIME_PT_playhead_snapping", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.column", "col.prop", "col.separator", "col.label", "col.prop", "col.separator", "col.prop", "col.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "playhead_snap_distance", text: "", icon: "", args: "(tool_settings, 'playhead_snap_distance')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "label", receiver: "col", target: "", text: "Snap Target", icon: "", args: "(text='Snap Target')" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "snap_playhead_element", text: "", icon: "", args: "(tool_settings, 'snap_playhead_element', expand=True)" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "snap_playhead_frame_step", text: "", icon: "", args: "(tool_settings, 'snap_playhead_frame_step')" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "snap_playhead_second_step", text: "", icon: "", args: "(tool_settings, 'snap_playhead_second_step')" },
                ],
                checks: &[
                    ("'FRAME'", "In tool_settings.snap_playhead_element"),
                    ("'SECOND'", "In tool_settings.snap_playhead_element"),
                ],
                assignments: &[
                    ("tool_settings", "context.tool_settings"),
                    ("layout", "self.layout"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "playhead_snap_distance", "Snap Target", "snap_playhead_element", "FRAME", "snap_playhead_frame_step",
                    "SECOND", "snap_playhead_second_step",
                ],
            },
        ],
    },
    ClassDef {
        name: "TIME_MT_view", bases: &["Menu"],
        bl_idname: "",
        bl_label: "View",
        bl_space_type: "",
        bl_region_type: "",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[("bl_label", "'View'")],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TIME_MT_view", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.prop", "layout.prop", "layout.separator", "layout.operator", "layout.operator", "layout.operator",
                    "layout.operator", "layout.separator", "layout.prop", "layout.prop", "layout.prop", "layout.separator",
                    "layout.prop", "layout.prop", "layout.separator", "layout.menu", "layout.separator", "layout.menu",
                ],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_hud", text: "", icon: "", args: "(st, 'show_region_hud')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_region_channels", text: "", icon: "", args: "(st, 'show_region_channels')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.view_all", text: "", icon: "", args: "('action.view_all')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "Frame Preview Range", icon: "", args: "('anim.scene_range_frame', text='Frame Preview Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "anim.scene_range_frame", text: "Frame Scene Range", icon: "", args: "('anim.scene_range_frame', text='Frame Scene Range')" },
                    LayoutNode { kind: "operator", receiver: "layout", target: "action.view_frame", text: "", icon: "", args: "('action.view_frame')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_markers", text: "", icon: "", args: "(st, 'show_markers')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_seconds", text: "", icon: "", args: "(st, 'show_seconds')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st", target: "show_locked_time", text: "", icon: "", args: "(st, 'show_locked_time')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- scene", target: "show_keys_from_selected_only", text: "", icon: "", args: "(scene, 'show_keys_from_selected_only')" },
                    LayoutNode { kind: "prop", receiver: "layout <- st.dopesheet", target: "show_only_errors", text: "", icon: "", args: "(st.dopesheet, 'show_only_errors')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "DOPESHEET_MT_cache", text: "", icon: "", args: "('DOPESHEET_MT_cache')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "menu", receiver: "layout", target: "INFO_MT_area", text: "", icon: "", args: "('INFO_MT_area')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("scene", "context.scene"),
                    ("st", "context.space_data"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "show_region_hud", "show_region_channels", "action.view_all", "anim.scene_range_frame", "Frame Preview Range",
                    "Frame Scene Range", "action.view_frame", "show_markers", "show_seconds", "show_locked_time",
                    "show_keys_from_selected_only", "show_only_errors", "DOPESHEET_MT_cache", "INFO_MT_area",
                ],
            },
        ],
    },
    ClassDef {
        name: "TimelinePanelButtons", bases: &[],
        bl_idname: "",
        bl_label: "",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "UI",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_space_type", "'DOPESHEET_EDITOR'"),
            ("bl_region_type", "'UI'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[],
    },
    ClassDef {
        name: "TIME_PT_playback", bases: &["TimelinePanelButtons", "Panel"],
        bl_idname: "",
        bl_label: "Playback",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Playback'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_ui_units_x", "13"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TIME_PT_playback", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.panel", "header.label", "panel.prop", "panel.column", "col.prop", "col.row", "row.prop", "col.prop",
                    "panel.column", "col.prop", "col.separator", "panel.column", "col.prop", "layout.panel", "header.label",
                    "panel.column", "col.prop", "col.prop", "layout.panel", "header.label", "panel.column", "col.prop", "col.prop",
                    "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "layout.panel",
                    "header.label", "panel.column", "col.prop", "panel.column", "col.prop", "layout.separator", "layout.row",
                    "row.operator", "row.operator",
                ],
                layout: &[
                    LayoutNode { kind: "panel", receiver: "layout", target: "TIME_PT_playback_timeline", text: "", icon: "", args: "('TIME_PT_playback_timeline')" },
                    LayoutNode { kind: "label", receiver: "header", target: "", text: "Timeline", icon: "", args: "(text='Timeline')" },
                    LayoutNode { kind: "prop", receiver: "panel <- scene", target: "sync_mode", text: "Sync", icon: "", args: "(scene, 'sync_mode', text='Sync')" },
                    LayoutNode { kind: "column", receiver: "panel", target: "", text: "", icon: "", args: "(heading='Playback')" },
                    LayoutNode { kind: "prop", receiver: "col <- scene", target: "lock_frame_selection_to_range", text: "Limit to Frame Range", icon: "", args: "(scene, 'lock_frame_selection_to_range', text='Limit to Frame Range')" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "row <- scene", target: "allow_preroll", text: "", icon: "", args: "(scene, 'allow_preroll')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_follow", text: "Follow Current Frame", icon: "", args: "(screen, 'use_follow', text='Follow Current Frame')" },
                    LayoutNode { kind: "column", receiver: "panel", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- scene", target: "playback_loop_mode", text: "Loop", icon: "", args: "(scene, 'playback_loop_mode', text='Loop')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "column", receiver: "panel", target: "", text: "", icon: "", args: "(heading='Show')" },
                    LayoutNode { kind: "prop", receiver: "col <- scene", target: "show_subframe", text: "Subframes", icon: "", args: "(scene, 'show_subframe', text='Subframes')" },
                    LayoutNode { kind: "panel", receiver: "layout", target: "TIME_PT_playback_audio", text: "", icon: "", args: "('TIME_PT_playback_audio')" },
                    LayoutNode { kind: "label", receiver: "header", target: "", text: "Audio", icon: "", args: "(text='Audio')" },
                    LayoutNode { kind: "column", receiver: "panel", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- scene", target: "use_audio", text: "", icon: "", args: "(scene, 'use_audio')" },
                    LayoutNode { kind: "prop", receiver: "col <- scene", target: "use_audio_scrub", text: "Scrubbing", icon: "", args: "(scene, 'use_audio_scrub', text='Scrubbing')" },
                    LayoutNode { kind: "panel", receiver: "layout", target: "TIME_PT_playback_editors", text: "", icon: "", args: "('TIME_PT_playback_editors', default_closed=True)" },
                    LayoutNode { kind: "label", receiver: "header", target: "", text: "Editors", icon: "", args: "(text='Editors')" },
                    LayoutNode { kind: "column", receiver: "panel", target: "", text: "", icon: "", args: "(heading='Play In')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_top_left_3d_editor", text: "Active Editor", icon: "", args: "(screen, 'use_play_top_left_3d_editor', text='Active Editor')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_3d_editors", text: "3D Viewport", icon: "", args: "(screen, 'use_play_3d_editors', text='3D Viewport')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_animation_editors", text: "Animation Editors", icon: "", args: "(screen, 'use_play_animation_editors', text='Animation Editors')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_image_editors", text: "Image Editor", icon: "", args: "(screen, 'use_play_image_editors', text='Image Editor')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_properties_editors", text: "Properties and Sidebars", icon: "", args: "(screen, 'use_play_properties_editors', text='Properties and Sidebars')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_clip_editors", text: "Movie Clip Editor", icon: "", args: "(screen, 'use_play_clip_editors', text='Movie Clip Editor')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_node_editors", text: "Node Editors", icon: "", args: "(screen, 'use_play_node_editors', text='Node Editors')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_sequence_editors", text: "Video Sequencer", icon: "", args: "(screen, 'use_play_sequence_editors', text='Video Sequencer')" },
                    LayoutNode { kind: "prop", receiver: "col <- screen", target: "use_play_spreadsheet_editors", text: "Spreadsheet", icon: "", args: "(screen, 'use_play_spreadsheet_editors', text='Spreadsheet')" },
                    LayoutNode { kind: "panel", receiver: "layout", target: "TIME_PT_playback_sequencer", text: "", icon: "", args: "('TIME_PT_playback_sequencer')" },
                    LayoutNode { kind: "label", receiver: "header", target: "", text: "Sequencer", icon: "", args: "(text='Sequencer')" },
                    LayoutNode { kind: "column", receiver: "panel", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- context.workspace", target: "use_strip_scene_range_for_playback", text: "Use Scene Strip Range", icon: "", args: "(context.workspace, 'use_strip_scene_range_for_playback', text='Use Scene Strip Range')" },
                    LayoutNode { kind: "column", receiver: "panel", target: "", text: "", icon: "", args: "(heading='Sync')" },
                    LayoutNode { kind: "prop", receiver: "col <- context.workspace", target: "use_scene_time_sync", text: "Scene Time", icon: "", args: "(context.workspace, 'use_scene_time_sync', text='Scene Time')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "operator", receiver: "row", target: "anim.start_frame_set", text: "", icon: "", args: "('anim.start_frame_set')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "anim.end_frame_set", text: "", icon: "", args: "('anim.end_frame_set')" },
                ],
                checks: &[
                    ("st.type", "Eq 'SEQUENCE_EDITOR'"),
                    ("st.view_type", "Eq 'SEQUENCER'"),
                    ("st.type", "Eq 'SEQUENCE_EDITOR'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("screen", "context.screen"),
                    ("st", "context.space_data"),
                    ("is_sequencer", "st.type == 'SEQUENCE_EDITOR' and st.view_type == 'SEQUENCER'"),
                    ("scene", "context.scene if not is_sequencer else context.sequencer_scene"),
                    ("(header, panel)", "layout.panel('TIME_PT_playback_timeline')"),
                    ("col", "panel.column(heading='Playback')"),
                    ("row", "col.row()"),
                    ("row.active", "not scene.lock_frame_selection_to_range"),
                    ("col", "panel.column()"),
                    ("col", "panel.column(heading='Show')"),
                    ("(header, panel)", "layout.panel('TIME_PT_playback_audio')"),
                    ("col", "panel.column()"),
                    ("(header, panel)", "layout.panel('TIME_PT_playback_editors', default_closed=True)"),
                    ("col", "panel.column(heading='Play In')"),
                    ("(header, panel)", "layout.panel('TIME_PT_playback_sequencer')"),
                    ("col", "panel.column()"),
                    ("col", "panel.column(heading='Sync')"),
                    ("row", "layout.row(align=True)"),
                ],
                returns: &[],
                control_flow: &["BoolOp", "IfExp", "If"],
                nested: &[],
                strings: &[
                    "SEQUENCE_EDITOR", "SEQUENCER", "TIME_PT_playback_timeline", "Timeline", "sync_mode", "Sync", "Playback",
                    "lock_frame_selection_to_range", "Limit to Frame Range", "allow_preroll", "use_follow", "Follow Current Frame",
                    "playback_loop_mode", "Loop", "Show", "show_subframe", "Subframes", "TIME_PT_playback_audio", "Audio",
                    "use_audio", "use_audio_scrub", "Scrubbing", "TIME_PT_playback_editors", "Editors", "Play In",
                    "use_play_top_left_3d_editor", "Active Editor", "use_play_3d_editors", "3D Viewport",
                    "use_play_animation_editors", "Animation Editors", "use_play_image_editors", "Image Editor",
                    "use_play_properties_editors", "Properties and Sidebars", "use_play_clip_editors", "Movie Clip Editor",
                    "use_play_node_editors", "Node Editors", "use_play_sequence_editors", "Video Sequencer",
                    "use_play_spreadsheet_editors", "Spreadsheet", "TIME_PT_playback_sequencer", "Sequencer",
                    "use_strip_scene_range_for_playback", "Use Scene Strip Range", "use_scene_time_sync", "Scene Time",
                    "anim.start_frame_set", "anim.end_frame_set",
                ],
            },
        ],
    },
    ClassDef {
        name: "TIME_PT_keyframing", bases: &["TimelinePanelButtons", "Panel"],
        bl_idname: "",
        bl_label: "Keyframing",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Keyframing'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_ui_units_x", "13"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TIME_PT_keyframing", name: "draw",
                args: &["self", "_context"],
                decorators: &[],
                calls: &[],
                layout: &[],
                checks: &[],
                assignments: &[],
                returns: &[],
                control_flow: &[],
                nested: &[],
                strings: &[],
            },
        ],
    },
    ClassDef {
        name: "TIME_PT_keyframing_settings", bases: &["TimelinePanelButtons", "Panel"],
        bl_idname: "",
        bl_label: "Keyframing",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "TIME_PT_keyframing",
        bl_description: "Active keying set and keyframing settings",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Keyframing'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_description", "'Active keying set and keyframing settings'"),
            ("bl_parent_id", "'TIME_PT_keyframing'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TIME_PT_keyframing_settings", name: "poll",
                args: &["cls", "context"],
                decorators: &["classmethod"],
                calls: &[],
                layout: &[],
                checks: &[("st.type", "Eq 'SEQUENCE_EDITOR'")],
                assignments: &[
                    ("st", "context.space_data"),
                    ("is_sequencer", "st.type == 'SEQUENCE_EDITOR'"),
                    ("scene", "context.scene if not is_sequencer else context.sequencer_scene"),
                    ("tool_settings", "scene.tool_settings if scene else None"),
                ],
                returns: &["tool_settings"],
                control_flow: &["IfExp"],
                nested: &[],
                strings: &["SEQUENCE_EDITOR"],
            },
            MethodDef {
                owner: "TIME_PT_keyframing_settings", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &[
                    "layout.column", "col.row", "row.prop_search", "row.operator", "row.operator", "col.separator", "layout.prop",
                    "layout.prop",
                ],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                    LayoutNode { kind: "prop_search", receiver: "row <- scene.keying_sets_all", target: "active", text: "", icon: "", args: "(scene.keying_sets_all, 'active', scene, 'keying_sets_all', text='')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "anim.keyframe_insert", text: "", icon: "KEY_HLT", args: "('anim.keyframe_insert', text='', icon='KEY_HLT')" },
                    LayoutNode { kind: "operator", receiver: "row", target: "anim.keyframe_delete", text: "", icon: "KEY_DEHLT", args: "('anim.keyframe_delete', text='', icon='KEY_DEHLT')" },
                    LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "keyframe_type", text: "New Keyframes", icon: "", args: "(tool_settings, 'keyframe_type', text='New Keyframes')" },
                    LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "use_keyframe_cycle_aware", text: "Cycle Aware", icon: "", args: "(tool_settings, 'use_keyframe_cycle_aware', text='Cycle Aware')" },
                ],
                checks: &[
                    ("st.type", "Eq 'SEQUENCE_EDITOR'"),
                    ("st.view_type", "Eq 'SEQUENCER'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("st", "context.space_data"),
                    ("is_sequencer", "st.type == 'SEQUENCE_EDITOR' and st.view_type == 'SEQUENCER'"),
                    ("scene", "context.scene if not is_sequencer else context.sequencer_scene"),
                    ("tool_settings", "context.tool_settings"),
                    ("col", "layout.column()"),
                    ("row", "col.row(align=True)"),
                ],
                returns: &[],
                control_flow: &["BoolOp", "IfExp"],
                nested: &[],
                strings: &[
                    "SEQUENCE_EDITOR", "SEQUENCER", "active", "keying_sets_all", "", "anim.keyframe_insert", "KEY_HLT",
                    "anim.keyframe_delete", "KEY_DEHLT", "keyframe_type", "New Keyframes", "use_keyframe_cycle_aware",
                    "Cycle Aware",
                ],
            },
        ],
    },
    ClassDef {
        name: "TIME_PT_auto_keyframing", bases: &["TimelinePanelButtons", "Panel"],
        bl_idname: "",
        bl_label: "Auto Keying",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "TIME_PT_keyframing",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &[],
        attrs: &[
            ("bl_label", "'Auto Keying'"),
            ("bl_region_type", "'HEADER'"),
            ("bl_parent_id", "'TIME_PT_keyframing'"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TIME_PT_auto_keyframing", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["layout.column", "col.prop", "layout.column", "col.prop", "col.prop"],
                layout: &[
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "auto_keying_mode", text: "Mode", icon: "", args: "(tool_settings, 'auto_keying_mode', expand=True, text='Mode')" },
                    LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "use_keyframe_insert_keyingset", text: "Only Active Keying Set", icon: "", args: "(tool_settings, 'use_keyframe_insert_keyingset', text='Only Active Keying Set', toggle=False)" },
                    LayoutNode { kind: "prop", receiver: "col <- tool_settings", target: "use_record_with_nla", text: "Layered Recording", icon: "", args: "(tool_settings, 'use_record_with_nla', text='Layered Recording')" },
                ],
                checks: &[],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("tool_settings", "context.tool_settings"),
                    ("prefs", "context.preferences"),
                    ("layout.active", "tool_settings.use_keyframe_insert_auto"),
                    ("col", "layout.column()"),
                    ("col", "layout.column()"),
                ],
                returns: &[],
                control_flow: &["If"],
                nested: &[],
                strings: &[
                    "auto_keying_mode", "Mode", "use_keyframe_insert_keyingset", "Only Active Keying Set", "use_record_with_nla",
                    "Layered Recording",
                ],
            },
        ],
    },
    ClassDef {
        name: "TIME_PT_playback_options", bases: &["TimelinePanelButtons", "Panel"],
        bl_idname: "",
        bl_label: "Playback Options",
        bl_space_type: "DOPESHEET_EDITOR",
        bl_region_type: "HEADER",
        bl_context: "",
        bl_category: "",
        bl_parent_id: "",
        bl_description: "",
        bl_translation_context: "",
        bl_options: &["HIDE_HEADER"],
        attrs: &[
            ("bl_label", "'Playback Options'"),
            ("bl_options", "{'HIDE_HEADER'}"),
            ("bl_region_type", "'HEADER'"),
            ("bl_ui_units_x", "14"),
        ],
        properties: &[],
        nested_classes: &[],
        methods: &[
            MethodDef {
                owner: "TIME_PT_playback_options", name: "draw",
                args: &["self", "context"],
                decorators: &[],
                calls: &["layout.prop", "layout.separator", "layout.prop", "layout.prop"],
                layout: &[
                    LayoutNode { kind: "prop", receiver: "layout <- scene", target: "wrap_timeline_navigation", text: "Wrap Timeline Navigation", icon: "", args: "(scene, 'wrap_timeline_navigation', text='Wrap Timeline Navigation')" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                    LayoutNode { kind: "prop", receiver: "layout <- scene", target: "time_jump_unit", text: "Jump Unit", icon: "", args: "(scene, 'time_jump_unit', expand=True, text='Jump Unit')" },
                    LayoutNode { kind: "prop", receiver: "layout <- scene", target: "time_jump_delta", text: "Delta", icon: "", args: "(scene, 'time_jump_delta', text='Delta')" },
                ],
                checks: &[
                    ("st.type", "Eq 'SEQUENCE_EDITOR'"),
                    ("st.view_type", "Eq 'SEQUENCER'"),
                ],
                assignments: &[
                    ("layout", "self.layout"),
                    ("layout.use_property_split", "True"),
                    ("layout.use_property_decorate", "False"),
                    ("st", "context.space_data"),
                    ("is_sequencer", "st.type == 'SEQUENCE_EDITOR' and st.view_type == 'SEQUENCER'"),
                    ("scene", "context.scene if not is_sequencer else context.sequencer_scene"),
                ],
                returns: &[],
                control_flow: &["BoolOp", "IfExp"],
                nested: &[],
                strings: &[
                    "SEQUENCE_EDITOR", "SEQUENCER", "wrap_timeline_navigation", "Wrap Timeline Navigation", "time_jump_unit",
                    "Jump Unit", "time_jump_delta", "Delta",
                ],
            },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef {
        owner: "", name: "playback_controls",
        args: &["layout", "context"],
        decorators: &[],
        calls: &[
            "layout.popover", "layout.separator_spacer", "layout.row", "row.prop", "row.row", "'KEYTYPE_{:s}_VEC'.format",
            "sub.popover", "layout.row", "row.operator", "row.operator", "row.operator", "row.operator", "row.operator",
            "row.operator", "row.operator", "row.operator", "row.operator", "row.operator", "row.popover", "layout.row",
            "row.prop", "row.row", "sub.popover", "layout.separator_spacer", "layout.row", "row.prop", "row.prop",
            "layout.row", "row.prop", "row.row", "sub.prop", "sub.prop", "sub.prop", "sub.prop",
        ],
        layout: &[
            LayoutNode { kind: "popover", receiver: "layout", target: "TIME_PT_playback", text: "Playback", icon: "", args: "(panel='TIME_PT_playback', text='Playback')" },
            LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_keyframe_insert_auto", text: "", icon: "", args: "(tool_settings, 'use_keyframe_insert_auto', text='', toggle=True)" },
            LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "popover", receiver: "sub", target: "TIME_PT_keyframing", text: "", icon: "icon_keytype", args: "(panel='TIME_PT_keyframing', text='', icon=icon_keytype)" },
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.frame_jump", text: "", icon: "REW", args: "('screen.frame_jump', text='', icon='REW')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.time_jump", text: "", icon: "FRAME_PREV", args: "('screen.time_jump', text='', icon='FRAME_PREV')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.keyframe_jump", text: "", icon: "PREV_KEYFRAME", args: "('screen.keyframe_jump', text='', icon='PREV_KEYFRAME')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.animation_play", text: "", icon: "PLAY", args: "('screen.animation_play', text='', icon='PLAY')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.animation_play", text: "", icon: "PLAY_REVERSE", args: "('screen.animation_play', text='', icon='PLAY_REVERSE')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.animation_play", text: "", icon: "PLAY", args: "('screen.animation_play', text='', icon='PLAY')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.animation_pause", text: "", icon: "PAUSE", args: "('screen.animation_pause', text='', icon='PAUSE')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.keyframe_jump", text: "", icon: "NEXT_KEYFRAME", args: "('screen.keyframe_jump', text='', icon='NEXT_KEYFRAME')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.time_jump", text: "", icon: "FRAME_NEXT", args: "('screen.time_jump', text='', icon='FRAME_NEXT')" },
            LayoutNode { kind: "operator", receiver: "row", target: "screen.frame_jump", text: "", icon: "FF", args: "('screen.frame_jump', text='', icon='FF')" },
            LayoutNode { kind: "popover", receiver: "row", target: "TIME_PT_playback_options", text: "", icon: "", args: "(panel='TIME_PT_playback_options', text='')" },
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "row <- tool_settings", target: "use_snap_playhead", text: "", icon: "", args: "(tool_settings, 'use_snap_playhead', text='')" },
            LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "popover", receiver: "sub", target: "TIME_PT_playhead_snapping", text: "", icon: "", args: "(panel='TIME_PT_playhead_snapping', text='')" },
            LayoutNode { kind: "separator_spacer", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "row <- scene", target: "frame_float", text: "", icon: "", args: "(scene, 'frame_float', text='')" },
            LayoutNode { kind: "prop", receiver: "row <- scene", target: "frame_current", text: "", icon: "", args: "(scene, 'frame_current', text='')" },
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "row <- scene", target: "use_preview_range", text: "", icon: "", args: "(scene, 'use_preview_range', text='', toggle=True)" },
            LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "prop", receiver: "sub <- scene", target: "frame_start", text: "Start", icon: "", args: "(scene, 'frame_start', text='Start')" },
            LayoutNode { kind: "prop", receiver: "sub <- scene", target: "frame_end", text: "End", icon: "", args: "(scene, 'frame_end', text='End')" },
            LayoutNode { kind: "prop", receiver: "sub <- scene", target: "frame_preview_start", text: "Start", icon: "", args: "(scene, 'frame_preview_start', text='Start')" },
            LayoutNode { kind: "prop", receiver: "sub <- scene", target: "frame_preview_end", text: "End", icon: "", args: "(scene, 'frame_preview_end', text='End')" },
        ],
        checks: &[
            ("st.type", "Eq 'SEQUENCE_EDITOR'"),
            ("scene.sync_mode", "Eq 'AUDIO_SYNC'"),
            ("context.preferences.system.audio_device", "Eq 'JACK'"),
        ],
        assignments: &[
            ("st", "context.space_data"),
            ("is_sequencer", "st.type == 'SEQUENCE_EDITOR'"),
            ("scene", "context.scene if not is_sequencer else context.sequencer_scene"),
            ("tool_settings", "scene.tool_settings if scene else None"),
            ("screen", "context.screen"),
            ("row", "layout.row(align=True)"),
            ("sub", "row.row(align=True)"),
            ("icon_keytype", "'KEYTYPE_{:s}_VEC'.format(tool_settings.keyframe_type)"),
            ("row", "layout.row(align=True)"),
            ("row.operator('screen.frame_jump', text='', icon='REW').end", "False"),
            ("row.operator('screen.time_jump', text='', icon='FRAME_PREV').backward", "True"),
            ("row.operator('screen.keyframe_jump', text='', icon='PREV_KEYFRAME').next", "False"),
            ("row.scale_x", "2"),
            ("row.scale_x", "1"),
            ("row.operator('screen.animation_play', text='', icon='PLAY_REVERSE').reverse", "True"),
            ("row.scale_x", "2"),
            ("row.scale_x", "1"),
            ("row.operator('screen.keyframe_jump', text='', icon='NEXT_KEYFRAME').next", "True"),
            ("row.operator('screen.time_jump', text='', icon='FRAME_NEXT').backward", "False"),
            ("row.operator('screen.frame_jump', text='', icon='FF').end", "True"),
            ("row", "layout.row(align=True)"),
            ("sub", "row.row(align=True)"),
            ("row", "layout.row()"),
            ("row.scale_x", "1.15"),
            ("row.scale_x", "0.95"),
            ("row", "layout.row(align=True)"),
            ("sub", "row.row(align=True)"),
            ("sub.scale_x", "0.8"),
        ],
        returns: &[""],
        control_flow: &["IfExp", "If", "BoolOp"],
        nested: &[],
        strings: &[
            "SEQUENCE_EDITOR", "TIME_PT_playback", "Playback", "use_keyframe_insert_auto", "", "KEYTYPE_{:s}_VEC",
            "TIME_PT_keyframing", "screen.frame_jump", "REW", "screen.time_jump", "FRAME_PREV", "screen.keyframe_jump",
            "PREV_KEYFRAME", "AUDIO_SYNC", "JACK", "screen.animation_play", "PLAY", "PLAY_REVERSE",
            "screen.animation_pause", "PAUSE", "NEXT_KEYFRAME", "FRAME_NEXT", "FF", "TIME_PT_playback_options",
            "use_snap_playhead", "TIME_PT_playhead_snapping", "frame_float", "frame_current", "use_preview_range",
            "frame_start", "Start", "frame_end", "End", "frame_preview_start", "frame_preview_end",
        ],
    },
    MethodDef {
        owner: "", name: "marker_menu_generic",
        args: &["layout", "context"],
        decorators: &[],
        calls: &[
            "layout.column", "layout.prop", "layout.separator", "layout.operator", "layout.operator", "layout.separator",
            "layout.operator", "layout.separator", "layout.menu", "layout.separator", "layout.operator", "layout.operator",
            "layout.separator", "layout.operator", "len", "layout.operator", "layout.operator_menu_enum",
            "layout.operator", "layout.operator",
        ],
        layout: &[
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "prop", receiver: "layout <- tool_settings", target: "lock_markers", text: "", icon: "", args: "(tool_settings, 'lock_markers')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "operator", receiver: "layout", target: "screen.marker_jump", text: "Jump to Previous Marker", icon: "", args: "('screen.marker_jump', text='Jump to Previous Marker')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "screen.marker_jump", text: "Jump to Next Marker", icon: "", args: "('screen.marker_jump', text='Jump to Next Marker')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "operator", receiver: "layout", target: "marker.camera_bind", text: "", icon: "", args: "('marker.camera_bind')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "menu", receiver: "layout", target: "NLA_MT_marker_select", text: "", icon: "", args: "('NLA_MT_marker_select')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "operator", receiver: "layout", target: "marker.move", text: "Move Marker", icon: "", args: "('marker.move', text='Move Marker')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "wm.call_panel", text: "Rename Marker", icon: "", args: "('wm.call_panel', text='Rename Marker')" },
            LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "operator", receiver: "layout", target: "marker.delete", text: "Delete Marker", icon: "", args: "('marker.delete', text='Delete Marker')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "marker.make_links_scene", text: "Duplicate Marker to Scene...", icon: "OUTLINER_OB_EMPTY", args: "('marker.make_links_scene', text='Duplicate Marker to Scene...', icon='OUTLINER_OB_EMPTY')" },
            LayoutNode { kind: "operator_menu_enum", receiver: "layout", target: "marker.make_links_scene", text: "Duplicate Marker to Scene", icon: "", args: "('marker.make_links_scene', 'scene', text='Duplicate Marker to Scene')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "marker.duplicate", text: "Duplicate Marker", icon: "DUPLICATE", args: "('marker.duplicate', text='Duplicate Marker', icon='DUPLICATE')" },
            LayoutNode { kind: "operator", receiver: "layout", target: "marker.add", text: "Add Marker", icon: "", args: "('marker.add', text='Add Marker')" },
        ],
        checks: &[("len(bpy.data.scenes)", "Gt 10")],
        assignments: &[
            ("tool_settings", "context.tool_settings"),
            ("layout.operator('screen.marker_jump', text='Jump to Previous Marker').next", "False"),
            ("layout.operator('screen.marker_jump', text='Jump to Next Marker').next", "True"),
            ("props", "layout.operator('wm.call_panel', text='Rename Marker')"),
            ("props.name", "'TOPBAR_PT_name_marker'"),
            ("props.keep_open", "False"),
            ("layout.operator_context", "'INVOKE_DEFAULT'"),
        ],
        returns: &[],
        control_flow: &["If"],
        nested: &[],
        strings: &[
            "lock_markers", "screen.marker_jump", "Jump to Previous Marker", "Jump to Next Marker", "marker.camera_bind",
            "NLA_MT_marker_select", "marker.move", "Move Marker", "wm.call_panel", "Rename Marker",
            "TOPBAR_PT_name_marker", "marker.delete", "Delete Marker", "INVOKE_DEFAULT", "marker.make_links_scene",
            "Duplicate Marker to Scene...", "OUTLINER_OB_EMPTY", "scene", "Duplicate Marker to Scene", "marker.duplicate",
            "Duplicate Marker", "DUPLICATE", "marker.add", "Add Marker",
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_shape() {
        assert_eq!(CLASSES.len(), 8);
        assert_eq!(REGISTERED_CLASSES.len(), 7);
        assert!(is_registered("TIME_PT_playback"));
        assert!(!is_registered("TimelinePanelButtons"));
        assert_eq!(FUNCTIONS.len(), 2);
    }

    #[test]
    fn effective_panel_fields() {
        let playback = class_by_name("TIME_PT_playback").unwrap();
        assert_eq!(playback.bl_space_type, "DOPESHEET_EDITOR");
        assert_eq!(playback.bl_region_type, "HEADER");
        assert_eq!(playback.bl_label, "Playback");
        let settings = class_by_idname("TIME_PT_keyframing_settings").unwrap();
        assert_eq!(settings.bl_parent_id, "TIME_PT_keyframing");
        assert_eq!(child_panels("TIME_PT_keyframing").len(), 2);
    }

    #[test]
    fn playback_controls_layout() {
        let controls = function_by_name("playback_controls").unwrap();
        let ops: Vec<&str> = controls.layout.iter()
            .filter(|n| n.kind == "operator").map(|n| n.target).collect();
        assert!(ops.contains(&"screen.animation_play"));
        assert!(ops.contains(&"screen.frame_jump"));
        assert!(controls.layout.iter().any(|n| n.kind == "popover"
            && n.target == "TIME_PT_playback"));
        assert!(layout_operator_targets().contains(&"marker.add"));
        assert!(layout_node_count() > 50);
    }

    #[test]
    fn pure_helpers() {
        assert_eq!(scene_source("SEQUENCE_EDITOR"), "sequencer_scene");
        assert_eq!(scene_source("DOPESHEET_EDITOR"), "scene");
        assert!(is_sequencer_playback("SEQUENCE_EDITOR", "SEQUENCER"));
        assert!(!is_sequencer_playback("SEQUENCE_EDITOR", "PREVIEW"));
        assert_eq!(keytype_icon("BEZIER"), "KEYTYPE_BEZIER_VEC");
        assert!(marker_link_uses_operator(11));
        assert!(!marker_link_uses_operator(10));
        assert_eq!(snap_step_properties(&["SECOND"]),
                   vec!["snap_playhead_second_step"]);
    }
}
