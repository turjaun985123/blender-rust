//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/bone_selection_sets.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons, call
//! sequences, assignments, returns and control flow are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/bone_selection_sets.py";
pub const ORIGINAL_LINES: u32 = 443;
pub const STATUS: &str = "written-partial: bpy host objects, RNA registration and operator execution not modelled; tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator, PropertyGroup", "bpy.props: StringProperty, IntProperty, EnumProperty, BoolProperty, CollectionProperty"];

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
        name: "SelectionEntry", bases: &["PropertyGroup"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__slots__", "()"), ("name: StringProperty(name='Bone Name', override={'LIBRARY_OVERRIDABLE'})", "")],
        properties: &[
            PropertyDef { name: "name", kind: "StringProperty", args: &[("name", "'Bone Name'"), ("override", "{'LIBRARY_OVERRIDABLE'}")] },
        ],
        methods: &[],
        nested_classes: &[],
    },
    ClassDef {
        name: "SelectionSet", bases: &["PropertyGroup"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[
            ("__slots__", "()"),
            ("name: StringProperty(name='Set Name', override={'LIBRARY_OVERRIDABLE'})", ""),
            ("bone_ids: CollectionProperty(type=SelectionEntry, override={'LIBRARY_OVERRIDABLE', 'USE_INSERTION'})", ""),
            ("is_selected: BoolProperty(name='Include this selection set when copying to the clipboard. If none are specified, all sets will be copied.', override={'LIBRARY_OVERRIDABLE'})", ""),
        ],
        properties: &[
            PropertyDef { name: "name", kind: "StringProperty", args: &[("name", "'Set Name'"), ("override", "{'LIBRARY_OVERRIDABLE'}")] },
            PropertyDef { name: "bone_ids", kind: "CollectionProperty", args: &[("type", "SelectionEntry"), ("override", "{'LIBRARY_OVERRIDABLE', 'USE_INSERTION'}")] },
            PropertyDef { name: "is_selected", kind: "BoolProperty", args: &[
                ("name", "'Include this selection set when copying to the clipboard. If none are specified, all sets will be copied.'"),
                ("override", "{'LIBRARY_OVERRIDABLE'}"),
            ] },
        ],
        methods: &[],
        nested_classes: &[],
    },
    ClassDef {
        name: "_PoseModeOnlyMixin", bases: &[], decorators: &[],
        keywords: &[],
        doc: "Operator only available for objects of type armature in pose mode.",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Operator only available for objects of type armature in pose mode.")],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("context.object.type", "Eq 'ARMATURE'"), ("context.mode", "Eq 'POSE'")], assignments: &[],
                returns: &["context.object and context.object.type == 'ARMATURE' and (context.mode == 'POSE')"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "_NeedSelSetMixin", bases: &["_PoseModeOnlyMixin"], decorators: &[],
        keywords: &[],
        doc: "Operator only available if the armature has a selected selection set.",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Operator only available if the armature has a selected selection set.")],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["super().poll(context)", "super()", "len(arm.selection_sets)"],
                layout: &[],
                checks: &[("if", "not super().poll(context)"), ("0", "LtE arm.active_selection_set Lt len(arm.selection_sets)")], assignments: &[("arm", "context.object")],
                returns: &["False", "0 <= arm.active_selection_set < len(arm.selection_sets)"], raises: &[], control_flow: &["if not super().poll(context)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_delete_all", bases: &["_PoseModeOnlyMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_delete_all", bl_label: "Delete All Sets", bl_description: "Remove all Selection Sets from this Armature",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_delete_all'"),
            ("bl_label", "'Delete All Sets'"),
            ("bl_description", "'Remove all Selection Sets from this Armature'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["arm.selection_sets.clear()"],
                layout: &[],
                checks: &[], assignments: &[("arm", "context.object")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_remove_bones", bases: &["_PoseModeOnlyMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_remove_bones", bl_label: "Remove Selected Bones from All Sets", bl_description: "Remove the selected bones from all Selection Sets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_remove_bones'"),
            ("bl_label", "'Remove Selected Bones from All Sets'"),
            ("bl_description", "'Remove the selected bones from all Selection Sets'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["selset.bone_ids.find(bone.name)", "selset.bone_ids.remove(idx)"],
                layout: &[],
                checks: &[("if", "bone.name in selset.bone_ids"), ("bone.name", "In selset.bone_ids")], assignments: &[("arm", "context.object"), ("for bone", "context.selected_pose_bones"), ("for selset", "arm.selection_sets"), ("idx", "selset.bone_ids.find(bone.name)")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for bone in context.selected_pose_bones", "for selset in arm.selection_sets", "if bone.name in selset.bone_ids"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_move", bases: &["_NeedSelSetMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_move", bl_label: "Move Selection Set in List", bl_description: "Move the active Selection Set up/down the list of sets",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_move'"),
            ("bl_label", "'Move Selection Set in List'"),
            ("bl_description", "'Move the active Selection Set up/down the list of sets'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
            (concat!("direction: EnumProperty(name='Move Direction', description='Direction to move the active Selection Set: UP ", "(default) or DOWN', items=[('UP', 'Up', '', -1), ('DOWN', 'Down', '', 1)], default='UP', options={'HIDDEN'})"), ""),
        ],
        properties: &[
            PropertyDef { name: "direction", kind: "EnumProperty", args: &[
                ("name", "'Move Direction'"),
                ("description", "'Direction to move the active Selection Set: UP (default) or DOWN'"),
                ("items", "[('UP', 'Up', '', -1), ('DOWN', 'Down', '', 1)]"),
                ("default", "'UP'"),
                ("options", "{'HIDDEN'}"),
            ] },
        ],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["super().poll(context)", "super()", "len(arm.selection_sets)"],
                layout: &[],
                checks: &[("if", "not super().poll(context)"), ("len(arm.selection_sets)", "Gt 1")], assignments: &[("arm", "context.object")],
                returns: &["False", "len(arm.selection_sets) > 1"], raises: &[], control_flow: &["if not super().poll(context)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["len(arm.selection_sets)", "arm.selection_sets.move(active_idx, new_idx)"],
                layout: &[],
                checks: &[("self.direction", "Eq 'UP'"), ("if", "new_idx < 0 or new_idx >= len(arm.selection_sets)"), ("new_idx", "Lt 0"), ("new_idx", "GtE len(arm.selection_sets)")], assignments: &[("arm", "context.object"), ("active_idx", "arm.active_selection_set"), ("new_idx", "active_idx + (-1 if self.direction == 'UP' else 1)"), ("arm.active_selection_set", "new_idx")],
                returns: &["{'FINISHED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if new_idx < 0 or new_idx >= len(arm.selection_sets)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_add", bases: &["_PoseModeOnlyMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_add", bl_label: "Create Selection Set", bl_description: "Create a new empty Selection Set",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_add'"),
            ("bl_label", "'Create Selection Set'"),
            ("bl_description", "'Create a new empty Selection Set'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["sel_sets.add()", "_uniqify('SelectionSet', sel_sets.keys())", "sel_sets.keys()", "len(sel_sets)"],
                layout: &[],
                checks: &[], assignments: &[
                    ("arm", "context.object"),
                    ("sel_sets", "arm.selection_sets"),
                    ("new_sel_set", "sel_sets.add()"),
                    ("new_sel_set.name", "_uniqify('SelectionSet', sel_sets.keys())"),
                    ("arm.active_selection_set", "len(sel_sets) - 1"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_remove", bases: &["_NeedSelSetMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_remove", bl_label: "Delete Selection Set", bl_description: "Remove a Selection Set from this Armature",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_remove'"),
            ("bl_label", "'Delete Selection Set'"),
            ("bl_description", "'Remove a Selection Set from this Armature'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["arm.selection_sets.remove(arm.active_selection_set)", "len(arm.selection_sets)", "len(arm.selection_sets)"],
                layout: &[],
                checks: &[("if", "arm.active_selection_set > numsets - 1 and numsets > 0"), ("arm.active_selection_set", "Gt numsets - 1"), ("numsets", "Gt 0")], assignments: &[("arm", "context.object"), ("numsets", "len(arm.selection_sets)"), ("arm.active_selection_set", "len(arm.selection_sets) - 1")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if arm.active_selection_set > numsets - 1 and numsets > 0"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_assign", bases: &["_PoseModeOnlyMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_assign", bl_label: "Add Bones to Selection Set", bl_description: "Add selected bones to Selection Set",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_assign'"),
            ("bl_label", "'Add Bones to Selection Set'"),
            ("bl_description", "'Add selected bones to Selection Set'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "len(arm.selection_sets)",
                    "bpy.ops.wm.call_menu('INVOKE_DEFAULT', name='POSE_MT_selection_set_create')",
                    "bpy.ops.pose.selection_set_assign('EXEC_DEFAULT')",
                ],
                layout: &[],
                checks: &[("if", "not arm.active_selection_set < len(arm.selection_sets)"), ("arm.active_selection_set", "Lt len(arm.selection_sets)")], assignments: &[("arm", "context.object")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if not arm.active_selection_set < len(arm.selection_sets)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["act_sel_set.bone_ids.add()"],
                layout: &[],
                checks: &[("if", "bone.name not in act_sel_set.bone_ids"), ("bone.name", "NotIn act_sel_set.bone_ids")], assignments: &[
                    ("arm", "context.object"),
                    ("act_sel_set", "arm.selection_sets[arm.active_selection_set]"),
                    ("for bone", "context.selected_pose_bones"),
                    ("bone_id", "act_sel_set.bone_ids.add()"),
                    ("bone_id.name", "bone.name"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for bone in context.selected_pose_bones", "if bone.name not in act_sel_set.bone_ids"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_unassign", bases: &["_NeedSelSetMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_unassign", bl_label: "Remove Bones from Selection Set", bl_description: "Remove selected bones from Selection Set",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_unassign'"),
            ("bl_label", "'Remove Bones from Selection Set'"),
            ("bl_description", "'Remove selected bones from Selection Set'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["act_sel_set.bone_ids.find(bone.name)", "act_sel_set.bone_ids.remove(idx)"],
                layout: &[],
                checks: &[("if", "bone.name in act_sel_set.bone_ids"), ("bone.name", "In act_sel_set.bone_ids")], assignments: &[
                    ("arm", "context.object"),
                    ("act_sel_set", "arm.selection_sets[arm.active_selection_set]"),
                    ("for bone", "context.selected_pose_bones"),
                    ("idx", "act_sel_set.bone_ids.find(bone.name)"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for bone in context.selected_pose_bones", "if bone.name in act_sel_set.bone_ids"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_select", bases: &["_NeedSelSetMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_select", bl_label: "Select Selection Set", bl_description: "Select the bones from this Selection Set",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_select'"),
            ("bl_label", "'Select Selection Set'"),
            ("bl_description", "'Select the bones from this Selection Set'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
            ("selection_set_index: IntProperty(name='Selection Set Index', default=-1, description='Which Selection Set to select; -1 uses the active Selection Set', options={'HIDDEN'})", ""),
        ],
        properties: &[
            PropertyDef { name: "selection_set_index", kind: "IntProperty", args: &[("name", "'Selection Set Index'"), ("default", "-1"), ("description", "'Which Selection Set to select; -1 uses the active Selection Set'"), ("options", "{'HIDDEN'}")] },
        ],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("if", "self.selection_set_index == -1"), ("self.selection_set_index", "Eq -1"), ("if", "bone.name in sel_set.bone_ids"), ("bone.name", "In sel_set.bone_ids")], assignments: &[
                    ("arm", "context.object"),
                    ("idx", "arm.active_selection_set"),
                    ("idx", "self.selection_set_index"),
                    ("sel_set", "arm.selection_sets[idx]"),
                    ("for bone", "context.visible_pose_bones"),
                    ("bone.select", "True"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if self.selection_set_index == -1", "for bone in context.visible_pose_bones", "if bone.name in sel_set.bone_ids"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_deselect", bases: &["_NeedSelSetMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_deselect", bl_label: "Deselect Selection Set", bl_description: "Remove Selection Set bones from current selection",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_deselect'"),
            ("bl_label", "'Deselect Selection Set'"),
            ("bl_description", "'Remove Selection Set bones from current selection'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("if", "bone.name in act_sel_set.bone_ids"), ("bone.name", "In act_sel_set.bone_ids")], assignments: &[("arm", "context.object"), ("act_sel_set", "arm.selection_sets[arm.active_selection_set]"), ("for bone", "context.selected_pose_bones"), ("bone.select", "False")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for bone in context.selected_pose_bones", "if bone.name in act_sel_set.bone_ids"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_add_and_assign", bases: &["_PoseModeOnlyMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_add_and_assign", bl_label: "Create and Add Bones to Selection Set", bl_description: "Create a new Selection Set with the currently selected bones",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_add_and_assign'"),
            ("bl_label", "'Create and Add Bones to Selection Set'"),
            ("bl_description", "'Create a new Selection Set with the currently selected bones'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["bpy.ops.pose.selection_set_add('EXEC_DEFAULT')", "bpy.ops.pose.selection_set_assign('EXEC_DEFAULT')"],
                layout: &[],
                checks: &[], assignments: &[],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_copy", bases: &["_NeedSelSetMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_copy", bl_label: "Copy Selection Set(s)", bl_description: "Copy the selected Selection Set(s) to the clipboard",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_copy'"),
            ("bl_label", "'Copy Selection Set(s)'"),
            ("bl_description", "'Copy the selected Selection Set(s) to the clipboard'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["_to_json(context)", "self.report({'INFO'}, 'Copied Selection Set(s) to clipboard')"],
                layout: &[],
                checks: &[], assignments: &[("context.window_manager.clipboard", "_to_json(context)")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "POSE_OT_selection_set_paste", bases: &["_PoseModeOnlyMixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "pose.selection_set_paste", bl_label: "Paste Selection Set(s)", bl_description: "Add new Selection Set(s) from the clipboard",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO", "REGISTER"],
        attrs: &[
            ("bl_idname", "'pose.selection_set_paste'"),
            ("bl_label", "'Paste Selection Set(s)'"),
            ("bl_description", "'Add new Selection Set(s) from the clipboard'"),
            ("bl_options", "{'UNDO', 'REGISTER'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "_from_json(context, context.window_manager.clipboard)",
                    "self.report({'ERROR'}, 'The clipboard does not contain a Selection Set')",
                    "len(context.object.selection_sets)",
                ],
                layout: &[],
                checks: &[], assignments: &[("context.object.active_selection_set", "len(context.object.selection_sets) - 1")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["try handlers: (json.JSONDecodeError, KeyError)"],
                other_statements: &["import json"],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
];
pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "_uniqify", args: &["name", "other_names"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[
            "len(name)",
            "n.startswith(name + '.')",
            "sorted((int(suffix) for suffix in others if suffix.isdigit()))",
            "int(suffix)",
            "suffix.isdigit()",
            "'{:s}.{:03d}'.format(name, min_index)",
        ],
        layout: &[],
        checks: &[("if", "name not in other_names"), ("name", "NotIn other_names"), ("if", "min_index < num"), ("min_index", "Lt num")], assignments: &[
            ("offset", "len(name) + 1"),
            ("others", "(n[offset:] for n in other_names if n.startswith(name + '.'))"),
            ("numbers", "sorted((int(suffix) for suffix in others if suffix.isdigit()))"),
            ("min_index", "1"),
            ("for num", "numbers"),
            ("min_index", "num + 1"),
        ],
        returns: &["name", "'{:s}.{:03d}'.format(name, min_index)"], raises: &[], control_flow: &["if name not in other_names", "for num in numbers", "if min_index < num", "break"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_to_json", args: &["context"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["enumerate(context.object.selection_sets)", "json.dumps(json_obj)"],
        layout: &[],
        checks: &[("if", "idx == active_idx or sel_set.is_selected"), ("idx", "Eq active_idx")], assignments: &[
            ("arm", "context.object"),
            ("active_idx", "arm.active_selection_set"),
            ("json_obj", "{}"),
            ("for (idx, sel_set)", "enumerate(context.object.selection_sets)"),
            ("bones", "[bone_id.name for bone_id in sel_set.bone_ids]"),
            ("json_obj[sel_set.name]", "bones"),
        ],
        returns: &["json.dumps(json_obj)"], raises: &[], control_flow: &["for (idx, sel_set) in enumerate(context.object.selection_sets)", "if idx == active_idx or sel_set.is_selected"],
        other_statements: &["import json"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_from_json", args: &["context", "as_json"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["json.loads(as_json)", "json_obj.items()", "arm_sel_sets.add()", "_uniqify(name, arm_sel_sets.keys())", "arm_sel_sets.keys()", "new_sel_set.bone_ids.add()"],
        layout: &[],
        checks: &[], assignments: &[
            ("json_obj", "json.loads(as_json)"),
            ("arm_sel_sets", "context.object.selection_sets"),
            ("for (name, bones)", "json_obj.items()"),
            ("new_sel_set", "arm_sel_sets.add()"),
            ("new_sel_set.name", "_uniqify(name, arm_sel_sets.keys())"),
            ("for bone_name", "bones"),
            ("bone_id", "new_sel_set.bone_ids.add()"),
            ("bone_id.name", "bone_name"),
        ],
        returns: &[], raises: &[], control_flow: &["for (name, bones) in json_obj.items()", "for bone_name in bones"],
        other_statements: &["import json"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "register", args: &[], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[
            "CollectionProperty(type=SelectionSet, name='Selection Sets', description='List of groups of bones for easy selection', override={'LIBRARY_OVERRIDABLE', 'USE_INSERTION'})",
            "IntProperty(name='Active Selection Set', description='Index of the currently active selection set', default=0, override={'LIBRARY_OVERRIDABLE'})",
        ],
        layout: &[],
        checks: &[], assignments: &[
            ("bpy.types.Object.selection_sets", "CollectionProperty(type=SelectionSet, name='Selection Sets', description='List of groups of bones for easy selection', override={'LIBRARY_OVERRIDABLE', 'USE_INSERTION'})"),
            ("bpy.types.Object.active_selection_set", "IntProperty(name='Active Selection Set', description='Index of the currently active selection set', default=0, override={'LIBRARY_OVERRIDABLE'})"),
        ],
        returns: &[], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "unregister", args: &[], decorators: &[],
        doc: "", return_annotation: "",
        calls: &[],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &[], raises: &[], control_flow: &[],
        other_statements: &["del bpy.types.Object.selection_sets", "del bpy.types.Object.active_selection_set"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &[
    "SelectionEntry",
    "SelectionSet",
    "POSE_OT_selection_set_delete_all",
    "POSE_OT_selection_set_remove_bones",
    "POSE_OT_selection_set_move",
    "POSE_OT_selection_set_add",
    "POSE_OT_selection_set_remove",
    "POSE_OT_selection_set_assign",
    "POSE_OT_selection_set_unassign",
    "POSE_OT_selection_set_select",
    "POSE_OT_selection_set_deselect",
    "POSE_OT_selection_set_add_and_assign",
    "POSE_OT_selection_set_copy",
    "POSE_OT_selection_set_paste",
];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[
    ("classes", concat!("(SelectionEntry, SelectionSet, POSE_OT_selection_set_delete_all, POSE_OT_selection_set_remove_bones, ", "POSE_OT_selection_set_move, POSE_OT_selection_set_add, POSE_OT_selection_set_remove, POSE_OT_selection_set_assign, ", "POSE_OT_selection_set_unassign, POSE_OT_selection_set_select, POSE_OT_selection_set_deselect, ", "POSE_OT_selection_set_add_and_assign, POSE_OT_selection_set_copy, POSE_OT_selection_set_paste)")),
];
pub const MODULE_ASSIGNMENTS: &[(&str, &str)] = &[
    ("classes", concat!("(SelectionEntry, SelectionSet, POSE_OT_selection_set_delete_all, POSE_OT_selection_set_remove_bones, ", "POSE_OT_selection_set_move, POSE_OT_selection_set_add, POSE_OT_selection_set_remove, POSE_OT_selection_set_assign, ", "POSE_OT_selection_set_unassign, POSE_OT_selection_set_select, POSE_OT_selection_set_deselect, ", "POSE_OT_selection_set_add_and_assign, POSE_OT_selection_set_copy, POSE_OT_selection_set_paste)")),
];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[
    ("import", "import bpy"),
    ("import", "from bpy.types import Operator, PropertyGroup"),
    ("import", "from bpy.props import StringProperty, IntProperty, EnumProperty, BoolProperty, CollectionProperty"),
    ("class", "SelectionEntry"),
    ("class", "SelectionSet"),
    ("class", "_PoseModeOnlyMixin"),
    ("class", "_NeedSelSetMixin"),
    ("class", "POSE_OT_selection_set_delete_all"),
    ("class", "POSE_OT_selection_set_remove_bones"),
    ("class", "POSE_OT_selection_set_move"),
    ("class", "POSE_OT_selection_set_add"),
    ("class", "POSE_OT_selection_set_remove"),
    ("class", "POSE_OT_selection_set_assign"),
    ("class", "POSE_OT_selection_set_unassign"),
    ("class", "POSE_OT_selection_set_select"),
    ("class", "POSE_OT_selection_set_deselect"),
    ("class", "POSE_OT_selection_set_add_and_assign"),
    ("class", "POSE_OT_selection_set_copy"),
    ("class", "POSE_OT_selection_set_paste"),
    ("function", "_uniqify"),
    ("function", "_to_json"),
    ("function", "_from_json"),
    ("assign", "classes"),
    ("function", "register"),
    ("function", "unregister"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 16); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 5); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "SelectionEntry"); assert!(class_by_name("SelectionEntry").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "POSE_OT_selection_set_paste"); }
    #[test] fn first_function() { assert_eq!(FUNCTIONS[0].name, "_uniqify"); assert!(function_by_name("_uniqify").is_some()); }
    #[test] fn last_function() { assert_eq!(FUNCTIONS[FUNCTIONS.len() - 1].name, "unregister"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("pose.selection_set_delete_all").map(|c| c.name), Some("POSE_OT_selection_set_delete_all")); assert_eq!(operator_idnames().len(), 12); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 6); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 21); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 14); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn module_assignments_count() { assert_eq!(MODULE_ASSIGNMENTS.len(), 1); }
    #[test] fn script_calls_count() { assert_eq!(SCRIPT_CALLS.len(), 0); }
    #[test] fn top_level_count() { assert_eq!(TOP_LEVEL.len(), 25); assert_eq!(top_level_kinds().len(), 25); }
    #[test] fn apply_assignments() { let mut host = std::collections::HashMap::new(); assert_eq!(apply_module_assignments(&mut host), 1); assert!(host.len() <= 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/bone_selection_sets.py"); assert_eq!(ORIGINAL_LINES, 443); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
