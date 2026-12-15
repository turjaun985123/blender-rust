//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/uvcalc_follow_active.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/uvcalc_follow_active.py";
pub const ORIGINAL_LINES: u32 = 313;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy.types: Operator", "bpy.props: EnumProperty", "extend: bmesh", "extend: .uvcalc_transform: is_face_uv_selected_fn_from_context"];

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
        name: "FollowActiveQuads", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "uv.follow_active_quads", bl_label: "Follow Active Quads", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Follow UVs from active quads along continuous face loops"), ("bl_idname", "'uv.follow_active_quads'"), ("bl_label", "'Follow Active Quads'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("mode", "EnumProperty(name='Edge Length Mode', description='Method to space UV edge loops', items=(('EVEN', 'Even', 'Space all UVs evenly'), ('LENGTH', 'Length', 'Average space UVs edge length of each loop'), ('LENGTH_AVERAGE', 'Length Average', 'Average space UVs edge length of each loop')), default='LENGTH_AVERAGE')")],
        properties: &[PropertyDef { name: "mode", kind: "EnumProperty", args: &[("name", "'Edge Length Mode'"), ("description", "'Method to space UV edge loops'"), ("items", "(('EVEN', 'Even', 'Space all UVs evenly'), ('LENGTH', 'Length', 'Average space UVs edge length of each loop'), ('LENGTH_AVERAGE', 'Length Average', 'Average space UVs edge length of each loop'))"), ("default", "'LENGTH_AVERAGE'")] }],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("context.mode", "Eq 'EDIT_MESH'")], assignments: &[],
            returns: &["context.mode == 'EDIT_MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["main"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.invoke_props_dialog"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["wm.invoke_props_dialog(self)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "extend", args: &["scene", "obj", "EXTEND_MODE", "use_uv_selection"], decorators: &[],
        calls: &["bmesh.from_edit_mesh", "len", "is_face_uv_selected_fn_from_context", "len", "face_select_test_fn", "len", "bm.edges.index_update", "len", "walk_edgeloop_all", "e.calc_length", "walk_face_init", "walk_face", "apply_uv", "bmesh.update_edit_mesh"],
        layout: &[],
        checks: &[("f_act", "Is None"), ("if", "not f_act.select"), ("len(f_act.verts)", "NotEq 4"), ("uv_act", "Is None"), ("if", "use_uv_selection"), ("len(f.verts)", "Eq 4"), ("len(f.verts)", "Eq 4"), ("if", "not faces"), ("EXTEND_MODE", "Eq 'LENGTH_AVERAGE'"), ("edge_lengths[l_init_edge.index]", "IsNot None"), ("assert", "edge_lengths[e.index] is None"), ("edge_lengths[e.index]", "Is None")], assignments: &[("me", "obj.data"), ("bm", "bmesh.from_edit_mesh(me)"), ("f_act", "bm.faces.active"), ("uv_act", "bm.loops.layers.uv.active"), ("face_select_test_fn", "is_face_uv_selected_fn_from_context(scene, bm)"), ("faces", "[f for f in bm.faces if f.select and len(f.verts) == 4 and face_select_test_fn(f, False)]"), ("faces", "[f for f in bm.faces if f.select and len(f.verts) == 4]"), ("edge_lengths", "[None] * len(bm.edges)"), ("for f", "faces"), ("l_quad", "f.loops[:]"), ("for l_init", "(l_quad[0], l_quad[1])"), ("l_init_edge", "l_init.edge"), ("edge_length_store", "[-1.0]"), ("edge_length_accum", "0.0"), ("edge_length_total", "0"), ("for e", "walk_edgeloop_all(l_init_edge)"), ("edge_lengths[e.index]", "edge_length_store"), ("edge_length_accum Add", "e.calc_length()"), ("edge_length_total Add", "1"), ("edge_length_store[0]", "edge_length_accum / edge_length_total"), ("for f_triple", "walk_face(f_act)")],
        returns: &["STATUS_ERR_ACTIVE_FACE", "STATUS_ERR_NOT_SELECTED", "STATUS_ERR_NOT_QUAD", "STATUS_ERR_MISSING_UV_LAYER", "STATUS_ERR_NO_FACES_SELECTED", "STATUS_OK"], raises: &[], control_flow: &["if", "if", "if", "if", "if", "if", "if", "for", "for", "if", "continue", "for", "for"],
        nested_functions: &["walk_face_init", "walk_face", "walk_edgeloop_all_impl_loop", "walk_edgeloop_all", "extrapolate_uv", "apply_uv"],
        nested_methods: &[
            MethodDef { name: "walk_face_init", args: &["faces", "f_act"], decorators: &[],
                calls: &[],
                layout: &[],
                checks: &[], assignments: &[("for f", "bm.faces"), ("f.tag", "True"), ("for f", "faces"), ("f.tag", "False"), ("f_act.tag", "True")],
                returns: &[], raises: &[], control_flow: &["for", "for"],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "walk_face", args: &["f"], decorators: &[],
                calls: &["faces_b.append", "faces_b.clear"],
                layout: &[],
                checks: &[("while", "faces_a"), ("if", "l_edge.is_manifold is True and l_edge.seam is False"), ("l_edge.is_manifold", "Is True"), ("l_edge.seam", "Is False"), ("if", "not f_other.tag")], assignments: &[("f.tag", "True"), ("faces_a", "[f]"), ("faces_b", "[]"), ("for f", "faces_a"), ("for l", "f.loops"), ("l_edge", "l.edge"), ("l_other", "l.link_loop_radial_next"), ("f_other", "l_other.face"), ("f_other.tag", "True"), ("(faces_a, faces_b)", "(faces_b, faces_a)")],
                returns: &["yield (f, l, f_other)"], raises: &[], control_flow: &["while", "for", "for", "if", "if", "yield"],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "walk_edgeloop_all_impl_loop", args: &["loop_stack", "edges_visited", "l"], decorators: &[],
                calls: &["edges_visited.add", "loop_stack.append"],
                layout: &[],
                checks: &[("l_other_edge", "NotIn edges_visited"), ("if", "not l_other_edge.is_boundary")], assignments: &[("l_other", "l.link_loop_next.link_loop_next"), ("l_other_edge", "l_other.edge")],
                returns: &["yield l_other_edge"], raises: &[], control_flow: &["if", "yield", "if"],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "walk_edgeloop_all", args: &["e"], decorators: &[],
                calls: &["len", "walk_edgeloop_all_impl_loop", "loop_stack.pop", "len", "walk_edgeloop_all_impl_loop"],
                layout: &[],
                checks: &[("len(l.face.verts)", "NotEq 4"), ("while", "loop_stack and (l_test := loop_stack.pop())"), ("(l := l.link_loop_radial_next)", "IsNot l_test"), ("len(l.face.verts)", "NotEq 4")], assignments: &[("loop_stack", "[]"), ("edges_visited", "{e}"), ("for l", "e.link_loops"), ("l_test", "loop_stack.pop()"), ("l", "l_test"), ("l", "l.link_loop_radial_next")],
                returns: &["yield e", "yield from walk_edgeloop_all_impl_loop(loop_stack, edges_visited, l)", "yield from walk_edgeloop_all_impl_loop(loop_stack, edges_visited, l)"], raises: &[], control_flow: &["yield", "for", "if", "continue", "yield_from", "while", "while", "if", "continue", "yield_from"],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "extrapolate_uv", args: &["fac", "l_a_outer", "l_a_inner", "l_b_outer", "l_b_inner"], decorators: &[],
                calls: &[],
                layout: &[],
                checks: &[], assignments: &[("l_b_inner[:]", "l_a_inner"), ("l_b_outer[:]", "l_a_inner + (l_a_inner - l_a_outer) * fac")],
                returns: &[], raises: &[], control_flow: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "apply_uv", args: &["_f_prev", "l_prev", "_f_next"], decorators: &[],
                calls: &["extrapolate_uv", "extrapolate_uv"],
                layout: &[],
                checks: &[("l_next.vert", "NotEq l_prev.vert"), ("EXTEND_MODE", "Eq 'LENGTH_AVERAGE'"), ("EXTEND_MODE", "Eq 'LENGTH'")], assignments: &[("l_a", "[None, None, None, None]"), ("l_b", "[None, None, None, None]"), ("l_a[0]", "l_prev"), ("l_a[1]", "l_a[0].link_loop_next"), ("l_a[2]", "l_a[1].link_loop_next"), ("l_a[3]", "l_a[2].link_loop_next"), ("l_next", "l_prev.link_loop_radial_next"), ("l_b[1]", "l_next"), ("l_b[0]", "l_b[1].link_loop_next"), ("l_b[3]", "l_b[0].link_loop_next"), ("l_b[2]", "l_b[3].link_loop_next"), ("l_b[0]", "l_next"), ("l_b[1]", "l_b[0].link_loop_next"), ("l_b[2]", "l_b[1].link_loop_next"), ("l_b[3]", "l_b[2].link_loop_next"), ("l_a_uv", "[l[uv_act].uv for l in l_a]"), ("l_b_uv", "[l[uv_act].uv for l in l_b]"), ("d1", "edge_lengths[l_a[1].edge.index][0]"), ("d2", "edge_lengths[l_b[2].edge.index][0]"), ("fac", "d2 / d1"), ("fac", "1.0"), ("(a0, b0, c0)", "(l_a[3].vert.co, l_a[0].vert.co, l_b[3].vert.co)"), ("(a1, b1, c1)", "(l_a[2].vert.co, l_a[1].vert.co, l_b[2].vert.co)"), ("d1", "(a0 - b0).length + (a1 - b1).length"), ("d2", "(b0 - c0).length + (b1 - c1).length"), ("fac", "d2 / d1"), ("fac", "1.0"), ("fac", "1.0")],
                returns: &[], raises: &[], control_flow: &["if", "if", "try", "if", "try"],
                nested_functions: &[],
                nested_methods: &[] },
        ] },
    MethodDef { name: "main", args: &["context", "operator"], decorators: &[],
        calls: &["extend", "operator.report", "operator.report", "operator.report", "operator.report", "operator.report"],
        layout: &[],
        checks: &[("if", "context.space_data and context.space_data.type == 'VIEW_3D'"), ("context.space_data.type", "Eq 'VIEW_3D'"), ("ret", "NotEq STATUS_OK"), ("num_errors", "Eq num_meshes"), ("if", "status & STATUS_ERR_NOT_QUAD"), ("if", "status & STATUS_ERR_NOT_SELECTED"), ("if", "status & STATUS_ERR_NO_FACES_SELECTED"), ("if", "status & STATUS_ERR_MISSING_UV_LAYER"), ("assert", "status & STATUS_ERR_ACTIVE_FACE != 0"), ("status & STATUS_ERR_ACTIVE_FACE", "NotEq 0")], assignments: &[("scene", "context.scene"), ("use_uv_selection", "True"), ("use_uv_selection", "False"), ("num_meshes", "0"), ("num_errors", "0"), ("status", "0"), ("ob_list", "context.objects_in_mode_unique_data"), ("for ob", "ob_list"), ("num_meshes Add", "1"), ("ret", "extend(scene, ob, operator.properties.mode, use_uv_selection)"), ("num_errors Add", "1"), ("status BitOr", "ret")],
        returns: &[], raises: &[], control_flow: &["if", "for", "if", "if", "if", "if", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["FollowActiveQuads"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("__all__", "('classes',)"), ("STATUS_OK", "1 << 0"), ("STATUS_ERR_ACTIVE_FACE", "1 << 1"), ("STATUS_ERR_NOT_SELECTED", "1 << 2"), ("STATUS_ERR_NOT_QUAD", "1 << 3"), ("STATUS_ERR_MISSING_UV_LAYER", "1 << 4"), ("STATUS_ERR_NO_FACES_SELECTED", "1 << 5"), ("classes", "(FollowActiveQuads,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("assign", "__all__"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import EnumProperty"), ("assign", "STATUS_OK"), ("assign", "STATUS_ERR_ACTIVE_FACE"), ("assign", "STATUS_ERR_NOT_SELECTED"), ("assign", "STATUS_ERR_NOT_QUAD"), ("assign", "STATUS_ERR_MISSING_UV_LAYER"), ("assign", "STATUS_ERR_NO_FACES_SELECTED"), ("function", "extend"), ("function", "main"), ("class", "FollowActiveQuads"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "FollowActiveQuads"); assert!(class_by_name("FollowActiveQuads").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "FollowActiveQuads"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 1); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 8); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/uvcalc_follow_active.py"); assert_eq!(ORIGINAL_LINES, 313); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
