//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/add_mesh_torus.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons, call
//! sequences, assignments, returns and control flow are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/add_mesh_torus.py";
pub const ORIGINAL_LINES: u32 = 262;
pub const STATUS: &str = "written-partial: bpy host objects, RNA registration and operator execution not modelled; tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &[
    "__future__: annotations",
    "bpy",
    "bpy.types: Operator",
    "bpy.props: BoolProperty, EnumProperty, FloatProperty, IntProperty",
    "bpy.app.translations: pgettext_data as data_",
    "bpy_extras: object_utils",
];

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


pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "AddTorus", bases: &["Operator", "object_utils.AddObjectHelper"], decorators: &[],
        keywords: &[],
        doc: "Construct a torus mesh",
        bl_idname: "mesh.primitive_torus_add", bl_label: "Add Torus", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO", "PRESET"],
        attrs: &[
            ("__doc__", "Construct a torus mesh"),
            ("bl_idname", "'mesh.primitive_torus_add'"),
            ("bl_label", "'Add Torus'"),
            ("bl_options", "{'REGISTER', 'UNDO', 'PRESET'}"),
            ("major_segments: IntProperty(name='Major Segments', description='Number of segments for the main ring of the torus', min=3, max=256, default=48)", ""),
            ("minor_segments: IntProperty(name='Minor Segments', description='Number of segments for the minor ring of the torus', min=3, max=256, default=12)", ""),
            (concat!("mode: EnumProperty(name='Dimensions Mode', items=(('MAJOR_MINOR', 'Major/Minor', ", "'Use the major/minor radii for torus dimensions'), ('EXT_INT', 'Exterior/Interior', ", "'Use the exterior/interior radii for torus dimensions')), update=AddTorus.mode_update_callback)"), ""),
            (concat!("major_radius: FloatProperty(name='Major Radius', description='Radius from the origin to the center of the cross ", "sections', soft_min=0.0, soft_max=100.0, min=0.0, max=10000.0, default=1.0, subtype='DISTANCE', unit='LENGTH')"), ""),
            (concat!("minor_radius: FloatProperty(name='Minor Radius', description=\"Radius of the torus's cross section\", soft_min=0.0, ", "soft_max=100.0, min=0.0, max=10000.0, default=0.25, subtype='DISTANCE', unit='LENGTH')"), ""),
            (concat!("abso_major_rad: FloatProperty(name='Exterior Radius', description='Total Exterior Radius of the torus', ", "soft_min=0.0, soft_max=100.0, min=0.0, max=10000.0, default=1.25, subtype='DISTANCE', unit='LENGTH')"), ""),
            (concat!("abso_minor_rad: FloatProperty(name='Interior Radius', description='Total Interior Radius of the torus', ", "soft_min=0.0, soft_max=100.0, min=0.0, max=10000.0, default=0.75, subtype='DISTANCE', unit='LENGTH')"), ""),
            ("generate_uvs: BoolProperty(name='Generate UVs', description='Generate a default UV map', default=True)", ""),
        ],
        properties: &[
            PropertyDef { name: "major_segments", kind: "IntProperty", args: &[
                ("name", "'Major Segments'"),
                ("description", "'Number of segments for the main ring of the torus'"),
                ("min", "3"),
                ("max", "256"),
                ("default", "48"),
            ] },
            PropertyDef { name: "minor_segments", kind: "IntProperty", args: &[
                ("name", "'Minor Segments'"),
                ("description", "'Number of segments for the minor ring of the torus'"),
                ("min", "3"),
                ("max", "256"),
                ("default", "12"),
            ] },
            PropertyDef { name: "mode", kind: "EnumProperty", args: &[
                ("name", "'Dimensions Mode'"),
                ("items", "(('MAJOR_MINOR', 'Major/Minor', 'Use the major/minor radii for torus dimensions'), ('EXT_INT', 'Exterior/Interior', 'Use the exterior/interior radii for torus dimensions'))"),
                ("update", "AddTorus.mode_update_callback"),
            ] },
            PropertyDef { name: "major_radius", kind: "FloatProperty", args: &[
                ("name", "'Major Radius'"),
                ("description", "'Radius from the origin to the center of the cross sections'"),
                ("soft_min", "0.0"),
                ("soft_max", "100.0"),
                ("min", "0.0"),
                ("max", "10000.0"),
                ("default", "1.0"),
                ("subtype", "'DISTANCE'"),
                ("unit", "'LENGTH'"),
            ] },
            PropertyDef { name: "minor_radius", kind: "FloatProperty", args: &[
                ("name", "'Minor Radius'"),
                ("description", "\"Radius of the torus's cross section\""),
                ("soft_min", "0.0"),
                ("soft_max", "100.0"),
                ("min", "0.0"),
                ("max", "10000.0"),
                ("default", "0.25"),
                ("subtype", "'DISTANCE'"),
                ("unit", "'LENGTH'"),
            ] },
            PropertyDef { name: "abso_major_rad", kind: "FloatProperty", args: &[
                ("name", "'Exterior Radius'"),
                ("description", "'Total Exterior Radius of the torus'"),
                ("soft_min", "0.0"),
                ("soft_max", "100.0"),
                ("min", "0.0"),
                ("max", "10000.0"),
                ("default", "1.25"),
                ("subtype", "'DISTANCE'"),
                ("unit", "'LENGTH'"),
            ] },
            PropertyDef { name: "abso_minor_rad", kind: "FloatProperty", args: &[
                ("name", "'Interior Radius'"),
                ("description", "'Total Interior Radius of the torus'"),
                ("soft_min", "0.0"),
                ("soft_max", "100.0"),
                ("min", "0.0"),
                ("max", "10000.0"),
                ("default", "0.75"),
                ("subtype", "'DISTANCE'"),
                ("unit", "'LENGTH'"),
            ] },
            PropertyDef { name: "generate_uvs", kind: "BoolProperty", args: &[("name", "'Generate UVs'"), ("description", "'Generate a default UV map'"), ("default", "True")] },
        ],
        methods: &[
            MethodDef { name: "mode_update_callback", args: &["self", "_context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("if", "self.mode == 'EXT_INT'"), ("self.mode", "Eq 'EXT_INT'")], assignments: &[("self.abso_major_rad", "self.major_radius + self.minor_radius"), ("self.abso_minor_rad", "self.major_radius - self.minor_radius")],
                returns: &[], raises: &[], control_flow: &["if self.mode == 'EXT_INT'"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "layout.separator()",
                    "layout.prop(self, 'major_segments')",
                    "layout.prop(self, 'minor_segments')",
                    "layout.separator()",
                    "layout.prop(self, 'mode')",
                    "layout.prop(self, 'major_radius')",
                    "layout.prop(self, 'minor_radius')",
                    "layout.prop(self, 'abso_major_rad')",
                    "layout.prop(self, 'abso_minor_rad')",
                    "layout.separator()",
                    "layout.prop(self, 'generate_uvs')",
                    "layout.prop(self, 'align')",
                    "layout.prop(self, 'location')",
                    "layout.prop(self, 'rotation')",
                ],
                layout: &[
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "major_segments", text: "", icon: "", args: "self, 'major_segments'" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "minor_segments", text: "", icon: "", args: "self, 'minor_segments'" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "mode", text: "", icon: "", args: "self, 'mode'" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "major_radius", text: "", icon: "", args: "self, 'major_radius'" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "minor_radius", text: "", icon: "", args: "self, 'minor_radius'" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "abso_major_rad", text: "", icon: "", args: "self, 'abso_major_rad'" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "abso_minor_rad", text: "", icon: "", args: "self, 'abso_minor_rad'" },
                    LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "generate_uvs", text: "", icon: "", args: "self, 'generate_uvs'" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "align", text: "", icon: "", args: "self, 'align'" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "location", text: "", icon: "", args: "self, 'location'" },
                    LayoutNode { kind: "prop", receiver: "layout", target: "rotation", text: "", icon: "", args: "self, 'rotation'" },
                ],
                checks: &[("if", "self.mode == 'MAJOR_MINOR'"), ("self.mode", "Eq 'MAJOR_MINOR'")], assignments: &[("layout", "self.layout"), ("layout.use_property_split", "True"), ("layout.use_property_decorate", "False")],
                returns: &[], raises: &[], control_flow: &["if self.mode == 'MAJOR_MINOR'"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["object_utils.object_add_grid_scale_apply_operator(self, context)", "self.execute(context)"],
                layout: &[],
                checks: &[], assignments: &[],
                returns: &["self.execute(context)"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "add_torus(self.major_radius, self.minor_radius, self.major_segments, self.minor_segments)",
                    "bpy.data.meshes.new(data_('Torus'))",
                    "data_('Torus')",
                    "mesh.vertices.add(len(verts_loc) // 3)",
                    "len(verts_loc)",
                    "len(faces)",
                    "mesh.loops.add(nbr_loops)",
                    "mesh.polygons.add(nbr_polys)",
                    "mesh.vertices.foreach_set('co', verts_loc)",
                    "mesh.polygons.foreach_set('loop_start', range(0, nbr_loops, 4))",
                    "range(0, nbr_loops, 4)",
                    "mesh.loops.foreach_set('vertex_index', faces)",
                    "mesh.shade_flat()",
                    "add_uvs(mesh, self.minor_segments, self.major_segments)",
                    "mesh.update()",
                    "object_utils.object_data_add(context, mesh, operator=self)",
                ],
                layout: &[],
                checks: &[("if", "self.mode == 'EXT_INT'"), ("self.mode", "Eq 'EXT_INT'"), ("if", "self.generate_uvs")], assignments: &[
                    ("extra_helper", "(self.abso_major_rad - self.abso_minor_rad) * 0.5"),
                    ("self.major_radius", "self.abso_minor_rad + extra_helper"),
                    ("self.minor_radius", "extra_helper"),
                    ("(verts_loc, faces)", "add_torus(self.major_radius, self.minor_radius, self.major_segments, self.minor_segments)"),
                    ("mesh", "bpy.data.meshes.new(data_('Torus'))"),
                    ("nbr_loops", "len(faces)"),
                    ("nbr_polys", "nbr_loops // 4"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if self.mode == 'EXT_INT'", "if self.generate_uvs"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
];
pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "add_torus", args: &["major_rad", "minor_rad", "major_seg", "minor_seg"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[
            "range(major_seg)",
            "Matrix.Rotation(major_index / major_seg * pi_2, 3, 'Z')",
            "range(minor_seg)",
            "Vector((major_rad + cos(angle) * minor_rad, 0.0, sin(angle) * minor_rad))",
            "cos(angle)",
            "sin(angle)",
            "verts.extend(vec[:])",
            "faces.extend([i1, i3, i4, i2])",
        ],
        layout: &[],
        checks: &[
            ("if", "minor_index + 1 == minor_seg"),
            ("minor_index + 1", "Eq minor_seg"),
            ("if", "i2 >= tot_verts"),
            ("i2", "GtE tot_verts"),
            ("if", "i3 >= tot_verts"),
            ("i3", "GtE tot_verts"),
            ("if", "i4 >= tot_verts"),
            ("i4", "GtE tot_verts"),
        ], assignments: &[
            ("pi_2", "pi * 2.0"),
            ("verts", "[]"),
            ("faces", "[]"),
            ("i1", "0"),
            ("tot_verts", "major_seg * minor_seg"),
            ("for major_index", "range(major_seg)"),
            ("matrix", "Matrix.Rotation(major_index / major_seg * pi_2, 3, 'Z')"),
            ("for minor_index", "range(minor_seg)"),
            ("angle", "pi_2 * minor_index / minor_seg"),
            ("vec", "matrix @ Vector((major_rad + cos(angle) * minor_rad, 0.0, sin(angle) * minor_rad))"),
            ("i2", "major_index * minor_seg"),
            ("i3", "i1 + minor_seg"),
            ("i4", "i2 + minor_seg"),
            ("i2", "i1 + 1"),
            ("i3", "i1 + minor_seg"),
            ("i4", "i3 + 1"),
            ("i2", "i2 - tot_verts"),
            ("i3", "i3 - tot_verts"),
            ("i4", "i4 - tot_verts"),
            ("i1 Add", "1"),
        ],
        returns: &["(verts, faces)"], raises: &[], control_flow: &[
            "for major_index in range(major_seg)",
            "for minor_index in range(minor_seg)",
            "if minor_index + 1 == minor_seg",
            "if i2 >= tot_verts",
            "if i3 >= tot_verts",
            "if i4 >= tot_verts",
        ],
        other_statements: &["from math import cos, sin, pi", "from mathutils import Vector, Matrix"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "add_uvs", args: &["mesh", "minor_seg", "major_seg"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["mesh.uv_layers.new()", "fmod(0.5, u_step)", "fmod(0.5, v_step)", "range(major_seg)", "range(minor_seg)"],
        layout: &[],
        checks: &[("if", "v_next > v_wrap"), ("v_next", "Gt v_wrap"), ("if", "u_next > u_wrap"), ("u_next", "Gt u_wrap")], assignments: &[
            ("uv_data", "mesh.uv_layers.active.data"),
            ("polygons", "mesh.polygons"),
            ("u_step", "1.0 / major_seg"),
            ("v_step", "1.0 / minor_seg"),
            ("u_init", "0.5 + fmod(0.5, u_step)"),
            ("v_init", "0.5 + fmod(0.5, v_step)"),
            ("u_wrap", "1.0 - u_step / 2.0"),
            ("v_wrap", "1.0 - v_step / 2.0"),
            ("vertex_index", "0"),
            ("u_prev", "u_init"),
            ("u_next", "u_prev + u_step"),
            ("for _major_index", "range(major_seg)"),
            ("v_prev", "v_init"),
            ("v_next", "v_prev + v_step"),
            ("for _minor_index", "range(minor_seg)"),
            ("loops", "polygons[vertex_index].loop_indices"),
            ("uv_data[loops[0]].uv", "(u_prev, v_prev)"),
            ("uv_data[loops[1]].uv", "(u_next, v_prev)"),
            ("uv_data[loops[3]].uv", "(u_prev, v_next)"),
            ("uv_data[loops[2]].uv", "(u_next, v_next)"),
            ("v_prev", "v_next - 1.0"),
            ("v_prev", "v_next"),
            ("v_next", "v_prev + v_step"),
            ("vertex_index Add", "1"),
            ("u_prev", "u_next - 1.0"),
            ("u_prev", "u_next"),
            ("u_next", "u_prev + u_step"),
        ],
        returns: &[], raises: &[], control_flow: &["for _major_index in range(major_seg)", "for _minor_index in range(minor_seg)", "if v_next > v_wrap", "if u_next > u_wrap"],
        other_statements: &["from math import fmod"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["AddTorus"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(AddTorus,)")];
pub const MODULE_ASSIGNMENTS: &[(&str, &str)] = &[("classes", "(AddTorus,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[
    ("import", "from __future__ import annotations"),
    ("import", "import bpy"),
    ("import", "from bpy.types import Operator"),
    ("import", "from bpy.props import BoolProperty, EnumProperty, FloatProperty, IntProperty"),
    ("import", "from bpy.app.translations import pgettext_data as data_"),
    ("import", "from bpy_extras import object_utils"),
    ("function", "add_torus"),
    ("function", "add_uvs"),
    ("class", "AddTorus"),
    ("assign", "classes"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "AddTorus"); assert!(class_by_name("AddTorus").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "AddTorus"); }
    #[test] fn first_function() { assert_eq!(FUNCTIONS[0].name, "add_torus"); assert!(function_by_name("add_torus").is_some()); }
    #[test] fn last_function() { assert_eq!(FUNCTIONS[FUNCTIONS.len() - 1].name, "add_uvs"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("mesh.primitive_torus_add").map(|c| c.name), Some("AddTorus")); assert_eq!(operator_idnames().len(), 1); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 14); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 8); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 6); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn module_assignments_count() { assert_eq!(MODULE_ASSIGNMENTS.len(), 1); }
    #[test] fn script_calls_count() { assert_eq!(SCRIPT_CALLS.len(), 0); }
    #[test] fn top_level_count() { assert_eq!(TOP_LEVEL.len(), 10); assert_eq!(top_level_kinds().len(), 10); }
    #[test] fn apply_assignments() { let mut host = std::collections::HashMap::new(); assert_eq!(apply_module_assignments(&mut host), 1); assert!(host.len() <= 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/add_mesh_torus.py"); assert_eq!(ORIGINAL_LINES, 262); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
