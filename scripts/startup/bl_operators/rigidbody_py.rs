//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/rigidbody.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/rigidbody.py";
pub const ORIGINAL_LINES: u32 = 323;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "bpy.props: EnumProperty, IntProperty", "BakeToKeyframes.execute: bpy_extras: anim_utils"];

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
        name: "CopyRigidbodySettings", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Copy Rigid Body settings from active object to selected",
        bl_idname: "rigidbody.object_settings_copy", bl_label: "Copy Rigid Body Settings", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Copy Rigid Body settings from active object to selected"), ("bl_idname", "'rigidbody.object_settings_copy'"), ("bl_label", "'Copy Rigid Body Settings'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("_attrs", "('type', 'kinematic', 'mass', 'collision_shape', 'use_margin', 'collision_margin', 'friction', 'restitution', 'use_deactivation', 'use_start_deactivated', 'deactivate_linear_velocity', 'deactivate_angular_velocity', 'linear_damping', 'angular_damping', 'collision_collections', 'mesh_source', 'use_deform', 'enabled')")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("obj", "context.object")],
            returns: &["obj and obj.rigid_body"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["o.select_set(False)", "rb_objects.append(o)", "bpy.ops.rigidbody.objects_add()", "o.select_set(True)", "setattr(rb_to, attr, getattr(rb_from, attr))", "getattr(rb_from, attr)"],
            layout: &[],
            checks: &[("if", "o.type != 'MESH' or o.rigid_body is not None"), ("if", "o.rigid_body is not None"), ("if", "objects"), ("if", "o == obj_act")], assignments: &[("obj_act", "context.object"), ("rb_objects", "[]"), ("for o", "context.selected_objects"), ("for o", "rb_objects"), ("objects", "context.selected_objects"), ("rb_from", "obj_act.rigid_body"), ("for o", "objects"), ("rb_to", "o.rigid_body"), ("for attr", "self._attrs")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for o in context.selected_objects", "if o.type != 'MESH' or o.rigid_body is not None", "if o.rigid_body is not None", "for o in rb_objects", "if objects", "for o in objects", "if o == obj_act", "continue", "for attr in self._attrs"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "BakeToKeyframes", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Bake rigid body transformations of selected objects to keyframes",
        bl_idname: "rigidbody.bake_to_keyframes", bl_label: "Bake to Keyframes", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Bake rigid body transformations of selected objects to keyframes"), ("bl_idname", "'rigidbody.bake_to_keyframes'"), ("bl_label", "'Bake to Keyframes'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("frame_start: IntProperty(name='Start Frame', description='Start frame for baking', min=0, max=300000, default=1)", ""), ("frame_end: IntProperty(name='End Frame', description='End frame for baking', min=1, max=300000, default=250)", ""), ("step: IntProperty(name='Frame Step', description='Frame Step', min=1, max=120, default=1)", "")],
        properties: &[
            PropertyDef { name: "frame_start", kind: "IntProperty", args: &[("name", "'Start Frame'"), ("description", "'Start frame for baking'"), ("min", "0"), ("max", "300000"), ("default", "1")] },
            PropertyDef { name: "frame_end", kind: "IntProperty", args: &[("name", "'End Frame'"), ("description", "'End frame for baking'"), ("min", "1"), ("max", "300000"), ("default", "250")] },
            PropertyDef { name: "step", kind: "IntProperty", args: &[("name", "'Frame Step'"), ("description", "'Frame Step'"), ("min", "1"), ("max", "120"), ("default", "1")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("obj", "context.object")],
            returns: &["obj and obj.rigid_body"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["range(self.frame_start, self.frame_end + 1, self.step)", "range(self.frame_start, self.frame_end + 1)", "obj.select_set(False)", "scene.frame_set(f)", "enumerate(objects)", "obj.matrix_world.copy()", "bake.append(mat)", "enumerate(frames_step)", "scene.frame_set(f)", "enumerate(objects)", "obj.matrix_parent_inverse.inverted()", "obj.parent.matrix_world.inverted()", "mat.to_translation()", "mat.to_quaternion()", "q1.dot(q2)", "mat.to_quaternion().to_axis_angle()", "mat.to_quaternion()", "mat.to_euler(rot_mode, obj.rotation_euler)", "bpy.ops.anim.keyframe_insert_by_name(type='BUILTIN_KSI_LocRot')", "bpy.ops.rigidbody.objects_remove()", "anim_utils.action_get_channelbag_for_slot(obj.animation_data.action, obj.animation_data.action_slot)", "len(keyframe_points)", "abs(val - val_prev)", "abs(val - val_next)", "keyframe_points.remove(keyframe_points[i])", "scene.frame_set(frame_orig)"],
            layout: &[],
            checks: &[("if", "not obj.rigid_body or obj.rigid_body.type != 'ACTIVE'"), ("if", "objects"), ("if", "f in frames_step"), ("if", "obj.parent"), ("if", "rot_mode == 'QUATERNION'"), ("if", "q1.dot(q2) < 0.0"), ("if", "rot_mode == 'AXIS_ANGLE'"), ("if", "not channelbag"), ("while", "i < len(keyframe_points) - 1"), ("if", "abs(val - val_prev) + abs(val - val_next) < 0.0001")], assignments: &[("bake", "[]"), ("objects", "[]"), ("scene", "context.scene"), ("frame_orig", "scene.frame_current"), ("frames_step", "range(self.frame_start, self.frame_end + 1, self.step)"), ("frames_full", "range(self.frame_start, self.frame_end + 1)"), ("for obj", "context.selected_objects"), ("objects", "context.selected_objects"), ("for f", "frames_full"), ("mat", "{}"), ("for (i, obj)", "enumerate(objects)"), ("mat[i]", "obj.matrix_world.copy()"), ("for (i, f)", "enumerate(frames_step)"), ("for (j, obj)", "enumerate(objects)"), ("mat", "bake[i][j]"), ("mat", "obj.matrix_parent_inverse.inverted() @ obj.parent.matrix_world.inverted() @ mat"), ("obj.location", "mat.to_translation()"), ("rot_mode", "obj.rotation_mode"), ("q1", "obj.rotation_quaternion"), ("q2", "mat.to_quaternion()"), ("obj.rotation_quaternion", "-q2"), ("obj.rotation_quaternion", "q2"), ("aa", "mat.to_quaternion().to_axis_angle()"), ("obj.rotation_axis_angle", "(aa[1], *aa[0])"), ("obj.rotation_euler", "mat.to_euler(rot_mode, obj.rotation_euler)"), ("for obj", "objects"), ("channelbag", "anim_utils.action_get_channelbag_for_slot(obj.animation_data.action, obj.animation_data.action_slot)"), ("for fcu", "channelbag.fcurves"), ("keyframe_points", "fcu.keyframe_points"), ("i", "1"), ("val_prev", "keyframe_points[i - 1].co[1]"), ("val_next", "keyframe_points[i + 1].co[1]"), ("val", "keyframe_points[i].co[1]"), ("i +=", "1"), ("for keyframe", "keyframe_points"), ("keyframe.interpolation", "'LINEAR'")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for obj in context.selected_objects", "if not obj.rigid_body or obj.rigid_body.type != 'ACTIVE'", "if objects", "for f in frames_full", "if f in frames_step", "for (i, obj) in enumerate(objects)", "for (i, f) in enumerate(frames_step)", "for (j, obj) in enumerate(objects)", "if obj.parent", "if rot_mode == 'QUATERNION'", "if q1.dot(q2) < 0.0", "if rot_mode == 'AXIS_ANGLE'", "for obj in objects", "if not channelbag", "continue", "for fcu in channelbag.fcurves", "while i < len(keyframe_points) - 1", "if abs(val - val_prev) + abs(val - val_next) < 0.0001", "for keyframe in keyframe_points"],
            other_statements: &["from bpy_extras import anim_utils"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["wm.invoke_props_dialog(self)"],
            layout: &[],
            checks: &[], assignments: &[("scene", "context.scene"), ("self.frame_start", "scene.frame_start"), ("self.frame_end", "scene.frame_end"), ("wm", "context.window_manager")],
            returns: &["wm.invoke_props_dialog(self)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ConnectRigidBodies", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Create rigid body constraints between selected rigid bodies",
        bl_idname: "rigidbody.connect", bl_label: "Connect Rigid Bodies", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Create rigid body constraints between selected rigid bodies"), ("bl_idname", "'rigidbody.connect'"), ("bl_label", "'Connect Rigid Bodies'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("con_type: EnumProperty(name='Type', description='Type of generated constraint', items=tuple(((e.identifier, e.name, e.description, e.value) for e in bpy.types.RigidBodyConstraint.bl_rna.properties['type'].enum_items)), default='FIXED')", ""), ("pivot_type: EnumProperty(name='Location', description='Constraint pivot location', items=(('CENTER', 'Center', 'Pivot location is between the constrained rigid bodies'), ('ACTIVE', 'Active', 'Pivot location is at the active object position'), ('SELECTED', 'Selected', 'Pivot location is at the selected object position')), default='CENTER')", ""), ("connection_pattern: EnumProperty(name='Connection Pattern', description='Pattern used to connect objects', items=(('SELECTED_TO_ACTIVE', 'Selected to Active', 'Connect selected objects to the active object'), ('CHAIN_DISTANCE', 'Chain by Distance', 'Connect objects as a chain based on distance, starting at the active object')), default='SELECTED_TO_ACTIVE')", "")],
        properties: &[
            PropertyDef { name: "con_type", kind: "EnumProperty", args: &[("name", "'Type'"), ("description", "'Type of generated constraint'"), ("items", "tuple(((e.identifier, e.name, e.description, e.value) for e in bpy.types.RigidBodyConstraint.bl_rna.properties['type'].enum_items))"), ("default", "'FIXED'")] },
            PropertyDef { name: "pivot_type", kind: "EnumProperty", args: &[("name", "'Location'"), ("description", "'Constraint pivot location'"), ("items", "(('CENTER', 'Center', 'Pivot location is between the constrained rigid bodies'), ('ACTIVE', 'Active', 'Pivot location is at the active object position'), ('SELECTED', 'Selected', 'Pivot location is at the selected object position'))"), ("default", "'CENTER'")] },
            PropertyDef { name: "connection_pattern", kind: "EnumProperty", args: &[("name", "'Connection Pattern'"), ("description", "'Pattern used to connect objects'"), ("items", "(('SELECTED_TO_ACTIVE', 'Selected to Active', 'Connect selected objects to the active object'), ('CHAIN_DISTANCE', 'Chain by Distance', 'Connect objects as a chain based on distance, starting at the active object'))"), ("default", "'SELECTED_TO_ACTIVE'")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("obj", "context.object")],
            returns: &["obj and obj.rigid_body"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_add_constraint", args: &["self", "context", "object1", "object2"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.data.objects.new('Constraint', object_data=None)", "context.scene.collection.objects.link(ob)", "ob.select_set(True)", "bpy.ops.rigidbody.constraint_add()"],
            layout: &[],
            checks: &[("if", "object1 == object2"), ("if", "self.pivot_type == 'ACTIVE'"), ("if", "self.pivot_type == 'SELECTED'")], assignments: &[("loc", "object1.location"), ("loc", "object2.location"), ("loc", "(object1.location + object2.location) / 2.0"), ("ob", "bpy.data.objects.new('Constraint', object_data=None)"), ("ob.location", "loc"), ("context.view_layer.objects.active", "ob"), ("con_obj", "context.active_object"), ("con_obj.empty_display_type", "'ARROWS'"), ("con", "con_obj.rigid_body_constraint"), ("con.type", "self.con_type"), ("con.object1", "object1"), ("con.object2", "object2")],
            returns: &[""], raises: &[], control_flow: &["if object1 == object2", "if self.pivot_type == 'ACTIVE'", "if self.pivot_type == 'SELECTED'"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["objects_tmp.remove(obj_act)", "objects_tmp.sort(key=lambda o: (last_obj.location - o.location).length)", "objects_tmp.pop(0)", "objs_sorted.append(last_obj)", "range(1, len(objs_sorted))", "len(objs_sorted)", "self._add_constraint(context, objs_sorted[i - 1], objs_sorted[i])", "self._add_constraint(context, obj_act, obj)", "bpy.ops.object.select_all(action='DESELECT')", "obj.select_set(True)", "self.report({'WARNING'}, 'No other objects selected')"],
            layout: &[],
            checks: &[("if", "self.connection_pattern == 'CHAIN_DISTANCE'"), ("while", "objects_tmp"), ("if", "change")], assignments: &[("view_layer", "context.view_layer"), ("objects", "context.selected_objects"), ("obj_act", "context.active_object"), ("change", "False"), ("objs_sorted", "[obj_act]"), ("objects_tmp", "context.selected_objects"), ("last_obj", "obj_act"), ("last_obj", "objects_tmp.pop(0)"), ("for i", "range(1, len(objs_sorted))"), ("change", "True"), ("for obj", "objects"), ("change", "True"), ("for obj", "objects"), ("view_layer.objects.active", "obj_act")],
            returns: &["{'FINISHED'}", "{'CANCELLED'}"], raises: &[], control_flow: &["if self.connection_pattern == 'CHAIN_DISTANCE'", "try", "except ValueError", "pass", "while objects_tmp", "for i in range(1, len(objs_sorted))", "for obj in objects", "if change", "for obj in objects"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[];
pub const REGISTERED_CLASSES: &[&str] = &["BakeToKeyframes", "ConnectRigidBodies", "CopyRigidbodySettings"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(BakeToKeyframes, ConnectRigidBodies, CopyRigidbodySettings)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import EnumProperty, IntProperty"), ("class", "CopyRigidbodySettings"), ("class", "BakeToKeyframes"), ("class", "ConnectRigidBodies"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 3); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "CopyRigidbodySettings"); assert!(class_by_name("CopyRigidbodySettings").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "ConnectRigidBodies"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("rigidbody.object_settings_copy").map(|c| c.name), Some("CopyRigidbodySettings")); assert_eq!(operator_idnames().len(), 3); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 6); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 8); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 3); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/rigidbody.py"); assert_eq!(ORIGINAL_LINES, 323); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
