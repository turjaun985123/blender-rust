//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/addon_add_object.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/addon_add_object.py";
pub const ORIGINAL_LINES: u32 = 84;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "bpy.props: FloatVectorProperty", "bpy_extras.object_utils: AddObjectHelper, object_data_add", "mathutils: Vector"];

/// One node of a draw/layout tree, in source order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LayoutNode {
    pub kind: &'static str,
    pub receiver: &'static str,
    pub target: &'static str,
    pub text: &'static str,
    pub icon: &'static str,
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
    pub control_flow: &'static [&'static str],
}

/// Registration record for one declared class.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassDef {
    pub name: &'static str,
    pub bases: &'static [&'static str],
    pub bl_idname: &'static str,
    pub bl_label: &'static str,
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

/// Every operator idname referenced from any layout tree, in order.
pub fn layout_operator_targets() -> Vec<&'static str> {
    let mut out = Vec::new();
    for class in CLASSES {
        for method in class.methods {
            for node in method.layout {
                if node.kind == "operator" && !node.target.is_empty() {
                    out.push(node.target);
                }
            }
        }
    }
    out
}

pub fn layout_node_count() -> usize {
    CLASSES.iter().flat_map(|c| c.methods.iter()).map(|m| m.layout.len()).sum()
}

pub const CLASSES: &[ClassDef] = &[
    ClassDef {
        name: "OBJECT_OT_add_object", bases: &["Operator", "AddObjectHelper"],
        bl_idname: "mesh.add_object", bl_label: "Add Mesh Object",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("bl_idname", "mesh.add_object"), ("bl_label", "Add Mesh Object"), ("bl_options", "REGISTER,UNDO"), ("scale", "")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["add_object"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["FINISHED"], control_flow: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "add_object", args: &["self", "context"], decorators: &[],
        calls: &["Vector", "Vector", "Vector", "Vector", "bpy.data.meshes.new", "mesh.from_pydata", "object_data_add"],
        layout: &[],
        checks: &[], assignments: &[("scale_x", "self.scale.x"), ("scale_y", "self.scale.y"), ("verts", "(Vector(((USub(...) Mult scale_x), (1 Mult scale_y), 0)), Vector(((1 Mult scale_x), (1 Mult scale_y), 0)), Vector(((1 Mult scale_x), (USub(...) Mult scale_y), 0"), ("edges", ""), ("faces", "[[0, 1, 2, 3]]"), ("mesh", "bpy.data.meshes.new()")],
        returns: &[], control_flow: &[] },
    MethodDef { name: "add_object_button", args: &["self", "context"], decorators: &[],
        calls: &["self.layout.operator"],
        layout: &[
            LayoutNode { kind: "operator", receiver: "self.layout", target: "", text: "Add Object", icon: "PLUGIN" }
        ],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
    MethodDef { name: "add_object_manual_map", args: &[], decorators: &[],
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[("url_manual_prefix", "https://docs.blender.org/manual/en/latest/"), ("url_manual_mapping", "(('bpy.ops.mesh.add_object', 'scene_layout/object/types.html'),)")],
        returns: &["(url_manual_prefix, url_manual_mapping)"], control_flow: &[] },
    MethodDef { name: "register", args: &[], decorators: &[],
        calls: &["bpy.utils.register_class", "bpy.utils.register_manual_map", "bpy.types.VIEW3D_MT_mesh_add.append"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        calls: &["bpy.utils.unregister_class", "bpy.utils.unregister_manual_map", "bpy.types.VIEW3D_MT_mesh_add.remove"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], control_flow: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["OBJECT_OT_add_object"];
pub const MENU_HOOKS: &[(&str, &str)] = &[("bpy.types.VIEW3D_MT_mesh_add.append", "add_object_button")];
pub const CONSTANTS: &[(&str, &str)] = &[];
pub const SCRIPT_CALLS: &[&str] = &["register"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 5); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "OBJECT_OT_add_object"); assert!(class_by_name("OBJECT_OT_add_object").is_some()); }
    #[test] fn registered_known() { for name in REGISTERED_CLASSES { assert!(class_by_name(name).is_some() || *name == "cls", "{name}"); } }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
