//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/object_align.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/object_align.py";
pub const ORIGINAL_LINES: u32 = 407;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy.types: Operator", "mathutils: Vector", "bpy.props: BoolProperty, EnumProperty"];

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
        name: "AlignObjects", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Align objects",
        bl_idname: "object.align", bl_label: "Align Objects", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Align objects"), ("bl_idname", "'object.align'"), ("bl_label", "'Align Objects'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("bb_quality: BoolProperty(name='High Quality', description='Enables high quality but slow calculation of the bounding box for perfect results on complex shape meshes with rotation/scale', default=True)", ""), ("align_mode: EnumProperty(name='Align Mode', description='Side of object to use for alignment', items=(('OPT_1', 'Negative Sides', ''), ('OPT_2', 'Centers', ''), ('OPT_3', 'Positive Sides', '')), default='OPT_2')", ""), ("relative_to: EnumProperty(name='Relative To', description='Reference location to align to', items=(('OPT_1', 'Scene Origin', 'Use the scene origin as the position for the selected objects to align to'), ('OPT_2', '3D Cursor', 'Use the 3D cursor as the position for the selected objects to align to'), ('OPT_3', 'Selection', 'Use the selected objects as the position for the selected objects to align to'), ('OPT_4', 'Active', 'Use the active object as the position for the selected objects to align to')), default='OPT_4')", ""), ("align_axis: EnumProperty(name='Align', description='Align to axis', items=(('X', 'X', ''), ('Y', 'Y', ''), ('Z', 'Z', '')), options={'ENUM_FLAG'})", "")],
        properties: &[
            PropertyDef { name: "bb_quality", kind: "BoolProperty", args: &[("name", "'High Quality'"), ("description", "'Enables high quality but slow calculation of the bounding box for perfect results on complex shape meshes with rotation/scale'"), ("default", "True")] },
            PropertyDef { name: "align_mode", kind: "EnumProperty", args: &[("name", "'Align Mode'"), ("description", "'Side of object to use for alignment'"), ("items", "(('OPT_1', 'Negative Sides', ''), ('OPT_2', 'Centers', ''), ('OPT_3', 'Positive Sides', ''))"), ("default", "'OPT_2'")] },
            PropertyDef { name: "relative_to", kind: "EnumProperty", args: &[("name", "'Relative To'"), ("description", "'Reference location to align to'"), ("items", "(('OPT_1', 'Scene Origin', 'Use the scene origin as the position for the selected objects to align to'), ('OPT_2', '3D Cursor', 'Use the 3D cursor as the position for the selected objects to align to'), ('OPT_3', 'Selection', 'Use the selected objects as the position for the selected objects to align to'), ('OPT_4', 'Active', 'Use the active object as the position for the selected objects to align to'))"), ("default", "'OPT_4'")] },
            PropertyDef { name: "align_axis", kind: "EnumProperty", args: &[("name", "'Align'"), ("description", "'Align to axis'"), ("items", "(('X', 'X', ''), ('Y', 'Y', ''), ('Z', 'Z', ''))"), ("options", "{'ENUM_FLAG'}")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.mode == 'OBJECT'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["align_objects(context, 'X' in align_axis, 'Y' in align_axis, 'Z' in align_axis, self.align_mode, self.relative_to, self.bb_quality)", "self.report({'WARNING'}, 'No objects with bound-box selected')"],
            layout: &[],
            checks: &[("if", "not ret")], assignments: &[("align_axis", "self.align_axis"), ("ret", "align_objects(context, 'X' in align_axis, 'Y' in align_axis, 'Z' in align_axis, self.align_mode, self.relative_to, self.bb_quality)")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not ret"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "worldspace_bounds_from_object_bounds", args: &["bb_world"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["range(7)", "Vector((left, front, up))", "Vector((right, back, down))"],
        layout: &[],
        checks: &[("if", "val < left"), ("if", "val > right"), ("if", "val < front"), ("if", "val > back"), ("if", "val < down"), ("if", "val > up")], assignments: &[("(left, right, front, back, down, up)", "(bb_world[7][0], bb_world[7][0], bb_world[7][1], bb_world[7][1], bb_world[7][2], bb_world[7][2])"), ("for i", "range(7)"), ("val", "bb_world[i][0]"), ("left", "val"), ("right", "val"), ("val", "bb_world[i][1]"), ("front", "val"), ("back", "val"), ("val", "bb_world[i][2]"), ("down", "val"), ("up", "val")],
        returns: &["(Vector((left, front, up)), Vector((right, back, down)))"], raises: &[], control_flow: &["for i in range(7)", "if val < left", "if val > right", "if val < front", "if val > back", "if val < down", "if val > up"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "worldspace_bounds_from_object_data", args: &["depsgraph", "obj"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["obj.matrix_world.copy()", "obj.evaluated_get(depsgraph)", "ob_eval.to_mesh()", "Vector((0.0, 0.0, 0.0))", "ob_eval.to_mesh_clear()", "Vector((left, front, up))", "Vector((right, back, down))"],
        layout: &[],
        checks: &[("ifexp", "verts"), ("if", "val < left"), ("if", "val > right"), ("if", "val < front"), ("if", "val > back"), ("if", "val < down"), ("if", "val > up")], assignments: &[("matrix_world", "obj.matrix_world.copy()"), ("ob_eval", "obj.evaluated_get(depsgraph)"), ("me", "ob_eval.to_mesh()"), ("verts", "me.vertices"), ("val", "matrix_world @ (verts[-1].co if verts else Vector((0.0, 0.0, 0.0)))"), ("(left, right, front, back, down, up)", "(val[0], val[0], val[1], val[1], val[2], val[2])"), ("for v", "verts"), ("vco", "matrix_world @ v.co"), ("val", "vco[0]"), ("left", "val"), ("right", "val"), ("val", "vco[1]"), ("front", "val"), ("back", "val"), ("val", "vco[2]"), ("down", "val"), ("up", "val")],
        returns: &["(Vector((left, front, up)), Vector((right, back, down)))"], raises: &[], control_flow: &["for v in verts", "if val < left", "if val > right", "if val < front", "if val > back", "if val < down", "if val > up"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "align_objects", args: &["context", "align_x", "align_y", "align_z", "align_mode", "relative_to", "bb_quality"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["context.evaluated_depsgraph_get()", "context.view_layer.update()", "obj.matrix_world.copy()", "Vector(v)", "objects.append((obj, bb_world))", "worldspace_bounds_from_object_data(depsgraph, obj)", "worldspace_bounds_from_object_bounds(bb_world)", "obj.matrix_world.copy()", "Vector(v[:])", "worldspace_bounds_from_object_data(depsgraph, obj)", "worldspace_bounds_from_object_bounds(bb_world)"],
        layout: &[],
        checks: &[("if", "not objects"), ("if", "bb_quality and obj.type == 'MESH'"), ("if", "obj == context.active_object"), ("if", "flag_first"), ("if", "Left_Front_Up[0] < Left_Front_Up_SEL[0]"), ("if", "Left_Front_Up[1] < Left_Front_Up_SEL[1]"), ("if", "Left_Front_Up[2] > Left_Front_Up_SEL[2]"), ("if", "Right_Back_Down[0] > Right_Back_Down_SEL[0]"), ("if", "Right_Back_Down[1] > Right_Back_Down_SEL[1]"), ("if", "Right_Back_Down[2] < Right_Back_Down_SEL[2]"), ("if", "bb_quality and obj.type == 'MESH'"), ("if", "align_x"), ("if", "relative_to == 'OPT_4'"), ("if", "align_mode == 'OPT_1'"), ("if", "align_mode == 'OPT_3'"), ("if", "align_mode == 'OPT_1'"), ("if", "align_mode == 'OPT_3'"), ("if", "align_mode == 'OPT_2'"), ("if", "relative_to == 'OPT_1'"), ("if", "relative_to == 'OPT_2'"), ("if", "relative_to == 'OPT_3'"), ("if", "relative_to == 'OPT_4'"), ("if", "align_y"), ("if", "relative_to == 'OPT_4'"), ("if", "align_mode == 'OPT_1'"), ("if", "align_mode == 'OPT_3'"), ("if", "align_mode == 'OPT_1'"), ("if", "align_mode == 'OPT_3'"), ("if", "align_mode == 'OPT_2'"), ("if", "relative_to == 'OPT_1'"), ("if", "relative_to == 'OPT_2'"), ("if", "relative_to == 'OPT_3'"), ("if", "relative_to == 'OPT_4'"), ("if", "align_z"), ("if", "relative_to == 'OPT_4'"), ("if", "align_mode == 'OPT_1'"), ("if", "align_mode == 'OPT_3'"), ("if", "align_mode == 'OPT_1'"), ("if", "align_mode == 'OPT_3'"), ("if", "align_mode == 'OPT_2'"), ("if", "relative_to == 'OPT_1'"), ("if", "relative_to == 'OPT_2'"), ("if", "relative_to == 'OPT_3'"), ("if", "relative_to == 'OPT_4'")], assignments: &[("for v", "obj.bound_box"), ("for v", "obj.bound_box"), ("depsgraph", "context.evaluated_depsgraph_get()"), ("scene", "context.scene"), ("cursor", "scene.cursor.location"), ("Left_Front_Up_SEL", "[0.0, 0.0, 0.0]"), ("Right_Back_Down_SEL", "[0.0, 0.0, 0.0]"), ("flag_first", "True"), ("objects", "[]"), ("for obj", "context.selected_objects"), ("matrix_world", "obj.matrix_world.copy()"), ("bb_world", "[matrix_world @ Vector(v) for v in obj.bound_box]"), ("for (obj, bb_world)", "objects"), ("GBB", "worldspace_bounds_from_object_data(depsgraph, obj)"), ("GBB", "worldspace_bounds_from_object_bounds(bb_world)"), ("Left_Front_Up", "GBB[0]"), ("Right_Back_Down", "GBB[1]"), ("center_active_x", "(Left_Front_Up[0] + Right_Back_Down[0]) / 2.0"), ("center_active_y", "(Left_Front_Up[1] + Right_Back_Down[1]) / 2.0"), ("center_active_z", "(Left_Front_Up[2] + Right_Back_Down[2]) / 2.0"), ("size_active_x", "(Right_Back_Down[0] - Left_Front_Up[0]) / 2.0"), ("size_active_y", "(Right_Back_Down[1] - Left_Front_Up[1]) / 2.0"), ("size_active_z", "(Left_Front_Up[2] - Right_Back_Down[2]) / 2.0"), ("flag_first", "False"), ("Left_Front_Up_SEL[0]", "Left_Front_Up[0]"), ("Left_Front_Up_SEL[1]", "Left_Front_Up[1]"), ("Left_Front_Up_SEL[2]", "Left_Front_Up[2]"), ("Right_Back_Down_SEL[0]", "Right_Back_Down[0]"), ("Right_Back_Down_SEL[1]", "Right_Back_Down[1]"), ("Right_Back_Down_SEL[2]", "Right_Back_Down[2]"), ("Left_Front_Up_SEL[0]", "Left_Front_Up[0]"), ("Left_Front_Up_SEL[1]", "Left_Front_Up[1]"), ("Left_Front_Up_SEL[2]", "Left_Front_Up[2]"), ("Right_Back_Down_SEL[0]", "Right_Back_Down[0]"), ("Right_Back_Down_SEL[1]", "Right_Back_Down[1]"), ("Right_Back_Down_SEL[2]", "Right_Back_Down[2]"), ("center_sel_x", "(Left_Front_Up_SEL[0] + Right_Back_Down_SEL[0]) / 2.0"), ("center_sel_y", "(Left_Front_Up_SEL[1] + Right_Back_Down_SEL[1]) / 2.0"), ("center_sel_z", "(Left_Front_Up_SEL[2] + Right_Back_Down_SEL[2]) / 2.0"), ("for (obj, bb_world)", "objects"), ("matrix_world", "obj.matrix_world.copy()"), ("bb_world", "[matrix_world @ Vector(v[:]) for v in obj.bound_box]"), ("GBB", "worldspace_bounds_from_object_data(depsgraph, obj)"), ("GBB", "worldspace_bounds_from_object_bounds(bb_world)"), ("Left_Front_Up", "GBB[0]"), ("Right_Back_Down", "GBB[1]"), ("center_x", "(Left_Front_Up[0] + Right_Back_Down[0]) / 2.0"), ("center_y", "(Left_Front_Up[1] + Right_Back_Down[1]) / 2.0"), ("center_z", "(Left_Front_Up[2] + Right_Back_Down[2]) / 2.0"), ("positive_x", "Right_Back_Down[0]"), ("positive_y", "Right_Back_Down[1]"), ("positive_z", "Left_Front_Up[2]"), ("negative_x", "Left_Front_Up[0]"), ("negative_y", "Left_Front_Up[1]"), ("negative_z", "Right_Back_Down[2]"), ("obj_loc", "obj.location"), ("obj_x", "obj_loc[0] - negative_x - size_active_x"), ("obj_x", "obj_loc[0] - positive_x + size_active_x"), ("obj_x", "obj_loc[0] - negative_x"), ("obj_x", "obj_loc[0] - positive_x"), ("obj_x", "obj_loc[0] - center_x"), ("loc_x", "obj_x"), ("loc_x", "obj_x + cursor[0]"), ("loc_x", "obj_x + center_sel_x"), ("loc_x", "obj_x + center_active_x"), ("obj.location[0]", "loc_x"), ("obj_y", "obj_loc[1] - negative_y - size_active_y"), ("obj_y", "obj_loc[1] - positive_y + size_active_y"), ("obj_y", "obj_loc[1] - negative_y"), ("obj_y", "obj_loc[1] - positive_y"), ("obj_y", "obj_loc[1] - center_y"), ("loc_y", "obj_y"), ("loc_y", "obj_y + cursor[1]"), ("loc_y", "obj_y + center_sel_y"), ("loc_y", "obj_y + center_active_y"), ("obj.location[1]", "loc_y"), ("obj_z", "obj_loc[2] - negative_z - size_active_z"), ("obj_z", "obj_loc[2] - positive_z + size_active_z"), ("obj_z", "obj_loc[2] - negative_z"), ("obj_z", "obj_loc[2] - positive_z"), ("obj_z", "obj_loc[2] - center_z"), ("loc_z", "obj_z"), ("loc_z", "obj_z + cursor[2]"), ("loc_z", "obj_z + center_sel_z"), ("loc_z", "obj_z + center_active_z"), ("obj.location[2]", "loc_z")],
        returns: &["False", "True"], raises: &[], control_flow: &["for obj in context.selected_objects", "if not objects", "for (obj, bb_world) in objects", "if bb_quality and obj.type == 'MESH'", "if obj == context.active_object", "if flag_first", "if Left_Front_Up[0] < Left_Front_Up_SEL[0]", "if Left_Front_Up[1] < Left_Front_Up_SEL[1]", "if Left_Front_Up[2] > Left_Front_Up_SEL[2]", "if Right_Back_Down[0] > Right_Back_Down_SEL[0]", "if Right_Back_Down[1] > Right_Back_Down_SEL[1]", "if Right_Back_Down[2] < Right_Back_Down_SEL[2]", "for (obj, bb_world) in objects", "if bb_quality and obj.type == 'MESH'", "if align_x", "if relative_to == 'OPT_4'", "if align_mode == 'OPT_1'", "if align_mode == 'OPT_3'", "if align_mode == 'OPT_1'", "if align_mode == 'OPT_3'", "if align_mode == 'OPT_2'", "if relative_to == 'OPT_1'", "if relative_to == 'OPT_2'", "if relative_to == 'OPT_3'", "if relative_to == 'OPT_4'", "if align_y", "if relative_to == 'OPT_4'", "if align_mode == 'OPT_1'", "if align_mode == 'OPT_3'", "if align_mode == 'OPT_1'", "if align_mode == 'OPT_3'", "if align_mode == 'OPT_2'", "if relative_to == 'OPT_1'", "if relative_to == 'OPT_2'", "if relative_to == 'OPT_3'", "if relative_to == 'OPT_4'", "if align_z", "if relative_to == 'OPT_4'", "if align_mode == 'OPT_1'", "if align_mode == 'OPT_3'", "if align_mode == 'OPT_1'", "if align_mode == 'OPT_3'", "if align_mode == 'OPT_2'", "if relative_to == 'OPT_1'", "if relative_to == 'OPT_2'", "if relative_to == 'OPT_3'", "if relative_to == 'OPT_4'"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["AlignObjects"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(AlignObjects,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "from bpy.types import Operator"), ("import", "from mathutils import Vector"), ("function", "worldspace_bounds_from_object_bounds"), ("function", "worldspace_bounds_from_object_data"), ("function", "align_objects"), ("import", "from bpy.props import BoolProperty, EnumProperty"), ("class", "AlignObjects"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 3); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "AlignObjects"); assert!(class_by_name("AlignObjects").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "AlignObjects"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("object.align").map(|c| c.name), Some("AlignObjects")); assert_eq!(operator_idnames().len(), 1); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 4); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 5); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/object_align.py"); assert_eq!(ORIGINAL_LINES, 407); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
