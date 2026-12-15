//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/properties_output.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/properties_output.py";
pub const ORIGINAL_LINES: u32 = 756;
pub const STATUS: &str = "written-partial: draw/poll bodies captured as layout/call/check data, not executable host behaviour; bpy output/render objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Menu, Panel, UIList", "bl_ui.utils: PresetPanel", "bpy.app.translations: contexts as i18n_contexts, pgettext_iface as iface_"];

/// One node of a draw/layout tree, in source order. `args` is the full
/// argument list of the layout call, so nothing is truncated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
    pub args: &'static str,
}

/// A declared RNA-style property with its literal keyword arguments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub args: &'static [(&'static str, &'static str)],
}

/// A method/function: signature, call sequence, layout tree, poll-style
/// comparisons, assignments and the control-flow constructs it uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MethodDef {
    pub name: &'static str,
    pub args: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub control_flow: &'static [&'static str],
}

/// Registration record for one declared class.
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
    pub bl_options: &'static [&'static str],
    pub attrs: &'static [(&'static str, &'static str)],
    pub properties: &'static [PropertyDef],
    pub methods: &'static [MethodDef],
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| c.name == name)
}

pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    CLASSES.iter().find(|c| !c.bl_idname.is_empty() && c.bl_idname == idname)
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            for node in method.layout {
                if node.kind == "operator" && !node.target.is_empty() {
                    out.push(node.target);
                }
            }
        }
    }
    for method in FUNCTIONS {
        for node in method.layout {
            if node.kind == "operator" && !node.target.is_empty() {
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


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "RENDER_PT_format_presets", bases: &["PresetPanel", "Panel"],
        bl_idname: "", bl_label: "Format Presets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Format Presets"), ("preset_subdir", "render"), ("preset_operator", "script.execute_preset"), ("preset_add_operator", "render.preset_add")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "RENDER_PT_ffmpeg_presets", bases: &["PresetPanel", "Panel"],
        bl_idname: "", bl_label: "FFmpeg Presets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "FFmpeg Presets"), ("preset_subdir", "ffmpeg"), ("preset_operator", "script.python_file_run")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "RENDER_MT_framerate_presets", bases: &["Menu"],
        bl_idname: "", bl_label: "Frame Rate Presets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Frame Rate Presets"), ("preset_subdir", "framerate"), ("preset_operator", "script.execute_preset"), ("draw", "Menu.draw_preset")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "RENDER_MT_pixeldensity_presets", bases: &["Menu"],
        bl_idname: "", bl_label: "Pixel Density Presets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Pixel Density Presets"), ("preset_subdir", "pixel_density"), ("preset_operator", "script.execute_preset"), ("draw", "Menu.draw_preset")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "RenderOutputButtonsPanel", bases: &[],
        bl_idname: "", bl_label: "",
        bl_space_type: "PROPERTIES", bl_region_type: "WINDOW",
        bl_context: "output", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_space_type", "PROPERTIES"), ("bl_region_type", "WINDOW"), ("bl_context", "output")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.engine", "In cls.COMPAT_ENGINES")], assignments: &[],
            returns: &["context.engine in cls.COMPAT_ENGINES"], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_format", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Format",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Format"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH"), ("_frame_rate_args_prev", "None"), ("_preset_class", "None")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header_preset", args: &["self", "_context"], decorators: &[],
            calls: &["RENDER_PT_format_presets.draw_panel_header"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "_draw_framerate_label", args: &["*args"], decorators: &["staticmethod"],
            calls: &["round", "round", "iface_('Custom ({:.4g} fps)')().format", "iface_", "iface_('{:.4g} fps')().format", "iface_"],
            layout: &[],
            checks: &[("RENDER_PT_format._frame_rate_args_prev", "Eq args"), ("fps_base", "Eq 1.0"), ("fps_rate", "NotIn {6, 8, 12, 23.98, 24, 25, 29.97, 30, 50, 59.94, 60, 120, 240}"), ("custom_framerate", "Is True"), ("preset_label", "Eq 'Custom'")], assignments: &[("(fps, fps_base, preset_label)", "args"), ("fps_rate", "round(fps)"), ("fps_rate", "round(fps / fps_base, 2)"), ("custom_framerate", "fps_rate not in {6, 8, 12, 23.98, 24, 25, 29.97, 30, 50, 59.94, 60, 120, 240}"), ("fps_label_text", "iface_('Custom ({:.4g} fps)').format(fps_rate)"), ("show_framerate", "True"), ("fps_label_text", "iface_('{:.4g} fps').format(fps_rate)"), ("show_framerate", "preset_label == 'Custom'"), ("RENDER_PT_format._frame_rate_args_prev", "args"), ("RENDER_PT_format._frame_rate_ret", "(fps_label_text, show_framerate)"), ("args", "(fps_label_text, show_framerate)")],
            returns: &["RENDER_PT_format._frame_rate_ret", "args"], control_flow: &["if"] },
        MethodDef { name: "draw_framerate", args: &["layout", "rd"], decorators: &["staticmethod"],
            calls: &["RENDER_PT_format._draw_framerate_label", "layout.menu", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "menu", receiver: "layout", target: "RENDER_MT_framerate_presets", text: "fps_label_text", icon: "", args: "('RENDER_MT_framerate_presets', text=fps_label_text)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "fps", text: "", icon: "", args: "(rd, 'fps')" },
                LayoutNode { kind: "prop", receiver: "col", target: "fps_base", text: "Base", icon: "", args: "(rd, 'fps_base', text='Base')" },
            ],
            checks: &[("RENDER_PT_format._preset_class", "Is None")], assignments: &[("RENDER_PT_format._preset_class", "bpy.types.RENDER_MT_framerate_presets"), ("args", "(rd.fps, rd.fps_base, RENDER_PT_format._preset_class.bl_label)"), ("(fps_label_text, show_framerate)", "RENDER_PT_format._draw_framerate_label(*args)"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop", "layout.column", "col.prop", "col.prop", "layout.column", "col.prop", "col.column", "sub.prop", "layout.column", "self.draw_framerate"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "resolution_x", text: "Resolution X", icon: "", args: "(rd, 'resolution_x', text='Resolution X')" },
                LayoutNode { kind: "prop", receiver: "col", target: "resolution_y", text: "Y", icon: "", args: "(rd, 'resolution_y', text='Y')" },
                LayoutNode { kind: "prop", receiver: "col", target: "resolution_percentage", text: "%", icon: "", args: "(rd, 'resolution_percentage', text='%')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "pixel_aspect_x", text: "Aspect X", icon: "", args: "(rd, 'pixel_aspect_x', text='Aspect X')" },
                LayoutNode { kind: "prop", receiver: "col", target: "pixel_aspect_y", text: "Y", icon: "", args: "(rd, 'pixel_aspect_y', text='Y')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_border", text: "", icon: "", args: "(rd, 'use_border')" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "rd.use_border", text: "", icon: "", args: "rd.use_border" },
                LayoutNode { kind: "prop", receiver: "sub", target: "use_crop_to_border", text: "", icon: "", args: "(rd, 'use_crop_to_border')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Frame Rate')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("rd", "context.scene.render"), ("col", "layout.column(align=True)"), ("col", "layout.column(align=True)"), ("col", "layout.column(align=True)"), ("sub", "col.column(align=True)"), ("sub.active", "rd.use_border"), ("col", "layout.column(heading='Frame Rate')")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_frame_range", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Frame Range",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Frame Range"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_start", text: "Frame Start", icon: "", args: "(scene, 'frame_start', text='Frame Start')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_end", text: "End", icon: "", args: "(scene, 'frame_end', text='End')" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_step", text: "Step", icon: "", args: "(scene, 'frame_step', text='Step')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_time_stretching", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Time Stretching",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_frame_range", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Time Stretching"), ("bl_parent_id", "RENDER_PT_frame_range"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_map_old", text: "Old", icon: "", args: "(rd, 'frame_map_old', text='Old', text_ctxt=i18n_contexts.time)" },
                LayoutNode { kind: "prop", receiver: "col", target: "frame_map_new", text: "New", icon: "", args: "(rd, 'frame_map_new', text='New', text_ctxt=i18n_contexts.time)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("rd", "context.scene.render"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_post_processing", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Post Processing",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Post Processing"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Pipeline')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_compositing", text: "", icon: "", args: "(rd, 'use_compositing')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_sequencer", text: "", icon: "", args: "(rd, 'use_sequencer')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "dither_intensity", text: "Dither", icon: "", args: "(rd, 'dither_intensity', text='Dither', slider=True)" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("rd", "context.scene.render"), ("col", "layout.column(heading='Pipeline')")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_stamp", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Metadata",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Metadata"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "layout", target: "metadata_input", text: "", icon: "", args: "(rd, 'metadata_input')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Include')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_date", text: "Date", icon: "", args: "(rd, 'use_stamp_date', text='Date')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_time", text: "Time", icon: "", args: "(rd, 'use_stamp_time', text='Time')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_render_time", text: "Render Time", icon: "", args: "(rd, 'use_stamp_render_time', text='Render Time')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_frame", text: "Frame", icon: "", args: "(rd, 'use_stamp_frame', text='Frame')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_frame_range", text: "Frame Range", icon: "", args: "(rd, 'use_stamp_frame_range', text='Frame Range')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_memory", text: "Memory", icon: "", args: "(rd, 'use_stamp_memory', text='Memory')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_hostname", text: "Hostname", icon: "", args: "(rd, 'use_stamp_hostname', text='Hostname')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_camera", text: "Camera", icon: "", args: "(rd, 'use_stamp_camera', text='Camera')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_lens", text: "Lens", icon: "", args: "(rd, 'use_stamp_lens', text='Lens')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_scene", text: "Scene", icon: "", args: "(rd, 'use_stamp_scene', text='Scene')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_marker", text: "Marker", icon: "", args: "(rd, 'use_stamp_marker', text='Marker')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_filename", text: "Filename", icon: "", args: "(rd, 'use_stamp_filename', text='Filename')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_sequencer_strip", text: "Strip Name", icon: "", args: "(rd, 'use_stamp_sequencer_strip', text='Strip Name')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("rd", "context.scene.render"), ("col", "layout.column(heading='Include')")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_stamp_note", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Note",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_stamp", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Note"), ("bl_parent_id", "RENDER_PT_stamp"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_stamp_note", text: "", icon: "", args: "(rd, 'use_stamp_note', text='')" },
            ],
            checks: &[], assignments: &[("rd", "context.scene.render")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.textbox"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "layout", target: "rd.use_stamp_note", text: "", icon: "", args: "rd.use_stamp_note" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("rd", "context.scene.render"), ("layout.active", "rd.use_stamp_note")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_stamp_burn", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Burn Into Image",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_stamp", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Burn Into Image"), ("bl_parent_id", "RENDER_PT_stamp"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_stamp", text: "", icon: "", args: "(rd, 'use_stamp', text='')" },
            ],
            checks: &[], assignments: &[("rd", "context.scene.render")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.column", "col.prop", "col.column()().prop", "col.column", "col.column()().prop", "col.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "col", target: "rd.use_stamp", text: "", icon: "", args: "rd.use_stamp" },
                LayoutNode { kind: "prop", receiver: "col", target: "stamp_font_size", text: "Font Size", icon: "", args: "(rd, 'stamp_font_size', text='Font Size')" },
                LayoutNode { kind: "prop", receiver: "col.column()", target: "stamp_foreground", text: "", icon: "", args: "(rd, 'stamp_foreground', slider=True)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col.column()", target: "stamp_background", text: "", icon: "", args: "(rd, 'stamp_background', slider=True)" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_stamp_labels", text: "Include Labels", icon: "", args: "(rd, 'use_stamp_labels', text='Include Labels')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("rd", "context.scene.render"), ("layout.use_property_split", "True"), ("col", "layout.column()"), ("col.active", "rd.use_stamp")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_output", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Output",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "Output"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "save_output", text: "", icon: "", args: "(rd, 'save_output', text='')" },
            ],
            checks: &[], assignments: &[("rd", "context.scene.render")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.column", "col.prop", "col.prop", "layout.template_image_settings", "layout.column", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "rd.save_output", text: "", icon: "", args: "rd.save_output" },
                LayoutNode { kind: "prop", receiver: "layout", target: "filepath", text: "", icon: "", args: "(rd, 'filepath', text='')" },
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Saving')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_file_extension", text: "", icon: "", args: "(rd, 'use_file_extension')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_render_cache", text: "", icon: "", args: "(rd, 'use_render_cache')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(heading='Image Sequence')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_overwrite", text: "", icon: "", args: "(rd, 'use_overwrite')" },
                LayoutNode { kind: "prop", receiver: "col", target: "use_placeholder", text: "", icon: "", args: "(rd, 'use_placeholder')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "False"), ("layout.use_property_decorate", "False"), ("rd", "context.scene.render"), ("image_settings", "rd.image_settings"), ("layout.active", "rd.save_output"), ("layout.use_property_split", "True"), ("col", "layout.column(heading='Saving')"), ("col", "layout.column(heading='Image Sequence')")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_output_views", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Views",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_output", bl_options: &[],
        attrs: &[("bl_label", "Views"), ("bl_parent_id", "RENDER_PT_output"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("rd", "context.scene.render")],
            returns: &["rd.use_multiview"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.template_image_views"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "False"), ("layout.use_property_decorate", "False"), ("rd", "context.scene.render")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_output_color_management", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Color Management",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_output", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Color Management"), ("bl_options", "DEFAULT_CLOSED"), ("bl_parent_id", "RENDER_PT_output"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row()().prop", "layout.row", "layout.grid_flow", "flow.column", "hasattr", "col.prop_with_menu", "col.prop", "col.separator", "col.template_colormanaged_view_settings"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "rd.save_output", text: "", icon: "", args: "rd.save_output" },
                LayoutNode { kind: "prop", receiver: "layout.row()", target: "color_management", text: " ", icon: "", args: "(image_settings, 'color_management', text=' ', expand=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "grid_flow", receiver: "layout", target: "", text: "", icon: "", args: "(row_major=True, columns=0, even_columns=False, even_rows=False, align=True)" },
                LayoutNode { kind: "set:enabled", receiver: "flow", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "column", receiver: "flow", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop_with_menu", receiver: "col", target: "name", text: "Color Space", icon: "", args: "(owner.linear_colorspace_settings, 'name', text='Color Space', menu='UI_MT_color_space_select')" },
                LayoutNode { kind: "prop", receiver: "col", target: "display_device", text: "", icon: "", args: "(owner.display_settings, 'display_device')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
            ],
            checks: &[("image_settings.color_management", "Eq 'OVERRIDE'")], assignments: &[("scene", "context.scene"), ("image_settings", "scene.render.image_settings"), ("rd", "scene.render"), ("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("layout.active", "rd.save_output"), ("flow", "layout.grid_flow(row_major=True, columns=0, even_columns=False, even_rows=False, align=True)"), ("owner", "image_settings"), ("owner", "scene"), ("flow.enabled", "False"), ("col", "flow.column()")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_output_pixel_density", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Pixel Density",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_output", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Pixel Density"), ("bl_options", "DEFAULT_CLOSED"), ("bl_parent_id", "RENDER_PT_output"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH"), ("_pixel_density_args_prev", "None"), ("_preset_class", "None")],
        properties: &[],
        methods: &[
        MethodDef { name: "_draw_pixeldensity_label", args: &["*args"], decorators: &["staticmethod"],
            calls: &["unpack", "pack", "{as_float_32(0.0254): iface_('Inch'), as_float_32(0.01): iface_('Centimeter'), as_float_32(1.0): iface_('Meter')}.get", "as_float_32", "iface_", "as_float_32", "iface_", "as_float_32", "iface_", "iface_", "iface_('Pixels/{:s}')().format", "iface_"],
            layout: &[],
            checks: &[("RENDER_PT_output_pixel_density._pixel_density_args_prev", "Eq args"), ("unit_name", "Is None"), ("preset_label", "Eq 'Custom'")], assignments: &[("(ppm_base, preset_label)", "args"), ("unit_name", "{as_float_32(0.0254): iface_('Inch'), as_float_32(0.01): iface_('Centimeter'), as_float_32(1.0): iface_('Meter')}.get(ppm_base)"), ("pixeldensity_label_text", "iface_('Custom')"), ("show_pixeldensity", "True"), ("pixeldensity_label_text", "iface_('Pixels/{:s}').format(unit_name)"), ("show_pixeldensity", "preset_label == 'Custom'"), ("RENDER_PT_output_pixel_density._pixel_density_args_prev", "args"), ("RENDER_PT_output_pixel_density._pixel_density_ret", "(pixeldensity_label_text, show_pixeldensity)"), ("args", "(pixeldensity_label_text, show_pixeldensity)")],
            returns: &["RENDER_PT_output_pixel_density._pixel_density_ret", "unpack('f', pack('f', f))[0]", "args"], control_flow: &["if"] },
        MethodDef { name: "draw_pixeldensity", args: &["layout", "rd"], decorators: &["staticmethod"],
            calls: &["RENDER_PT_output_pixel_density._draw_pixeldensity_label", "layout.prop", "layout.split", "row.label", "row.menu", "layout.column", "col.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "ppm_factor", text: "Pixels", icon: "", args: "(rd, 'ppm_factor', text='Pixels')" },
                LayoutNode { kind: "set:active", receiver: "layout", target: "rd.save_output", text: "", icon: "", args: "rd.save_output" },
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                LayoutNode { kind: "set:alignment", receiver: "row", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "label", receiver: "row", target: "", text: "Unit", icon: "", args: "(text='Unit')" },
                LayoutNode { kind: "menu", receiver: "row", target: "RENDER_MT_pixeldensity_presets", text: "pixeldensity_label_text", icon: "", args: "('RENDER_MT_pixeldensity_presets', text=pixeldensity_label_text)" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "col", target: "ppm_base", text: "Base", icon: "", args: "(rd, 'ppm_base', text='Base')" },
            ],
            checks: &[("RENDER_PT_output_pixel_density._preset_class", "Is None")], assignments: &[("RENDER_PT_output_pixel_density._preset_class", "bpy.types.RENDER_MT_pixeldensity_presets"), ("args", "(rd.ppm_base, RENDER_PT_output_pixel_density._preset_class.bl_label)"), ("(pixeldensity_label_text, show_pixeldensity)", "RENDER_PT_output_pixel_density._draw_pixeldensity_label(*args)"), ("layout.active", "rd.save_output"), ("row", "layout.split(factor=layout.property_split_factor)"), ("row.alignment", "'RIGHT'"), ("col", "layout.column(align=True)")],
            returns: &[], control_flow: &["if"] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_pixeldensity"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("scene", "context.scene"), ("rd", "scene.render")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_encoding", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Encoding",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_output", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Encoding"), ("bl_parent_id", "RENDER_PT_output"), ("bl_options", "DEFAULT_CLOSED"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header_preset", args: &["self", "_context"], decorators: &[],
            calls: &["RENDER_PT_ffmpeg_presets.draw_panel_header"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], control_flow: &[] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rd.image_settings.file_format", "In {'FFMPEG', 'XVID', 'H264', 'THEORA'}")], assignments: &[("rd", "context.scene.render")],
            returns: &["rd.image_settings.file_format in {'FFMPEG', 'XVID', 'H264', 'THEORA'}"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "layout", target: "format", text: "", icon: "", args: "(rd.ffmpeg, 'format')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_autosplit", text: "", icon: "", args: "(ffmpeg, 'use_autosplit')" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("rd", "context.scene.render"), ("ffmpeg", "rd.ffmpeg")],
            returns: &[], control_flow: &[] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_encoding_video", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Video",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_encoding", bl_options: &[],
        attrs: &[("bl_label", "Video"), ("bl_parent_id", "RENDER_PT_encoding"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rd.image_settings.file_format", "In {'FFMPEG', 'XVID', 'H264', 'THEORA'}")], assignments: &[("rd", "context.scene.render")],
            returns: &["rd.image_settings.file_format in {'FFMPEG', 'XVID', 'H264', 'THEORA'}"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["self.draw_vcodec"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw_vcodec", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.row", "row.prop", "layout.label", "layout.prop", "layout.label", "layout.split", "split.column", "col.label", "split.column", "col.row", "row.prop", "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.row", "row.prop", "row.row", "sub.prop", "layout.column", "col.column", "sub.prop", "sub.prop", "sub.prop", "col.prop", "col.separator", "col.prop", "col.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "codec", text: "", icon: "", args: "(ffmpeg, 'codec')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:active", receiver: "row", target: "ffmpeg.encoder != 'HARDWARE' or ffmpeg.hardware_encoder_available", text: "", icon: "", args: "ffmpeg.encoder != 'HARDWARE' or ffmpeg.hardware_encoder_available" },
                LayoutNode { kind: "prop", receiver: "row", target: "encoder", text: "", icon: "", args: "(ffmpeg, 'encoder')" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "HDR needs H.265 or AV1", icon: "STATUS_ERROR", args: "(text='HDR needs H.265 or AV1', icon='STATUS_ERROR')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "color_depth", text: "", icon: "", args: "(image_settings, 'color_depth', expand=True)" },
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "HDR needs 10 or 12 bits", icon: "STATUS_ERROR", args: "(text='HDR needs 10 or 12 bits', icon='STATUS_ERROR')" },
                LayoutNode { kind: "split", receiver: "layout", target: "", text: "", icon: "", args: "(factor=layout.property_split_factor)" },
                LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:alignment", receiver: "col", target: "'RIGHT'", text: "", icon: "", args: "'RIGHT'" },
                LayoutNode { kind: "label", receiver: "col", target: "", text: "Color Space", icon: "", args: "(text='Color Space')" },
                LayoutNode { kind: "column", receiver: "split", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:enabled", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "display_device", text: "", icon: "", args: "(display_settings, 'display_device', text='')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use_lossless_output", text: "", icon: "", args: "(ffmpeg, 'use_lossless_output')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "ffmpeg_prores_profile", text: "", icon: "", args: "(ffmpeg, 'ffmpeg_prores_profile')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "constant_rate_factor", text: "", icon: "", args: "(ffmpeg, 'constant_rate_factor')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "custom_constant_rate_factor", text: "", icon: "", args: "(ffmpeg, 'custom_constant_rate_factor')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "ffmpeg_preset", text: "", icon: "", args: "(ffmpeg, 'ffmpeg_preset')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "gopsize", text: "", icon: "", args: "(ffmpeg, 'gopsize')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "(align=True, heading='Max B-frames')" },
                LayoutNode { kind: "prop", receiver: "row", target: "use_max_b_frames", text: "", icon: "", args: "(ffmpeg, 'use_max_b_frames', text='')" },
                LayoutNode { kind: "row", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "set:active", receiver: "sub", target: "ffmpeg.use_max_b_frames", text: "", icon: "", args: "ffmpeg.use_max_b_frames" },
                LayoutNode { kind: "prop", receiver: "sub", target: "max_b_frames", text: "", icon: "", args: "(ffmpeg, 'max_b_frames', text='')" },
                LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "column", receiver: "col", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "prop", receiver: "sub", target: "video_bitrate", text: "", icon: "", args: "(ffmpeg, 'video_bitrate')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "minrate", text: "Minimum", icon: "", args: "(ffmpeg, 'minrate', text='Minimum')" },
                LayoutNode { kind: "prop", receiver: "sub", target: "maxrate", text: "Maximum", icon: "", args: "(ffmpeg, 'maxrate', text='Maximum')" },
                LayoutNode { kind: "prop", receiver: "col", target: "buffersize", text: "Buffer", icon: "", args: "(ffmpeg, 'buffersize', text='Buffer')" },
                LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "col", target: "muxrate", text: "Mux Rate", icon: "", args: "(ffmpeg, 'muxrate', text='Mux Rate')" },
                LayoutNode { kind: "prop", receiver: "col", target: "packetsize", text: "Mux Packet Size", icon: "", args: "(ffmpeg, 'packetsize', text='Mux Packet Size')" },
            ],
            checks: &[("ffmpeg.format", "In {'AVI', 'QUICKTIME', 'MKV', 'OGG', 'MPEG4', 'WEBM'}"), ("ffmpeg.codec", "Eq 'NONE'"), ("ffmpeg.codec", "In {'H264', 'H265', 'AV1'}"), ("ffmpeg.encoder", "NotEq 'HARDWARE'"), ("image_settings.color_management", "Eq 'OVERRIDE'"), ("ffmpeg.codec", "NotIn {'H265', 'AV1'}"), ("ffmpeg.codec", "In {'H264', 'H265', 'AV1', 'PRORES', 'FFV1'}"), ("image_settings.color_depth", "NotIn {'10', '12'}"), ("ffmpeg.codec", "Eq 'DNXHD'"), ("ffmpeg.codec", "Eq 'PRORES'"), ("ffmpeg.codec", "In {'H264', 'H265', 'MPEG4', 'WEBM', 'AV1'}"), ("ffmpeg.constant_rate_factor", "Eq 'CUSTOM'"), ("ffmpeg.codec", "NotIn {'DNXHD', 'FFV1', 'HUFFYUV', 'PNG', 'PRORES', 'QTRLE'}"), ("ffmpeg.codec", "NotIn {'FFV1', 'HUFFYUV', 'PNG', 'PRORES', 'QTRLE'}"), ("ffmpeg.codec", "NotIn {'DNXHD'}"), ("ffmpeg.codec", "NotIn {'DNXHD', 'HUFFYUV', 'PNG', 'PRORES'}"), ("ffmpeg.codec", "NotIn {'FFV1', 'QTRLE'}"), ("ffmpeg.constant_rate_factor", "Eq 'NONE'")], assignments: &[("layout", "self.layout"), ("ffmpeg", "context.scene.render.ffmpeg"), ("needs_codec", "ffmpeg.format in {'AVI', 'QUICKTIME', 'MKV', 'OGG', 'MPEG4', 'WEBM'}"), ("row", "layout.row()"), ("row.active", "ffmpeg.encoder != 'HARDWARE' or ffmpeg.hardware_encoder_available"), ("image_settings", "context.scene.render.image_settings"), ("display_settings", "image_settings.display_settings"), ("view_settings", "image_settings.view_settings"), ("display_settings", "context.scene.display_settings"), ("view_settings", "context.scene.view_settings"), ("use_bpp", "needs_codec and ffmpeg.codec in {'H264', 'H265', 'AV1', 'PRORES', 'FFV1'}"), ("split", "layout.split(factor=layout.property_split_factor)"), ("col", "split.column()"), ("col.alignment", "'RIGHT'"), ("col", "split.column()"), ("row", "col.row()"), ("row.enabled", "False"), ("use_crf", "needs_codec and ffmpeg.codec in {'H264', 'H265', 'MPEG4', 'WEBM', 'AV1'}"), ("use_encoding_speed", "needs_codec and ffmpeg.codec not in {'DNXHD', 'FFV1', 'HUFFYUV', 'PNG', 'PRORES', 'QTRLE'}"), ("use_bitrate", "needs_codec and ffmpeg.codec not in {'FFV1', 'HUFFYUV', 'PNG', 'PRORES', 'QTRLE'}"), ("use_min_max_bitrate", "ffmpeg.codec not in {'DNXHD'}"), ("use_gop", "needs_codec and ffmpeg.codec not in {'DNXHD', 'HUFFYUV', 'PNG', 'PRORES'}"), ("use_b_frames", "needs_codec and use_gop and (ffmpeg.codec not in {'FFV1', 'QTRLE'})"), ("row", "layout.row(align=True, heading='Max B-frames')"), ("sub", "row.row(align=True)"), ("sub.active", "ffmpeg.use_max_b_frames"), ("col", "layout.column()"), ("sub", "col.column(align=True)")],
            returns: &[""], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_encoding_audio", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Audio",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "RENDER_PT_encoding", bl_options: &[],
        attrs: &[("bl_label", "Audio"), ("bl_parent_id", "RENDER_PT_encoding"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("rd.image_settings.file_format", "In {'FFMPEG', 'XVID', 'H264', 'THEORA'}")], assignments: &[("rd", "context.scene.render")],
            returns: &["rd.image_settings.file_format in {'FFMPEG', 'XVID', 'H264', 'THEORA'}"], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "layout", target: "audio_codec", text: "Audio Codec", icon: "", args: "(ffmpeg, 'audio_codec', text='Audio Codec')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "audio_channels", text: "", icon: "", args: "(ffmpeg, 'audio_channels')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "audio_mixrate", text: "Sample Rate", icon: "", args: "(ffmpeg, 'audio_mixrate', text='Sample Rate')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "audio_bitrate", text: "", icon: "", args: "(ffmpeg, 'audio_bitrate')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "audio_volume", text: "", icon: "", args: "(ffmpeg, 'audio_volume', slider=True)" },
            ],
            checks: &[("ffmpeg.format", "NotEq 'MP3'"), ("ffmpeg.audio_codec", "NotEq 'NONE'"), ("ffmpeg.audio_codec", "NotIn {'FLAC', 'PCM'}")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("rd", "context.scene.render"), ("ffmpeg", "rd.ffmpeg")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "RENDER_UL_renderviews", bases: &["UIList"],
        bl_idname: "", bl_label: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_item", args: &["self", "_context", "layout", "_data", "item", "icon", "_active_data", "_active_propname", "index"], decorators: &[],
            calls: &["layout.label", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "view.name", icon: "", args: "(text=view.name, icon_value=icon - (not view.use))" },
                LayoutNode { kind: "prop", receiver: "layout", target: "name", text: "", icon: "", args: "(view, 'name', text='', index=index, icon_value=icon, emboss=False)" },
                LayoutNode { kind: "prop", receiver: "layout", target: "use", text: "", icon: "", args: "(view, 'use', text='', index=index)" },
            ],
            checks: &[("view.name", "In {'left', 'right'}")], assignments: &[("view", "item")],
            returns: &[], control_flow: &["if"] },
        ],
    },
    ClassDef {
        name: "RENDER_PT_stereoscopy", bases: &["RenderOutputButtonsPanel", "Panel"],
        bl_idname: "", bl_label: "Stereoscopy",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["DEFAULT_CLOSED"],
        attrs: &[("bl_label", "Stereoscopy"), ("COMPAT_ENGINES", "BLENDER_RENDER, BLENDER_EEVEE, BLENDER_WORKBENCH"), ("bl_options", "DEFAULT_CLOSED")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw_header", args: &["self", "context"], decorators: &[],
            calls: &["self.layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "self.layout", target: "use_multiview", text: "", icon: "", args: "(rd, 'use_multiview', text='')" },
            ],
            checks: &[], assignments: &[("rd", "context.scene.render")],
            returns: &[], control_flow: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.row", "layout.row()().prop", "layout.row", "layout.row", "row.template_list", "layout.row", "row.prop", "layout.row", "row.template_list", "row.column", "col.operator", "col.operator", "layout.row", "row.prop"],
            layout: &[
                LayoutNode { kind: "set:active", receiver: "layout", target: "rd.use_multiview", text: "", icon: "", args: "rd.use_multiview" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "prop", receiver: "layout.row()", target: "views_format", text: "", icon: "", args: "(rd, 'views_format', expand=True)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "row", target: "'RENDER_UL_renderviews'", text: "", icon: "", args: "('RENDER_UL_renderviews', 'name', rd, 'stereo_views', rd.views, 'active_index', rows=2)" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:use_property_split", receiver: "row", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "file_suffix", text: "", icon: "", args: "(rv, 'file_suffix')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "template_list", receiver: "row", target: "'RENDER_UL_renderviews'", text: "", icon: "", args: "('RENDER_UL_renderviews', 'name', rd, 'views', rd.views, 'active_index', rows=2)" },
                LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
                LayoutNode { kind: "operator", receiver: "col", target: "scene.render_view_add", text: "", icon: "ADD", args: "('scene.render_view_add', icon='ADD', text='')" },
                LayoutNode { kind: "operator", receiver: "col", target: "scene.render_view_remove", text: "", icon: "REMOVE", args: "('scene.render_view_remove', icon='REMOVE', text='')" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
                LayoutNode { kind: "set:use_property_split", receiver: "row", target: "True", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "row", target: "False", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "row", target: "camera_suffix", text: "", icon: "", args: "(rv, 'camera_suffix')" },
            ],
            checks: &[("rd.views_format", "Eq 'STEREO_3D'")], assignments: &[("layout", "self.layout"), ("scene", "context.scene"), ("rd", "scene.render"), ("rv", "rd.views.active"), ("layout.active", "rd.use_multiview"), ("basic_stereo", "rd.views_format == 'STEREO_3D'"), ("row", "layout.row()"), ("row", "layout.row()"), ("row", "layout.row()"), ("row.use_property_split", "True"), ("row.use_property_decorate", "False"), ("row", "layout.row()"), ("col", "row.column(align=True)"), ("row", "layout.row()"), ("row.use_property_split", "True"), ("row.use_property_decorate", "False")],
            returns: &[], control_flow: &["if"] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "as_float_32", args: &["f"], decorators: &[],
        calls: &["unpack", "pack"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["unpack('f', pack('f', f))[0]"], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["RENDER_PT_format_presets", "RENDER_PT_ffmpeg_presets", "RENDER_MT_framerate_presets", "RENDER_MT_pixeldensity_presets", "RENDER_PT_format", "RENDER_PT_frame_range", "RENDER_PT_time_stretching", "RENDER_PT_stereoscopy", "RENDER_PT_output", "RENDER_PT_output_views", "RENDER_PT_output_color_management", "RENDER_PT_output_pixel_density", "RENDER_PT_encoding", "RENDER_PT_encoding_video", "RENDER_PT_encoding_audio", "RENDER_PT_stamp", "RENDER_PT_stamp_note", "RENDER_PT_stamp_burn", "RENDER_UL_renderviews", "RENDER_PT_post_processing", "cls"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(RENDER_PT_format_presets, RENDER_PT_ffmpeg_presets, RENDER_MT_framerate_presets, RENDER_MT_pixeldensity_presets, RENDER_PT_format, RENDER_PT_frame_range, RENDER_PT_time_stretching, RENDER_PT_stereoscopy, RENDER_PT_output, RENDER_PT_output_views, RENDER_PT_output_color_management, RENDER_PT_output_pixel_density, RENDER_PT_encoding, RENDER_PT_encoding_video, RENDER_PT_encoding_audio, RENDER_PT_stamp, RENDER_PT_stamp_note, RENDER_PT_stamp_burn, RENDER_UL_renderviews, RENDER_PT_post_processing)")];
pub const SCRIPT_CALLS: &[&str] = &["register_class"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 21); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "RENDER_PT_format_presets"); assert!(class_by_name("RENDER_PT_format_presets").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/properties_output.py"); assert_eq!(ORIGINAL_LINES, 756); }
}
