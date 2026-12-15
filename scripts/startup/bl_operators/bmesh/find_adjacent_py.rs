//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/bmesh/find_adjacent.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons, call
//! sequences, assignments, returns and control flow are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/bmesh/find_adjacent.py";
pub const ORIGINAL_LINES: u32 = 341;
pub const STATUS: &str = "written-partial: bpy host objects, RNA registration and operator execution not modelled; tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bmesh"];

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

/// A method/function: full signature (defaults included), call sequence,
/// layout tree, checks, assignments, returns, raises and control flow.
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
    pub nested_classes: &'static [ClassDef],
}

fn find_class<'a>(classes: &'a [ClassDef], name: &str) -> Option<&'a ClassDef> {
    for class in classes {
        if class.name == name {
            return Some(class);
        }
        if let Some(found) = find_class(class.nested_classes, name) {
            return Some(found);
        }
    }
    None
}

pub fn class_by_name(name: &str) -> Option<&'static ClassDef> {
    find_class(CLASSES, name)
}

fn find_class_idname<'a>(classes: &'a [ClassDef], idname: &str) -> Option<&'a ClassDef> {
    for class in classes {
        if !class.bl_idname.is_empty() && class.bl_idname == idname {
            return Some(class);
        }
        if let Some(found) = find_class_idname(class.nested_classes, idname) {
            return Some(found);
        }
    }
    None
}

pub fn class_by_idname(idname: &str) -> Option<&'static ClassDef> {
    find_class_idname(CLASSES, idname)
}

pub fn classes_in_space(space_type: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_space_type == space_type).collect()
}

pub fn classes_with_option(option: &str) -> Vec<&'static ClassDef> {
    CLASSES.iter().filter(|c| c.bl_options.contains(&option)).collect()
}

fn collect_idnames(classes: &[ClassDef], out: &mut Vec<&'static str>) {
    for class in classes {
        if !class.bl_idname.is_empty() {
            out.push(class.bl_idname);
        }
        collect_idnames(class.nested_classes, out);
    }
}

/// Every non-empty operator/panel/menu idname declared by a class.
pub fn operator_idnames() -> Vec<&'static str> {
    let mut out = Vec::new();
    collect_idnames(CLASSES, &mut out);
    out
}

pub fn property_by_name<'a>(class: &'a ClassDef, name: &str) -> Option<&'a PropertyDef> {
    class.properties.iter().find(|p| p.name == name)
}

pub fn function_by_name(name: &str) -> Option<&'static MethodDef> {
    FUNCTIONS.iter().find(|f| f.name == name)
}

/// All methods (class methods and free functions, incl. nested) with `name`.
pub fn methods_named(name: &str) -> Vec<&'static MethodDef> {
    fn walk<'a>(m: &'a MethodDef, name: &str, out: &mut Vec<&'a MethodDef>) {
        if m.name == name { out.push(m); }
        for n in m.nested_methods { walk(n, name, out); }
    }
    fn walk_classes<'a>(classes: &'a [ClassDef], name: &str, out: &mut Vec<&'a MethodDef>) {
        for class in classes {
            for m in class.methods { walk(m, name, out); }
            walk_classes(class.nested_classes, name, out);
        }
    }
    let mut out = Vec::new();
    walk_classes(CLASSES, name, &mut out);
    for m in FUNCTIONS { walk(m, name, &mut out); }
    out
}

/// Full call expressions containing `needle`, across every method/function.
pub fn calls_containing(needle: &str) -> Vec<&'static str> {
    fn walk(m: &MethodDef, needle: &str, out: &mut Vec<&'static str>) {
        for c in m.calls { if c.contains(needle) { out.push(c); } }
        for n in m.nested_methods { walk(n, needle, out); }
    }
    fn walk_classes(classes: &[ClassDef], needle: &str, out: &mut Vec<&'static str>) {
        for class in classes {
            for m in class.methods { walk(m, needle, out); }
            walk_classes(class.nested_classes, needle, out);
        }
    }
    let mut out = Vec::new();
    walk_classes(CLASSES, needle, &mut out);
    for m in FUNCTIONS { walk(m, needle, &mut out); }
    out
}

fn method_layout_count(m: &MethodDef) -> usize {
    m.layout.len() + m.nested_methods.iter().map(method_layout_count).sum::<usize>()
}

fn class_layout_count(class: &ClassDef) -> usize {
    class.methods.iter().map(method_layout_count).sum::<usize>()
        + class.nested_classes.iter().map(class_layout_count).sum::<usize>()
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

fn collect_class_layout_operators(class: &ClassDef, out: &mut Vec<&'static str>) {
    for method in class.methods {
        collect_layout_operators(method, out);
    }
    for nested in class.nested_classes {
        collect_class_layout_operators(nested, out);
    }
}

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        collect_class_layout_operators(class, &mut out);
    }
    for method in FUNCTIONS {
        collect_layout_operators(method, &mut out);
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().map(class_layout_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_layout_count).sum::<usize>()
}

fn class_property_count(class: &ClassDef) -> usize {
    class.properties.len()
        + class.nested_classes.iter().map(class_property_count).sum::<usize>()
}

pub fn property_count() -> usize {
    CLASSES.iter().map(class_property_count).sum()
}

fn method_tree_count(m: &MethodDef) -> usize {
    1 + m.nested_methods.iter().map(method_tree_count).sum::<usize>()
}

fn class_method_count(class: &ClassDef) -> usize {
    class.methods.iter().map(method_tree_count).sum::<usize>()
        + class.nested_classes.iter().map(class_method_count).sum::<usize>()
}

pub fn method_count() -> usize {
    CLASSES.iter().map(class_method_count).sum::<usize>()
        + FUNCTIONS.iter().map(method_tree_count).sum::<usize>()
}

/// Value of a module-level constant/assignment by name (first match).
pub fn constant(name: &str) -> Option<&'static str> {
    CONSTANTS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}

/// Last module-level assignment to `target`, if any (preset semantics).
pub fn module_assignment(target: &str) -> Option<&'static str> {
    MODULE_ASSIGNMENTS.iter().rev().find(|(n, _)| *n == target).map(|(_, v)| *v)
}

/// Apply the module-level assignments, in source order, to a stand-in
/// host-property map. Returns how many assignments were applied; later
/// assignments to the same target overwrite earlier ones.
pub fn apply_module_assignments(
    host: &mut std::collections::HashMap<String, String>,
) -> usize {
    for (target, value) in MODULE_ASSIGNMENTS {
        host.insert((*target).to_string(), (*value).to_string());
    }
    MODULE_ASSIGNMENTS.len()
}

/// Top-level statement kinds in source order.
pub fn top_level_kinds() -> Vec<&'static str> {
    TOP_LEVEL.iter().map(|(kind, _)| *kind).collect()
}

/// Module-level calls (outside any function/class) containing `needle`.
pub fn script_calls_containing(needle: &str) -> Vec<&'static str> {
    SCRIPT_CALLS.iter().copied().filter(|c| c.contains(needle)).collect()
}


pub const CLASSES: &[ClassDef] = &[];
pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "other_edges_over_face", args: &["e"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[("for l", "e.link_loops")],
        returns: &[], raises: &[], control_flow: &["for l in e.link_loops"],
        other_statements: &["(yield l.link_loop_next.edge)", "(yield l.link_loop_next.edge)", "(yield l.link_loop_prev.edge)", "(yield l.link_loop_prev.edge)"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "other_edges_over_edge", args: &["e"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[("if", "e_other is not e"), ("e_other", "IsNot e"), ("if", "not e.is_wire")], assignments: &[("for v", "e.verts"), ("for e_other", "v.link_edges")],
        returns: &[], raises: &[], control_flow: &["for v in e.verts", "for e_other in v.link_edges", "if e_other is not e", "if not e.is_wire"],
        other_statements: &["(yield e_other)", "(yield e_other)"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "verts_from_elem", args: &["ele"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["type(ele)", "TypeError('wrong type')"],
        layout: &[],
        checks: &[
            ("if", "ele_type is bmesh.types.BMFace"),
            ("ele_type", "Is bmesh.types.BMFace"),
            ("if", "ele_type is bmesh.types.BMEdge"),
            ("ele_type", "Is bmesh.types.BMEdge"),
            ("if", "ele_type is bmesh.types.BMVert"),
            ("ele_type", "Is bmesh.types.BMVert"),
        ], assignments: &[("ele_type", "type(ele)")],
        returns: &["[l.vert for l in ele.loops]", "[v for v in ele.verts]", "[ele]"], raises: &["TypeError('wrong type')"], control_flow: &["if ele_type is bmesh.types.BMFace", "if ele_type is bmesh.types.BMEdge", "if ele_type is bmesh.types.BMVert"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "edges_from_elem", args: &["ele"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["type(ele)", "TypeError('wrong type')"],
        layout: &[],
        checks: &[
            ("if", "ele_type is bmesh.types.BMFace"),
            ("ele_type", "Is bmesh.types.BMFace"),
            ("if", "ele_type is bmesh.types.BMEdge"),
            ("ele_type", "Is bmesh.types.BMEdge"),
            ("if", "ele_type is bmesh.types.BMVert"),
            ("ele_type", "Is bmesh.types.BMVert"),
        ], assignments: &[("ele_type", "type(ele)")],
        returns: &["[l.edge for l in ele.loops]", "[ele]", "[e for e in ele.link_edges]"], raises: &["TypeError('wrong type')"], control_flow: &["if ele_type is bmesh.types.BMFace", "if ele_type is bmesh.types.BMEdge", "if ele_type is bmesh.types.BMVert"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "elems_depth_search", args: &["ele_init", "depths", "other_edges_over_cb", "results_init=None"], decorators: &[],
        doc: "List of depths -> List of elems that match those depths.", return_annotation: "",
        calls: &[
            "max(depths)",
            "min(depths)",
            "tuple(sorted(depths))",
            "sorted(depths)",
            "edges_from_elem(ele_init)",
            "set(stack_old)",
            "verts_from_elem(ele)",
            "vert_depths_setdefault(v, depth)",
            "other_edges_over_cb(ele)",
            "len(stack_visit)",
            "stack_visit.add(ele_other)",
            "len(stack_visit)",
            "stack_new.append(ele_other)",
            "type(ele_init)",
            "vert_depths.items()",
            "type(ele_init)",
            "vert_depths.items()",
            "vert_depths.items()",
            "set()",
            "len(depths)",
            "verts_from_elem(ele)",
            "len(verts_test)",
            "len(depths)",
            "enumerate(verts_test)",
            "vert_depths_get(v)",
            "tuple(sorted(depths_test))",
            "sorted(depths_test)",
            "result_ele.add(ele)",
        ],
        layout: &[],
        checks: &[
            ("while", "stack_old and depth <= depth_max"),
            ("depth", "LtE depth_max"),
            ("if", "stack_visit_len != len(stack_visit)"),
            ("stack_visit_len", "NotEq len(stack_visit)"),
            ("if", "type(ele_init) is bmesh.types.BMFace"),
            ("type(ele_init)", "Is bmesh.types.BMFace"),
            ("depth", "GtE depth_min"),
            ("if", "type(ele_init) is bmesh.types.BMEdge"),
            ("type(ele_init)", "Is bmesh.types.BMEdge"),
            ("depth", "GtE depth_min"),
            ("depth", "GtE depth_min"),
            ("if", "len(verts_test) != len(depths)"),
            ("len(verts_test)", "NotEq len(depths)"),
            ("if", "results_init is not None and ele not in results_init"),
            ("results_init", "IsNot None"),
            ("ele", "NotIn results_init"),
            ("if", "ele in result_ele"),
            ("ele", "In result_ele"),
            ("if", "depth is not None"),
            ("depth", "IsNot None"),
            ("if", "ok"),
            ("if", "depths_sorted == tuple(sorted(depths_test))"),
            ("depths_sorted", "Eq tuple(sorted(depths_test))"),
        ], assignments: &[
            ("depth_max", "max(depths)"),
            ("depth_min", "min(depths)"),
            ("depths_sorted", "tuple(sorted(depths))"),
            ("stack_old", "edges_from_elem(ele_init)"),
            ("stack_new", "[]"),
            ("stack_visit", "set(stack_old)"),
            ("vert_depths", "{}"),
            ("vert_depths_setdefault", "vert_depths.setdefault"),
            ("depth", "0"),
            ("for ele", "stack_old"),
            ("for v", "verts_from_elem(ele)"),
            ("for ele_other", "other_edges_over_cb(ele)"),
            ("stack_visit_len", "len(stack_visit)"),
            ("(stack_new, stack_old)", "(stack_old, stack_new)"),
            ("stack_new[:]", "[]"),
            ("depth Add", "1"),
            ("test_ele", "{l.face for v, depth in vert_depths.items() if depth >= depth_min for l in v.link_loops}"),
            ("test_ele", "{e for v, depth in vert_depths.items() if depth >= depth_min for e in v.link_edges if not e.is_wire}"),
            ("test_ele", "{v for v, depth in vert_depths.items() if depth >= depth_min}"),
            ("result_ele", "set()"),
            ("vert_depths_get", "vert_depths.get"),
            ("depths_test", "[None] * len(depths)"),
            ("for ele", "test_ele"),
            ("verts_test", "verts_from_elem(ele)"),
            ("ok", "True"),
            ("for (i, v)", "enumerate(verts_test)"),
            ("depth", "vert_depths_get(v)"),
            ("depths_test[i]", "depth"),
            ("ok", "False"),
        ],
        returns: &["result_ele"], raises: &[], control_flow: &[
            "while stack_old and depth <= depth_max",
            "for ele in stack_old",
            "for v in verts_from_elem(ele)",
            "for ele_other in other_edges_over_cb(ele)",
            "if stack_visit_len != len(stack_visit)",
            "if type(ele_init) is bmesh.types.BMFace",
            "if type(ele_init) is bmesh.types.BMEdge",
            "for ele in test_ele",
            "if len(verts_test) != len(depths)",
            "continue",
            "if results_init is not None and ele not in results_init",
            "continue",
            "if ele in result_ele",
            "continue",
            "for (i, v) in enumerate(verts_test)",
            "if depth is not None",
            "break",
            "if ok",
            "if depths_sorted == tuple(sorted(depths_test))",
        ],
        other_statements: &["'\\n    List of depths -> List of elems that match those depths.\\n    '"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "elems_depth_measure", args: &["ele_dst", "ele_src", "other_edges_over_cb"], decorators: &[],
        doc: "Returns·ele_dst vert depths from ele_src, aligned with ele_dst verts.", return_annotation: "",
        calls: &[
            "edges_from_elem(ele_src)",
            "set(stack_old)",
            "verts_from_elem(ele_dst)",
            "set(ele_dst_verts)",
            "verts_from_elem(ele)",
            "len(all_dst)",
            "all_dst_discard(v)",
            "len(all_dst)",
            "other_edges_over_cb(ele)",
            "len(stack_visit)",
            "stack_visit.add(ele_other)",
            "len(stack_visit)",
            "stack_new.append(ele_other)",
        ],
        layout: &[],
        checks: &[
            ("while", "stack_old and all_dst"),
            ("if", "len_prev != len(all_dst)"),
            ("len_prev", "NotEq len(all_dst)"),
            ("if", "stack_visit_len != len(stack_visit)"),
            ("stack_visit_len", "NotEq len(stack_visit)"),
            ("if", "not all_dst"),
        ], assignments: &[
            ("stack_old", "edges_from_elem(ele_src)"),
            ("stack_new", "[]"),
            ("stack_visit", "set(stack_old)"),
            ("ele_dst_verts", "verts_from_elem(ele_dst)"),
            ("all_dst", "set(ele_dst_verts)"),
            ("all_dst_discard", "all_dst.discard"),
            ("vert_depths", "{}"),
            ("depth", "0"),
            ("for ele", "stack_old"),
            ("for v", "verts_from_elem(ele)"),
            ("len_prev", "len(all_dst)"),
            ("vert_depths[v]", "depth"),
            ("for ele_other", "other_edges_over_cb(ele)"),
            ("stack_visit_len", "len(stack_visit)"),
            ("(stack_new, stack_old)", "(stack_old, stack_new)"),
            ("stack_new[:]", "[]"),
            ("depth Add", "1"),
        ],
        returns: &["[vert_depths[v] for v in ele_dst_verts]", "None"], raises: &[], control_flow: &[
            "while stack_old and all_dst",
            "for ele in stack_old",
            "for v in verts_from_elem(ele)",
            "if len_prev != len(all_dst)",
            "for ele_other in other_edges_over_cb(ele)",
            "if stack_visit_len != len(stack_visit)",
            "if not all_dst",
        ],
        other_statements: &["'\\n    Returns·ele_dst vert depths from ele_src, aligned with ele_dst verts.\\n    '"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "find_next", args: &["ele_dst", "ele_src"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[
            "elems_depth_measure(ele_dst, ele_src, other_edges_over_edge)",
            "elems_depth_measure(ele_dst, ele_src, other_edges_over_face)",
            "tuple(zip(depth_src_a, depth_src_b))",
            "zip(depth_src_a, depth_src_b)",
            "elems_depth_search(ele_dst, depth_src_a, other_edges_over_edge)",
            "elems_depth_search(ele_dst, depth_src_b, other_edges_over_face, candidates)",
            "candidates.discard(ele_src)",
            "candidates.discard(ele_dst)",
            "elems_depth_measure(ele_dst, ele_test, other_edges_over_edge)",
            "elems_depth_measure(ele_dst, ele_test, other_edges_over_face)",
            "tuple(zip(depth_test_a, depth_test_b))",
            "zip(depth_test_a, depth_test_b)",
            "sum((abs(a[0] - b[0]) ** 2 + abs(a[1] - b[1]) ** 2 for a, b in zip(depth_src, depth_test)))",
            "abs(a[0] - b[0])",
            "abs(a[1] - b[1])",
            "zip(depth_src, depth_test)",
            "ele_best_ls.append(ele_test)",
            "len(ele_best_ls)",
            "elems_depth_measure(ele_src, ele_test, other_edges_over_edge)",
            "elems_depth_measure(ele_src, ele_test, other_edges_over_face)",
            "sum(depth_test_a)",
            "sum(depth_test_b)",
            "ele_best_ls.append(ele_test)",
        ],
        layout: &[],
        checks: &[
            ("if", "depth_src_a is None or depth_src_b is None"),
            ("depth_src_a", "Is None"),
            ("depth_src_b", "Is None"),
            ("if", "not candidates"),
            ("if", "depth_test_a is None or depth_test_b is None"),
            ("depth_test_a", "Is None"),
            ("depth_test_b", "Is None"),
            ("if", "diff_test > diff_best"),
            ("diff_test", "Gt diff_best"),
            ("if", "diff_test == diff_best"),
            ("diff_test", "Eq diff_best"),
            ("if", "ele_best is None"),
            ("ele_best", "Is None"),
            ("if", "len(ele_best_ls) > 1"),
            ("len(ele_best_ls)", "Gt 1"),
            ("if", "depth_test_a is None or depth_test_b is None"),
            ("depth_test_a", "Is None"),
            ("depth_test_b", "Is None"),
            ("if", "depth_accum_test > depth_accum_max"),
            ("depth_accum_test", "Gt depth_accum_max"),
            ("if", "depth_accum_test == depth_accum_max"),
            ("depth_accum_test", "Eq depth_accum_max"),
        ], assignments: &[
            ("depth_src_a", "elems_depth_measure(ele_dst, ele_src, other_edges_over_edge)"),
            ("depth_src_b", "elems_depth_measure(ele_dst, ele_src, other_edges_over_face)"),
            ("depth_src", "tuple(zip(depth_src_a, depth_src_b))"),
            ("candidates", "elems_depth_search(ele_dst, depth_src_a, other_edges_over_edge)"),
            ("candidates", "elems_depth_search(ele_dst, depth_src_b, other_edges_over_face, candidates)"),
            ("diff_best", "0"),
            ("ele_best", "None"),
            ("ele_best_ls", "[]"),
            ("for ele_test", "candidates"),
            ("depth_test_a", "elems_depth_measure(ele_dst, ele_test, other_edges_over_edge)"),
            ("depth_test_b", "elems_depth_measure(ele_dst, ele_test, other_edges_over_face)"),
            ("depth_test", "tuple(zip(depth_test_a, depth_test_b))"),
            ("diff_test", "sum((abs(a[0] - b[0]) ** 2 + abs(a[1] - b[1]) ** 2 for a, b in zip(depth_src, depth_test)))"),
            ("diff_best", "diff_test"),
            ("ele_best", "ele_test"),
            ("ele_best_ls[:]", "[ele_best]"),
            ("ele_best", "ele_test"),
            ("ele_best_ls_init", "ele_best_ls"),
            ("ele_best_ls", "[]"),
            ("depth_accum_max", "-1"),
            ("for ele_test", "ele_best_ls_init"),
            ("depth_test_a", "elems_depth_measure(ele_src, ele_test, other_edges_over_edge)"),
            ("depth_test_b", "elems_depth_measure(ele_src, ele_test, other_edges_over_face)"),
            ("depth_accum_test", "sum(depth_test_a) + sum(depth_test_b)"),
            ("depth_accum_max", "depth_accum_test"),
            ("ele_best", "ele_test"),
            ("ele_best_ls[:]", "[ele_best]"),
        ],
        returns: &["[]", "[]", "ele_best_ls"], raises: &[], control_flow: &[
            "if depth_src_a is None or depth_src_b is None",
            "if not candidates",
            "for ele_test in candidates",
            "if depth_test_a is None or depth_test_b is None",
            "continue",
            "if diff_test > diff_best",
            "if diff_test == diff_best",
            "if ele_best is None",
            "if len(ele_best_ls) > 1",
            "for ele_test in ele_best_ls_init",
            "if depth_test_a is None or depth_test_b is None",
            "continue",
            "if depth_accum_test > depth_accum_max",
            "if depth_accum_test == depth_accum_max",
        ],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "select_next", args: &["bm", "report"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[
            "enumerate(reversed(bm.select_history))",
            "reversed(bm.select_history)",
            "report({'INFO'}, 'Selection pair not found')",
            "find_next(*ele_pair)",
            "len(ele_pair_next)",
            "ele_uuid_filter()",
            "len(ele_pair_next)",
            "report({'INFO'}, 'No single next item found')",
            "report({'INFO'}, 'Next element is hidden')",
            "ele.select_set(False)",
            "ele.select_set(True)",
            "bm.select_history.discard(ele)",
            "bm.select_history.add(ele)",
            "type(ele)",
        ],
        layout: &[],
        checks: &[
            ("if", "i == 1"),
            ("i", "Eq 1"),
            ("if", "ele_pair[-1] is None"),
            ("ele_pair[-1]", "Is None"),
            ("if", "len(ele_pair_next) > 1"),
            ("len(ele_pair_next)", "Gt 1"),
            ("if", "len(ele_pair_next) != 1"),
            ("len(ele_pair_next)", "NotEq 1"),
            ("if", "ele.hide"),
            ("if", "type(ele) is bmesh.types.BMFace"),
            ("type(ele)", "Is bmesh.types.BMFace"),
        ], assignments: &[
            ("ele_pair", "[None, None]"),
            ("for (i, ele)", "enumerate(reversed(bm.select_history))"),
            ("ele_pair[i]", "ele"),
            ("ele_pair_next", "find_next(*ele_pair)"),
            ("ele_pair_next[:]", "ele_uuid_filter()"),
            ("ele", "ele_pair_next[0]"),
            ("bm.faces.active", "ele"),
        ],
        returns: &["False", "False", "False", "True"], raises: &[], control_flow: &[
            "for (i, ele) in enumerate(reversed(bm.select_history))",
            "if i == 1",
            "break",
            "if ele_pair[-1] is None",
            "if len(ele_pair_next) > 1",
            "if len(ele_pair_next) != 1",
            "if ele.hide",
            "if type(ele) is bmesh.types.BMFace",
        ],
        other_statements: &["del ele_uuid, ele_uuid_filter"],
        nested_functions: &["ele_uuid", "ele_uuid_filter"],
        nested_methods: &[
            MethodDef { name: "ele_uuid", args: &["ele"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "type(ele)",
                    "len(f.verts)",
                    "len(l.face.verts)",
                    "len(l.face.verts)",
                    "TypeError('wrong type')",
                    "tuple(sorted(ret))",
                    "sorted(ret)",
                ],
                layout: &[],
                checks: &[
                    ("if", "ele_type is bmesh.types.BMFace"),
                    ("ele_type", "Is bmesh.types.BMFace"),
                    ("f", "IsNot ele"),
                    ("if", "ele_type is bmesh.types.BMEdge"),
                    ("ele_type", "Is bmesh.types.BMEdge"),
                    ("if", "ele_type is bmesh.types.BMVert"),
                    ("ele_type", "Is bmesh.types.BMVert"),
                ], assignments: &[
                    ("ele_type", "type(ele)"),
                    ("ret", "[len(f.verts) for l in ele.loops for f in l.edge.link_faces if f is not ele]"),
                    ("ret", "[len(l.face.verts) for l in ele.link_loops]"),
                    ("ret", "[len(l.face.verts) for l in ele.link_loops]"),
                ],
                returns: &["tuple(sorted(ret))"], raises: &["TypeError('wrong type')"], control_flow: &["if ele_type is bmesh.types.BMFace", "if ele_type is bmesh.types.BMEdge", "if ele_type is bmesh.types.BMVert"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "ele_uuid_filter", args: &[], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "sum(set(seq))",
                    "set(seq)",
                    "ele_uuid(ele_pair[0])",
                    "ele_uuid(ele)",
                    "fn(uuid_cmp)",
                    "fn(uuid)",
                    "len(ele_pair_next_uuid_test)",
                    "len(ele_pair_next_uuid_test)",
                ],
                layout: &[],
                checks: &[
                    ("uuid_cmp_test", "Eq fn(uuid)"),
                    ("if", "len(ele_pair_next_uuid_test) > 1"),
                    ("len(ele_pair_next_uuid_test)", "Gt 1"),
                    ("if", "len(ele_pair_next_uuid_test) == 1"),
                    ("len(ele_pair_next_uuid_test)", "Eq 1"),
                ], assignments: &[
                    ("uuid_cmp", "ele_uuid(ele_pair[0])"),
                    ("ele_pair_next_uuid", "[(ele, ele_uuid(ele)) for ele in ele_pair_next]"),
                    ("for fn", "(pass_fn, set, sum_set, len)"),
                    ("uuid_cmp_test", "fn(uuid_cmp)"),
                    ("ele_pair_next_uuid_test", "[(ele, uuid) for ele, uuid in ele_pair_next_uuid if uuid_cmp_test == fn(uuid)]"),
                    ("ele_pair_next_uuid", "ele_pair_next_uuid_test"),
                ],
                returns: &["seq", "sum(set(seq))", "[ele for ele, uuid in ele_pair_next_uuid_test]", "[]"], raises: &[], control_flow: &["for fn in (pass_fn, set, sum_set, len)", "if len(ele_pair_next_uuid_test) > 1", "if len(ele_pair_next_uuid_test) == 1"],
                other_statements: &[],
                nested_functions: &["pass_fn", "sum_set"],
                nested_methods: &[
                    MethodDef { name: "pass_fn", args: &["seq"], decorators: &[],
                        doc: "", return_annotation: "",
                        calls: &[],
                        layout: &[],
                        checks: &[], assignments: &[],
                        returns: &["seq"], raises: &[], control_flow: &[],
                        other_statements: &[],
                        nested_functions: &[],
                        nested_methods: &[] },
                    MethodDef { name: "sum_set", args: &["seq"], decorators: &[],
                        doc: "", return_annotation: "",
                        calls: &["sum(set(seq))", "set(seq)"],
                        layout: &[],
                        checks: &[], assignments: &[],
                        returns: &["sum(set(seq))"], raises: &[], control_flow: &[],
                        other_statements: &[],
                        nested_functions: &[],
                        nested_methods: &[] },
                ] },
        ] },
    MethodDef { name: "select_prev", args: &["bm", "report"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[
            "reversed(bm.select_history)",
            "report({'INFO'}, 'Last selected not found')",
            "ele.select_set(False)",
            "enumerate(reversed(bm.select_history))",
            "reversed(bm.select_history)",
            "type(ele)",
        ],
        layout: &[],
        checks: &[("if", "i == 1"), ("i", "Eq 1"), ("if", "type(ele) is bmesh.types.BMFace"), ("type(ele)", "Is bmesh.types.BMFace")], assignments: &[("for ele", "reversed(bm.select_history)"), ("for (i, ele)", "enumerate(reversed(bm.select_history))"), ("bm.faces.active", "ele")],
        returns: &["False", "True"], raises: &[], control_flow: &[
            "for ele in reversed(bm.select_history)",
            "break",
            "for (i, ele) in enumerate(reversed(bm.select_history))",
            "if i == 1",
            "if type(ele) is bmesh.types.BMFace",
            "break",
        ],
        other_statements: &["import bmesh"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &[];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("__all__", "('select_prev', 'select_next')")];
pub const MODULE_ASSIGNMENTS: &[(&str, &str)] = &[("__all__", "('select_prev', 'select_next')")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[
    ("import", "import bmesh"),
    ("assign", "__all__"),
    ("function", "other_edges_over_face"),
    ("function", "other_edges_over_edge"),
    ("function", "verts_from_elem"),
    ("function", "edges_from_elem"),
    ("function", "elems_depth_search"),
    ("function", "elems_depth_measure"),
    ("function", "find_next"),
    ("function", "select_next"),
    ("function", "select_prev"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 0); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 9); }
    #[test] fn first_function() { assert_eq!(FUNCTIONS[0].name, "other_edges_over_face"); assert!(function_by_name("other_edges_over_face").is_some()); }
    #[test] fn last_function() { assert_eq!(FUNCTIONS[FUNCTIONS.len() - 1].name, "select_prev"); }
    #[test] fn idname_lookup() { assert_eq!(operator_idnames().len(), 0); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 13); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 0); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn module_assignments_count() { assert_eq!(MODULE_ASSIGNMENTS.len(), 1); }
    #[test] fn script_calls_count() { assert_eq!(SCRIPT_CALLS.len(), 0); }
    #[test] fn top_level_count() { assert_eq!(TOP_LEVEL.len(), 11); assert_eq!(top_level_kinds().len(), 11); }
    #[test] fn apply_assignments() { let mut host = std::collections::HashMap::new(); assert_eq!(apply_module_assignments(&mut host), 1); assert!(host.len() <= 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/bmesh/find_adjacent.py"); assert_eq!(ORIGINAL_LINES, 341); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
