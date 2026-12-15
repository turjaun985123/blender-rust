//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/object.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/object.py";
pub const ORIGINAL_LINES: u32 = 1036;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "bpy.props: BoolProperty, EnumProperty, IntProperty, StringProperty", "bpy.app.translations: pgettext_rpt as rpt_, contexts as i18n_contexts", "SelectPattern.execute: fnmatch", "ShapeTransfer._main: mathutils.geometry: barycentric_transform", "ShapeTransfer._main: mathutils: Vector", "ShapeTransfer._main: functools: reduce", "JoinUVs._main: array", "MakeDupliFace._main: mathutils: Vector", "MakeDupliFace._main: collections: defaultdict", "TransformsToDeltasAnim.execute: bpy_extras: anim_utils", "OBJECT_OT_assign_property_defaults.assign_defaults: rna_prop_ui: rna_idprop_ui_prop_default_set"];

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
        name: "SelectPattern", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Select objects matching a naming pattern",
        bl_idname: "object.select_pattern", bl_label: "Select Pattern", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Select objects matching a naming pattern"), ("bl_idname", "'object.select_pattern'"), ("bl_label", "'Select Pattern'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("bl_property", "'pattern'"), ("pattern: StringProperty(name='Pattern', translation_context=i18n_contexts.id_text, description=\"Name filter using '*', '?' and '[abc]' unix style wildcards\", maxlen=256, default='*')", ""), ("case_sensitive: BoolProperty(name='Case Sensitive', description='Do a case sensitive compare', default=False)", ""), ("extend: BoolProperty(name='Extend', description='Extend the existing selection', default=True)", "")],
        properties: &[
            PropertyDef { name: "pattern", kind: "StringProperty", args: &[("name", "'Pattern'"), ("translation_context", "i18n_contexts.id_text"), ("description", "\"Name filter using '*', '?' and '[abc]' unix style wildcards\""), ("maxlen", "256"), ("default", "'*'")] },
            PropertyDef { name: "case_sensitive", kind: "BoolProperty", args: &[("name", "'Case Sensitive'"), ("description", "'Do a case sensitive compare'"), ("default", "False")] },
            PropertyDef { name: "extend", kind: "BoolProperty", args: &[("name", "'Extend'"), ("description", "'Extend the existing selection'"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["fnmatch.fnmatchcase(a.upper(), b.upper())", "a.upper()", "b.upper()", "bpy.ops.pose.select_all(action='DESELECT')", "bpy.ops.armature.select_all(action='DESELECT')", "bpy.ops.object.select_all(action='DESELECT')", "pattern_match(item.name, self.pattern)", "item.select_set(True)"],
            layout: &[],
            checks: &[("if", "self.case_sensitive"), ("if", "obj and obj.mode == 'POSE'"), ("if", "not self.extend"), ("if", "obj and obj.type == 'ARMATURE' and (obj.mode == 'EDIT')"), ("if", "not self.extend"), ("if", "not self.extend"), ("if", "pattern_match(item.name, self.pattern)"), ("if", "is_ebone"), ("if", "item.use_connect"), ("if", "item_parent is not None"), ("if", "is_pbone")], assignments: &[("pattern_match", "fnmatch.fnmatchcase"), ("pattern_match", "lambda a, b: fnmatch.fnmatchcase(a.upper(), b.upper())"), ("is_ebone", "False"), ("is_pbone", "False"), ("obj", "context.object"), ("items", "obj.pose.bones"), ("is_pbone", "True"), ("items", "obj.data.edit_bones"), ("is_ebone", "True"), ("items", "context.visible_objects"), ("for item", "items"), ("item.select", "True"), ("item.select_head", "True"), ("item.select_tail", "True"), ("item_parent", "item.parent"), ("item_parent.select_tail", "True"), ("item.select", "True")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if self.case_sensitive", "if obj and obj.mode == 'POSE'", "if not self.extend", "if obj and obj.type == 'ARMATURE' and (obj.mode == 'EDIT')", "if not self.extend", "if not self.extend", "for item in items", "if pattern_match(item.name, self.pattern)", "if is_ebone", "if item.use_connect", "if item_parent is not None", "if is_pbone"],
            other_statements: &["import fnmatch"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["wm.invoke_props_popup(self, event)"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["wm.invoke_props_popup(self, event)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["layout.prop(self, 'pattern')", "layout.row()", "row.prop(self, 'case_sensitive')", "row.prop(self, 'extend')"],
            layout: &[
                LayoutNode { kind: "prop", receiver: "layout", target: "pattern", text: "", icon: "", args: "self, 'pattern'" },
                LayoutNode { kind: "row", receiver: "layout", target: "", text: "", icon: "", args: "" },
                LayoutNode { kind: "prop", receiver: "row", target: "case_sensitive", text: "", icon: "", args: "self, 'case_sensitive'" },
                LayoutNode { kind: "prop", receiver: "row", target: "extend", text: "", icon: "", args: "self, 'extend'" },
            ],
            checks: &[], assignments: &[("layout", "self.layout"), ("row", "layout.row()")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("obj", "context.object")],
            returns: &["not obj or obj.mode == 'OBJECT' or obj.type == 'ARMATURE'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SelectCamera", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Select the active camera",
        bl_idname: "object.select_camera", bl_label: "Select Camera", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Select the active camera"), ("bl_idname", "'object.select_camera'"), ("bl_label", "'Select Camera'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("extend: BoolProperty(name='Extend', description='Extend the selection', default=False)", "")],
        properties: &[
            PropertyDef { name: "extend", kind: "BoolProperty", args: &[("name", "'Extend'"), ("description", "'Extend the selection'"), ("default", "False")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'WARNING'}, 'No camera found')", "self.report({'WARNING'}, 'Active camera is not in this scene')", "bpy.ops.object.select_all(action='DESELECT')", "camera.select_set(True)"],
            layout: &[],
            checks: &[("if", "view and view.type == 'VIEW_3D' and view.use_local_camera"), ("if", "camera is None"), ("if", "camera.name not in scene.objects"), ("if", "not self.extend")], assignments: &[("scene", "context.scene"), ("view_layer", "context.view_layer"), ("view", "context.space_data"), ("camera", "view.camera"), ("camera", "scene.camera"), ("view_layer.objects.active", "camera")],
            returns: &["{'FINISHED'}", "{'CANCELLED'}"], raises: &[], control_flow: &["if view and view.type == 'VIEW_3D' and view.use_local_camera", "if camera is None", "if camera.name not in scene.objects", "if not self.extend"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SelectHierarchy", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Select object relative to the active object's position in the hierarchy",
        bl_idname: "object.select_hierarchy", bl_label: "Select Hierarchy", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Select object relative to the active object's position in the hierarchy"), ("bl_idname", "'object.select_hierarchy'"), ("bl_label", "'Select Hierarchy'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("direction: EnumProperty(items=(('PARENT', 'Parent', ''), ('CHILD', 'Child', '')), name='Direction', description='Direction to select in the hierarchy', default='PARENT')", ""), ("extend: BoolProperty(name='Extend', description='Extend the existing selection', default=False)", "")],
        properties: &[
            PropertyDef { name: "direction", kind: "EnumProperty", args: &[("items", "(('PARENT', 'Parent', ''), ('CHILD', 'Child', ''))"), ("name", "'Direction'"), ("description", "'Direction to select in the hierarchy'"), ("default", "'PARENT'")] },
            PropertyDef { name: "extend", kind: "BoolProperty", args: &[("name", "'Extend'"), ("description", "'Extend the existing selection'"), ("default", "False")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.object"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["selected_objects.append(context.object)", "parent.visible_get()", "select_new.append(parent)", "select_new.extend([child for child in obj.children if child.visible_get()])", "child.visible_get()", "select_new.sort(key=lambda obj_iter: obj_iter.name)", "bpy.ops.object.select_all(action='DESELECT')", "obj.select_set(True)"],
            layout: &[],
            checks: &[("comprehension-if", "child.visible_get()"), ("if", "context.object not in selected_objects"), ("if", "self.direction == 'PARENT'"), ("if", "parent and parent.visible_get()"), ("if", "obj_act == obj"), ("if", "select_new"), ("if", "select_new"), ("if", "not self.extend")], assignments: &[("for child", "obj.children"), ("view_layer", "context.view_layer"), ("select_new", "[]"), ("act_new", "None"), ("selected_objects", "context.selected_objects"), ("obj_act", "context.object"), ("for obj", "selected_objects"), ("parent", "obj.parent"), ("act_new", "parent"), ("for obj", "selected_objects"), ("act_new", "select_new[0]"), ("for obj", "select_new"), ("view_layer.objects.active", "act_new")],
            returns: &["{'FINISHED'}", "{'CANCELLED'}"], raises: &[], control_flow: &["if context.object not in selected_objects", "if self.direction == 'PARENT'", "for obj in selected_objects", "if parent and parent.visible_get()", "if obj_act == obj", "for obj in selected_objects", "if select_new", "if select_new", "if not self.extend", "for obj in select_new"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SubdivisionSet", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Sets a Subdivision Surface level (1 to 5)",
        bl_idname: "object.subdivision_set", bl_label: "Subdivision Set", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Sets a Subdivision Surface level (1 to 5)"), ("bl_idname", "'object.subdivision_set'"), ("bl_label", "'Subdivision Set'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("level: IntProperty(name='Level', min=-100, max=100, soft_min=-6, soft_max=6, default=1)", ""), ("relative: BoolProperty(name='Relative', description='Apply the subdivision surface level as an offset relative to the current level', default=False)", ""), ("ensure_modifier: BoolProperty(name='Ensure Modifier', description='Create the corresponding modifier if it does not exist', default=True, options={'HIDDEN'})", "")],
        properties: &[
            PropertyDef { name: "level", kind: "IntProperty", args: &[("name", "'Level'"), ("min", "-100"), ("max", "100"), ("soft_min", "-6"), ("soft_max", "6"), ("default", "1")] },
            PropertyDef { name: "relative", kind: "BoolProperty", args: &[("name", "'Relative'"), ("description", "'Apply the subdivision surface level as an offset relative to the current level'"), ("default", "False")] },
            PropertyDef { name: "ensure_modifier", kind: "BoolProperty", args: &[("name", "'Ensure Modifier'"), ("description", "'Create the corresponding modifier if it does not exist'"), ("default", "True"), ("options", "{'HIDDEN'}")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'WARNING'}, 'No selected editable objects to operate on')", "any((mod.type == 'MULTIRES' for mod in obj.modifiers))", "any((mod.type == 'SUBSURF' for mod in obj.modifiers))", "self.report({'WARNING'}, rpt_('No {:s} modifiers found').format(mod_name))", "rpt_('No {:s} modifiers found').format(mod_name)", "rpt_('No {:s} modifiers found')", "set_object_subd(obj)"],
            layout: &[],
            checks: &[("if", "active_object and active_object.mode in {'SCULPT', 'VERTEX_PAINT', 'WEIGHT_PAINT', 'TEXTURE_PAINT'}"), ("if", "not objs"), ("if", "relative and level == 0"), ("if", "not ensure_modifier"), ("if", "obj.mode == 'SCULPT'"), ("if", "obj.mode == 'OBJECT'"), ("if", "any_object_has_relevant_modifier"), ("if", "not any_object_has_relevant_modifier"), ("if", "obj.mode == 'SCULPT'"), ("if", "not relative and level < 0")], assignments: &[("for mod", "obj.modifiers"), ("for mod", "obj.modifiers"), ("level", "self.level"), ("relative", "self.relative"), ("ensure_modifier", "self.ensure_modifier"), ("active_object", "context.active_object"), ("objs", "[active_object]"), ("objs", "context.selected_editable_objects"), ("any_object_has_relevant_modifier", "False"), ("for obj", "objs"), ("any_object_has_relevant_modifier |=", "any((mod.type == 'MULTIRES' for mod in obj.modifiers))"), ("any_object_has_relevant_modifier |=", "any((mod.type == 'SUBSURF' for mod in obj.modifiers))"), ("mod_name", "''"), ("mod_name", "'Multiresolution'"), ("mod_name", "'Subdivision Surface'"), ("self.level", "0"), ("level", "0"), ("for obj", "objs")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if active_object and active_object.mode in {'SCULPT', 'VERTEX_PAINT', 'WEIGHT_PAINT', 'TEXTURE_PAINT'}", "if not objs", "if relative and level == 0", "if not ensure_modifier", "for obj in objs", "if obj.mode == 'SCULPT'", "if obj.mode == 'OBJECT'", "if any_object_has_relevant_modifier", "break", "if not any_object_has_relevant_modifier", "if obj.mode == 'SCULPT'", "if not relative and level < 0", "for obj in objs"],
            other_statements: &[],
            nested_functions: &["set_object_subd"],
            nested_methods: &[
                MethodDef { name: "set_object_subd", args: &["obj"], decorators: &[],
                    doc: "", return_annotation: "",
                    calls: &["range(sub)", "bpy.ops.object.multires_subdivide(modifier='Multires')", "obj.modifiers.new('Multires', 'MULTIRES')", "range(level)", "bpy.ops.object.multires_subdivide(modifier='Multires')", "obj.modifiers.new('Subdivision', 'SUBSURF')", "self.report({'WARNING'}, rpt_('Modifiers cannot be added to object: {:s}').format(obj.name))", "rpt_('Modifiers cannot be added to object: {:s}').format(obj.name)", "rpt_('Modifiers cannot be added to object: {:s}')"],
                    layout: &[],
                    checks: &[("if", "mod.type == 'MULTIRES'"), ("if", "not relative"), ("if", "level > mod.total_levels"), ("if", "obj.mode == 'SCULPT'"), ("if", "mod.sculpt_levels != level"), ("if", "obj.mode == 'OBJECT'"), ("if", "mod.levels != level"), ("if", "obj.mode == 'SCULPT'"), ("if", "mod.sculpt_levels + level <= mod.total_levels"), ("if", "obj.mode == 'OBJECT'"), ("if", "mod.levels + level <= mod.total_levels"), ("if", "mod.type == 'SUBSURF'"), ("if", "relative"), ("if", "mod.levels != level"), ("if", "ensure_modifier"), ("if", "obj.mode == 'SCULPT'"), ("if", "level > 0")], assignments: &[("for mod", "obj.modifiers"), ("sub", "level - mod.total_levels"), ("for _", "range(sub)"), ("mod.sculpt_levels", "level"), ("mod.levels", "level"), ("mod.sculpt_levels +=", "level"), ("mod.levels +=", "level"), ("mod.levels +=", "level"), ("mod.levels", "level"), ("mod", "obj.modifiers.new('Multires', 'MULTIRES')"), ("for _", "range(level)"), ("mod", "obj.modifiers.new('Subdivision', 'SUBSURF')"), ("mod.levels", "level")],
                    returns: &["", "", ""], raises: &[], control_flow: &["for mod in obj.modifiers", "if mod.type == 'MULTIRES'", "if not relative", "if level > mod.total_levels", "for _ in range(sub)", "if obj.mode == 'SCULPT'", "if mod.sculpt_levels != level", "if obj.mode == 'OBJECT'", "if mod.levels != level", "if obj.mode == 'SCULPT'", "if mod.sculpt_levels + level <= mod.total_levels", "if obj.mode == 'OBJECT'", "if mod.levels + level <= mod.total_levels", "if mod.type == 'SUBSURF'", "if relative", "if mod.levels != level", "if ensure_modifier", "try", "if obj.mode == 'SCULPT'", "if level > 0", "for _ in range(level)", "except Exception"],
                    other_statements: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
            ] },
        ],
    },
    ClassDef {
        name: "ShapeTransfer", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Copy the active shape key of another selected object to this one",
        bl_idname: "object.shape_key_transfer", bl_label: "Transfer Shape Key", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Copy the active shape key of another selected object to this one"), ("bl_idname", "'object.shape_key_transfer'"), ("bl_label", "'Transfer Shape Key'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("mode: EnumProperty(items=(('OFFSET', 'Offset', 'Apply the relative positional offset'), ('RELATIVE_FACE', 'Relative Face', 'Calculate relative position (using faces)'), ('RELATIVE_EDGE', 'Relative Edge', 'Calculate relative position (using edges)')), name='Transformation Mode', description='Relative shape positions to the new shape method', default='OFFSET')", ""), ("use_clamp: BoolProperty(name='Clamp Offset', description='Clamp the transformation to the distance each vertex moves in the original shape', default=False)", "")],
        properties: &[
            PropertyDef { name: "mode", kind: "EnumProperty", args: &[("items", "(('OFFSET', 'Offset', 'Apply the relative positional offset'), ('RELATIVE_FACE', 'Relative Face', 'Calculate relative position (using faces)'), ('RELATIVE_EDGE', 'Relative Edge', 'Calculate relative position (using edges)'))"), ("name", "'Transformation Mode'"), ("description", "'Relative shape positions to the new shape method'"), ("default", "'OFFSET'")] },
            PropertyDef { name: "use_clamp", kind: "BoolProperty", args: &[("name", "'Clamp Offset'"), ("description", "'Clamp the transformation to the distance each vertex moves in the original shape'"), ("default", "False")] },
        ],
        methods: &[
        MethodDef { name: "_main", args: &["self", "ob_act", "objects", "mode='OFFSET'", "use_clamp=False"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["me_cos(ob_act.active_shape_key.data)", "me_nos(me.vertices)", "me_cos(me.shape_keys.key_blocks[0].data)", "self.report({'WARNING'}, rpt_(\"Skipping '{:s}', not a mesh\").format(ob_other.name))", "rpt_(\"Skipping '{:s}', not a mesh\").format(ob_other.name)", "rpt_(\"Skipping '{:s}', not a mesh\")", "len(me_other.vertices)", "len(me.vertices)", "self.report({'WARNING'}, rpt_(\"Skipping '{:s}', vertex count differs\").format(ob_other.name))", "rpt_(\"Skipping '{:s}', vertex count differs\").format(ob_other.name)", "rpt_(\"Skipping '{:s}', vertex count differs\")", "me_nos(me_other.vertices)", "me_cos(me_other.shape_keys.key_blocks[0].data)", "me_cos(me_other.vertices)", "ob_add_shape(ob_other, orig_key_name)", "range(len(me.vertices))", "len(me.vertices)", "enumerate(median_coords)", "vert_cos.append(target_coords[i] + (orig_shape_coords[i] - orig_coords[i]))", "barycentric_transform(orig_shape_coords[v], orig_coords[v_before], orig_coords[v], orig_coords[v_after], target_coords[v_before], target_coords[v], target_coords[v_after])", "median_coords[v].append(pt)", "barycentric_transform(orig_shape_coords[i1], v2, v1, n1loc, v2_to, v1_to, n1loc_to)", "median_coords[i1].append(pt)", "barycentric_transform(orig_shape_coords[i2], v1, v2, n2loc, v1_to, v2_to, n2loc_to)", "median_coords[i2].append(pt)", "enumerate(median_coords)", "reduce(VectorAdd, vert_cos)", "len(vert_cos)"],
            layout: &[],
            checks: &[("if", "use_clamp and mode == 'OFFSET'"), ("if", "ob_other.type != 'MESH'"), ("if", "len(me_other.vertices) != len(me.vertices)"), ("if", "me_other.shape_keys"), ("if", "mode == 'OFFSET'"), ("if", "mode == 'RELATIVE_FACE'"), ("if", "mode == 'RELATIVE_EDGE'"), ("if", "vert_cos"), ("if", "use_clamp")], assignments: &[("for v", "ob_other.active_shape_key.data"), ("for i", "range(len(me.vertices))"), ("use_clamp", "False"), ("me", "ob_act.data"), ("orig_key_name", "ob_act.active_shape_key.name"), ("orig_shape_coords", "me_cos(ob_act.active_shape_key.data)"), ("orig_normals", "me_nos(me.vertices)"), ("orig_coords", "me_cos(me.shape_keys.key_blocks[0].data)"), ("for ob_other", "objects"), ("me_other", "ob_other.data"), ("target_normals", "me_nos(me_other.vertices)"), ("target_coords", "me_cos(me_other.shape_keys.key_blocks[0].data)"), ("target_coords", "me_cos(me_other.vertices)"), ("target_shape_coords", "[v.co for v in ob_other.active_shape_key.data]"), ("median_coords", "[[] for i in range(len(me.vertices))]"), ("for (i, vert_cos)", "enumerate(median_coords)"), ("for poly", "me.polygons"), ("idxs", "poly.vertices[:]"), ("v_before", "idxs[-2]"), ("v", "idxs[-1]"), ("for v_after", "idxs"), ("pt", "barycentric_transform(orig_shape_coords[v], orig_coords[v_before], orig_coords[v], orig_coords[v_after], target_coords[v_before], target_coords[v], target_coords[v_after])"), ("v_before", "v"), ("v", "v_after"), ("for ed", "me.edges"), ("(i1, i2)", "ed.vertices"), ("(v1, v2)", "(orig_coords[i1], orig_coords[i2])"), ("edge_length", "(v1 - v2).length"), ("n1loc", "v1 + orig_normals[i1] * edge_length"), ("n2loc", "v2 + orig_normals[i2] * edge_length"), ("(v1_to, v2_to)", "(target_coords[i1], target_coords[i2])"), ("edlen_to", "(v1_to - v2_to).length"), ("n1loc_to", "v1_to + target_normals[i1] * edlen_to"), ("n2loc_to", "v2_to + target_normals[i2] * edlen_to"), ("pt", "barycentric_transform(orig_shape_coords[i1], v2, v1, n1loc, v2_to, v1_to, n1loc_to)"), ("pt", "barycentric_transform(orig_shape_coords[i2], v1, v2, n2loc, v1_to, v2_to, n2loc_to)"), ("VectorAdd", "Vector.__add__"), ("for (i, vert_cos)", "enumerate(median_coords)"), ("co", "reduce(VectorAdd, vert_cos) / len(vert_cos)"), ("len_from", "(orig_shape_coords[i] - orig_coords[i]).length"), ("ofs", "co - target_coords[i]"), ("ofs.length", "len_from"), ("co", "target_coords[i] + ofs"), ("target_shape_coords[i][:]", "co")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if use_clamp and mode == 'OFFSET'", "for ob_other in objects", "if ob_other.type != 'MESH'", "continue", "if len(me_other.vertices) != len(me.vertices)", "continue", "if me_other.shape_keys", "if mode == 'OFFSET'", "for (i, vert_cos) in enumerate(median_coords)", "if mode == 'RELATIVE_FACE'", "for poly in me.polygons", "for v_after in idxs", "if mode == 'RELATIVE_EDGE'", "for ed in me.edges", "for (i, vert_cos) in enumerate(median_coords)", "if vert_cos", "if use_clamp"],
            other_statements: &["from mathutils.geometry import barycentric_transform", "from mathutils import Vector", "from functools import reduce"],
            nested_functions: &["me_nos", "me_cos", "ob_add_shape"],
            nested_methods: &[
                MethodDef { name: "me_nos", args: &["verts"], decorators: &[],
                    doc: "", return_annotation: "",
                    calls: &["v.normal.copy()"],
                    layout: &[],
                    checks: &[], assignments: &[("for v", "verts")],
                    returns: &["[v.normal.copy() for v in verts]"], raises: &[], control_flow: &[],
                    other_statements: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
                MethodDef { name: "me_cos", args: &["verts"], decorators: &[],
                    doc: "", return_annotation: "",
                    calls: &["v.co.copy()"],
                    layout: &[],
                    checks: &[], assignments: &[("for v", "verts")],
                    returns: &["[v.co.copy() for v in verts]"], raises: &[], control_flow: &[],
                    other_statements: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
                MethodDef { name: "ob_add_shape", args: &["ob", "name"], decorators: &[],
                    doc: "", return_annotation: "",
                    calls: &["ob.shape_key_add(from_mix=False)", "len(me.shape_keys.key_blocks)", "ob.shape_key_add(from_mix=False)", "len(me.shape_keys.key_blocks)"],
                    layout: &[],
                    checks: &[("if", "len(me.shape_keys.key_blocks) == 1")], assignments: &[("me", "ob.data"), ("key", "ob.shape_key_add(from_mix=False)"), ("key.name", "'Basis'"), ("key", "ob.shape_key_add(from_mix=False)"), ("key.value", "0.0"), ("key.name", "name"), ("ob.active_shape_key_index", "len(me.shape_keys.key_blocks) - 1"), ("ob.show_only_shape_key", "True")],
                    returns: &[], raises: &[], control_flow: &["if len(me.shape_keys.key_blocks) == 1"],
                    other_statements: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
            ] },
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("obj", "context.active_object")],
            returns: &["obj and obj.type == 'MESH' and (obj.mode != 'EDIT')"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["len(objects)", "self.report({'ERROR'}, 'Expected one other selected mesh object to copy from')", "self.report({'ERROR'}, 'Both objects must be meshes')", "self.report({'ERROR'}, 'Other object has no shape key')", "self._main(ob_act, objects, self.mode, self.use_clamp)"],
            layout: &[],
            checks: &[("comprehension-if", "ob != ob_act"), ("if", "len(objects) != 1"), ("if", "ob_act.type != 'MESH' or objects[0].type != 'MESH'"), ("if", "ob_act.active_shape_key is None")], assignments: &[("for ob", "context.selected_editable_objects"), ("ob_act", "context.active_object"), ("objects", "[ob for ob in context.selected_editable_objects if ob != ob_act]"), ("(ob_act, objects)", "(objects[0], [ob_act])")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "self._main(ob_act, objects, self.mode, self.use_clamp)"], raises: &[], control_flow: &["if len(objects) != 1", "if ob_act.type != 'MESH' or objects[0].type != 'MESH'", "if ob_act.active_shape_key is None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "JoinUVs", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Transfer UV Maps from active to selected objects (needs matching geometry)",
        bl_idname: "object.join_uvs", bl_label: "Transfer UV Maps", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Transfer UV Maps from active to selected objects (needs matching geometry)"), ("bl_idname", "'object.join_uvs'"), ("bl_label", "'Transfer UV Maps'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("obj", "context.active_object")],
            returns: &["obj and obj.type == 'MESH'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_main", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.ops.object.mode_set(mode='OBJECT', toggle=False)", "self.report({'WARNING'}, rpt_(\"Object: {:s}, Mesh: '{:s}' has no UVs\").format(obj.name, mesh.name))", "rpt_(\"Object: {:s}, Mesh: '{:s}' has no UVs\").format(obj.name, mesh.name)", "rpt_(\"Object: {:s}, Mesh: '{:s}' has no UVs\")", "len(mesh.loops)", "array.array('f', [0.0] * 2)", "mesh.uv_layers.active.data.foreach_get('uv', uv_array)", "len(mesh_other.loops)", "self.report({'WARNING'}, rpt_(\"Object: {:s}, Mesh: '{:s}' has {:d} loops (for {:d} faces), expected {:d}\").format(obj_other.name, mesh_other.name, len(mesh_other.loops), len(mesh_other.polygons), nbr_loops))", "rpt_(\"Object: {:s}, Mesh: '{:s}' has {:d} loops (for {:d} faces), expected {:d}\").format(obj_other.name, mesh_other.name, len(mesh_other.loops), len(mesh_other.polygons), nbr_loops)", "rpt_(\"Object: {:s}, Mesh: '{:s}' has {:d} loops (for {:d} faces), expected {:d}\")", "len(mesh_other.loops)", "len(mesh_other.polygons)", "mesh_other.uv_layers.new()", "self.report({'ERROR'}, rpt_(\"Could not add a new UV map to object '{:s}' (Mesh '{:s}')\").format(obj_other.name, mesh_other.name))", "rpt_(\"Could not add a new UV map to object '{:s}' (Mesh '{:s}')\").format(obj_other.name, mesh_other.name)", "rpt_(\"Could not add a new UV map to object '{:s}' (Mesh '{:s}')\")", "uv_other.data.foreach_set('uv', uv_array)", "mesh_other.update()", "bpy.ops.object.mode_set(mode='EDIT', toggle=False)"],
            layout: &[],
            checks: &[("if", "is_editmode"), ("if", "not mesh.uv_layers"), ("if", "obj_other.type == 'MESH'"), ("if", "not (obj_other != obj and obj_other.type == 'MESH')"), ("if", "mesh_other == mesh"), ("if", "mesh_other.tag is True"), ("if", "len(mesh_other.loops) != nbr_loops"), ("if", "not uv_other"), ("if", "not uv_other"), ("if", "is_editmode")], assignments: &[("obj", "context.active_object"), ("mesh", "obj.data"), ("is_editmode", "obj.mode == 'EDIT'"), ("nbr_loops", "len(mesh.loops)"), ("uv_array", "array.array('f', [0.0] * 2) * nbr_loops"), ("objects", "context.selected_editable_objects[:]"), ("for obj_other", "objects"), ("obj_other.data.tag", "False"), ("for obj_other", "objects"), ("mesh_other", "obj_other.data"), ("mesh_other.tag", "True"), ("uv_other", "mesh_other.uv_layers.active"), ("uv_other", "mesh_other.uv_layers.active")],
            returns: &[], raises: &[], control_flow: &["if is_editmode", "if not mesh.uv_layers", "for obj_other in objects", "if obj_other.type == 'MESH'", "for obj_other in objects", "if not (obj_other != obj and obj_other.type == 'MESH')", "continue", "if mesh_other == mesh", "continue", "if mesh_other.tag is True", "continue", "if len(mesh_other.loops) != nbr_loops", "if not uv_other", "if not uv_other", "if is_editmode"],
            other_statements: &["import array"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self._main(context)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "MakeDupliFace", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Convert objects into instanced faces",
        bl_idname: "object.make_dupli_face", bl_label: "Make Instance Face", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Convert objects into instanced faces"), ("bl_idname", "'object.make_dupli_face'"), ("bl_label", "'Make Instance Face'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "_main", args: &["context"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &["Vector((-offset, -offset, 0.0))", "Vector((+offset, -offset, 0.0))", "Vector((+offset, +offset, 0.0))", "Vector((-offset, +offset, 0.0))", "defaultdict(list)", "linked[obj.data].append(obj)", "linked[obj.instance_collection].append(obj)", "linked.items()", "matrix_to_quad(obj.matrix_world)", "len(face_verts)", "list(range(nbr_verts))", "range(nbr_verts)", "bpy.data.meshes.new(data.name + '_dupli')", "mesh.vertices.add(nbr_verts)", "mesh.loops.add(nbr_faces * 4)", "mesh.polygons.add(nbr_faces)", "mesh.vertices.foreach_set('co', face_verts)", "mesh.loops.foreach_set('vertex_index', faces)", "mesh.polygons.foreach_set('loop_start', range(0, nbr_faces * 4, 4))", "range(0, nbr_faces * 4, 4)", "mesh.update()", "bpy.data.objects.new(mesh.name, mesh)", "context.collection.objects.link(ob_new)", "type(data)", "bpy.data.objects.new(data.name, None)", "bpy.data.objects.new(data.name, data)", "context.collection.objects.link(ob_inst)", "ob_inst.select_set(True)", "ob_new.select_set(True)", "collection.objects.unlink(obj)"],
            layout: &[],
            checks: &[("if", "obj.type == 'MESH'"), ("if", "obj.type == 'EMPTY' and obj.instance_type == 'COLLECTION' and obj.instance_collection"), ("if", "type(data) is bpy.types.Collection")], assignments: &[("for obj", "objects"), ("for v", "matrix_to_quad(obj.matrix_world)"), ("for axis", "v"), ("SCALE_FAC", "0.01"), ("offset", "0.5 * SCALE_FAC"), ("base_tri", "(Vector((-offset, -offset, 0.0)), Vector((+offset, -offset, 0.0)), Vector((+offset, +offset, 0.0)), Vector((-offset, +offset, 0.0)))"), ("linked", "defaultdict(list)"), ("for obj", "context.selected_objects"), ("for (data, objects)", "linked.items()"), ("face_verts", "[axis for obj in objects for v in matrix_to_quad(obj.matrix_world) for axis in v]"), ("nbr_verts", "len(face_verts) // 3"), ("nbr_faces", "nbr_verts // 4"), ("faces", "list(range(nbr_verts))"), ("mesh", "bpy.data.meshes.new(data.name + '_dupli')"), ("ob_new", "bpy.data.objects.new(mesh.name, mesh)"), ("ob_inst", "bpy.data.objects.new(data.name, None)"), ("ob_inst.instance_type", "'COLLECTION'"), ("ob_inst.instance_collection", "data"), ("ob_inst", "bpy.data.objects.new(data.name, data)"), ("ob_new.instance_type", "'FACES'"), ("ob_inst.parent", "ob_new"), ("ob_new.use_instance_faces_scale", "True"), ("ob_new.instance_faces_scale", "1.0 / SCALE_FAC"), ("for obj", "objects"), ("for collection", "obj.users_collection")],
            returns: &[], raises: &[], control_flow: &["for obj in context.selected_objects", "if obj.type == 'MESH'", "if obj.type == 'EMPTY' and obj.instance_type == 'COLLECTION' and obj.instance_collection", "for (data, objects) in linked.items()", "if type(data) is bpy.types.Collection", "for obj in objects", "for collection in obj.users_collection"],
            other_statements: &["from mathutils import Vector", "from collections import defaultdict"],
            nested_functions: &["matrix_to_quad"],
            nested_methods: &[
                MethodDef { name: "matrix_to_quad", args: &["matrix"], decorators: &[],
                    doc: "", return_annotation: "",
                    calls: &["matrix.to_translation()", "matrix.to_3x3()"],
                    layout: &[],
                    checks: &[], assignments: &[("for b", "base_tri"), ("trans", "matrix.to_translation()"), ("rot", "matrix.to_3x3()")],
                    returns: &["[rot @ b + trans for b in base_tri]"], raises: &[], control_flow: &[],
                    other_statements: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
            ] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self._main(context)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "IsolateTypeRender", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Hide unselected render objects of same type as active by setting the hide render flag",
        bl_idname: "object.isolate_type_render", bl_label: "Restrict Render Unselected", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Hide unselected render objects of same type as active by setting the hide render flag"), ("bl_idname", "'object.isolate_type_render'"), ("bl_label", "'Restrict Render Unselected'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("ob", "context.object")],
            returns: &["ob is not None"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["obj.select_get()"],
            layout: &[],
            checks: &[("if", "obj.select_get()"), ("if", "obj.type == act_type")], assignments: &[("act_type", "context.object.type"), ("for obj", "context.visible_objects"), ("obj.hide_render", "False"), ("obj.hide_render", "True")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for obj in context.visible_objects", "if obj.select_get()", "if obj.type == act_type"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ClearAllRestrictRender", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Reveal all render objects by setting the hide render flag",
        bl_idname: "object.hide_render_clear_all", bl_label: "Clear All Restrict Render", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Reveal all render objects by setting the hide render flag"), ("bl_idname", "'object.hide_render_clear_all'"), ("bl_label", "'Clear All Restrict Render'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("for obj", "context.scene.objects"), ("obj.hide_render", "False")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for obj in context.scene.objects"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "TransformsToDeltas", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Convert normal object transforms to delta transforms, any existing delta transforms will be included as well",
        bl_idname: "object.transforms_to_deltas", bl_label: "Transforms to Deltas", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Convert normal object transforms to delta transforms, any existing delta transforms will be included as well"), ("bl_idname", "'object.transforms_to_deltas'"), ("bl_label", "'Transforms to Deltas'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("mode: EnumProperty(items=(('ALL', 'All Transforms', 'Transfer location, rotation, and scale transforms'), ('LOC', 'Location', 'Transfer location transforms only'), ('ROT', 'Rotation', 'Transfer rotation transforms only'), ('SCALE', 'Scale', 'Transfer scale transforms only')), name='Mode', description='Which transforms to transfer', default='ALL')", ""), ("reset_values: BoolProperty(name='Reset Values', description='Clear transform values after transferring to deltas', default=True)", "")],
        properties: &[
            PropertyDef { name: "mode", kind: "EnumProperty", args: &[("items", "(('ALL', 'All Transforms', 'Transfer location, rotation, and scale transforms'), ('LOC', 'Location', 'Transfer location transforms only'), ('ROT', 'Rotation', 'Transfer rotation transforms only'), ('SCALE', 'Scale', 'Transfer scale transforms only'))"), ("name", "'Mode'"), ("description", "'Which transforms to transfer'"), ("default", "'ALL'")] },
            PropertyDef { name: "reset_values", kind: "BoolProperty", args: &[("name", "'Reset Values'"), ("description", "'Clear transform values after transferring to deltas'"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.scene.is_editable"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'WARNING'}, 'No selected editable objects to operate on')", "self.transfer_location(obj)", "self.transfer_rotation(obj)", "self.transfer_scale(obj)"],
            layout: &[],
            checks: &[("if", "not objects"), ("if", "self.mode in {'ALL', 'LOC'}"), ("if", "self.mode in {'ALL', 'ROT'}"), ("if", "self.mode in {'ALL', 'SCALE'}")], assignments: &[("objects", "context.selected_editable_objects"), ("for obj", "objects")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not objects", "for obj in objects", "if self.mode in {'ALL', 'LOC'}", "if self.mode in {'ALL', 'ROT'}", "if self.mode in {'ALL', 'SCALE'}"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "transfer_location", args: &["self", "obj"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["obj.location.zero()"],
            layout: &[],
            checks: &[("if", "self.reset_values")], assignments: &[("obj.delta_location +=", "obj.location")],
            returns: &[], raises: &[], control_flow: &["if self.reset_values"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "transfer_rotation", args: &["self", "obj"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["obj.delta_rotation_quaternion.copy()", "obj.delta_rotation_quaternion.rotate(delta)", "obj.rotation_quaternion.identity()", "obj.delta_rotation_euler.copy()", "obj.delta_rotation_euler.rotate(delta)", "obj.rotation_euler.zero()"],
            layout: &[],
            checks: &[("if", "obj.rotation_mode == 'QUATERNION'"), ("if", "self.reset_values"), ("if", "obj.rotation_mode == 'AXIS_ANGLE'"), ("if", "self.reset_values")], assignments: &[("delta", "obj.delta_rotation_quaternion.copy()"), ("obj.delta_rotation_quaternion", "obj.rotation_quaternion"), ("delta", "obj.delta_rotation_euler.copy()"), ("obj.delta_rotation_euler", "obj.rotation_euler")],
            returns: &[], raises: &[], control_flow: &["if obj.rotation_mode == 'QUATERNION'", "if self.reset_values", "if obj.rotation_mode == 'AXIS_ANGLE'", "pass", "if self.reset_values"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "transfer_scale", args: &["self", "obj"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[("if", "self.reset_values")], assignments: &[("obj.delta_scale[0] *=", "obj.scale[0]"), ("obj.delta_scale[1] *=", "obj.scale[1]"), ("obj.delta_scale[2] *=", "obj.scale[2]"), ("obj.scale[:]", "(1, 1, 1)")],
            returns: &[], raises: &[], control_flow: &["if self.reset_values"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "TransformsToDeltasAnim", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Convert object animation for normal transforms to delta transforms",
        bl_idname: "object.anim_transforms_to_deltas", bl_label: "Animated Transforms to Deltas", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Convert object animation for normal transforms to delta transforms"), ("bl_idname", "'object.anim_transforms_to_deltas'"), ("bl_label", "'Animated Transforms to Deltas'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.scene.is_editable"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["STANDARD_TO_DELTA_PATHS.values()", "self.report({'WARNING'}, 'No selected editable objects to operate on')", "self.report({'WARNING'}, rpt_('No animation data to convert on object: {!r}').format(obj.name))", "rpt_('No animation data to convert on object: {!r}').format(obj.name)", "rpt_('No animation data to convert on object: {!r}')", "anim_utils.action_get_channelbag_for_slot(adt.action, adt.action_slot)", "self.report({'ERROR'}, rpt_('Object {!r} already has {!r} F-Curve(s). Remove these before trying again').format(obj.name, dpath))", "rpt_('Object {!r} already has {!r} F-Curve(s). Remove these before trying again').format(obj.name, dpath)", "rpt_('Object {!r} already has {!r} F-Curve(s). Remove these before trying again')", "getattr(obj, standard_path)", "context.scene.frame_set(context.scene.frame_current)"],
            layout: &[],
            checks: &[("if", "not objects"), ("if", "adt is None or adt.action is None"), ("if", "not channelbag"), ("if", "path in STANDARD_TO_DELTA_PATHS"), ("if", "path in DELTA_PATHS"), ("if", "dpath in existingFCurves"), ("if", "fcu.array_index in existingFCurves[dpath]")], assignments: &[("STANDARD_TO_DELTA_PATHS", "{'location': 'delta_location', 'rotation_euler': 'delta_rotation_euler', 'rotation_quaternion': 'delta_rotation_quaternion', 'scale': 'delta_scale'}"), ("DELTA_PATHS", "STANDARD_TO_DELTA_PATHS.values()"), ("objects", "context.selected_editable_objects"), ("for obj", "objects"), ("adt", "obj.animation_data"), ("existingFCurves", "{}"), ("channelbag", "anim_utils.action_get_channelbag_for_slot(adt.action, adt.action_slot)"), ("for fcu", "channelbag.fcurves"), ("path", "fcu.data_path"), ("dpath", "STANDARD_TO_DELTA_PATHS[path]"), ("dpath", "path"), ("existingFCurves[dpath] +=", "[fcu.array_index]"), ("existingFCurves[dpath]", "[fcu.array_index]"), ("for fcu", "channelbag.fcurves"), ("standard_path", "fcu.data_path"), ("array_index", "fcu.array_index"), ("delta_path", "STANDARD_TO_DELTA_PATHS[standard_path]"), ("fcu.data_path", "delta_path"), ("default_array", "obj.bl_rna.properties[standard_path].default_array"), ("property_array", "getattr(obj, standard_path)"), ("property_array[array_index]", "default_array[array_index]")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not objects", "for obj in objects", "if adt is None or adt.action is None", "continue", "if not channelbag", "continue", "for fcu in channelbag.fcurves", "if path in STANDARD_TO_DELTA_PATHS", "if path in DELTA_PATHS", "continue", "if dpath in existingFCurves", "if fcu.array_index in existingFCurves[dpath]", "for fcu in channelbag.fcurves", "try", "except KeyError", "continue"],
            other_statements: &["from bpy_extras import anim_utils"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "DupliOffsetFromCursor", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Set offset used for collection instances based on cursor position",
        bl_idname: "object.instance_offset_from_cursor", bl_label: "Set Offset from Cursor", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL", "UNDO"],
        attrs: &[("__doc__", "Set offset used for collection instances based on cursor position"), ("bl_idname", "'object.instance_offset_from_cursor'"), ("bl_label", "'Set Offset from Cursor'"), ("bl_options", "{'INTERNAL', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("scene", "context.scene"), ("collection", "context.collection"), ("collection.instance_offset", "scene.cursor.location")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "DupliOffsetToCursor", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Set cursor position to the offset used for collection instances",
        bl_idname: "object.instance_offset_to_cursor", bl_label: "Set Cursor to Offset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL", "UNDO"],
        attrs: &[("__doc__", "Set cursor position to the offset used for collection instances"), ("bl_idname", "'object.instance_offset_to_cursor'"), ("bl_label", "'Set Cursor to Offset'"), ("bl_options", "{'INTERNAL', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("scene", "context.scene"), ("collection", "context.collection"), ("scene.cursor.location", "collection.instance_offset")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "DupliOffsetFromObject", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Set offset used for collection instances based on the active object position",
        bl_idname: "object.instance_offset_from_object", bl_label: "Set Offset from Object", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL", "UNDO"],
        attrs: &[("__doc__", "Set offset used for collection instances based on the active object position"), ("bl_idname", "'object.instance_offset_from_object'"), ("bl_label", "'Set Offset from Object'"), ("bl_options", "{'INTERNAL', 'UNDO'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.active_object is not None"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["context.active_object.evaluated_get(context.view_layer.depsgraph)", "ob_eval.matrix_world.to_translation()"],
            layout: &[],
            checks: &[], assignments: &[("ob_eval", "context.active_object.evaluated_get(context.view_layer.depsgraph)"), ("world_loc", "ob_eval.matrix_world.to_translation()"), ("collection", "context.collection"), ("collection.instance_offset", "world_loc")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "OBJECT_OT_assign_property_defaults", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Assign the current values of custom properties as their defaults, for use as part of the rest pose state in NLA track mixing",
        bl_idname: "object.assign_property_defaults", bl_label: "Assign Custom Property Values as Default", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Assign the current values of custom properties as their defaults, for use as part of the rest pose state in NLA track mixing"), ("bl_idname", "'object.assign_property_defaults'"), ("bl_label", "'Assign Custom Property Values as Default'"), ("bl_options", "{'UNDO', 'REGISTER'}"), ("process_data: BoolProperty(name='Process data properties', default=True)", ""), ("process_bones: BoolProperty(name='Process bone properties', default=True)", "")],
        properties: &[
            PropertyDef { name: "process_data", kind: "BoolProperty", args: &[("name", "'Process data properties'"), ("default", "True")] },
            PropertyDef { name: "process_bones", kind: "BoolProperty", args: &[("name", "'Process bone properties'"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("obj", "context.active_object")],
            returns: &["obj is not None and obj.is_editable and (obj.mode in {'POSE', 'OBJECT'})"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "assign_defaults", args: &["obj"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &["obj.items()", "rna_idprop_ui_prop_default_set(obj, prop, value)"],
            layout: &[],
            checks: &[("comprehension-if", "prop.is_runtime"), ("if", "prop not in rna_properties")], assignments: &[("for prop", "obj.bl_rna.properties"), ("rna_properties", "{prop.identifier for prop in obj.bl_rna.properties if prop.is_runtime}"), ("for (prop, value)", "obj.items()")],
            returns: &[], raises: &[], control_flow: &["for (prop, value) in obj.items()", "if prop not in rna_properties"],
            other_statements: &["from rna_prop_ui import rna_idprop_ui_prop_default_set"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.assign_defaults(obj)", "self.assign_defaults(pbone)", "self.assign_defaults(obj.data)", "isinstance(obj.data, bpy.types.Armature)", "self.assign_defaults(bone)"],
            layout: &[],
            checks: &[("if", "self.process_bones and obj.pose"), ("if", "self.process_data and obj.data and obj.data.is_editable"), ("if", "self.process_bones and isinstance(obj.data, bpy.types.Armature)")], assignments: &[("obj", "context.active_object"), ("for pbone", "obj.pose.bones"), ("for bone", "obj.data.bones")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if self.process_bones and obj.pose", "for pbone in obj.pose.bones", "if self.process_data and obj.data and obj.data.is_editable", "if self.process_bones and isinstance(obj.data, bpy.types.Armature)", "for bone in obj.data.bones"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[];
pub const REGISTERED_CLASSES: &[&str] = &["ClearAllRestrictRender", "DupliOffsetFromCursor", "DupliOffsetToCursor", "DupliOffsetFromObject", "IsolateTypeRender", "JoinUVs", "MakeDupliFace", "SelectCamera", "SelectHierarchy", "SelectPattern", "ShapeTransfer", "SubdivisionSet", "TransformsToDeltas", "TransformsToDeltasAnim", "OBJECT_OT_assign_property_defaults"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(ClearAllRestrictRender, DupliOffsetFromCursor, DupliOffsetToCursor, DupliOffsetFromObject, IsolateTypeRender, JoinUVs, MakeDupliFace, SelectCamera, SelectHierarchy, SelectPattern, ShapeTransfer, SubdivisionSet, TransformsToDeltas, TransformsToDeltasAnim, OBJECT_OT_assign_property_defaults)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import BoolProperty, EnumProperty, IntProperty, StringProperty"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_, contexts as i18n_contexts"), ("class", "SelectPattern"), ("class", "SelectCamera"), ("class", "SelectHierarchy"), ("class", "SubdivisionSet"), ("class", "ShapeTransfer"), ("class", "JoinUVs"), ("class", "MakeDupliFace"), ("class", "IsolateTypeRender"), ("class", "ClearAllRestrictRender"), ("class", "TransformsToDeltas"), ("class", "TransformsToDeltasAnim"), ("class", "DupliOffsetFromCursor"), ("class", "DupliOffsetToCursor"), ("class", "DupliOffsetFromObject"), ("class", "OBJECT_OT_assign_property_defaults"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 15); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "SelectPattern"); assert!(class_by_name("SelectPattern").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "OBJECT_OT_assign_property_defaults"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("object.select_pattern").map(|c| c.name), Some("SelectPattern")); assert_eq!(operator_idnames().len(), 15); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 4); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 15); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 33); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 15); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/object.py"); assert_eq!(ORIGINAL_LINES, 1036); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
