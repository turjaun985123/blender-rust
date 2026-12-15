//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/uvcalc_lightmap.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/uvcalc_lightmap.py";
pub const ORIGINAL_LINES: u32 = 691;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "mathutils", "prettyface.place: math: pi", "lightmap_uvpack: time", "lightmap_uvpack: math: sqrt", "bpy.props: BoolProperty, FloatProperty, IntProperty"];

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
        name: "prettyface", bases: &[], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__slots__", "('uv', 'width', 'height', 'children', 'xoff', 'yoff', 'has_parent', 'rot')")],
        properties: &[],
        methods: &[
        MethodDef { name: "__init__", args: &["self", "data"], decorators: &[],
            calls: &["type", "len", "len", "type", "len", "no.rotation_difference", "mathutils.Vector", "mathutils.geometry.box_fit_2d", "mathutils.Matrix.Rotation", "min", "min", "max", "max", "range", "len", "enumerate"],
            layout: &[],
            checks: &[("type(data)", "Eq list"), ("len(data)", "Eq 2"), ("len(data)", "Eq 4"), ("type(data)", "Eq tuple"), ("if", "data[1]"), ("len(self.uv)", "Eq 4"), ("if", "xspan < 1e-07 or yspan < 1e-07"), ("xspan", "Lt 1e-07"), ("yspan", "Lt 1e-07")], assignments: &[("self.has_parent", "False"), ("self.rot", "False"), ("self.xoff", "0"), ("self.yoff", "0"), ("self.uv", "None"), ("data[1].xoff", "data[0].width"), ("self.width", "data[0].width * 2"), ("self.height", "data[0].height"), ("d", "data[0].width"), ("data[1].xoff Add", "d"), ("data[2].yoff Add", "d"), ("data[3].xoff Add", "d"), ("data[3].yoff Add", "d"), ("self.width", "d * 2"), ("self.height", "d * 2"), ("for pf", "data"), ("pf.has_parent", "True"), ("self.children", "data"), ("self.uv", "data"), ("(_f1, lens1, lens1ord)", "data[0]"), ("(_f2, lens2, lens2ord)", "data[1]"), ("self.width", "(lens1[lens1ord[0]] + lens2[lens2ord[0]]) / 2.0"), ("self.height", "(lens1[lens1ord[1]] + lens2[lens2ord[1]]) / 2.0"), ("self.width", "lens1[0]"), ("self.height", "lens1[1]"), ("self.children", "[]"), ("uv_layer", "data.id_data.uv_layers.active.data"), ("self.uv", "[uv_layer[i].uv for i in data.loop_indices]"), ("cos", "[data.id_data.vertices[v].co for v in data.vertices]"), ("self.width", "((cos[0] - cos[1]).length + (cos[2] - cos[3]).length) / 2.0"), ("self.height", "((cos[1] - cos[2]).length + (cos[0] - cos[3]).length) / 2.0"), ("no", "data.normal"), ("r", "no.rotation_difference(mathutils.Vector((0.0, 0.0, 1.0)))"), ("cos_2d", "[(r @ co).xy for co in cos]"), ("angle", "mathutils.geometry.box_fit_2d(cos_2d)"), ("mat", "mathutils.Matrix.Rotation(angle, 2)"), ("cos_2d", "[mat @ co for co in cos_2d]"), ("xs", "[co.x for co in cos_2d]"), ("ys", "[co.y for co in cos_2d]"), ("xmin", "min(xs)"), ("ymin", "min(ys)"), ("xmax", "max(xs)"), ("ymax", "max(ys)"), ("xspan", "xmax - xmin"), ("yspan", "ymax - ymin"), ("self.width", "xspan"), ("self.height", "yspan"), ("for i", "range(len(cos_2d))"), ("self.uv[i][:]", "(0.0, 0.0)"), ("for (i, co)", "enumerate(cos_2d)"), ("self.uv[i][:]", "((co.x - xmin) / xspan, (co.y - ymin) / yspan)"), ("self.children", "[]")],
            returns: &[], raises: &[], control_flow: &["if", "if", "if", "for", "if", "if", "if", "if", "for", "for"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "spin", args: &["self"], decorators: &[],
            calls: &["len", "pf.spin"],
            layout: &[],
            checks: &[("if", "self.uv and len(self.uv) == 4"), ("len(self.uv)", "Eq 4")], assignments: &[("self.uv", "(self.uv[1], self.uv[2], self.uv[3], self.uv[0])"), ("(self.width, self.height)", "(self.height, self.width)"), ("(self.xoff, self.yoff)", "(self.yoff, self.xoff)"), ("self.rot", "not self.rot"), ("for pf", "self.children")],
            returns: &[], raises: &[], control_flow: &["if", "for"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "place", args: &["self", "xoff", "yoff", "xfac", "yfac", "margin_w", "margin_h"], decorators: &[],
            calls: &["pf.place", "len", "set_uv", "set_uv", "len"],
            layout: &[],
            checks: &[("if", "not uv"), ("len(uv)", "Eq 2"), ("if", "uv[1]"), ("len(uv)", "Eq 4")], assignments: &[("xoff Add", "self.xoff"), ("yoff Add", "self.yoff"), ("for pf", "self.children"), ("uv", "self.uv"), ("x1", "xoff"), ("y1", "yoff"), ("x2", "xoff + self.width"), ("y2", "yoff + self.height"), ("x1", "x1 / xfac + margin_w"), ("x2", "x2 / xfac - margin_w"), ("y1", "y1 / yfac + margin_h"), ("y2", "y2 / yfac - margin_h"), ("f", "uv[0][0]"), ("f", "uv[1][0]"), ("uv[1][:]", "(x1, y1)"), ("uv[2][:]", "(x1, y2)"), ("uv[3][:]", "(x2, y2)"), ("uv[0][:]", "(x2, y1)"), ("xspan", "x2 - x1"), ("yspan", "y2 - y1"), ("for uvco", "uv"), ("(x, y)", "uvco"), ("uvco[:]", "(x1 + x * xspan, y1 + y * yspan)")],
            returns: &[""], raises: &[], control_flow: &["for", "if", "if", "if", "if", "for"],
            nested_functions: &["get_tri_angles", "set_uv"],
            nested_methods: &[
                MethodDef { name: "get_tri_angles", args: &["v1", "v2", "v3"], decorators: &[],
                    calls: &["(v2 - v1).angle", "(v1 - v2).angle"],
                    layout: &[],
                    checks: &[], assignments: &[("a1", "(v2 - v1).angle(v3 - v1, pi)"), ("a2", "(v1 - v2).angle(v3 - v2, pi)"), ("a3", "pi - (a1 + a2)")],
                    returns: &["[(a1, 0), (a2, 1), (a3, 2)]"], raises: &[], control_flow: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
                MethodDef { name: "set_uv", args: &["f", "p1", "p2", "p3"], decorators: &[],
                    calls: &["get_tri_angles", "angles_co.sort"],
                    layout: &[],
                    checks: &[("if", "self.rot")], assignments: &[("angles_co", "get_tri_angles(*[f.id_data.vertices[v].co for v in f.vertices])"), ("I", "[i for a, i in angles_co]"), ("uv_layer", "f.id_data.uv_layers.active.data"), ("fuv", "[uv_layer[i].uv for i in f.loop_indices]"), ("fuv[I[2]][:]", "p1"), ("fuv[I[1]][:]", "p2"), ("fuv[I[0]][:]", "p3"), ("fuv[I[2]][:]", "p1"), ("fuv[I[0]][:]", "p2"), ("fuv[I[1]][:]", "p3")],
                    returns: &[], raises: &[], control_flow: &["if"],
                    nested_functions: &[],
                    nested_methods: &[] },
            ] },
        MethodDef { name: "__hash__", args: &["self"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["(self.width, self.height)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "LightMapPack", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "uv.lightmap_pack", bl_label: "Lightmap Pack", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO"],
        attrs: &[("__doc__", "Pack each face's UVs into the UV bounds"), ("bl_idname", "'uv.lightmap_pack'"), ("bl_label", "'Lightmap Pack'"), ("bl_options", "{'UNDO'}"), ("PREF_CONTEXT", "bpy.props.EnumProperty(name='Selection', items=(('SEL_FACES', 'Selected Faces', 'Pack only selected faces'), ('ALL_FACES', 'All Faces', 'Pack all faces in the mesh')))"), ("PREF_PACK_IN_ONE", "BoolProperty(name='Share Texture Space', description='Objects share texture space, map all objects into a single UV map', default=True)"), ("PREF_NEW_UVLAYER", "BoolProperty(name='New UV Map', description='Create a new UV map for every mesh packed', default=False)"), ("PREF_BOX_DIV", "IntProperty(name='Pack Quality', description='Quality of the packing. Higher values will be slower but waste less space', min=1, max=48, default=12)"), ("PREF_MARGIN_DIV", "FloatProperty(name='Margin', description='Size of the margin as a division of the UV', min=0.001, max=1.0, default=0.1)")],
        properties: &[PropertyDef { name: "PREF_CONTEXT", kind: "bpy.props.EnumProperty", args: &[("name", "'Selection'"), ("items", "(('SEL_FACES', 'Selected Faces', 'Pack only selected faces'), ('ALL_FACES', 'All Faces', 'Pack all faces in the mesh'))")] }, PropertyDef { name: "PREF_PACK_IN_ONE", kind: "BoolProperty", args: &[("name", "'Share Texture Space'"), ("description", "'Objects share texture space, map all objects into a single UV map'"), ("default", "True")] }, PropertyDef { name: "PREF_NEW_UVLAYER", kind: "BoolProperty", args: &[("name", "'New UV Map'"), ("description", "'Create a new UV map for every mesh packed'"), ("default", "False")] }, PropertyDef { name: "PREF_BOX_DIV", kind: "IntProperty", args: &[("name", "'Pack Quality'"), ("description", "'Quality of the packing. Higher values will be slower but waste less space'"), ("min", "1"), ("max", "48"), ("default", "12")] }, PropertyDef { name: "PREF_MARGIN_DIV", kind: "FloatProperty", args: &[("name", "'Margin'"), ("description", "'Size of the margin as a division of the UV'"), ("min", "0.001"), ("max", "1.0"), ("default", "0.1")] }],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            calls: &["layout.prop", "layout.prop", "layout.prop", "layout.prop", "layout.prop"],
            layout: &[
                LayoutNode { kind: "set:use_property_split", receiver: "layout", target: "use_property_split", text: "", icon: "", args: "True" },
                LayoutNode { kind: "set:use_property_decorate", receiver: "layout", target: "use_property_decorate", text: "", icon: "", args: "False" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'PREF_CONTEXT')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'PREF_PACK_IN_ONE')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'PREF_NEW_UVLAYER')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'PREF_BOX_DIV')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'PREF_MARGIN_DIV')" },
            ],
            checks: &[("context.active_object.mode", "Eq 'EDIT'"), ("if", "is_editmode")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False"), ("is_editmode", "context.active_object.mode == 'EDIT'")],
            returns: &[], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("ob.type", "Eq 'MESH'")], assignments: &[("ob", "context.active_object")],
            returns: &["ob and ob.type == 'MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["self.as_keywords", "kwargs.pop", "Exception", "int", "unwrap"],
            layout: &[],
            checks: &[("context.active_object.mode", "Eq 'EDIT'"), ("if", "not is_editmode"), ("PREF_CONTEXT", "Eq 'SEL_FACES'"), ("PREF_CONTEXT", "Eq 'ALL_FACES'")], assignments: &[("kwargs", "self.as_keywords()"), ("PREF_CONTEXT", "kwargs.pop('PREF_CONTEXT')"), ("is_editmode", "context.active_object.mode == 'EDIT'"), ("kwargs['PREF_SEL_ONLY']", "False"), ("kwargs['PREF_SEL_ONLY']", "True"), ("kwargs['PREF_SEL_ONLY']", "False"), ("kwargs['PREF_MARGIN_DIV']", "int(1.0 / (kwargs['PREF_MARGIN_DIV'] / 100.0))")],
            returns: &["unwrap(self, context, **kwargs)"], raises: &["Exception('invalid context')"], control_flow: &["if", "if", "if"],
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
    MethodDef { name: "lightmap_uvpack", args: &["meshes", "PREF_SEL_ONLY=True", "PREF_NEW_UVLAYER=False", "PREF_PACK_IN_ONE=False", "PREF_BOX_DIV=8", "PREF_MARGIN_DIV=512"], decorators: &[],
        calls: &["time.time", "face_groups[0].extend", "face_groups.append", "me.uv_layers.new", "me.uv_layers.new", "print", "prettyface", "len", "len", "trylens", "mathutils.kdtree.KDTree", "len", "enumerate", "kd.insert", "kd.balance", "len", "range", "len", "kd.find", "pretty_faces.append", "prettyface", "pretty_faces.append", "prettyface", "kd.find_range", "len", "range", "len", "len", "pretty_faces.append", "prettyface", "sqrt", "sqrt", "sqrt", "print", "lengths.append", "lengths.append", "reversed", "list", "lengths_to_ints.items", "lengths_to_ints.sort", "print", "abs", "abs", "pf.spin", "print", "print", "even_dict.setdefault(w, []).append", "even_dict.setdefault", "odd_dict.setdefault((w, h), []).append", "odd_dict.setdefault", "int", "list", "odd_dict.items", "len", "prettyface", "boxes.pop", "boxes.pop", "pretty_faces.append", "even_dict.setdefault(w, []).append", "even_dict.setdefault", "odd_dict.setdefault((w, h), []).append", "odd_dict.setdefault", "list", "even_dict.items", "boxes.sort", "len", "len", "prettyface", "boxes.pop", "boxes.pop", "boxes.pop", "boxes.pop", "pretty_faces.append", "even_dict.setdefault(w, []).append", "even_dict.setdefault", "len", "pf.spin", "print", "print", "len", "enumerate", "mathutils.geometry.box_pack_2d", "float", "float", "print", "print", "enumerate", "pretty_faces[i].place", "print", "me.update", "print", "'finished all {:.2f} '.format", "time.time"],
        layout: &[],
        checks: &[("if", "not meshes"), ("if", "PREF_PACK_IN_ONE"), ("if", "PREF_SEL_ONLY"), ("if", "PREF_PACK_IN_ONE"), ("if", "PREF_NEW_UVLAYER"), ("if", "not me.uv_layers"), ("if", "not face_sel"), ("f.loop_total", "GtE 4"), ("len(pretty_faces)", "NotEq len(face_sel)"), ("f.loop_total", "Eq 3"), ("if", "added_ids[i]"), ("if", "not nearest or nearest < 0"), ("nearest", "Lt 0"), ("dist", "Lt tri_equality_threshold"), ("len(cluster_tri_ids)", "Gt 1"), ("area", "Gt max_area"), ("area", "Lt min_area"), ("curr_len", "Gt min_len"), ("curr_len / 4.0", "Lt side_len / PREF_MARGIN_DIV"), ("if", "not lengths"), ("d", "Lt bestw_diff"), ("d", "Lt besth_diff"), ("new_w", "Gt new_h"), ("w", "Eq h"), ("float_to_int_factor", "Gt 0"), ("while", "ok"), ("d[1]", "Lt max_int_dimension"), ("len(boxes)", "GtE 2"), ("assert", "w <= h"), ("w", "LtE h"), ("w", "Eq h"), ("d", "Lt max_int_dimension"), ("len(boxes)", "GtE 4"), ("while", "i"), ("pf.width", "NotEq pf.height"), ("if", "d % 2")], assignments: &[("t", "time.time()"), ("face_groups", "[[]]"), ("face_groups", "[]"), ("for me", "meshes"), ("faces", "[f for f in me.polygons if f.select]"), ("faces", "me.polygons[:]"), ("for face_sel", "face_groups"), ("pretty_faces", "[prettyface(f) for f in face_sel if f.loop_total >= 4]"), ("tri_lengths", "[trylens(f) for f in face_sel if f.loop_total == 3]"), ("del", "trylens"), ("kd", "mathutils.kdtree.KDTree(len(tri_lengths))"), ("for (i, (f, lens, o))", "enumerate(tri_lengths)"), ("vector", "(lens[o[0]], lens[o[1]], lens[o[2]])"), ("added_ids", "[False] * len(tri_lengths)"), ("pairs_added", "0"), ("tri_equality_threshold", "1e-05"), ("for i", "range(len(tri_lengths))"), ("tri1", "tri_lengths[i]"), ("(_f1, lens1, lo1)", "tri1"), ("sorted_l", "(lens1[lo1[0]], lens1[lo1[1]], lens1[lo1[2]])"), ("added_ids[i]", "True"), ("(_vec, nearest, dist)", "kd.find(sorted_l, filter=lambda idx: not added_ids[idx])"), ("tri2", "tri_lengths[nearest]"), ("pairs_added", "pairs_added + 1"), ("added_ids[nearest]", "True"), ("cluster_tri_ids", "[idx for _, idx, _ in kd.find_range(sorted_l, tri_equality_threshold) if not added_ids[idx]]"), ("for ci", "range(0, len(cluster_tri_ids) - len(cluster_tri_ids) % 2, 2)"), ("added_ids[cluster_tri_ids[ci]]", "True"), ("added_ids[cluster_tri_ids[ci + 1]]", "True"), ("pairs_added", "pairs_added + 1"), ("max_area", "0.0"), ("min_area", "100000000.0"), ("tot_area", "0"), ("for f", "face_sel"), ("area", "f.area"), ("max_area", "area"), ("min_area", "area"), ("tot_area Add", "area"), ("max_len", "sqrt(max_area)"), ("min_len", "sqrt(min_area)"), ("side_len", "sqrt(tot_area)"), ("curr_len", "max_len"), ("lengths", "[]"), ("curr_len", "curr_len / 2.0"), ("lengths_to_ints", "{}"), ("l_int", "1"), ("for l", "reversed(lengths)"), ("lengths_to_ints[l]", "l_int"), ("l_int Mult", "2"), ("lengths_to_ints", "list(lengths_to_ints.items())"), ("for pf", "pretty_faces"), ("w", "pf.width"), ("h", "pf.height"), ("bestw_diff", "1000000000.0"), ("besth_diff", "1000000000.0"), ("new_w", "0.0"), ("new_h", "0.0"), ("for (l, i)", "lengths_to_ints"), ("d", "abs(l - w)"), ("bestw_diff", "d"), ("new_w", "i"), ("d", "abs(l - h)"), ("besth_diff", "d"), ("new_h", "i"), ("pf.width", "new_w"), ("pf.height", "new_h"), ("even_dict", "{}"), ("odd_dict", "{}"), ("for pf", "pretty_faces"), ("(w, h)", "(pf.width, pf.height)"), ("c", "0"), ("float_to_int_factor", "lengths_to_ints[0][0]"), ("max_int_dimension", "int(side_len / float_to_int_factor / PREF_BOX_DIV)"), ("ok", "True"), ("max_int_dimension", "0.0"), ("ok", "False"), ("ok", "False"), ("for (d, boxes)", "list(odd_dict.items())"), ("ok", "True"), ("c Add", "1"), ("pf_parent", "prettyface([boxes.pop(), boxes.pop()])"), ("(w, h)", "(pf_parent.width, pf_parent.height)"), ("for (d, boxes)", "list(even_dict.items())"), ("ok", "True"), ("c Add", "1"), ("pf_parent", "prettyface([boxes.pop(), boxes.pop(), boxes.pop(), boxes.pop()])"), ("w", "pf_parent.width"), ("del", "even_dict"), ("del", "odd_dict"), ("pretty_faces", "[pf for pf in pretty_faces if not pf.has_parent]"), ("i", "len(pretty_faces)"), ("d", "0"), ("i Sub", "1"), ("pf", "pretty_faces[i]"), ("d Add", "1"), ("boxes2Pack", "[[0.0, 0.0, pf.width, pf.height, i] for i, pf in enumerate(pretty_faces)]"), ("(packWidth, packHeight)", "mathutils.geometry.box_pack_2d(boxes2Pack)"), ("packWidth", "float(packWidth)"), ("packHeight", "float(packHeight)"), ("margin_w", "packWidth / PREF_MARGIN_DIV / packWidth"), ("margin_h", "packHeight / PREF_MARGIN_DIV / packHeight"), ("for (i, box)", "enumerate(boxes2Pack)"), ("for me", "meshes")],
        returns: &[""], raises: &[], control_flow: &["if", "if", "for", "if", "if", "if", "if", "for", "if", "continue", "if", "for", "for", "if", "continue", "if", "break", "if", "if", "for", "for", "if", "if", "while", "if", "break", "if", "for", "for", "for", "if", "if", "if", "for", "if", "if", "while", "for", "if", "while", "if", "for", "if", "while", "while", "if", "if", "for", "for"],
        nested_functions: &["trylens"],
        nested_methods: &[
            MethodDef { name: "trylens", args: &["f"], decorators: &[],
                calls: &["lens.index", "min", "lens.index", "max", "range"],
                layout: &[],
                checks: &[("if", "i != lens_min and i != lens_max"), ("i", "NotEq lens_min"), ("i", "NotEq lens_max")], assignments: &[("cos", "[f.id_data.vertices[v].co for v in f.vertices]"), ("lens", "[(cos[0] - cos[1]).length, (cos[1] - cos[2]).length, (cos[2] - cos[0]).length]"), ("lens_min", "lens.index(min(lens))"), ("lens_max", "lens.index(max(lens))"), ("for i", "range(3)"), ("lens_mid", "i"), ("lens_order", "(lens_min, lens_mid, lens_max)")],
                returns: &["(f, lens, lens_order)"], raises: &[], control_flow: &["for", "if", "break"],
                nested_functions: &[],
                nested_methods: &[] },
        ] },
    MethodDef { name: "unwrap", args: &["operator", "context", "**kwargs"], decorators: &[],
        calls: &["bpy.ops.object.mode_set", "list", "dict.fromkeys", "operator.report", "lightmap_uvpack", "bpy.ops.object.mode_set"],
        layout: &[],
        checks: &[("context.object.mode", "Eq 'EDIT'"), ("if", "is_editmode"), ("obj.type", "Eq 'MESH'"), ("if", "not meshes"), ("if", "is_editmode")], assignments: &[("is_editmode", "context.object and context.object.mode == 'EDIT'"), ("objects", "context.objects_in_mode_unique_data"), ("objects", "context.selected_objects"), ("meshes", "list(dict.fromkeys((me for obj in objects if obj.type == 'MESH' if (me := obj.data).polygons and me.is_editable)))"), ("me", "obj.data")],
        returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["LightMapPack"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(LightMapPack,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "import mathutils"), ("class", "prettyface"), ("function", "lightmap_uvpack"), ("function", "unwrap"), ("import", "from bpy.props import BoolProperty, FloatProperty, IntProperty"), ("class", "LightMapPack"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 2); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "prettyface"); assert!(class_by_name("prettyface").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "LightMapPack"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 7); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 5); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/uvcalc_lightmap.py"); assert_eq!(ORIGINAL_LINES, 691); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
