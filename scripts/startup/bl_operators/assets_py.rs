//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/assets.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons, call
//! sequences, assignments, returns and control flow are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/assets.py";
pub const ORIGINAL_LINES: u32 = 200;
pub const STATUS: &str = "written-partial: bpy host objects, RNA registration and operator execution not modelled; tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &[
    "__future__: annotations",
    "bpy",
    "bpy.types: Operator",
    "bpy.app.translations: pgettext_data as data_, pgettext_rpt as rpt_",
    "bpy_extras.asset_utils: SpaceAssetInfo",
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
        name: "AssetBrowserMetadataOperator", bases: &[], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "SpaceAssetInfo.is_asset_browser_poll(context)",
                    "Operator.poll_message_set('Asset metadata from external asset libraries cannot be edited, only assets stored in the current file can')",
                ],
                layout: &[],
                checks: &[("if", "not SpaceAssetInfo.is_asset_browser_poll(context) or not context.asset"), ("if", "not context.asset.local_id")], assignments: &[],
                returns: &["False", "False", "True"], raises: &[], control_flow: &["if not SpaceAssetInfo.is_asset_browser_poll(context) or not context.asset", "if not context.asset.local_id"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ASSET_OT_tag_add", bases: &["AssetBrowserMetadataOperator", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add a new keyword tag to the active asset",
        bl_idname: "asset.tag_add", bl_label: "Add Asset Tag", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Add a new keyword tag to the active asset"), ("bl_idname", "'asset.tag_add'"), ("bl_label", "'Add Asset Tag'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["active_asset.metadata.tags.new(data_('Tag'))", "data_('Tag')"],
                layout: &[],
                checks: &[], assignments: &[("active_asset", "context.asset")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ASSET_OT_tag_remove", bases: &["AssetBrowserMetadataOperator", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Remove an existing keyword tag from the active asset",
        bl_idname: "asset.tag_remove", bl_label: "Remove Asset Tag", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", "Remove an existing keyword tag from the active asset"),
            ("bl_idname", "'asset.tag_remove'"),
            ("bl_label", "'Remove Asset Tag'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["super().poll(context)", "super()", "range(len(asset_metadata.tags))", "len(asset_metadata.tags)"],
                layout: &[],
                checks: &[("if", "not super().poll(context)"), ("asset_metadata.active_tag", "In range(len(asset_metadata.tags))")], assignments: &[("active_asset", "context.asset"), ("asset_metadata", "active_asset.metadata")],
                returns: &["False", "asset_metadata.active_tag in range(len(asset_metadata.tags))"], raises: &[], control_flow: &["if not super().poll(context)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["asset_metadata.tags.remove(tag)"],
                layout: &[],
                checks: &[], assignments: &[("active_asset", "context.asset"), ("asset_metadata", "active_asset.metadata"), ("tag", "asset_metadata.tags[asset_metadata.active_tag]"), ("asset_metadata.active_tag Sub", "1")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ASSET_OT_open_containing_blend_file", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Open the blend file that contains the active asset",
        bl_idname: "asset.open_containing_blend_file", bl_label: "Open Blend File", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[
            ("__doc__", "Open the blend file that contains the active asset"),
            ("bl_idname", "'asset.open_containing_blend_file'"),
            ("bl_label", "'Open Blend File'"),
            ("bl_options", "{'REGISTER'}"),
            ("_process", "None"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "getattr(context, 'asset', None)",
                    "cls.poll_message_set('No asset selected')",
                    "cls.poll_message_set('Selected asset is contained in the current file')",
                    "cls.poll_message_set('Selected asset is stored online')",
                    "cls.poll_message_set('The asset library this asset belongs to is not editable')",
                    "asset.full_library_path.endswith('.asset.blend')",
                    "cls.poll_message_set('Selected asset is contained in a file managed by the asset system, manual edits should be avoided')",
                ],
                layout: &[],
                checks: &[
                    ("if", "not asset"),
                    ("if", "asset.local_id"),
                    ("if", "asset.is_online"),
                    ("if", "not asset.owner_asset_library.is_editable"),
                    ("if", "asset.full_library_path.endswith('.asset.blend')"),
                ], assignments: &[("asset", "getattr(context, 'asset', None)")],
                returns: &["False", "False", "False", "False", "False", "True"], raises: &[], control_flow: &[
                    "if not asset",
                    "if asset.local_id",
                    "if asset.is_online",
                    "if not asset.owner_asset_library.is_editable",
                    "if asset.full_library_path.endswith('.asset.blend')",
                ],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "self.report({'WARNING'}, 'This asset is stored in the current blend file')",
                    "self.open_in_new_blender(asset_lib_path)",
                    "wm.event_timer_add(0.1, window=context.window)",
                    "wm.modal_handler_add(self)",
                ],
                layout: &[],
                checks: &[("if", "asset.local_id")], assignments: &[("asset", "context.asset"), ("asset_lib_path", "asset.full_library_path"), ("wm", "context.window_manager"), ("self._timer", "wm.event_timer_add(0.1, window=context.window)")],
                returns: &["{'CANCELLED'}", "{'RUNNING_MODAL'}"], raises: &[], control_flow: &["if asset.local_id"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "modal", args: &["self", "context", "event"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "self.report({'ERROR'}, 'Unable to find any running process')",
                    "self.cancel(context)",
                    "self._process.poll()",
                    "self.report({'WARNING'}, rpt_('Blender sub-process exited with error code {:d}').format(returncode))",
                    "rpt_('Blender sub-process exited with error code {:d}').format(returncode)",
                    "rpt_('Blender sub-process exited with error code {:d}')",
                    "bpy.ops.asset.library_refresh.poll()",
                    "bpy.ops.asset.library_refresh()",
                    "self.cancel(context)",
                ],
                layout: &[],
                checks: &[
                    ("if", "event.type != 'TIMER'"),
                    ("event.type", "NotEq 'TIMER'"),
                    ("if", "self._process is None"),
                    ("self._process", "Is None"),
                    ("if", "returncode is None"),
                    ("returncode", "Is None"),
                    ("if", "returncode"),
                    ("if", "bpy.ops.asset.library_refresh.poll()"),
                ], assignments: &[("returncode", "self._process.poll()")],
                returns: &["{'PASS_THROUGH'}", "{'CANCELLED'}", "{'RUNNING_MODAL'}", "{'FINISHED'}"], raises: &[], control_flow: &["if event.type != 'TIMER'", "if self._process is None", "if returncode is None", "if returncode", "if bpy.ops.asset.library_refresh.poll()"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "cancel", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["wm.event_timer_remove(self._timer)"],
                layout: &[],
                checks: &[], assignments: &[("wm", "context.window_manager")],
                returns: &[], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "open_in_new_blender", args: &["self", "filepath"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["str(filepath)", "subprocess.Popen(cli_args)"],
                layout: &[],
                checks: &[], assignments: &[("cli_args", "[bpy.app.binary_path, str(filepath)]"), ("self._process", "subprocess.Popen(cli_args)")],
                returns: &[], raises: &[], control_flow: &[],
                other_statements: &["import subprocess"],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ASSET_OT_browse_containing_blend_file", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Open the system's file browser with the blend file that contains the active asset",
        bl_idname: "asset.browse_containing_blend_file", bl_label: "Open File Location", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[
            ("__doc__", "Open the system's file browser with the blend file that contains the active asset"),
            ("bl_idname", "'asset.browse_containing_blend_file'"),
            ("bl_label", "'Open File Location'"),
            ("bl_options", "{'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "getattr(context, 'asset', None)",
                    "cls.poll_message_set('No asset selected')",
                    "cls.poll_message_set('Asset local to the current file, which is not saved anywhere')",
                    "cls.poll_message_set('Selected asset is stored online')",
                ],
                layout: &[],
                checks: &[("if", "not asset"), ("if", "asset.local_id and (not bpy.data.filepath)"), ("if", "asset.is_online")], assignments: &[("asset", "getattr(context, 'asset', None)")],
                returns: &["False", "False", "False", "True"], raises: &[], control_flow: &["if not asset", "if asset.local_id and (not bpy.data.filepath)", "if asset.is_online"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["Path(bpy.data.filepath)", "Path(asset.full_library_path)", "bpy.ops.wm.path_open(filepath=str(asset_path.parent))", "str(asset_path.parent)"],
                layout: &[],
                checks: &[("if", "asset.local_id")], assignments: &[("asset", "context.asset"), ("asset_path", "Path(bpy.data.filepath)"), ("asset_path", "Path(asset.full_library_path)")],
                returns: &["bpy.ops.wm.path_open(filepath=str(asset_path.parent))"], raises: &[], control_flow: &["if asset.local_id"],
                other_statements: &["from pathlib import Path"],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
];
pub const FUNCTIONS: &[MethodDef] = &[];
pub const REGISTERED_CLASSES: &[&str] = &["ASSET_OT_tag_add", "ASSET_OT_tag_remove", "ASSET_OT_open_containing_blend_file", "ASSET_OT_browse_containing_blend_file"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(ASSET_OT_tag_add, ASSET_OT_tag_remove, ASSET_OT_open_containing_blend_file, ASSET_OT_browse_containing_blend_file)")];
pub const MODULE_ASSIGNMENTS: &[(&str, &str)] = &[("classes", "(ASSET_OT_tag_add, ASSET_OT_tag_remove, ASSET_OT_open_containing_blend_file, ASSET_OT_browse_containing_blend_file)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[
    ("import", "from __future__ import annotations"),
    ("import", "import bpy"),
    ("import", "from bpy.types import Operator"),
    ("import", "from bpy.app.translations import pgettext_data as data_, pgettext_rpt as rpt_"),
    ("import", "from bpy_extras.asset_utils import SpaceAssetInfo"),
    ("class", "AssetBrowserMetadataOperator"),
    ("class", "ASSET_OT_tag_add"),
    ("class", "ASSET_OT_tag_remove"),
    ("class", "ASSET_OT_open_containing_blend_file"),
    ("class", "ASSET_OT_browse_containing_blend_file"),
    ("assign", "classes"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 5); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "AssetBrowserMetadataOperator"); assert!(class_by_name("AssetBrowserMetadataOperator").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "ASSET_OT_browse_containing_blend_file"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("asset.tag_add").map(|c| c.name), Some("ASSET_OT_tag_add")); assert_eq!(operator_idnames().len(), 4); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 11); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 4); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn module_assignments_count() { assert_eq!(MODULE_ASSIGNMENTS.len(), 1); }
    #[test] fn script_calls_count() { assert_eq!(SCRIPT_CALLS.len(), 0); }
    #[test] fn top_level_count() { assert_eq!(TOP_LEVEL.len(), 11); assert_eq!(top_level_kinds().len(), 11); }
    #[test] fn apply_assignments() { let mut host = std::collections::HashMap::new(); assert_eq!(apply_module_assignments(&mut host), 1); assert!(host.len() <= 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/assets.py"); assert_eq!(ORIGINAL_LINES, 200); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
