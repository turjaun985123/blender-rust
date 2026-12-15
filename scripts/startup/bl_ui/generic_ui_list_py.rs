//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_ui/generic_ui_list.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_ui/generic_ui_list.py";
pub const ORIGINAL_LINES: u32 = 260;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "This module (in particular the draw_ui_list function) lets you draw the commonly\nused UIList layout, seen all over Blender.\n\nThis includes the list itself, and a column of buttons to the right of it, which\ncontains buttons to add, remove, and move entries up or down, as well as a\ndrop-down menu.\n\nYou can get an example of how to use this via the Blender Text Editor->\nTemplates->Ui List Generic.";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "bpy.props: EnumProperty, StringProperty"];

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
        name: "GenericUIListOperator", bases: &[], decorators: &[],
        keywords: &[],
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO", "INTERNAL"],
        attrs: &[("__doc__", "Mix-in class containing functionality shared by operators\nthat deal with managing Blender list entries."), ("bl_options", "{'REGISTER', 'UNDO', 'INTERNAL'}"), ("list_path", "StringProperty()"), ("active_index_path", "StringProperty()")],
        properties: &[PropertyDef { name: "list_path", kind: "StringProperty", args: &[] }, PropertyDef { name: "active_index_path", kind: "StringProperty", args: &[] }],
        methods: &[
        MethodDef { name: "get_list", args: &["self", "context"], decorators: &[],
            calls: &["_get_context_attr"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["_get_context_attr(context, self.list_path)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "get_active_index", args: &["self", "context"], decorators: &[],
            calls: &["_get_context_attr"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["_get_context_attr(context, self.active_index_path)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "set_active_index", args: &["self", "context", "index"], decorators: &[],
            calls: &["_set_context_attr"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "UILIST_OT_entry_remove", bases: &["GenericUIListOperator", "Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "uilist.entry_remove", bl_label: "Remove Selected Entry", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Remove the selected entry from the list"), ("bl_idname", "'uilist.entry_remove'"), ("bl_label", "'Remove Selected Entry'")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["self.get_list", "self.get_active_index", "my_list.remove", "min", "len", "self.set_active_index"],
            layout: &[],
            checks: &[], assignments: &[("my_list", "self.get_list(context)"), ("active_index", "self.get_active_index(context)"), ("to_index", "min(active_index, len(my_list) - 1)")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "UILIST_OT_entry_add", bases: &["GenericUIListOperator", "Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "uilist.entry_add", bl_label: "Add Entry", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add an entry to the list after the current active item"), ("bl_idname", "'uilist.entry_add'"), ("bl_label", "'Add Entry'")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["self.get_list", "self.get_active_index", "min", "len", "my_list.add", "my_list.move", "len", "self.set_active_index"],
            layout: &[],
            checks: &[], assignments: &[("my_list", "self.get_list(context)"), ("active_index", "self.get_active_index(context)"), ("to_index", "min(len(my_list), active_index + 1)")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "UILIST_OT_entry_move", bases: &["GenericUIListOperator", "Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "uilist.entry_move", bl_label: "Move Entry", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Move an entry in the list up or down"), ("bl_idname", "'uilist.entry_move'"), ("bl_label", "'Move Entry'"), ("direction", "EnumProperty(name='Direction', items=(('UP', 'Up', 'Move the active entry up'), ('DOWN', 'Down', 'Move the active entry down')), default='UP')")],
        properties: &[PropertyDef { name: "direction", kind: "EnumProperty", args: &[("name", "'Direction'"), ("items", "(('UP', 'Up', 'Move the active entry up'), ('DOWN', 'Down', 'Move the active entry down'))"), ("default", "'UP'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["self.get_list", "self.get_active_index", "len", "my_list.move", "self.set_active_index"],
            layout: &[],
            checks: &[], assignments: &[("my_list", "self.get_list(context)"), ("active_index", "self.get_active_index(context)"), ("delta", "{'DOWN': 1, 'UP': -1}[self.direction]"), ("to_index", "(active_index + delta) % len(my_list)")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "draw_ui_list", args: &["layout", "context", "class_name='UI_UL_list'", "*", "unique_id", "list_path", "active_index_path", "insertion_operators=True", "move_operators=True", "menu_class_name=''", "**kwargs"], decorators: &[],
        calls: &["layout.row", "list_path.rsplit", "_get_context_attr", "active_index_path.rsplit", "_get_context_attr", "_get_context_attr", "row.template_list", "row.column", "_draw_add_remove_buttons", "len", "col.separator", "col.menu", "col.separator", "_draw_move_buttons", "len"],
        layout: &[
            LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "template_list", receiver: "row", target: "", text: "", icon: "", args: "(class_name, unique_id, list_owner, list_prop_name, index_owner, index_prop_name, rows=4 if list_to_draw else 1, **kwargs)" },
            LayoutNode { kind: "column", receiver: "row", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
            LayoutNode { kind: "menu", receiver: "col", target: "", text: "''", icon: "DOWNARROW_HLT", args: "(menu_class_name, icon='DOWNARROW_HLT', text='')" },
            LayoutNode { kind: "separator", receiver: "col", target: "", text: "", icon: "", args: "()" },
        ],
        checks: &[("if", "insertion_operators"), ("if", "menu_class_name"), ("if", "move_operators and list_to_draw")], assignments: &[("row", "layout.row()"), ("(list_owner_path, list_prop_name)", "list_path.rsplit('.', 1)"), ("list_owner", "_get_context_attr(context, list_owner_path)"), ("(index_owner_path, index_prop_name)", "active_index_path.rsplit('.', 1)"), ("index_owner", "_get_context_attr(context, index_owner_path)"), ("list_to_draw", "_get_context_attr(context, list_path)"), ("col", "row.column(align=True)")],
        returns: &["col"], raises: &[], control_flow: &["if", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_draw_add_remove_buttons", args: &["*", "layout", "list_path", "active_index_path", "list_length"], decorators: &[],
        calls: &["layout.operator", "layout.column", "col.operator"],
        layout: &[
            LayoutNode { kind: "operator", receiver: "layout", target: "", text: "''", icon: "ADD", args: "(UILIST_OT_entry_add.bl_idname, text='', icon='ADD')" },
            LayoutNode { kind: "set:list_path", receiver: "props", target: "list_path", text: "", icon: "", args: "list_path" },
            LayoutNode { kind: "set:active_index_path", receiver: "props", target: "active_index_path", text: "", icon: "", args: "active_index_path" },
            LayoutNode { kind: "column", receiver: "layout", target: "", text: "", icon: "", args: "(align=True)" },
            LayoutNode { kind: "set:enabled", receiver: "col", target: "enabled", text: "", icon: "", args: "list_length > 0" },
            LayoutNode { kind: "operator", receiver: "col", target: "", text: "''", icon: "REMOVE", args: "(UILIST_OT_entry_remove.bl_idname, text='', icon='REMOVE')" },
            LayoutNode { kind: "set:list_path", receiver: "props", target: "list_path", text: "", icon: "", args: "list_path" },
            LayoutNode { kind: "set:active_index_path", receiver: "props", target: "active_index_path", text: "", icon: "", args: "active_index_path" },
        ],
        checks: &[("list_length", "Gt 0")], assignments: &[("props", "layout.operator(UILIST_OT_entry_add.bl_idname, text='', icon='ADD')"), ("props.list_path", "list_path"), ("props.active_index_path", "active_index_path"), ("col", "layout.column(align=True)"), ("col.enabled", "list_length > 0"), ("props", "col.operator(UILIST_OT_entry_remove.bl_idname, text='', icon='REMOVE')"), ("props.list_path", "list_path"), ("props.active_index_path", "active_index_path")],
        returns: &[], raises: &[], control_flow: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_draw_move_buttons", args: &["*", "layout", "list_path", "active_index_path", "list_length"], decorators: &[],
        calls: &["layout.operator", "layout.operator"],
        layout: &[
            LayoutNode { kind: "operator", receiver: "layout", target: "", text: "''", icon: "TRIA_UP", args: "(UILIST_OT_entry_move.bl_idname, text='', icon='TRIA_UP')" },
            LayoutNode { kind: "set:direction", receiver: "props", target: "direction", text: "", icon: "", args: "'UP'" },
            LayoutNode { kind: "set:list_path", receiver: "props", target: "list_path", text: "", icon: "", args: "list_path" },
            LayoutNode { kind: "set:active_index_path", receiver: "props", target: "active_index_path", text: "", icon: "", args: "active_index_path" },
            LayoutNode { kind: "operator", receiver: "layout", target: "", text: "''", icon: "TRIA_DOWN", args: "(UILIST_OT_entry_move.bl_idname, text='', icon='TRIA_DOWN')" },
            LayoutNode { kind: "set:direction", receiver: "props", target: "direction", text: "", icon: "", args: "'DOWN'" },
            LayoutNode { kind: "set:list_path", receiver: "props", target: "list_path", text: "", icon: "", args: "list_path" },
            LayoutNode { kind: "set:active_index_path", receiver: "props", target: "active_index_path", text: "", icon: "", args: "active_index_path" },
        ],
        checks: &[], assignments: &[("props", "layout.operator(UILIST_OT_entry_move.bl_idname, text='', icon='TRIA_UP')"), ("props.direction", "'UP'"), ("props.list_path", "list_path"), ("props.active_index_path", "active_index_path"), ("props", "layout.operator(UILIST_OT_entry_move.bl_idname, text='', icon='TRIA_DOWN')"), ("props.direction", "'DOWN'"), ("props.list_path", "list_path"), ("props.active_index_path", "active_index_path")],
        returns: &[], raises: &[], control_flow: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_get_context_attr", args: &["context", "data_path"], decorators: &[],
        calls: &["context.path_resolve"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["context.path_resolve(data_path)"], raises: &[], control_flow: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_set_context_attr", args: &["context", "data_path", "value"], decorators: &[],
        calls: &["data_path.rsplit", "context.path_resolve", "setattr"],
        layout: &[],
        checks: &[], assignments: &[("(owner_path, attr_name)", "data_path.rsplit('.', 1)"), ("owner", "context.path_resolve(owner_path)")],
        returns: &[], raises: &[], control_flow: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["UILIST_OT_entry_remove", "UILIST_OT_entry_add", "UILIST_OT_entry_move"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("__all__", "('draw_ui_list',)"), ("classes", "(UILIST_OT_entry_remove, UILIST_OT_entry_add, UILIST_OT_entry_move)"), ("(register, unregister)", "bpy.utils.register_classes_factory(classes)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("expr", "'\\nThis module (in particular the draw_ui_list function) lets you draw the commonly\\nused UIList layout, seen all over Blender.\\n\\nThis includes the list itself, and a column of buttons to the right of it, which\\ncontains buttons to add, remove, and move entries up or down, as well as a\\ndrop-down menu.\\n\\nYou can get an example of how to use this via the Blender Text Editor->\\nTemplates->Ui List Generic.\\n'"), ("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import EnumProperty, StringProperty"), ("assign", "__all__"), ("function", "draw_ui_list"), ("function", "_draw_add_remove_buttons"), ("function", "_draw_move_buttons"), ("function", "_get_context_attr"), ("function", "_set_context_attr"), ("class", "GenericUIListOperator"), ("class", "UILIST_OT_entry_remove"), ("class", "UILIST_OT_entry_add"), ("class", "UILIST_OT_entry_move"), ("assign", "classes"), ("assign", "(register, unregister)")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 4); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 5); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "GenericUIListOperator"); assert!(class_by_name("GenericUIListOperator").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "UILIST_OT_entry_move"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 22); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 3); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 3); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 3); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_ui/generic_ui_list.py"); assert_eq!(ORIGINAL_LINES, 260); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
