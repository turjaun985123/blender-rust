//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/sequencer.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/sequencer.py";
pub const ORIGINAL_LINES: u32 = 442;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: FileHandler, Operator", "bpy.props: EnumProperty, FloatProperty, IntProperty", "bpy.app.translations: pgettext_rpt as rpt_", "SequencerFadesClear.execute: bpy_extras: anim_utils", "SequencerFadesAdd.execute: math: floor", "Fade.__init__: mathutils: Vector"];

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
    pub doc: &'static str,
    pub return_annotation: &'static str,
    pub calls: &'static [&'static str],
    pub layout: &'static [LayoutNode],
    pub checks: &'static [(&'static str, &'static str)],
    pub assignments: &'static [(&'static str, &'static str)],
    pub returns: &'static [&'static str],
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
    pub other_statements: &'static [&'static str],
    pub nested_functions: &'static [&'static str],
    pub nested_methods: &'static [MethodDef],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub decorators: &'static [&'static str],
    pub keywords: &'static [(&'static str, &'static str)],
    pub doc: &'static str,
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
    pub bl_description: &'static str,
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

pub fn classes_with_option(option: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_options.contains(&option)).collect()
}

/// Every non-empty operator/panel/menu idname declared by a class.
pub fn operator_idnames() -> Vec<&'static str> {
    CLASSES.iter().map(|c| c.bl_idname).filter(|s| !s.is_empty()).collect()
}

pub fn property_by_name<'a>(class: &'a ClassDef, name: &str) -> Option<&'a PropertyDef> {
    class.properties.iter().find(|p| p.name == name)
}

/// All methods (class methods and free functions, incl. nested) with `name`.
pub fn methods_named(name: &str) -> Vec<&'static MethodDef> {
    fn walk<'a>(m: &'a MethodDef, name: &str, out: &mut Vec<&'a MethodDef>) {
        if m.name == name { out.push(m); }
        for n in m.nested_methods { walk(n, name, out); }
    }
    let mut out = Vec::new();
    for class in CLASSES { for m in class.methods { walk(m, name, &mut out); } }
    for m in FUNCTIONS { walk(m, name, &mut out); }
    out
}

/// Full call expressions containing `needle`, across every method/function.
pub fn calls_containing(needle: &str) -> Vec<&'static str> {
    fn walk(m: &MethodDef, needle: &str, out: &mut Vec<&'static str>) {
        for c in m.calls { if c.contains(needle) { out.push(c); } }
        for n in m.nested_methods { walk(n, needle, out); }
    }
    let mut out = Vec::new();
    for class in CLASSES { for m in class.methods { walk(m, needle, &mut out); } }
    for m in FUNCTIONS { walk(m, needle, &mut out); }
    out
}

fn method_layout_count(m: &MethodDef) -> usize {
    m.layout.len() + m.nested_methods.iter().map(method_layout_count).sum::<usize>()
}

fn collect_layout_operators(m: &MethodDef, out: &mut Vec<&'static str>) {
    for node in m.layout {
        if node.kind == "operator" && !node.target.is_empty() {
            out.push(node.target);
        }
    }
    for n in m.nested_methods {
        collect_layout_operators(n, out);
    }
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            collect_layout_operators(method, &mut out);
        }
    }
    for method in FUNCTIONS {
        collect_layout_operators(method, &mut out);
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(method_layout_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_layout_count).sum::<usize>()
}

pub fn property_count() -> usize {
    CLASSES.iter().map(|c| c.properties.len()).sum()
}

pub fn method_count() -> usize {
    CLASSES.iter().map(|c| c.methods.len()).sum::<usize>() + FUNCTIONS.len()
}


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "SequencerCrossfadeSounds", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Do cross-fading volume animation of two selected sound strips",
        bl_idname: "sequencer.crossfade_sounds", bl_label: "Crossfade Sounds", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Do cross-fading volume animation of two selected sound strips"), ("bl_idname", "'sequencer.crossfade_sounds'"), ("bl_label", "'Crossfade Sounds'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "not sequencer_scene")], assignments: &[("sequencer_scene", "context.sequencer_scene"), ("strip", "context.active_strip")],
            returns: &["False", "strip and strip.type == 'SOUND'"], raises: &[], control_flow: &["if not sequencer_scene"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, 'Select 2 sound strips')", "strip1.keyframe_insert('volume', frame=strip2.left_handle)", "strip1.keyframe_insert('volume', frame=strip1.right_handle)", "strip2.keyframe_insert('volume', frame=strip1.right_handle)", "strip2.keyframe_insert('volume', frame=strip2.left_handle)", "self.report({'ERROR'}, \"The selected strips don't overlap\")"],
            layout: &[],
            checks: &[("if", "strip.select and strip.type == 'SOUND'"), ("if", "strip1 is None"), ("if", "strip2 is None"), ("if", "strip2 is None"), ("if", "strip1.left_handle > strip2.left_handle"), ("if", "strip1.right_handle > strip2.left_handle")], assignments: &[("scene", "context.sequencer_scene"), ("strip1", "None"), ("strip2", "None"), ("for strip", "scene.sequence_editor.strips"), ("strip1", "strip"), ("strip2", "strip"), ("strip2", "None"), ("(strip1, strip2)", "(strip2, strip1)"), ("strip1.volume", "0"), ("strip2.volume", "0")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}", "{'CANCELLED'}"], raises: &[], control_flow: &["for strip in scene.sequence_editor.strips", "if strip.select and strip.type == 'SOUND'", "if strip1 is None", "if strip2 is None", "break", "if strip2 is None", "if strip1.left_handle > strip2.left_handle", "if strip1.right_handle > strip2.left_handle"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SequencerSplitMulticam", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Split multicam strip and select camera",
        bl_idname: "sequencer.split_multicam", bl_label: "Split Multicam", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Split multicam strip and select camera"), ("bl_idname", "'sequencer.split_multicam'"), ("bl_label", "'Split Multicam'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("camera: IntProperty(name='Camera', min=1, max=32, soft_min=1, soft_max=32, default=1)", "")],
        properties: &[
            PropertyDef { name: "camera", kind: "IntProperty", args: &[("name", "'Camera'"), ("min", "1"), ("max", "32"), ("soft_min", "1"), ("soft_max", "32"), ("default", "1")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "not sequencer_scene")], assignments: &[("sequencer_scene", "context.sequencer_scene"), ("strip", "context.active_strip")],
            returns: &["False", "strip and strip.type == 'MULTICAM'"], raises: &[], control_flow: &["if not sequencer_scene"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["strip.split(frame=cfra, split_method='SOFT')"],
            layout: &[],
            checks: &[("if", "strip.multicam_source == camera or camera >= strip.channel"), ("if", "right_strip")], assignments: &[("scene", "context.sequencer_scene"), ("camera", "self.camera"), ("strip", "context.active_strip"), ("cfra", "scene.frame_current"), ("right_strip", "strip.split(frame=cfra, split_method='SOFT')"), ("strip.select", "False"), ("right_strip.select", "True"), ("scene.sequence_editor.active_strip", "right_strip"), ("context.active_strip.multicam_source", "camera")],
            returns: &["{'FINISHED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if strip.multicam_source == camera or camera >= strip.channel", "if right_strip"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SequencerDeinterlaceSelectedMovies", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Deinterlace all selected movie sources",
        bl_idname: "sequencer.deinterlace_selected_movies", bl_label: "Deinterlace Movies", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Deinterlace all selected movie sources"), ("bl_idname", "'sequencer.deinterlace_selected_movies'"), ("bl_label", "'Deinterlace Movies'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("scene", "context.sequencer_scene")],
            returns: &["scene and scene.sequence_editor"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "strip.select and strip.type == 'MOVIE'")], assignments: &[("scene", "context.sequencer_scene"), ("for strip", "scene.sequence_editor.strips"), ("strip.use_deinterlace", "True")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for strip in scene.sequence_editor.strips", "if strip.select and strip.type == 'MOVIE'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SequencerFadesClear", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Removes fade animation from selected strips",
        bl_idname: "sequencer.fades_clear", bl_label: "Clear Fades", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Removes fade animation from selected strips"), ("bl_idname", "'sequencer.fades_clear'"), ("bl_label", "'Clear Fades'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "not scene or not scene.sequence_editor")], assignments: &[("scene", "context.sequencer_scene")],
            returns: &["False", "True"], raises: &[], control_flow: &["if not scene or not scene.sequence_editor"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["anim_utils.action_get_channelbag_for_slot(animation_data.action, animation_data.action_slot)", "curve.data_path.startswith('sequence_editor.strips')", "self.report({'ERROR'}, 'No strips selected')", "_animated_properties_get(strip)", "strip.path_from_id()", "fcurve_map.get(data_path)", "fcurves.remove(curve)", "setattr(strip, animated_property, 1.0)", "strip.invalidate_cache('COMPOSITE')"],
            layout: &[],
            checks: &[("comprehension-if", "curve.data_path.startswith('sequence_editor.strips')"), ("if", "animation_data is None"), ("if", "channelbag is None"), ("if", "not strips"), ("if", "curve")], assignments: &[("for curve", "fcurves"), ("scene", "context.sequencer_scene"), ("animation_data", "scene.animation_data"), ("channelbag", "anim_utils.action_get_channelbag_for_slot(animation_data.action, animation_data.action_slot)"), ("fcurves", "channelbag.fcurves"), ("fcurve_map", "{curve.data_path: curve for curve in fcurves if curve.data_path.startswith('sequence_editor.strips')}"), ("strips", "context.selected_strips"), ("for strip", "strips"), ("for animated_property", "_animated_properties_get(strip)"), ("data_path", "strip.path_from_id() + '.' + animated_property"), ("curve", "fcurve_map.get(data_path)")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if animation_data is None", "if channelbag is None", "if not strips", "for strip in strips", "for animated_property in _animated_properties_get(strip)", "if curve"],
            other_statements: &["from bpy_extras import anim_utils"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SequencerFadesAdd", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Adds or updates a fade animation for either visual or audio strips",
        bl_idname: "sequencer.fades_add", bl_label: "Add Fades", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Adds or updates a fade animation for either visual or audio strips"), ("bl_idname", "'sequencer.fades_add'"), ("bl_label", "'Add Fades'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("duration_seconds: FloatProperty(name='Fade Duration', description='Duration of the fade in seconds', default=1.0, min=0.01)", ""), ("type: EnumProperty(items=(('IN_OUT', 'Fade In and Out', 'Fade selected strips in and out'), ('IN', 'Fade In', 'Fade in selected strips'), ('OUT', 'Fade Out', 'Fade out selected strips'), ('CURSOR_FROM', 'From Current Frame', 'Fade from the time cursor to the end of overlapping strips'), ('CURSOR_TO', 'To Current Frame', 'Fade from the start of strips under the time cursor to the current frame')), name='Fade Type', description='Fade in, out, both in and out, to, or from the current frame. Default is both in and out', default='IN_OUT')", "")],
        properties: &[
            PropertyDef { name: "duration_seconds", kind: "FloatProperty", args: &[("name", "'Fade Duration'"), ("description", "'Duration of the fade in seconds'"), ("default", "1.0"), ("min", "0.01")] },
            PropertyDef { name: "type", kind: "EnumProperty", args: &[("items", "(('IN_OUT', 'Fade In and Out', 'Fade selected strips in and out'), ('IN', 'Fade In', 'Fade in selected strips'), ('OUT', 'Fade Out', 'Fade out selected strips'), ('CURSOR_FROM', 'From Current Frame', 'Fade from the time cursor to the end of overlapping strips'), ('CURSOR_TO', 'To Current Frame', 'Fade from the start of strips under the time cursor to the current frame'))"), ("name", "'Fade Type'"), ("description", "'Fade in, out, both in and out, to, or from the current frame. Default is both in and out'"), ("default", "'IN_OUT'")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "not scene or not scene.sequence_editor")], assignments: &[("scene", "context.sequencer_scene")],
            returns: &["False", "True"], raises: &[], control_flow: &["if not scene or not scene.sequence_editor"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["scene.animation_data_create()", "bpy.data.actions.new(scene.name + 'Action')", "self.report({'ERROR'}, 'No strips selected')", "self.report({'ERROR'}, 'Current frame not within strip framerange')", "min(strips, key=lambda strip: strip.duration)", "floor(max_duration / 2.0)", "self.calculate_fade_duration(context, strip)", "min(duration, max_duration)", "self.is_long_enough(strip, duration)", "_animated_properties_get(strip)", "self.fade_find_or_create_fcurve(context, strip, animated_property)", "self.calculate_fades(strip, fade_fcurve, animated_property, duration)", "self.fade_animation_clear(fade_fcurve, fades)", "self.fade_animation_create(fade_fcurve, fades)", "faded_strips.append(strip)", "strip.invalidate_cache('COMPOSITE')", "len(faded_strips)", "self.report({'INFO'}, rpt_('Added fade animation to {:d} {:s}').format(len(faded_strips), strip_string))", "rpt_('Added fade animation to {:d} {:s}').format(len(faded_strips), strip_string)", "rpt_('Added fade animation to {:d} {:s}')", "len(faded_strips)"],
            layout: &[],
            checks: &[("comprehension-if", "strip.left_handle < scene.frame_current < strip.right_handle"), ("if", "not scene.animation_data"), ("if", "not scene.animation_data.action"), ("if", "not strips"), ("if", "self.type in {'CURSOR_TO', 'CURSOR_FROM'}"), ("if", "not strips"), ("ifexp", "self.type == 'IN_OUT'"), ("if", "not self.is_long_enough(strip, duration)"), ("ifexp", "len(faded_strips) == 1")], assignments: &[("for strip", "strips"), ("scene", "context.sequencer_scene"), ("action", "bpy.data.actions.new(scene.name + 'Action')"), ("scene.animation_data.action", "action"), ("strips", "context.selected_strips"), ("strips", "[strip for strip in strips if strip.left_handle < scene.frame_current < strip.right_handle]"), ("max_duration", "min(strips, key=lambda strip: strip.duration).duration"), ("max_duration", "floor(max_duration / 2.0) if self.type == 'IN_OUT' else max_duration"), ("faded_strips", "[]"), ("for strip", "strips"), ("duration", "self.calculate_fade_duration(context, strip)"), ("duration", "min(duration, max_duration)"), ("for animated_property", "_animated_properties_get(strip)"), ("fade_fcurve", "self.fade_find_or_create_fcurve(context, strip, animated_property)"), ("fades", "self.calculate_fades(strip, fade_fcurve, animated_property, duration)"), ("strip_string", "'strip' if len(faded_strips) == 1 else 'strips'")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not scene.animation_data", "if not scene.animation_data.action", "if not strips", "if self.type in {'CURSOR_TO', 'CURSOR_FROM'}", "if not strips", "for strip in strips", "if not self.is_long_enough(strip, duration)", "continue", "for animated_property in _animated_properties_get(strip)"],
            other_statements: &["from math import floor"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "calculate_fade_duration", args: &["self", "context", "strip"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["abs(frame_current - strip.left_handle)", "abs(strip.right_handle - frame_current)", "calculate_duration_frames(scene, self.duration_seconds)", "max(1, duration)"],
            layout: &[],
            checks: &[("if", "self.type == 'CURSOR_TO'"), ("if", "self.type == 'CURSOR_FROM'")], assignments: &[("scene", "context.sequencer_scene"), ("frame_current", "scene.frame_current"), ("duration", "0.0"), ("duration", "abs(frame_current - strip.left_handle)"), ("duration", "abs(strip.right_handle - frame_current)"), ("duration", "calculate_duration_frames(scene, self.duration_seconds)")],
            returns: &["max(1, duration)"], raises: &[], control_flow: &["if self.type == 'CURSOR_TO'", "if self.type == 'CURSOR_FROM'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "is_long_enough", args: &["self", "strip", "duration=0.0"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("ifexp", "self.type == 'IN_OUT'")], assignments: &[("minimum_duration", "duration * 2 if self.type == 'IN_OUT' else duration")],
            returns: &["strip.duration >= minimum_duration"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "calculate_fades", args: &["self", "strip", "fade_fcurve", "animated_property", "duration"], decorators: &[],
            doc: "Returns a list of Fade objects", return_annotation: "",
            calls: &["Fade(strip, fade_fcurve, 'IN', animated_property, duration)", "fades.append(fade)", "Fade(strip, fade_fcurve, 'OUT', animated_property, duration)", "fades.append(fade)"],
            layout: &[],
            checks: &[("if", "self.type in {'IN', 'IN_OUT', 'CURSOR_TO'}"), ("if", "self.type in {'OUT', 'IN_OUT', 'CURSOR_FROM'}")], assignments: &[("fades", "[]"), ("fade", "Fade(strip, fade_fcurve, 'IN', animated_property, duration)"), ("fade", "Fade(strip, fade_fcurve, 'OUT', animated_property, duration)")],
            returns: &["fades"], raises: &[], control_flow: &["if self.type in {'IN', 'IN_OUT', 'CURSOR_TO'}", "if self.type in {'OUT', 'IN_OUT', 'CURSOR_FROM'}"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "fade_find_or_create_fcurve", args: &["self", "context", "strip", "animated_property"], decorators: &[],
            doc: "Iterates over all the fcurves until it finds an fcurve with a data path\nthat corresponds to the strip.\nReturns the matching FCurve or creates a new one if the function can't find a match.", return_annotation: "",
            calls: &["strip.path_from_id(animated_property)", "action.fcurve_ensure_for_datablock(scene, searched_data_path)"],
            layout: &[],
            checks: &[], assignments: &[("scene", "context.sequencer_scene"), ("action", "scene.animation_data.action"), ("searched_data_path", "strip.path_from_id(animated_property)")],
            returns: &["action.fcurve_ensure_for_datablock(scene, searched_data_path)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "fade_animation_clear", args: &["self", "fade_fcurve", "fades"], decorators: &[],
            doc: "Removes existing keyframes in the fades' time range, in fast mode, without\nupdating the fcurve", return_annotation: "",
            calls: &["keyframe_points.remove(keyframe, fast=True)", "fade_fcurve.update()"],
            layout: &[],
            checks: &[("if", "fade.start.x < keyframe.co[0] <= fade.end.x")], assignments: &[("keyframe_points", "fade_fcurve.keyframe_points"), ("for fade", "fades"), ("for keyframe", "keyframe_points")],
            returns: &[], raises: &[], control_flow: &["for fade in fades", "for keyframe in keyframe_points", "try", "if fade.start.x < keyframe.co[0] <= fade.end.x", "except Exception", "pass"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "fade_animation_create", args: &["self", "fade_fcurve", "fades"], decorators: &[],
            doc: "Inserts keyframes in the fade_fcurve in fast mode using the Fade objects.\nUpdates the fcurve after having inserted all keyframes to finish the animation.", return_annotation: "",
            calls: &["keyframe_points.insert(frame=point.x, value=point.y, options={'FAST'})", "fade_fcurve.update()"],
            layout: &[],
            checks: &[], assignments: &[("keyframe_points", "fade_fcurve.keyframe_points"), ("for fade", "fades"), ("for point", "(fade.start, fade.end)"), ("keyframe_points[-1].co", "keyframe_points[-1].co")],
            returns: &[], raises: &[], control_flow: &["for fade in fades", "for point in (fade.start, fade.end)"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "Fade", bases: &[], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__slots__", "('type', 'animated_property', 'duration', 'max_value', 'start', 'end')")],
        properties: &[],
        methods: &[
        MethodDef { name: "__init__", args: &["self", "strip", "fade_fcurve", "ty", "animated_property", "duration"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.calculate_max_value(strip, fade_fcurve)", "Vector((strip.left_handle, 0.0))", "Vector((strip.left_handle + self.duration, self.max_value))", "Vector((strip.right_handle - self.duration, self.max_value))", "Vector((strip.right_handle, 0.0))"],
            layout: &[],
            checks: &[("if", "ty == 'IN'"), ("if", "ty == 'OUT'")], assignments: &[("self.type", "ty"), ("self.animated_property", "animated_property"), ("self.duration", "duration"), ("self.max_value", "self.calculate_max_value(strip, fade_fcurve)"), ("self.start", "Vector((strip.left_handle, 0.0))"), ("self.end", "Vector((strip.left_handle + self.duration, self.max_value))"), ("self.start", "Vector((strip.right_handle - self.duration, self.max_value))"), ("self.end", "Vector((strip.right_handle, 0.0))")],
            returns: &[], raises: &[], control_flow: &["if ty == 'IN'", "if ty == 'OUT'"],
            other_statements: &["from mathutils import Vector"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "calculate_max_value", args: &["self", "strip", "fade_fcurve"], decorators: &[],
            doc: "Returns the maximum Y coordinate the fade animation should use for a given strip\nUses either the strip's value for the animated property, or the next keyframe after the fade", return_annotation: "",
            calls: &["getattr(strip, self.animated_property, 1.0)", "reversed(fade_fcurve.keyframe_points)", "next(keyframes)"],
            layout: &[],
            checks: &[("comprehension-if", "k.co[0] >= fade_end"), ("comprehension-if", "k.co[0] <= fade_start"), ("if", "not fade_fcurve.keyframe_points"), ("if", "self.type == 'IN'"), ("if", "self.type == 'OUT'"), ("ifexp", "max_value > 0.0")], assignments: &[("for k", "fade_fcurve.keyframe_points"), ("for k", "reversed(fade_fcurve.keyframe_points)"), ("max_value", "0.0"), ("max_value", "getattr(strip, self.animated_property, 1.0)"), ("fade_end", "strip.left_handle + self.duration"), ("keyframes", "(k for k in fade_fcurve.keyframe_points if k.co[0] >= fade_end)"), ("fade_start", "strip.right_handle - self.duration"), ("keyframes", "(k for k in reversed(fade_fcurve.keyframe_points) if k.co[0] <= fade_start)"), ("max_value", "next(keyframes).co[1]")],
            returns: &["max_value if max_value > 0.0 else 1.0"], raises: &[], control_flow: &["if not fade_fcurve.keyframe_points", "if self.type == 'IN'", "if self.type == 'OUT'", "try", "except StopIteration", "pass"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "__repr__", args: &["self"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["'Fade {!r}: {!r} to {!r}'.format(self.type, self.start, self.end)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["'Fade {!r}: {!r} to {!r}'.format(self.type, self.start, self.end)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SequencerFileHandlerBase", bases: &[], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
        MethodDef { name: "poll_drop", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.region is not None and context.region.type in {'WINDOW', 'PREVIEW'} and (context.area is not None) and (context.area.ui_type == 'SEQUENCE_EDITOR')"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SEQUENCER_FH_image_strip", bases: &["FileHandler", "SequencerFileHandlerBase"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "SEQUENCER_FH_image_strip", bl_label: "Image strip", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'SEQUENCER_FH_image_strip'"), ("bl_label", "'Image strip'"), ("bl_import_operator", "'SEQUENCER_OT_image_strip_add'"), ("bl_file_extensions", "';'.join(bpy.path.extensions_image)")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "SEQUENCER_FH_movie_strip", bases: &["FileHandler", "SequencerFileHandlerBase"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "SEQUENCER_FH_movie_strip", bl_label: "Movie strip", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'SEQUENCER_FH_movie_strip'"), ("bl_label", "'Movie strip'"), ("bl_import_operator", "'SEQUENCER_OT_movie_strip_add'"), ("bl_file_extensions", "';'.join(bpy.path.extensions_movie)")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "SEQUENCER_FH_sound_strip", bases: &["FileHandler", "SequencerFileHandlerBase"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "SEQUENCER_FH_sound_strip", bl_label: "Sound strip", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'SEQUENCER_FH_sound_strip'"), ("bl_label", "'Sound strip'"), ("bl_import_operator", "'SEQUENCER_OT_sound_strip_add'"), ("bl_file_extensions", "';'.join(bpy.path.extensions_audio)")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "SEQUENCER_FH_text_strip", bases: &["FileHandler", "SequencerFileHandlerBase"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "SEQUENCER_FH_text_strip", bl_label: "Text strip", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'SEQUENCER_FH_text_strip'"), ("bl_label", "'Text strip'"), ("bl_import_operator", "'SEQUENCER_OT_text_strip_add'"), ("bl_file_extensions", "'.txt'")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "_animated_properties_get", args: &["strip"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["hasattr(strip, 'volume')", "animated_properties.append('volume')", "hasattr(strip, 'blend_alpha')", "animated_properties.append('blend_alpha')"],
        layout: &[],
        checks: &[("if", "hasattr(strip, 'volume')"), ("if", "hasattr(strip, 'blend_alpha') and strip.type != 'SOUND'")], assignments: &[("animated_properties", "[]")],
        returns: &["animated_properties"], raises: &[], control_flow: &["if hasattr(strip, 'volume')", "if hasattr(strip, 'blend_alpha') and strip.type != 'SOUND'"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "calculate_duration_frames", args: &["scene", "duration_seconds"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["round(duration_seconds * scene.render.fps / scene.render.fps_base)"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["round(duration_seconds * scene.render.fps / scene.render.fps_base)"], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["SequencerCrossfadeSounds", "SequencerSplitMulticam", "SequencerDeinterlaceSelectedMovies", "SequencerFadesClear", "SequencerFadesAdd", "SEQUENCER_FH_image_strip", "SEQUENCER_FH_movie_strip", "SEQUENCER_FH_sound_strip", "SEQUENCER_FH_text_strip"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(SequencerCrossfadeSounds, SequencerSplitMulticam, SequencerDeinterlaceSelectedMovies, SequencerFadesClear, SequencerFadesAdd, SEQUENCER_FH_image_strip, SEQUENCER_FH_movie_strip, SEQUENCER_FH_sound_strip, SEQUENCER_FH_text_strip)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import FileHandler, Operator"), ("import", "from bpy.props import EnumProperty, FloatProperty, IntProperty"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_"), ("function", "_animated_properties_get"), ("class", "SequencerCrossfadeSounds"), ("class", "SequencerSplitMulticam"), ("class", "SequencerDeinterlaceSelectedMovies"), ("class", "SequencerFadesClear"), ("class", "SequencerFadesAdd"), ("class", "Fade"), ("function", "calculate_duration_frames"), ("class", "SequencerFileHandlerBase"), ("class", "SEQUENCER_FH_image_strip"), ("class", "SEQUENCER_FH_movie_strip"), ("class", "SEQUENCER_FH_sound_strip"), ("class", "SEQUENCER_FH_text_strip"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 11); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "SequencerCrossfadeSounds"); assert!(class_by_name("SequencerCrossfadeSounds").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "SEQUENCER_FH_text_strip"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("sequencer.crossfade_sounds").map(|c| c.name), Some("SequencerCrossfadeSounds")); assert_eq!(operator_idnames().len(), 9); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 3); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 22); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 9); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/sequencer.py"); assert_eq!(ORIGINAL_LINES, 442); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
