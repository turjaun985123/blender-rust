//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/freestyle.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/freestyle.py";
pub const ORIGINAL_LINES: u32 = 226;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.app.translations: pgettext_rpt as rpt_", "bpy.types: Operator", "bpy.props: BoolProperty, EnumProperty, StringProperty", "SCENE_OT_freestyle_fill_range_by_selection.execute: sys"];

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
        name: "SCENE_OT_freestyle_fill_range_by_selection", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Fill the Range Min/Max entries by the min/max distance between selected mesh objects and the source object (either a user-specified object or the active camera)",
        bl_idname: "scene.freestyle_fill_range_by_selection", bl_label: "Fill Range by Selection", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL"],
        attrs: &[("__doc__", "Fill the Range Min/Max entries by the min/max distance between selected mesh objects and the source object (either a user-specified object or the active camera)"), ("bl_idname", "'scene.freestyle_fill_range_by_selection'"), ("bl_label", "'Fill Range by Selection'"), ("bl_options", "{'INTERNAL'}"), ("type: EnumProperty(name='Type', description='Type of the modifier to work on', items=(('COLOR', 'Color', 'Color modifier type'), ('ALPHA', 'Alpha', 'Alpha modifier type'), ('THICKNESS', 'Thickness', 'Thickness modifier type')))", ""), ("name: StringProperty(name='Name', description='Name of the modifier to work on')", "")],
        properties: &[
            PropertyDef { name: "type", kind: "EnumProperty", args: &[("name", "'Type'"), ("description", "'Type of the modifier to work on'"), ("items", "(('COLOR', 'Color', 'Color modifier type'), ('ALPHA', 'Alpha', 'Alpha modifier type'), ('THICKNESS', 'Thickness', 'Thickness modifier type'))")] },
            PropertyDef { name: "name", kind: "StringProperty", args: &[("name", "'Name'"), ("description", "'Name of the modifier to work on'")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("view_layer", "context.view_layer")],
            returns: &["view_layer and view_layer.freestyle_settings.linesets.active"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, 'No active camera in the scene')", "ref.matrix_world.inverted()", "self.report({'ERROR'}, 'Target object not specified')", "self.report({'ERROR'}, rpt_('Unexpected modifier type: {:s}').format(m.type))", "rpt_('Unexpected modifier type: {:s}').format(m.type)", "rpt_('Unexpected modifier type: {:s}')", "bpy.ops.object.mode_set(mode='OBJECT')", "bpy.ops.object.mode_set(mode='EDIT')", "min(dist, min_dist)", "max(dist, max_dist)", "min(dist, min_dist)", "max(dist, max_dist)", "ob.select_get()", "min(dist, min_dist)", "max(dist, max_dist)", "min(dist, min_dist)", "max(dist, max_dist)"],
            layout: &[],
            checks: &[("comprehension-if", "v.select"), ("comprehension-if", "ob.select_get() and ob.type == 'MESH' and (ob.name != ref.name)"), ("if", "self.type == 'COLOR'"), ("if", "self.type == 'ALPHA'"), ("if", "m.type == 'DISTANCE_FROM_CAMERA'"), ("if", "ref is None"), ("if", "m.type == 'DISTANCE_FROM_OBJECT'"), ("if", "m.target is None"), ("if", "ob.type == 'MESH' and ob.mode == 'EDIT' and (ob.name != ref.name)"), ("if", "m.type == 'DISTANCE_FROM_CAMERA'"), ("if", "m.type == 'DISTANCE_FROM_OBJECT'"), ("if", "selection"), ("if", "m.type == 'DISTANCE_FROM_CAMERA'"), ("if", "m.type == 'DISTANCE_FROM_OBJECT'")], assignments: &[("for v", "ob.data.vertices"), ("for ob", "scene.objects"), ("scene", "context.scene"), ("view_layer", "context.view_layer"), ("lineset", "view_layer.freestyle_settings.linesets.active"), ("linestyle", "lineset.linestyle"), ("m", "linestyle.color_modifiers[self.name]"), ("m", "linestyle.alpha_modifiers[self.name]"), ("m", "linestyle.thickness_modifiers[self.name]"), ("ref", "scene.camera"), ("matrix_to_camera", "ref.matrix_world.inverted()"), ("ref", "m.target"), ("target_location", "ref.location"), ("ob", "context.active_object"), ("selected_verts", "[v for v in ob.data.vertices if v.select]"), ("min_dist", "sys.float_info.max"), ("max_dist", "-min_dist"), ("ob_to_cam", "matrix_to_camera @ ob.matrix_world"), ("for vert", "selected_verts"), ("dist", "(ob_to_cam @ vert.co).length"), ("min_dist", "min(dist, min_dist)"), ("max_dist", "max(dist, max_dist)"), ("for vert", "selected_verts"), ("dist", "(ob.matrix_world @ vert.co - target_location).length"), ("min_dist", "min(dist, min_dist)"), ("max_dist", "max(dist, max_dist)"), ("m.range_min", "min_dist"), ("m.range_max", "max_dist"), ("selection", "[ob for ob in scene.objects if ob.select_get() and ob.type == 'MESH' and (ob.name != ref.name)]"), ("min_dist", "sys.float_info.max"), ("max_dist", "-min_dist"), ("for ob", "selection"), ("ob_to_cam", "matrix_to_camera @ ob.matrix_world"), ("for vert", "ob.data.vertices"), ("dist", "(ob_to_cam @ vert.co).length"), ("min_dist", "min(dist, min_dist)"), ("max_dist", "max(dist, max_dist)"), ("for ob", "selection"), ("for vert", "ob.data.vertices"), ("dist", "(ob.matrix_world @ vert.co - target_location).length"), ("min_dist", "min(dist, min_dist)"), ("max_dist", "max(dist, max_dist)"), ("m.range_min", "min_dist"), ("m.range_max", "max_dist")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if self.type == 'COLOR'", "if self.type == 'ALPHA'", "if m.type == 'DISTANCE_FROM_CAMERA'", "if ref is None", "if m.type == 'DISTANCE_FROM_OBJECT'", "if m.target is None", "if ob.type == 'MESH' and ob.mode == 'EDIT' and (ob.name != ref.name)", "if m.type == 'DISTANCE_FROM_CAMERA'", "for vert in selected_verts", "if m.type == 'DISTANCE_FROM_OBJECT'", "for vert in selected_verts", "if selection", "if m.type == 'DISTANCE_FROM_CAMERA'", "for ob in selection", "for vert in ob.data.vertices", "if m.type == 'DISTANCE_FROM_OBJECT'", "for ob in selection", "for vert in ob.data.vertices"],
            other_statements: &["import sys"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_OT_freestyle_add_edge_marks_to_keying_set", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Add the data paths to the Freestyle Edge Mark property of selected edges to the active keying set",
        bl_idname: "scene.freestyle_add_edge_marks_to_keying_set", bl_label: "Add Edge Marks to Keying Set", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO"],
        attrs: &[("__doc__", "Add the data paths to the Freestyle Edge Mark property of selected edges to the active keying set"), ("bl_idname", "'scene.freestyle_add_edge_marks_to_keying_set'"), ("bl_label", "'Add Edge Marks to Keying Set'"), ("bl_options", "{'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.active_object")],
            returns: &["ob and ob.type == 'MESH'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["scene.keying_sets.new(idname='FreestyleEdgeMarkKeyingSet', name='Freestyle Edge Mark Keying Set')", "bpy.ops.object.mode_set(mode='OBJECT', toggle=False)", "enumerate(mesh.edges)", "'attributes[\"freestyle_edge\"].data[{:d}].value'.format(i)", "ks.paths.add(mesh, path, index=0)", "bpy.ops.object.mode_set(mode=ob_mode, toggle=False)"],
            layout: &[],
            checks: &[("if", "ks is None"), ("if", "not edge.hide and edge.select")], assignments: &[("scene", "context.scene"), ("ks", "scene.keying_sets.active"), ("ks", "scene.keying_sets.new(idname='FreestyleEdgeMarkKeyingSet', name='Freestyle Edge Mark Keying Set')"), ("ks.bl_description", "''"), ("ob", "context.active_object"), ("ob_mode", "ob.mode"), ("mesh", "ob.data"), ("for (i, edge)", "enumerate(mesh.edges)"), ("path", "'attributes[\"freestyle_edge\"].data[{:d}].value'.format(i)")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if ks is None", "for (i, edge) in enumerate(mesh.edges)", "if not edge.hide and edge.select"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_OT_freestyle_add_face_marks_to_keying_set", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Add the data paths to the Freestyle Face Mark property of selected polygons to the active keying set",
        bl_idname: "scene.freestyle_add_face_marks_to_keying_set", bl_label: "Add Face Marks to Keying Set", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO"],
        attrs: &[("__doc__", "Add the data paths to the Freestyle Face Mark property of selected polygons to the active keying set"), ("bl_idname", "'scene.freestyle_add_face_marks_to_keying_set'"), ("bl_label", "'Add Face Marks to Keying Set'"), ("bl_options", "{'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.active_object")],
            returns: &["ob and ob.type == 'MESH'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["scene.keying_sets.new(idname='FreestyleFaceMarkKeyingSet', name='Freestyle Face Mark Keying Set')", "bpy.ops.object.mode_set(mode='OBJECT', toggle=False)", "enumerate(mesh.polygons)", "'attributes[\"freestyle_face\"].data[{:d}].value'.format(i)", "ks.paths.add(mesh, path, index=0)", "bpy.ops.object.mode_set(mode=ob_mode, toggle=False)"],
            layout: &[],
            checks: &[("if", "ks is None"), ("if", "not polygon.hide and polygon.select")], assignments: &[("scene", "context.scene"), ("ks", "scene.keying_sets.active"), ("ks", "scene.keying_sets.new(idname='FreestyleFaceMarkKeyingSet', name='Freestyle Face Mark Keying Set')"), ("ks.bl_description", "''"), ("ob", "context.active_object"), ("ob_mode", "ob.mode"), ("mesh", "ob.data"), ("for (i, polygon)", "enumerate(mesh.polygons)"), ("path", "'attributes[\"freestyle_face\"].data[{:d}].value'.format(i)")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if ks is None", "for (i, polygon) in enumerate(mesh.polygons)", "if not polygon.hide and polygon.select"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SCENE_OT_freestyle_module_open", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Open a style module file",
        bl_idname: "scene.freestyle_module_open", bl_label: "Open Style Module File", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL"],
        attrs: &[("__doc__", "Open a style module file"), ("bl_idname", "'scene.freestyle_module_open'"), ("bl_label", "'Open Style Module File'"), ("bl_options", "{'INTERNAL'}"), ("filepath: StringProperty(subtype='FILE_PATH')", ""), ("make_internal: BoolProperty(name='Make internal', description='Make module file internal after loading', default=True)", "")],
        properties: &[
            PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'")] },
            PropertyDef { name: "make_internal", kind: "BoolProperty", args: &[("name", "'Make internal'"), ("description", "'Make module file internal after loading'"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("view_layer", "context.view_layer")],
            returns: &["view_layer and view_layer.freestyle_settings.mode == 'SCRIPT'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["wm.fileselect_add(self)"],
            layout: &[],
            checks: &[], assignments: &[("self.freestyle_module", "context.freestyle_module"), ("wm", "context.window_manager")],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.data.texts.load(self.filepath, internal=self.make_internal)"],
            layout: &[],
            checks: &[], assignments: &[("text", "bpy.data.texts.load(self.filepath, internal=self.make_internal)"), ("self.freestyle_module.script", "text")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[];
pub const REGISTERED_CLASSES: &[&str] = &["SCENE_OT_freestyle_add_edge_marks_to_keying_set", "SCENE_OT_freestyle_add_face_marks_to_keying_set", "SCENE_OT_freestyle_fill_range_by_selection", "SCENE_OT_freestyle_module_open"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(SCENE_OT_freestyle_add_edge_marks_to_keying_set, SCENE_OT_freestyle_add_face_marks_to_keying_set, SCENE_OT_freestyle_fill_range_by_selection, SCENE_OT_freestyle_module_open)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import BoolProperty, EnumProperty, StringProperty"), ("class", "SCENE_OT_freestyle_fill_range_by_selection"), ("class", "SCENE_OT_freestyle_add_edge_marks_to_keying_set"), ("class", "SCENE_OT_freestyle_add_face_marks_to_keying_set"), ("class", "SCENE_OT_freestyle_module_open"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 4); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "SCENE_OT_freestyle_fill_range_by_selection"); assert!(class_by_name("SCENE_OT_freestyle_fill_range_by_selection").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "SCENE_OT_freestyle_module_open"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("scene.freestyle_fill_range_by_selection").map(|c| c.name), Some("SCENE_OT_freestyle_fill_range_by_selection")); assert_eq!(operator_idnames().len(), 4); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 4); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 9); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 4); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/freestyle.py"); assert_eq!(ORIGINAL_LINES, 226); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
