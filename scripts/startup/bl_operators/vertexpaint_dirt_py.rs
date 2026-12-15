//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/vertexpaint_dirt.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/vertexpaint_dirt.py";
pub const ORIGINAL_LINES: u32 = 201;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["applyVertexDirt: mathutils: Vector", "applyVertexDirt: math: acos", "applyVertexDirt: array", "bpy.types: Operator", "bpy.props: FloatProperty, IntProperty, BoolProperty", "math: pi"];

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
        name: "VertexPaintDirt", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "paint.vertex_color_dirt", bl_label: "Dirty Vertex Colors", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Generate a dirt map gradient based on cavity"), ("bl_idname", "'paint.vertex_color_dirt'"), ("bl_label", "'Dirty Vertex Colors'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("blur_strength", "FloatProperty(name='Blur Strength', description='Blur strength per iteration', min=0.01, max=1.0, default=1.0)"), ("blur_iterations", "IntProperty(name='Blur Iterations', description='Number of times to blur the colors (higher blurs more)', min=0, max=40, default=1)"), ("clean_angle", "FloatProperty(name='Highlight Angle', description='Less than 90 limits the angle used in the tonal range', min=0.0, max=pi, default=pi, unit='ROTATION')"), ("dirt_angle", "FloatProperty(name='Dirt Angle', description='Less than 90 limits the angle used in the tonal range', min=0.0, max=pi, default=0.0, unit='ROTATION')"), ("dirt_only", "BoolProperty(name='Dirt Only', description=\"Don't calculate cleans for convex areas\", default=False)"), ("normalize", "BoolProperty(name='Normalize', description='Normalize the colors, increasing the contrast', default=True)")],
        properties: &[PropertyDef { name: "blur_strength", kind: "FloatProperty", args: &[("name", "'Blur Strength'"), ("description", "'Blur strength per iteration'"), ("min", "0.01"), ("max", "1.0"), ("default", "1.0")] }, PropertyDef { name: "blur_iterations", kind: "IntProperty", args: &[("name", "'Blur Iterations'"), ("description", "'Number of times to blur the colors (higher blurs more)'"), ("min", "0"), ("max", "40"), ("default", "1")] }, PropertyDef { name: "clean_angle", kind: "FloatProperty", args: &[("name", "'Highlight Angle'"), ("description", "'Less than 90 limits the angle used in the tonal range'"), ("min", "0.0"), ("max", "pi"), ("default", "pi"), ("unit", "'ROTATION'")] }, PropertyDef { name: "dirt_angle", kind: "FloatProperty", args: &[("name", "'Dirt Angle'"), ("description", "'Less than 90 limits the angle used in the tonal range'"), ("min", "0.0"), ("max", "pi"), ("default", "0.0"), ("unit", "'ROTATION'")] }, PropertyDef { name: "dirt_only", kind: "BoolProperty", args: &[("name", "'Dirt Only'"), ("description", "\"Don't calculate cleans for convex areas\""), ("default", "False")] }, PropertyDef { name: "normalize", kind: "BoolProperty", args: &[("name", "'Normalize'"), ("description", "'Normalize the colors, increasing the contrast'"), ("default", "True")] }],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[("obj.type", "Eq 'MESH'")], assignments: &[("obj", "context.object")],
            returns: &["obj and obj.type == 'MESH'"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["applyVertexDirt"],
            layout: &[],
            checks: &[], assignments: &[("obj", "context.object"), ("mesh", "obj.data"), ("ret", "applyVertexDirt(mesh, self.blur_iterations, self.blur_strength, self.dirt_angle, self.clean_angle, self.dirt_only, self.normalize)")],
            returns: &["ret"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "ensure_active_color_attribute", args: &["me"], decorators: &[],
        calls: &["me.color_attributes.new"],
        layout: &[],
        checks: &[("if", "me.attributes.active_color")], assignments: &[],
        returns: &["me.attributes.active_color", "me.color_attributes.new('Color', 'BYTE_COLOR', 'CORNER')"], raises: &[], control_flow: &["if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "applyVertexDirt", args: &["me", "blur_iterations", "blur_strength", "clamp_dirt", "clamp_clean", "dirt_only", "normalize"], decorators: &[],
        calls: &["array.array", "len", "range", "len", "con[e.vertices[0]].append", "con[e.vertices[1]].append", "enumerate", "Vector", "(me.vertices[c].co - co).normalized", "len", "acos", "no.dot", "max", "min", "range", "enumerate", "len", "min", "max", "ensure_active_color_attribute", "enumerate", "min", "me.update"],
        layout: &[],
        checks: &[("tot_con", "Eq 0"), ("if", "not dirt_only"), ("if", "normalize"), ("tone_range", "Lt 0.0001"), ("if", "not active_color_attribute"), ("active_color_attribute.domain", "Eq 'POINT'"), ("if", "p.hide"), ("if", "use_paint_mask and (not p.select)"), ("if", "dirt_only")], assignments: &[("vert_tone", "array.array('f', [0.0]) * len(me.vertices)"), ("con", "[[] for i in range(len(me.vertices))]"), ("for e", "me.edges"), ("for (i, v)", "enumerate(me.vertices)"), ("vec", "Vector()"), ("no", "v.normal"), ("co", "v.co"), ("for c", "con[i]"), ("vec Add", "(me.vertices[c].co - co).normalized()"), ("tot_con", "len(con[i])"), ("ang", "pi / 2.0"), ("vec Div", "tot_con"), ("ang", "acos(no.dot(vec))"), ("ang", "max(clamp_dirt, ang)"), ("ang", "min(clamp_clean, ang)"), ("vert_tone[i]", "ang"), ("for i", "range(blur_iterations)"), ("orig_vert_tone", "vert_tone[:]"), ("for (j, c)", "enumerate(con)"), ("for v", "c"), ("vert_tone[j] Add", "blur_strength * orig_vert_tone[v]"), ("vert_tone[j] Div", "len(c) * blur_strength + 1"), ("del", "orig_vert_tone"), ("min_tone", "min(vert_tone)"), ("max_tone", "max(vert_tone)"), ("min_tone", "clamp_dirt"), ("max_tone", "clamp_clean"), ("tone_range", "max_tone - min_tone"), ("tone_range", "0.0"), ("tone_range", "1.0 / tone_range"), ("active_color_attribute", "ensure_active_color_attribute(me)"), ("point_domain", "active_color_attribute.domain == 'POINT'"), ("attribute_data", "active_color_attribute.data"), ("use_paint_mask", "me.use_paint_mask"), ("for (i, p)", "enumerate(me.polygons)"), ("for loop_index", "p.loop_indices"), ("loop", "me.loops[loop_index]"), ("v", "loop.vertex_index"), ("col", "attribute_data[v if point_domain else loop_index].color"), ("tone", "vert_tone[v]"), ("tone", "(tone - min_tone) * tone_range"), ("tone", "min(tone, 0.5) * 2.0"), ("col[0]", "tone * col[0]"), ("col[1]", "tone * col[1]"), ("col[2]", "tone * col[2]")],
        returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["for", "for", "for", "if", "if", "for", "for", "for", "if", "if", "if", "for", "if", "continue", "if", "continue", "for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["VertexPaintDirt"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(VertexPaintDirt,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("function", "ensure_active_color_attribute"), ("function", "applyVertexDirt"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import FloatProperty, IntProperty, BoolProperty"), ("import", "from math import pi"), ("class", "VertexPaintDirt"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "VertexPaintDirt"); assert!(class_by_name("VertexPaintDirt").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "VertexPaintDirt"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 6); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/vertexpaint_dirt.py"); assert_eq!(ORIGINAL_LINES, 201); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
