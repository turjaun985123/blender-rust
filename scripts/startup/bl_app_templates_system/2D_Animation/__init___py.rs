//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_app_templates_system/2D_Animation/__init__.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons, call
//! sequences, assignments, returns and control flow are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_app_templates_system/2D_Animation/__init__.py";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: bpy host objects, app-template handlers and registration not modelled; tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.app.handlers: persistent"];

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
    MethodDef { name: "update_factory_startup_screens", args: &[], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[
            ("if", "area.type == 'PROPERTIES'"),
            ("area.type", "Eq 'PROPERTIES'"),
            ("if", "area.type == 'DOPESHEET_EDITOR'"),
            ("area.type", "Eq 'DOPESHEET_EDITOR'"),
            ("if", "area.type == 'VIEW_3D'"),
            ("area.type", "Eq 'VIEW_3D'"),
        ], assignments: &[
            ("screen", "bpy.data.screens['2D Animation']"),
            ("for area", "screen.areas"),
            ("space", "area.spaces.active"),
            ("space.context", "'TOOL'"),
            ("space", "area.spaces.active"),
            ("space.show_region_ui", "True"),
            ("screen", "bpy.data.screens['2D Full Canvas']"),
            ("for area", "screen.areas"),
            ("space", "area.spaces.active"),
            ("space.shading.type", "'MATERIAL'"),
            ("space.shading.use_scene_world", "True"),
        ],
        returns: &[], raises: &[], control_flow: &["for area in screen.areas", "if area.type == 'PROPERTIES'", "if area.type == 'DOPESHEET_EDITOR'", "for area in screen.areas", "if area.type == 'VIEW_3D'"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "update_factory_startup_scenes", args: &[], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[("for scene", "bpy.data.scenes"), ("scene.tool_settings.use_keyframe_insert_auto", "True"), ("scene.tool_settings.gpencil_sculpt.use_scale_thickness", "True")],
        returns: &[], raises: &[], control_flow: &["for scene in bpy.data.scenes"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "update_factory_startup_grease_pencils", args: &[], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[("for grease_pencil", "bpy.data.grease_pencils"), ("grease_pencil.onion_keyframe_type", "'ALL'")],
        returns: &[], raises: &[], control_flow: &["for grease_pencil in bpy.data.grease_pencils"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "load_handler", args: &["_"], decorators: &["persistent"],
        doc: "", return_annotation: "",
        calls: &["update_factory_startup_screens()", "update_factory_startup_scenes()", "update_factory_startup_grease_pencils()"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "register", args: &[], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["bpy.app.handlers.load_factory_startup_post.append(load_handler)"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["bpy.app.handlers.load_factory_startup_post.remove(load_handler)"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &[];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[];
pub const MODULE_ASSIGNMENTS: &[(&str, &str)] = &[];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[
    ("import", "import bpy"),
    ("import", "from bpy.app.handlers import persistent"),
    ("function", "update_factory_startup_screens"),
    ("function", "update_factory_startup_scenes"),
    ("function", "update_factory_startup_grease_pencils"),
    ("function", "load_handler"),
    ("function", "register"),
    ("function", "unregister"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 0); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 6); }
    #[test] fn first_function() { assert_eq!(FUNCTIONS[0].name, "update_factory_startup_screens"); assert!(function_by_name("update_factory_startup_screens").is_some()); }
    #[test] fn last_function() { assert_eq!(FUNCTIONS[FUNCTIONS.len() - 1].name, "unregister"); }
    #[test] fn idname_lookup() { assert_eq!(operator_idnames().len(), 0); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 6); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 0); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 0); }
    #[test] fn module_assignments_count() { assert_eq!(MODULE_ASSIGNMENTS.len(), 0); }
    #[test] fn script_calls_count() { assert_eq!(SCRIPT_CALLS.len(), 0); }
    #[test] fn top_level_count() { assert_eq!(TOP_LEVEL.len(), 8); assert_eq!(top_level_kinds().len(), 8); }
    #[test] fn apply_assignments() { let mut host = std::collections::HashMap::new(); assert_eq!(apply_module_assignments(&mut host), 0); assert!(host.len() <= 0); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_app_templates_system/2D_Animation/__init__.py"); assert_eq!(ORIGINAL_LINES, 56); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
