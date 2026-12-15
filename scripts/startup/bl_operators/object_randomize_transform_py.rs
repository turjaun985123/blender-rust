//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/object_randomize_transform.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/object_randomize_transform.py";
pub const ORIGINAL_LINES: u32 = 183;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy.types: Operator", "mathutils: Vector", "randomize_selected: random", "randomize_selected: random: uniform", "bpy.props: BoolProperty, FloatVectorProperty, IntProperty"];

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
        name: "RandomizeLocRotSize", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Randomize objects location, rotation, and scale",
        bl_idname: "object.randomize_transform", bl_label: "Randomize Transform", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Randomize objects location, rotation, and scale"), ("bl_idname", "'object.randomize_transform'"), ("bl_label", "'Randomize Transform'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("random_seed: IntProperty(name='Random Seed', description='Seed value for the random generator', min=0, max=10000, default=0)", ""), ("use_delta: BoolProperty(name='Transform Delta', description='Randomize delta transform values instead of regular transform', default=False)", ""), ("use_loc: BoolProperty(name='Randomize Location', description='Randomize the location values', default=True)", ""), ("loc: FloatVectorProperty(name='Location', description='Maximum distance the objects can spread over each axis', min=-100.0, max=100.0, default=(0.0, 0.0, 0.0), subtype='TRANSLATION')", ""), ("use_rot: BoolProperty(name='Randomize Rotation', description='Randomize the rotation values', default=True)", ""), ("rot: FloatVectorProperty(name='Rotation', description='Maximum rotation over each axis', min=-3.141592, max=+3.141592, default=(0.0, 0.0, 0.0), subtype='EULER')", ""), ("use_scale: BoolProperty(name='Randomize Scale', description='Randomize the scale values', default=True)", ""), ("scale_even: BoolProperty(name='Scale Even', description='Use the same scale value for all axis', default=False)", ""), ("scale: FloatVectorProperty(name='Scale', description='Maximum scale randomization over each axis', min=-100.0, max=100.0, default=(1.0, 1.0, 1.0))", "")],
        properties: &[
            PropertyDef { name: "random_seed", kind: "IntProperty", args: &[("name", "'Random Seed'"), ("description", "'Seed value for the random generator'"), ("min", "0"), ("max", "10000"), ("default", "0")] },
            PropertyDef { name: "use_delta", kind: "BoolProperty", args: &[("name", "'Transform Delta'"), ("description", "'Randomize delta transform values instead of regular transform'"), ("default", "False")] },
            PropertyDef { name: "use_loc", kind: "BoolProperty", args: &[("name", "'Randomize Location'"), ("description", "'Randomize the location values'"), ("default", "True")] },
            PropertyDef { name: "loc", kind: "FloatVectorProperty", args: &[("name", "'Location'"), ("description", "'Maximum distance the objects can spread over each axis'"), ("min", "-100.0"), ("max", "100.0"), ("default", "(0.0, 0.0, 0.0)"), ("subtype", "'TRANSLATION'")] },
            PropertyDef { name: "use_rot", kind: "BoolProperty", args: &[("name", "'Randomize Rotation'"), ("description", "'Randomize the rotation values'"), ("default", "True")] },
            PropertyDef { name: "rot", kind: "FloatVectorProperty", args: &[("name", "'Rotation'"), ("description", "'Maximum rotation over each axis'"), ("min", "-3.141592"), ("max", "+3.141592"), ("default", "(0.0, 0.0, 0.0)"), ("subtype", "'EULER'")] },
            PropertyDef { name: "use_scale", kind: "BoolProperty", args: &[("name", "'Randomize Scale'"), ("description", "'Randomize the scale values'"), ("default", "True")] },
            PropertyDef { name: "scale_even", kind: "BoolProperty", args: &[("name", "'Scale Even'"), ("description", "'Use the same scale value for all axis'"), ("default", "False")] },
            PropertyDef { name: "scale", kind: "FloatVectorProperty", args: &[("name", "'Scale'"), ("description", "'Maximum scale randomization over each axis'"), ("min", "-100.0"), ("max", "100.0"), ("default", "(1.0, 1.0, 1.0)")] },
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
            calls: &["Vector(self.rot)", "randomize_selected(context, seed, delta, loc, rot, scale, scale_even, scale_min)"],
            layout: &[],
            checks: &[("ifexp", "not self.use_loc"), ("ifexp", "not self.use_rot"), ("ifexp", "not self.use_scale")], assignments: &[("seed", "self.random_seed"), ("delta", "self.use_delta"), ("loc", "None if not self.use_loc else self.loc"), ("rot", "None if not self.use_rot else Vector(self.rot)"), ("scale", "None if not self.use_scale else self.scale"), ("scale_even", "self.scale_even"), ("scale_min", "0")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "randomize_selected", args: &["context", "seed", "delta", "loc", "rot", "scale", "scale_even", "_scale_min"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["random.seed(seed)", "rand_vec(loc)", "rand_vec(loc)", "uniform(0.0, 0.0)", "uniform(0.0, 0.0)", "uniform(0.0, 0.0)", "rand_vec(rot)", "uniform(0.0, 0.0)", "uniform(0.0, 0.0)", "uniform(0.0, 0.0)", "uniform(-scale[0] + 2.0, scale[0])", "uniform(-scale[1] + 2.0, scale[1])", "uniform(-scale[2] + 2.0, scale[2])", "uniform(0.0, 0.0)", "uniform(0.0, 0.0)", "uniform(0.0, 0.0)"],
        layout: &[],
        checks: &[("if", "loc"), ("if", "delta"), ("if", "rot"), ("if", "rotation_mode in {'QUATERNION', 'AXIS_ANGLE'}"), ("if", "delta"), ("if", "scale"), ("if", "delta"), ("if", "scale_even"), ("if", "delta")], assignments: &[("for obj", "context.selected_objects"), ("obj.delta_location +=", "rand_vec(loc)"), ("obj.location +=", "rand_vec(loc)"), ("vec", "rand_vec(rot)"), ("rotation_mode", "obj.rotation_mode"), ("obj.rotation_mode", "'XYZ'"), ("obj.delta_rotation_euler[0] +=", "vec[0]"), ("obj.delta_rotation_euler[1] +=", "vec[1]"), ("obj.delta_rotation_euler[2] +=", "vec[2]"), ("obj.rotation_euler[0] +=", "vec[0]"), ("obj.rotation_euler[1] +=", "vec[1]"), ("obj.rotation_euler[2] +=", "vec[2]"), ("obj.rotation_mode", "rotation_mode"), ("(org_sca_x, org_sca_y, org_sca_z)", "obj.delta_scale"), ("(org_sca_x, org_sca_y, org_sca_z)", "obj.scale"), ("(sca_x, sca_y, sca_z)", "(uniform(-scale[0] + 2.0, scale[0]), uniform(-scale[1] + 2.0, scale[1]), uniform(-scale[2] + 2.0, scale[2]))"), ("aX", "sca_x * org_sca_x"), ("aY", "sca_x * org_sca_y"), ("aZ", "sca_x * org_sca_z"), ("aX", "sca_x * org_sca_x"), ("aY", "sca_y * org_sca_y"), ("aZ", "sca_z * org_sca_z"), ("obj.delta_scale", "(aX, aY, aZ)"), ("obj.scale", "(aX, aY, aZ)")],
        returns: &[], raises: &[], control_flow: &["for obj in context.selected_objects", "if loc", "if delta", "if rot", "if rotation_mode in {'QUATERNION', 'AXIS_ANGLE'}", "if delta", "if scale", "if delta", "if scale_even", "if delta"],
        other_statements: &["import random", "from random import uniform", "(uniform(0.0, 0.0), uniform(0.0, 0.0), uniform(0.0, 0.0))"],
        nested_functions: &["rand_vec"],
        nested_methods: &[
            MethodDef { name: "rand_vec", args: &["vec_range"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["Vector((uniform(-val, val) for val in vec_range))", "uniform(-val, val)"],
                layout: &[],
                checks: &[], assignments: &[("for val", "vec_range")],
                returns: &["Vector((uniform(-val, val) for val in vec_range))"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ] },
];
pub const REGISTERED_CLASSES: &[&str] = &["RandomizeLocRotSize"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(RandomizeLocRotSize,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "from bpy.types import Operator"), ("import", "from mathutils import Vector"), ("function", "randomize_selected"), ("import", "from bpy.props import BoolProperty, FloatVectorProperty, IntProperty"), ("class", "RandomizeLocRotSize"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "RandomizeLocRotSize"); assert!(class_by_name("RandomizeLocRotSize").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "RandomizeLocRotSize"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("object.randomize_transform").map(|c| c.name), Some("RandomizeLocRotSize")); assert_eq!(operator_idnames().len(), 1); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 9); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 3); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/object_randomize_transform.py"); assert_eq!(ORIGINAL_LINES, 183); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
