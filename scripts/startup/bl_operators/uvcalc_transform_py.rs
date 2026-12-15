//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/uvcalc_transform.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/uvcalc_transform.py";
pub const ORIGINAL_LINES: u32 = 551;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["math", "bpy.types: Operator", "mathutils: Matrix, Vector", "bpy.props: BoolProperty, EnumProperty, FloatProperty, FloatVectorProperty, IntProperty", "align_uv_rotation_bmesh: bpy_extras.bmesh_utils", "align_uv_rotation: bmesh", "get_random_transform: random: uniform", "get_random_transform: random: seed as random_seed", "randomize_uv_transform_bmesh: bpy_extras.bmesh_utils", "randomize_uv_transform: bmesh"];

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
    pub raises: &'static [&'static str],
    pub control_flow: &'static [&'static str],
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
        name: "AlignUVRotation", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "uv.align_rotation", bl_label: "Align Rotation", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Align the UV island's rotation"), ("bl_idname", "'uv.align_rotation'"), ("bl_label", "'Align Rotation'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("method", "EnumProperty(name='Method', description='Method to calculate rotation angle', items=(('AUTO', 'Auto', 'Align from all edges'), ('EDGE', 'Edge', 'Only selected edges'), ('GEOMETRY', 'Geometry', 'Align to Geometry axis')))"), ("axis", "EnumProperty(name='Axis', description='Axis to align to', items=(('X', 'X', 'X axis'), ('Y', 'Y', 'Y axis'), ('Z', 'Z', 'Z axis')))"), ("correct_aspect", "BoolProperty(name='Correct Aspect', description='Take image aspect ratio into account', default=False)")],
        properties: &[PropertyDef { name: "method", kind: "EnumProperty", args: &[("name", "'Method'"), ("description", "'Method to calculate rotation angle'"), ("items", "(('AUTO', 'Auto', 'Align from all edges'), ('EDGE', 'Edge', 'Only selected edges'), ('GEOMETRY', 'Geometry', 'Align to Geometry axis'))")] }, PropertyDef { name: "axis", kind: "EnumProperty", args: &[("name", "'Axis'"), ("description", "'Axis to align to'"), ("items", "(('X', 'X', 'X axis'), ('Y', 'Y', 'Y axis'), ('Z', 'Z', 'Z axis'))")] }, PropertyDef { name: "correct_aspect", kind: "BoolProperty", args: &[("name", "'Correct Aspect'"), ("description", "'Take image aspect ratio into account'"), ("default", "False")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["align_uv_rotation"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["align_uv_rotation(context, self.method, self.axis, self.correct_aspect)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'method')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'axis')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'correct_aspect')" },
            ],
            checks: &[("self.method", "Eq 'GEOMETRY'")], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq 'EDIT_MESH'")], assignments: &[],
            returns: &["context.mode == 'EDIT_MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "RandomizeUVTransform", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "uv.randomize_uv_transform", bl_label: "Randomize", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Randomize the UV island's location, rotation, and scale"), ("bl_idname", "'uv.randomize_uv_transform'"), ("bl_label", "'Randomize'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("random_seed", "IntProperty(name='Random Seed', description='Seed value for the random generator', min=0, max=10000, default=0)"), ("use_loc", "BoolProperty(name='Randomize Location', description='Randomize the location values', default=True)"), ("loc", "FloatVectorProperty(name='Location', description='Maximum distance the objects can spread over each axis', min=-100.0, max=100.0, size=2, subtype='TRANSLATION', default=(0.0, 0.0))"), ("use_rot", "BoolProperty(name='Randomize Rotation', description='Randomize the rotation value', default=True)"), ("rot", "FloatProperty(name='Rotation', description='Maximum rotation', min=-2.0 * math.pi, max=2.0 * math.pi, subtype='ANGLE', default=0.0)"), ("use_scale", "BoolProperty(name='Randomize Scale', description='Randomize the scale values', default=True)"), ("scale_even", "BoolProperty(name='Scale Even', description='Use the same scale value for both axes', default=False)"), ("scale", "FloatVectorProperty(name='Scale', description='Maximum scale randomization over each axis', min=-100.0, max=100.0, default=(1.0, 1.0), size=2)")],
        properties: &[PropertyDef { name: "random_seed", kind: "IntProperty", args: &[("name", "'Random Seed'"), ("description", "'Seed value for the random generator'"), ("min", "0"), ("max", "10000"), ("default", "0")] }, PropertyDef { name: "use_loc", kind: "BoolProperty", args: &[("name", "'Randomize Location'"), ("description", "'Randomize the location values'"), ("default", "True")] }, PropertyDef { name: "loc", kind: "FloatVectorProperty", args: &[("name", "'Location'"), ("description", "'Maximum distance the objects can spread over each axis'"), ("min", "-100.0"), ("max", "100.0"), ("size", "2"), ("subtype", "'TRANSLATION'"), ("default", "(0.0, 0.0)")] }, PropertyDef { name: "use_rot", kind: "BoolProperty", args: &[("name", "'Randomize Rotation'"), ("description", "'Randomize the rotation value'"), ("default", "True")] }, PropertyDef { name: "rot", kind: "FloatProperty", args: &[("name", "'Rotation'"), ("description", "'Maximum rotation'"), ("min", "-2.0 * math.pi"), ("max", "2.0 * math.pi"), ("subtype", "'ANGLE'"), ("default", "0.0")] }, PropertyDef { name: "use_scale", kind: "BoolProperty", args: &[("name", "'Randomize Scale'"), ("description", "'Randomize the scale values'"), ("default", "True")] }, PropertyDef { name: "scale_even", kind: "BoolProperty", args: &[("name", "'Scale Even'"), ("description", "'Use the same scale value for both axes'"), ("default", "False")] }, PropertyDef { name: "scale", kind: "FloatVectorProperty", args: &[("name", "'Scale'"), ("description", "'Maximum scale randomization over each axis'"), ("min", "-100.0"), ("max", "100.0"), ("default", "(1.0, 1.0)"), ("size", "2")] }],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq 'EDIT_MESH'")], assignments: &[],
            returns: &["context.mode == 'EDIT_MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["randomize_uv_transform"],
            layout: &[],
            checks: &[], assignments: &[("seed", "self.random_seed"), ("loc", "[0.0, 0.0] if not self.use_loc else self.loc"), ("rot", "0.0 if not self.use_rot else self.rot"), ("scale", "None if not self.use_scale else self.scale"), ("scale_even", "self.scale_even"), ("transform_params", "[seed, loc, rot, scale, scale_even]")],
            returns: &["randomize_uv_transform(context, transform_params)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "is_face_uv_selected_for_uv_select_sync_valid", args: &["face", "any_edge"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "face.hide"), ("if", "face.uv_select"), ("if", "any_edge"), ("if", "loop.uv_select_edge")], assignments: &[("for loop", "face.loops")],
        returns: &["False", "True", "True", "False"], raises: &[], control_flow: &["if", "if", "if", "for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "is_loop_edge_uv_selected_for_uv_select_sync_valid", args: &["loop"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "loop.face.hide"), ("if", "loop.uv_select_edge")], assignments: &[],
        returns: &["False", "True", "False"], raises: &[], control_flow: &["if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "is_face_uv_selected_for_uv_select_sync_invalid", args: &["face", "any_edge"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "face.hide"), ("if", "face.select"), ("if", "any_edge"), ("if", "loop.edge.select")], assignments: &[("for loop", "face.loops")],
        returns: &["False", "True", "True", "False"], raises: &[], control_flow: &["if", "if", "if", "for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "is_loop_edge_uv_selected_for_uv_select_sync_invalid", args: &["loop"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "loop.face.hide"), ("if", "loop.edge.select")], assignments: &[],
        returns: &["False", "True", "False"], raises: &[], control_flow: &["if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "is_face_uv_selected_for_uv_select_no_sync", args: &["face", "any_edge"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "face.hide"), ("if", "face.select"), ("if", "face.uv_select"), ("if", "any_edge"), ("if", "loop.uv_select_edge")], assignments: &[("for loop", "face.loops")],
        returns: &["False", "True", "True", "False"], raises: &[], control_flow: &["if", "if", "if", "if", "for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "is_loop_edge_uv_selected_for_uv_select_no_sync", args: &["loop"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "loop.face.hide"), ("if", "loop.face.select"), ("if", "loop.uv_select_edge")], assignments: &[],
        returns: &["False", "True", "False"], raises: &[], control_flow: &["if", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "is_face_uv_selected_fn_from_context", args: &["scene", "bm"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "scene.tool_settings.use_uv_select_sync"), ("if", "bm.uv_select_sync_valid")], assignments: &[],
        returns: &["is_face_uv_selected_for_uv_select_sync_valid", "is_face_uv_selected_for_uv_select_sync_invalid", "is_face_uv_selected_for_uv_select_no_sync"], raises: &[], control_flow: &["if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "is_loop_edge_uv_selected_fn_from_context", args: &["scene", "bm"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "scene.tool_settings.use_uv_select_sync"), ("if", "bm.uv_select_sync_valid")], assignments: &[],
        returns: &["is_loop_edge_uv_selected_for_uv_select_sync_valid", "is_loop_edge_uv_selected_for_uv_select_sync_invalid", "is_loop_edge_uv_selected_for_uv_select_no_sync"], raises: &[], control_flow: &["if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "is_island_uv_selected", args: &["island", "any_edge", "face_select_test_fn"], decorators: &[],
        calls: &["face_select_test_fn"],
        layout: &[],
        checks: &[("if", "face_select_test_fn(face, any_edge)")], assignments: &[("for face", "island")],
        returns: &["True", "False"], raises: &[], control_flow: &["for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "island_uv_bounds", args: &["island", "uv_layer"], decorators: &[],
        calls: &["min", "min", "max", "max"],
        layout: &[],
        checks: &[], assignments: &[("minmax", "[1e+30, 1e+30, -1e+30, -1e+30]"), ("for face", "island"), ("for loop", "face.loops"), ("(u, v)", "loop[uv_layer].uv"), ("minmax[0]", "min(minmax[0], u)"), ("minmax[1]", "min(minmax[1], v)"), ("minmax[2]", "max(minmax[2], u)"), ("minmax[3]", "max(minmax[3], v)")],
        returns: &["minmax"], raises: &[], control_flow: &["for", "for"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "island_uv_bounds_center", args: &["island", "uv_layer"], decorators: &[],
        calls: &["island_uv_bounds"],
        layout: &[],
        checks: &[], assignments: &[("minmax", "island_uv_bounds(island, uv_layer)")],
        returns: &["((minmax[0] + minmax[2]) / 2.0, (minmax[1] + minmax[3]) / 2.0)"], raises: &[], control_flow: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "find_rotation_auto", args: &["bm", "uv_layer", "faces", "aspect_y"], decorators: &[],
        calls: &["math.atan2", "math.cos", "math.sin", "math.atan2"],
        layout: &[],
        checks: &[], assignments: &[("del", "bm"), ("sum_u", "0.0"), ("sum_v", "0.0"), ("for face", "faces"), ("prev_uv", "face.loops[-1][uv_layer].uv"), ("for loop", "face.loops"), ("uv", "loop[uv_layer].uv"), ("du", "uv[0] - prev_uv[0]"), ("dv", "uv[1] - prev_uv[1]"), ("edge_angle", "math.atan2(dv, du * aspect_y)"), ("edge_angle Mult", "4.0"), ("sum_u Add", "math.cos(edge_angle)"), ("sum_v Add", "math.sin(edge_angle)"), ("prev_uv", "uv")],
        returns: &["-math.atan2(sum_v, sum_u) / 4.0"], raises: &[], control_flow: &["for", "for"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "find_rotation_edge", args: &["bm", "uv_layer", "faces", "aspect_y", "loop_edge_select_test_fn"], decorators: &[],
        calls: &["loop_edge_select_test_fn", "math.atan2", "math.cos", "math.sin", "loop_edge_select_test_fn", "math.atan2"],
        layout: &[],
        checks: &[("if", "prev_select")], assignments: &[("del", "bm"), ("sum_u", "0.0"), ("sum_v", "0.0"), ("for face", "faces"), ("prev_uv", "face.loops[-1][uv_layer].uv"), ("prev_select", "loop_edge_select_test_fn(face.loops[-1])"), ("for loop", "face.loops"), ("uv", "loop[uv_layer].uv"), ("du", "uv[0] - prev_uv[0]"), ("dv", "uv[1] - prev_uv[1]"), ("edge_angle", "math.atan2(dv, du * aspect_y)"), ("edge_angle Mult", "2.0"), ("sum_u Add", "math.cos(edge_angle)"), ("sum_v Add", "math.sin(edge_angle)"), ("prev_uv", "uv"), ("prev_select", "loop_edge_select_test_fn(loop)"), ("(sum_u, sum_v)", "(-sum_u, -sum_v)")],
        returns: &["-math.atan2(sum_v, sum_u) / 2.0"], raises: &[], control_flow: &["for", "for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "find_rotation_geometry", args: &["bm", "uv_layer", "faces", "axis", "aspect_y"], decorators: &[],
        calls: &["Vector", "Vector", "range", "len", "Matrix", "mat.invert_safe", "delta_co0.cross", "math.atan2"],
        layout: &[],
        checks: &[("axis", "Eq 'X'"), ("axis", "Eq 'Y'"), ("axis", "Eq 'Z'")], assignments: &[("del", "bm"), ("sum_u_co", "Vector((0.0, 0.0, 0.0))"), ("sum_v_co", "Vector((0.0, 0.0, 0.0))"), ("for face", "faces"), ("for fan", "range(2, len(face.loops))"), ("delta_uv0", "face.loops[fan - 1][uv_layer].uv - face.loops[0][uv_layer].uv"), ("delta_uv1", "face.loops[fan][uv_layer].uv - face.loops[0][uv_layer].uv"), ("delta_uv0[0] Mult", "aspect_y"), ("delta_uv1[0] Mult", "aspect_y"), ("mat", "Matrix((delta_uv0, delta_uv1))"), ("delta_co0", "face.loops[fan - 1].vert.co - face.loops[0].vert.co"), ("delta_co1", "face.loops[fan].vert.co - face.loops[0].vert.co"), ("w", "delta_co0.cross(delta_co1).length"), ("sum_u_co Add", "(delta_co0 * mat[0][0] + delta_co1 * mat[0][1]) * w"), ("sum_v_co Add", "(delta_co0 * mat[1][0] + delta_co1 * mat[1][1]) * w"), ("axis_index", "0"), ("axis_index", "1"), ("axis_index", "2")],
        returns: &["math.atan2(sum_u_co[axis_index], sum_v_co[axis_index])"], raises: &[], control_flow: &["for", "for", "if", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "align_uv_rotation_island", args: &["bm", "uv_layer", "faces", "method", "axis", "aspect_y", "loop_edge_select_test_fn"], decorators: &[],
        calls: &["find_rotation_auto", "find_rotation_edge", "find_rotation_geometry", "island_uv_bounds_center", "math.cos", "math.sin"],
        layout: &[],
        checks: &[("method", "Eq 'AUTO'"), ("method", "Eq 'EDGE'"), ("method", "Eq 'GEOMETRY'"), ("angle", "Eq 0.0")], assignments: &[("angle", "0.0"), ("angle", "find_rotation_auto(bm, uv_layer, faces, aspect_y)"), ("angle", "find_rotation_edge(bm, uv_layer, faces, aspect_y, loop_edge_select_test_fn)"), ("angle", "find_rotation_geometry(bm, uv_layer, faces, axis, aspect_y)"), ("(mid_u, mid_v)", "island_uv_bounds_center(faces, uv_layer)"), ("cos_angle", "math.cos(angle)"), ("sin_angle", "math.sin(angle)"), ("delta_u", "mid_u - cos_angle * mid_u + sin_angle / aspect_y * mid_v"), ("delta_v", "mid_v - sin_angle * aspect_y * mid_u - cos_angle * mid_v"), ("for face", "faces"), ("for loop", "face.loops"), ("pre_uv", "loop[uv_layer].uv"), ("u", "cos_angle * pre_uv[0] - sin_angle / aspect_y * pre_uv[1] + delta_u"), ("v", "sin_angle * aspect_y * pre_uv[0] + cos_angle * pre_uv[1] + delta_v"), ("loop[uv_layer].uv", "(u, v)")],
        returns: &["False", "True"], raises: &[], control_flow: &["if", "if", "if", "if", "for", "for"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "align_uv_rotation_bmesh", args: &["bm", "method", "axis", "aspect_y", "loop_edge_select_test_fn", "face_select_test_fn"], decorators: &[],
        calls: &["bpy_extras.bmesh_utils.bmesh_linked_uv_islands", "is_island_uv_selected", "align_uv_rotation_island"],
        layout: &[],
        checks: &[("if", "not uv_layer"), ("if", "is_island_uv_selected(island, method == 'EDGE', face_select_test_fn)"), ("method", "Eq 'EDGE'"), ("if", "align_uv_rotation_island(bm, uv_layer, island, method, axis, aspect_y, loop_edge_select_test_fn)")], assignments: &[("uv_layer", "bm.loops.layers.uv.active"), ("islands", "bpy_extras.bmesh_utils.bmesh_linked_uv_islands(bm, uv_layer)"), ("changed", "False"), ("for island", "islands"), ("changed", "True")],
        returns: &["False", "changed"], raises: &[], control_flow: &["if", "for", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "get_aspect_y", args: &["context"], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[("if", "not area"), ("if", "not space_data"), ("if", "not space_data.image"), ("if", "image_height")], assignments: &[("area", "context.area"), ("space_data", "context.area.spaces.active"), ("image_width", "space_data.image.size[0]"), ("image_height", "space_data.image.size[1]")],
        returns: &["1.0", "1.0", "1.0", "image_width / image_height", "1.0"], raises: &[], control_flow: &["if", "if", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "align_uv_rotation", args: &["context", "method", "axis", "correct_aspect"], decorators: &[],
        calls: &["get_aspect_y", "bmesh.from_edit_mesh", "is_loop_edge_uv_selected_fn_from_context", "is_face_uv_selected_fn_from_context", "align_uv_rotation_bmesh", "bmesh.update_edit_mesh"],
        layout: &[],
        checks: &[("if", "correct_aspect"), ("if", "not bm.loops.layers.uv"), ("if", "align_uv_rotation_bmesh(bm, method, axis, aspect_y, loop_edge_select_test_fn, face_select_test_fn)")], assignments: &[("scene", "context.scene"), ("aspect_y", "1.0"), ("aspect_y", "get_aspect_y(context)"), ("ob_list", "context.objects_in_mode_unique_data"), ("for ob", "ob_list"), ("bm", "bmesh.from_edit_mesh(ob.data)"), ("loop_edge_select_test_fn", "is_loop_edge_uv_selected_fn_from_context(scene, bm)"), ("face_select_test_fn", "is_face_uv_selected_fn_from_context(scene, bm)")],
        returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if", "for", "if", "continue", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "get_random_transform", args: &["transform_params", "entropy"], decorators: &[],
        calls: &["random_seed", "uniform", "uniform", "uniform", "uniform", "uniform", "math.cos", "math.sin", "math.sin", "math.cos"],
        layout: &[],
        checks: &[("if", "loc"), ("if", "rot"), ("if", "scale"), ("if", "scale_even")], assignments: &[("(seed, loc, rot, scale, scale_even)", "transform_params"), ("offset_u", "uniform(0.0, 1.0)"), ("offset_v", "uniform(0.0, 1.0)"), ("angle", "uniform(0.0, 1.0)"), ("scale_u", "uniform(0.0, 1.0)"), ("scale_v", "uniform(0.0, 1.0)"), ("offset_u Mult", "loc[0]"), ("offset_v Mult", "loc[1]"), ("offset_u", "0.0"), ("offset_v", "0.0"), ("angle Mult", "rot"), ("angle", "0.0"), ("scale_u", "scale_u * (2.0 * scale[0] - 2.0) + 2.0 - scale[0]"), ("scale_v", "scale_v * (2.0 * scale[1] - 2.0) + 2.0 - scale[1]"), ("scale_u", "1.0"), ("scale_v", "1.0"), ("scale_v", "scale_u")],
        returns: &["[[scale_u * math.cos(angle), -scale_v * math.sin(angle), offset_u], [scale_u * math.sin(angle), scale_v * math.cos(angle), offset_v]]"], raises: &[], control_flow: &["if", "if", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "randomize_uv_transform_island", args: &["uv_layer", "faces", "transform_params"], decorators: &[],
        calls: &["min", "get_random_transform", "island_uv_bounds_center"],
        layout: &[],
        checks: &[], assignments: &[("entropy", "min((f.index for f in faces))"), ("transform", "get_random_transform(transform_params, entropy)"), ("(mid_u, mid_v)", "island_uv_bounds_center(faces, uv_layer)"), ("del_u", "transform[0][2] + mid_u - transform[0][0] * mid_u - transform[0][1] * mid_v"), ("del_v", "transform[1][2] + mid_v - transform[1][0] * mid_u - transform[1][1] * mid_v"), ("for face", "faces"), ("for loop", "face.loops"), ("pre_uv", "loop[uv_layer].uv"), ("u", "transform[0][0] * pre_uv[0] + transform[0][1] * pre_uv[1] + del_u"), ("v", "transform[1][0] * pre_uv[0] + transform[1][1] * pre_uv[1] + del_v"), ("loop[uv_layer].uv", "(u, v)")],
        returns: &[], raises: &[], control_flow: &["for", "for"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "randomize_uv_transform_bmesh", args: &["bm", "transform_params", "face_select_test_fn"], decorators: &[],
        calls: &["bm.loops.layers.uv.verify", "bpy_extras.bmesh_utils.bmesh_linked_uv_islands", "is_island_uv_selected", "randomize_uv_transform_island"],
        layout: &[],
        checks: &[("if", "is_island_uv_selected(island, False, face_select_test_fn)")], assignments: &[("uv_layer", "bm.loops.layers.uv.verify()"), ("islands", "bpy_extras.bmesh_utils.bmesh_linked_uv_islands(bm, uv_layer)"), ("for island", "islands")],
        returns: &[], raises: &[], control_flow: &["for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "randomize_uv_transform", args: &["context", "transform_params"], decorators: &[],
        calls: &["bmesh.from_edit_mesh", "bm.faces.index_update", "is_face_uv_selected_fn_from_context", "randomize_uv_transform_bmesh", "bmesh.update_edit_mesh"],
        layout: &[],
        checks: &[("if", "not bm.loops.layers.uv")], assignments: &[("scene", "context.scene"), ("ob_list", "context.objects_in_mode_unique_data"), ("for ob", "ob_list"), ("bm", "bmesh.from_edit_mesh(ob.data)"), ("face_select_test_fn", "is_face_uv_selected_fn_from_context(scene, bm)"), ("for ob", "ob_list")],
        returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for", "if", "continue", "for"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["AlignUVRotation", "RandomizeUVTransform"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("__all__", "('classes', 'is_face_uv_selected_fn_from_context')"), ("classes", "(AlignUVRotation, RandomizeUVTransform)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("assign", "__all__"), ("import", "import math"), ("import", "from bpy.types import Operator"), ("import", "from mathutils import Matrix, Vector"), ("import", "from bpy.props import BoolProperty, EnumProperty, FloatProperty, FloatVectorProperty, IntProperty"), ("function", "is_face_uv_selected_for_uv_select_sync_valid"), ("function", "is_loop_edge_uv_selected_for_uv_select_sync_valid"), ("function", "is_face_uv_selected_for_uv_select_sync_invalid"), ("function", "is_loop_edge_uv_selected_for_uv_select_sync_invalid"), ("function", "is_face_uv_selected_for_uv_select_no_sync"), ("function", "is_loop_edge_uv_selected_for_uv_select_no_sync"), ("function", "is_face_uv_selected_fn_from_context"), ("function", "is_loop_edge_uv_selected_fn_from_context"), ("function", "is_island_uv_selected"), ("function", "island_uv_bounds"), ("function", "island_uv_bounds_center"), ("function", "find_rotation_auto"), ("function", "find_rotation_edge"), ("function", "find_rotation_geometry"), ("function", "align_uv_rotation_island"), ("function", "align_uv_rotation_bmesh"), ("function", "get_aspect_y"), ("function", "align_uv_rotation"), ("class", "AlignUVRotation"), ("function", "get_random_transform"), ("function", "randomize_uv_transform_island"), ("function", "randomize_uv_transform_bmesh"), ("function", "randomize_uv_transform"), ("class", "RandomizeUVTransform"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 2); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 22); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "AlignUVRotation"); assert!(class_by_name("AlignUVRotation").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "RandomizeUVTransform"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 3); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 11); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 2); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 2); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/uvcalc_transform.py"); assert_eq!(ORIGINAL_LINES, 551); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
