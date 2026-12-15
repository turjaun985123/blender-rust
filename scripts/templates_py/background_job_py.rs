//! Rust data-model equivalent of upstream Blender script `scripts/templates_py/background_job.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order), poll comparisons and call sequences are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/templates_py/background_job.py";
pub const ORIGINAL_LINES: u32 = 118;
pub const STATUS: &str = "written-partial: if logic captured as layout/call/check data, not executable host behaviour; Blender (bpy) host objects not modelled";
pub const IMPORTS: &[&str] = &["bpy"];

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
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "example_function", args: &["text", "save_path", "render_path"], decorators: &[],
        calls: &["bpy.ops.wm.read_factory_settings", "bpy.data.curves.new", "bpy.data.objects.new", "scene.collection.objects.link", "bpy.data.cameras.new", "bpy.data.objects.new", "scene.collection.objects.link", "bpy.data.lights.new", "bpy.data.objects.new", "scene.collection.objects.link", "bpy.context.view_layer.update", "bpy.ops.wm.save_as_mainfile", "bpy.ops.render.render"],
        layout: &[],
        checks: &[], assignments: &[("scene", "bpy.context.scene"), ("txt_data", "bpy.data.curves.new()"), ("txt_ob", "bpy.data.objects.new()"), ("txt_data.body", "text"), ("txt_data.align_x", "CENTER"), ("cam_data", "bpy.data.cameras.new()"), ("cam_ob", "bpy.data.objects.new()"), ("scene.camera", "cam_ob"), ("cam_ob.location", "0.0,0.0,10.0"), ("light_data", "bpy.data.lights.new()"), ("light_ob", "bpy.data.objects.new()"), ("light_ob.location", "2.0,2.0,5.0"), ("render", "scene.render"), ("render.use_file_extension", "True"), ("render.filepath", "render_path")],
        returns: &[], control_flow: &["if"] },
    MethodDef { name: "main", args: &[], decorators: &[],
        calls: &["argv.index", "argparse.ArgumentParser", "parser.add_argument", "parser.add_argument", "parser.add_argument", "parser.parse_args", "parser.print_help", "print", "parser.print_help", "example_function", "print"],
        layout: &[],
        checks: &[("Constant", "NotIn argv")], assignments: &[("argv", "sys.argv"), ("argv", ""), ("argv", "argv[<Slice>]"), ("usage_text", "(('Run blender in background mode with this script:  blender --background --python ' Add __file__) Add ' -- [options]')"), ("parser", "argparse.ArgumentParser()"), ("args", "parser.parse_args()")],
        returns: &[], control_flow: &["if"] },
];
pub const REGISTERED_CLASSES: &[&str] = &[];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[];
pub const SCRIPT_CALLS: &[&str] = &["main"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 0); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
}
