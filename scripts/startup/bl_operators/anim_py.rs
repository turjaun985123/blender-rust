//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/anim.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons, call
//! sequences, assignments, returns and control flow are preserved as
//! data over local stand-in types; no Blender host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/anim.py";
pub const ORIGINAL_LINES: u32 = 836;
pub const STATUS: &str = "written-partial: bpy host objects, RNA registration and operator execution not modelled; tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &[
    "__future__: annotations",
    "bpy",
    "bpy.types: Operator",
    "bpy.props: IntProperty, BoolProperty, EnumProperty, StringProperty",
    "bpy.app.translations: pgettext_rpt as rpt_, contexts as i18n_contexts",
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
        name: "ANIM_OT_keying_set_export", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Export Keying Set to a Python script",
        bl_idname: "anim.keying_set_export", bl_label: "Export Keying Set...", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[
            ("__doc__", "Export Keying Set to a Python script"),
            ("bl_idname", "'anim.keying_set_export'"),
            ("bl_label", "'Export Keying Set...'"),
            ("filepath: StringProperty(subtype='FILE_PATH')", ""),
            ("filter_folder: BoolProperty(name='Filter folders', default=True, options={'HIDDEN'})", ""),
            ("filter_text: BoolProperty(name='Filter text', default=True, options={'HIDDEN'})", ""),
            ("filter_python: BoolProperty(name='Filter Python', default=True, options={'HIDDEN'})", ""),
        ],
        properties: &[
            PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'")] },
            PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("name", "'Filter folders'"), ("default", "True"), ("options", "{'HIDDEN'}")] },
            PropertyDef { name: "filter_text", kind: "BoolProperty", args: &[("name", "'Filter text'"), ("default", "True"), ("options", "{'HIDDEN'}")] },
            PropertyDef { name: "filter_python", kind: "BoolProperty", args: &[("name", "'Filter Python'"), ("default", "True"), ("options", "{'HIDDEN'}")] },
        ],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "Exception('Filepath not set')",
                    "open(self.filepath, 'w', encoding='utf8')",
                    "Exception('Could not open file')",
                    "f.write('# Keying Set: {:s}\\n'.format(ks.bl_idname))",
                    "'# Keying Set: {:s}\\n'.format(ks.bl_idname)",
                    "f.write('import bpy\\n\\n')",
                    "f.write('scene = bpy.context.scene\\n\\n')",
                    "f.write('# Keying Set Level declarations\\n')",
                    "f.write('ks = scene.keying_sets.new(idname={!r}, name={!r})\\n'.format(ks.bl_idname, ks.bl_label))",
                    "'ks = scene.keying_sets.new(idname={!r}, name={!r})\\n'.format(ks.bl_idname, ks.bl_label)",
                    "f.write('ks.bl_description = {!r}\\n'.format(ks.bl_description))",
                    "'ks.bl_description = {!r}\\n'.format(ks.bl_description)",
                    "f.write('\\n')",
                    "f.write('ks.use_insertkey_needed = {!r}\\n'.format(ks.use_insertkey_needed))",
                    "'ks.use_insertkey_needed = {!r}\\n'.format(ks.use_insertkey_needed)",
                    "f.write('ks.use_insertkey_visual = {!r}\\n'.format(ks.use_insertkey_visual))",
                    "'ks.use_insertkey_visual = {!r}\\n'.format(ks.use_insertkey_visual)",
                    "f.write('\\n')",
                    "ksp.id.bl_rna.identifier.startswith('ShaderNodeTree')",
                    "'bpy.data.materials[\"{:s}\"].node_tree'.format(escape_identifier(mat.name))",
                    "escape_identifier(mat.name)",
                    "'bpy.data.lights[\"{:s}\"].node_tree'.format(escape_identifier(light.name))",
                    "escape_identifier(light.name)",
                    "self.report({'WARNING'}, rpt_('Could not find material or light using Shader Node Tree - {:s}').format(str(ksp.id)))",
                    "rpt_('Could not find material or light using Shader Node Tree - {:s}').format(str(ksp.id))",
                    "rpt_('Could not find material or light using Shader Node Tree - {:s}')",
                    "str(ksp.id)",
                    "ksp.id.bl_rna.identifier.startswith('CompositorNodeTree')",
                    "'bpy.data.scenes[\"{:s}\"].compositing_node_group'.format(escape_identifier(scene.name))",
                    "escape_identifier(scene.name)",
                    "self.report({'WARNING'}, rpt_('Could not find scene using Compositor Node Tree - {:s}').format(str(ksp.id)))",
                    "rpt_('Could not find scene using Compositor Node Tree - {:s}').format(str(ksp.id))",
                    "rpt_('Could not find scene using Compositor Node Tree - {:s}')",
                    "str(ksp.id)",
                    "'bpy.data.shape_keys[\"{:s}\"]'.format(escape_identifier(ksp.id.name))",
                    "escape_identifier(ksp.id.name)",
                    "ksp.id.bl_rna.name.lower()",
                    "'bpy.data.{:s}[\"{:s}\"]'.format(idtype_list, escape_identifier(ksp.id.name))",
                    "escape_identifier(ksp.id.name)",
                    "'id_{:d}'.format(len(id_to_paths_cache))",
                    "len(id_to_paths_cache)",
                    "f.write(\"# ID's that are commonly used\\n\")",
                    "id_to_paths_cache.values()",
                    "f.write('{:s} = {:s}\\n'.format(id_pair[0], id_pair[1]))",
                    "'{:s} = {:s}\\n'.format(id_pair[0], id_pair[1])",
                    "f.write('\\n')",
                    "f.write('# Path Definitions\\n')",
                    "f.write('ksp = ks.paths.add(')",
                    "f.write('{:s}, {!r}'.format(id_bpy_path, ksp.data_path))",
                    "'{:s}, {!r}'.format(id_bpy_path, ksp.data_path)",
                    "f.write(', index=-1')",
                    "f.write(', index={:d}'.format(ksp.array_index))",
                    "', index={:d}'.format(ksp.array_index)",
                    "f.write(', group_method={!r}, group_name={!r}'.format(ksp.group_method, ksp.group))",
                    "', group_method={!r}, group_name={!r}'.format(ksp.group_method, ksp.group)",
                    "f.write(', group_method={!r}'.format(ksp.group_method))",
                    "', group_method={!r}'.format(ksp.group_method)",
                    "f.write(')\\n')",
                    "f.write('\\n')",
                    "f.close()",
                ],
                layout: &[],
                checks: &[
                    ("if", "not self.filepath"),
                    ("if", "not f"),
                    ("if", "ksp.id is None"),
                    ("ksp.id", "Is None"),
                    ("if", "ksp.id in id_to_paths_cache"),
                    ("ksp.id", "In id_to_paths_cache"),
                    ("if", "ksp.id.bl_rna.identifier.startswith('ShaderNodeTree')"),
                    ("if", "mat.node_tree == ksp.id"),
                    ("mat.node_tree", "Eq ksp.id"),
                    ("if", "not found"),
                    ("if", "light.node_tree == ksp.id"),
                    ("light.node_tree", "Eq ksp.id"),
                    ("if", "not found"),
                    ("if", "ksp.id.bl_rna.identifier.startswith('CompositorNodeTree')"),
                    ("if", "scene.compositing_node_group == ksp.id"),
                    ("scene.compositing_node_group", "Eq ksp.id"),
                    ("if", "ksp.id.bl_rna.name == 'Key'"),
                    ("ksp.id.bl_rna.name", "Eq 'Key'"),
                    ("if", "ksp.id"),
                    ("if", "ksp.use_entire_array"),
                    ("if", "ksp.group_method == 'NAMED'"),
                    ("ksp.group_method", "Eq 'NAMED'"),
                    ("if", "ksp.group_method != 'KEYINGSET'"),
                    ("ksp.group_method", "NotEq 'KEYINGSET'"),
                ], assignments: &[
                    ("f", "open(self.filepath, 'w', encoding='utf8')"),
                    ("scene", "context.scene"),
                    ("ks", "scene.keying_sets.active"),
                    ("id_to_paths_cache", "{}"),
                    ("for ksp", "ks.paths"),
                    ("id_bpy_path", "'bpy.data.nodes[\"{:s}\"]'"),
                    ("found", "False"),
                    ("for mat", "bpy.data.materials"),
                    ("id_bpy_path", "'bpy.data.materials[\"{:s}\"].node_tree'.format(escape_identifier(mat.name))"),
                    ("found", "True"),
                    ("for light", "bpy.data.lights"),
                    ("id_bpy_path", "'bpy.data.lights[\"{:s}\"].node_tree'.format(escape_identifier(light.name))"),
                    ("found", "True"),
                    ("for scene", "bpy.data.scenes"),
                    ("id_bpy_path", "'bpy.data.scenes[\"{:s}\"].compositing_node_group'.format(escape_identifier(scene.name))"),
                    ("id_bpy_path", "'bpy.data.shape_keys[\"{:s}\"]'.format(escape_identifier(ksp.id.name))"),
                    ("idtype_list", "ksp.id.bl_rna.name.lower() + 's'"),
                    ("id_bpy_path", "'bpy.data.{:s}[\"{:s}\"]'.format(idtype_list, escape_identifier(ksp.id.name))"),
                    ("short_id", "'id_{:d}'.format(len(id_to_paths_cache))"),
                    ("id_to_paths_cache[ksp.id]", "[short_id, id_bpy_path]"),
                    ("for id_pair", "id_to_paths_cache.values()"),
                    ("for ksp", "ks.paths"),
                    ("id_bpy_path", "id_to_paths_cache[ksp.id][0]"),
                    ("id_bpy_path", "'None'"),
                ],
                returns: &["{'FINISHED'}"], raises: &["Exception('Filepath not set')", "Exception('Could not open file')"], control_flow: &[
                    "if not self.filepath",
                    "if not f",
                    "for ksp in ks.paths",
                    "if ksp.id is None",
                    "continue",
                    "if ksp.id in id_to_paths_cache",
                    "continue",
                    "if ksp.id.bl_rna.identifier.startswith('ShaderNodeTree')",
                    "for mat in bpy.data.materials",
                    "if mat.node_tree == ksp.id",
                    "break",
                    "if not found",
                    "for light in bpy.data.lights",
                    "if light.node_tree == ksp.id",
                    "break",
                    "if not found",
                    "if ksp.id.bl_rna.identifier.startswith('CompositorNodeTree')",
                    "for scene in bpy.data.scenes",
                    "if scene.compositing_node_group == ksp.id",
                    "break",
                    "if ksp.id.bl_rna.name == 'Key'",
                    "for id_pair in id_to_paths_cache.values()",
                    "for ksp in ks.paths",
                    "if ksp.id",
                    "if ksp.use_entire_array",
                    "if ksp.group_method == 'NAMED'",
                    "if ksp.group_method != 'KEYINGSET'",
                ],
                other_statements: &["from bpy.utils import escape_identifier"],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["wm.fileselect_add(self)"],
                layout: &[],
                checks: &[], assignments: &[("wm", "context.window_manager")],
                returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "NLA_OT_bake", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Bake all selected objects location/scale/rotation animation to an action",
        bl_idname: "nla.bake", bl_label: "Bake Action", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", "Bake all selected objects location/scale/rotation animation to an action"),
            ("bl_idname", "'nla.bake'"),
            ("bl_label", "'Bake Action'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
            ("frame_start: IntProperty(name='Start Frame', description='Start frame for baking', min=0, max=300000, default=1)", ""),
            ("frame_end: IntProperty(name='End Frame', description='End frame for baking', min=1, max=300000, default=250)", ""),
            ("step: IntProperty(name='Frame Step', description='Number of frames to skip forward while baking each frame', min=1, max=120, default=1)", ""),
            ("only_selected: BoolProperty(name='Only Selected Bones', description='Only key selected bones (Pose baking only)', default=True)", ""),
            ("visual_keying: BoolProperty(name='Visual Keying', description='Keyframe from the final transformations (with constraints applied)', default=False)", ""),
            (concat!("clear_constraints: BoolProperty(name='Clear Local Constraints', ", "description='Remove all constraints from keyed object/bones. To get a correct bake with this setting Visual Keying ", "should be enabled', default=False)"), ""),
            ("clear_parents: BoolProperty(name='Clear Parents', description='Bake animation onto the object then clear parents (objects only)', default=False)", ""),
            (concat!("use_current_action: BoolProperty(name='Overwrite Current Action', description='Bake animation into current action, ", "instead of creating a new one (useful for baking only part of bones in an armature)', default=False)"), ""),
            ("clean_curves: BoolProperty(name='Clean Curves', description='After baking curves, remove redundant keys', default=False)", ""),
            (concat!("bake_types: EnumProperty(name='Bake Data', translation_context=i18n_contexts.id_action, ", "description=\"Which data's transformations to bake\", options={'ENUM_FLAG'}, items=(('POSE', 'Pose', ", "'Bake bones transformations'), ('OBJECT', 'Object', 'Bake object transformations')), default={'POSE'})"), ""),
            (concat!("channel_types: EnumProperty(name='Channels', description='Which channels to bake', options={'ENUM_FLAG'}, ", "items=(('LOCATION', 'Location', 'Bake location channels'), ('ROTATION', 'Rotation', 'Bake rotation channels'), ", "('SCALE', 'Scale', 'Bake scale channels'), ('BBONE', 'B-Bone', 'Bake B-Bone channels'), ('PROPS', ", "'Custom Properties', 'Bake custom properties')), default={'LOCATION', 'ROTATION', 'SCALE', 'BBONE', 'PROPS'})"), ""),
        ],
        properties: &[
            PropertyDef { name: "frame_start", kind: "IntProperty", args: &[
                ("name", "'Start Frame'"),
                ("description", "'Start frame for baking'"),
                ("min", "0"),
                ("max", "300000"),
                ("default", "1"),
            ] },
            PropertyDef { name: "frame_end", kind: "IntProperty", args: &[
                ("name", "'End Frame'"),
                ("description", "'End frame for baking'"),
                ("min", "1"),
                ("max", "300000"),
                ("default", "250"),
            ] },
            PropertyDef { name: "step", kind: "IntProperty", args: &[
                ("name", "'Frame Step'"),
                ("description", "'Number of frames to skip forward while baking each frame'"),
                ("min", "1"),
                ("max", "120"),
                ("default", "1"),
            ] },
            PropertyDef { name: "only_selected", kind: "BoolProperty", args: &[("name", "'Only Selected Bones'"), ("description", "'Only key selected bones (Pose baking only)'"), ("default", "True")] },
            PropertyDef { name: "visual_keying", kind: "BoolProperty", args: &[("name", "'Visual Keying'"), ("description", "'Keyframe from the final transformations (with constraints applied)'"), ("default", "False")] },
            PropertyDef { name: "clear_constraints", kind: "BoolProperty", args: &[
                ("name", "'Clear Local Constraints'"),
                ("description", "'Remove all constraints from keyed object/bones. To get a correct bake with this setting Visual Keying should be enabled'"),
                ("default", "False"),
            ] },
            PropertyDef { name: "clear_parents", kind: "BoolProperty", args: &[("name", "'Clear Parents'"), ("description", "'Bake animation onto the object then clear parents (objects only)'"), ("default", "False")] },
            PropertyDef { name: "use_current_action", kind: "BoolProperty", args: &[
                ("name", "'Overwrite Current Action'"),
                ("description", "'Bake animation into current action, instead of creating a new one (useful for baking only part of bones in an armature)'"),
                ("default", "False"),
            ] },
            PropertyDef { name: "clean_curves", kind: "BoolProperty", args: &[("name", "'Clean Curves'"), ("description", "'After baking curves, remove redundant keys'"), ("default", "False")] },
            PropertyDef { name: "bake_types", kind: "EnumProperty", args: &[
                ("name", "'Bake Data'"),
                ("translation_context", "i18n_contexts.id_action"),
                ("description", "\"Which data's transformations to bake\""),
                ("options", "{'ENUM_FLAG'}"),
                ("items", "(('POSE', 'Pose', 'Bake bones transformations'), ('OBJECT', 'Object', 'Bake object transformations'))"),
                ("default", "{'POSE'}"),
            ] },
            PropertyDef { name: "channel_types", kind: "EnumProperty", args: &[
                ("name", "'Channels'"),
                ("description", "'Which channels to bake'"),
                ("options", "{'ENUM_FLAG'}"),
                ("items", concat!("(('LOCATION', 'Location', 'Bake location channels'), ('ROTATION', 'Rotation', 'Bake rotation channels'), ('SCALE', ", "'Scale', 'Bake scale channels'), ('BBONE', 'B-Bone', 'Bake B-Bone channels'), ('PROPS', 'Custom Properties', ", "'Bake custom properties'))")),
                ("default", "{'LOCATION', 'ROTATION', 'SCALE', 'BBONE', 'PROPS'}"),
            ] },
        ],
        methods: &[
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    concat!("anim_utils.BakeOptions(only_selected=self.only_selected, do_pose='POSE' in self.bake_types, ", "do_object='OBJECT' in self.bake_types, do_visual_keying=self.visual_keying, ", "do_constraint_clear=self.clear_constraints, do_parents_clear=self.clear_parents, do_clean=self.clean_curves, ", "do_location='LOCATION' in self.channel_types, do_rotation='ROTATION' in self.channel_types, ", "do_scale='SCALE' in self.channel_types, do_bbone='BBONE' in self.channel_types, ", "do_custom_props='PROPS' in self.channel_types)"),
                    "list(armatures)",
                    "getattr(context, 'pose_object', None)",
                    "objects.append(pose_object)",
                    "getattr(obj.animation_data, 'action', None)",
                    "anim_utils.bake_action_objects(object_action_pairs, frames=range(self.frame_start, self.frame_end + 1, self.step), bake_options=bake_options)",
                    "range(self.frame_start, self.frame_end + 1, self.step)",
                    "any(actions)",
                    "self.report({'INFO'}, 'Nothing to bake')",
                ],
                layout: &[],
                checks: &[
                    ("'POSE'", "In self.bake_types"),
                    ("'OBJECT'", "In self.bake_types"),
                    ("'LOCATION'", "In self.channel_types"),
                    ("'ROTATION'", "In self.channel_types"),
                    ("'SCALE'", "In self.channel_types"),
                    ("'BBONE'", "In self.channel_types"),
                    ("'PROPS'", "In self.channel_types"),
                    ("if", "bake_options.do_pose and self.only_selected"),
                    ("if", "bake_options.do_pose and (not bake_options.do_object)"),
                    ("if", "pose_object and pose_object not in objects"),
                    ("pose_object", "NotIn objects"),
                    ("obj.pose", "IsNot None"),
                    ("if", "not any(actions)"),
                ], assignments: &[
                    ("bake_options", concat!("anim_utils.BakeOptions(only_selected=self.only_selected, do_pose='POSE' in self.bake_types, ", "do_object='OBJECT' in self.bake_types, do_visual_keying=self.visual_keying, ", "do_constraint_clear=self.clear_constraints, do_parents_clear=self.clear_parents, do_clean=self.clean_curves, ", "do_location='LOCATION' in self.channel_types, do_rotation='ROTATION' in self.channel_types, ", "do_scale='SCALE' in self.channel_types, do_bbone='BBONE' in self.channel_types, ", "do_custom_props='PROPS' in self.channel_types)")),
                    ("pose_bones", "context.selected_pose_bones or []"),
                    ("armatures", "{pose_bone.id_data for pose_bone in pose_bones}"),
                    ("objects", "list(armatures)"),
                    ("objects", "context.selected_editable_objects"),
                    ("pose_object", "getattr(context, 'pose_object', None)"),
                    ("objects", "[obj for obj in objects if obj.pose is not None]"),
                    ("object_action_pairs", "[(obj, getattr(obj.animation_data, 'action', None)) for obj in objects] if self.use_current_action else [(obj, None) for obj in objects]"),
                    ("actions", "anim_utils.bake_action_objects(object_action_pairs, frames=range(self.frame_start, self.frame_end + 1, self.step), bake_options=bake_options)"),
                ],
                returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &[
                    "if bake_options.do_pose and self.only_selected",
                    "if bake_options.do_pose and (not bake_options.do_object)",
                    "if pose_object and pose_object not in objects",
                    "if not any(actions)",
                ],
                other_statements: &["from bpy_extras import anim_utils"],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["wm.invoke_props_dialog(self)"],
                layout: &[],
                checks: &[("if", "scene.use_preview_range"), ("context.mode", "Eq 'POSE'")], assignments: &[
                    ("scene", "context.scene"),
                    ("self.frame_start", "scene.frame_preview_start"),
                    ("self.frame_end", "scene.frame_preview_end"),
                    ("self.frame_start", "scene.frame_start"),
                    ("self.frame_end", "scene.frame_end"),
                    ("self.bake_types", "{'POSE'} if context.mode == 'POSE' else {'OBJECT'}"),
                    ("wm", "context.window_manager"),
                ],
                returns: &["wm.invoke_props_dialog(self)"], raises: &[], control_flow: &["if scene.use_preview_range"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ClearUselessActions", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Mark actions with no F-Curves for deletion after save and reload of file preserving \"action libraries\"",
        bl_idname: "anim.clear_useless_actions", bl_label: "Clear Useless Actions", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", "Mark actions with no F-Curves for deletion after save and reload of file preserving \"action libraries\""),
            ("bl_idname", "'anim.clear_useless_actions'"),
            ("bl_label", "'Clear Useless Actions'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
            ("only_unused: BoolProperty(name='Only Unused', description='Only unused (Fake User only) actions get considered', default=True)", ""),
        ],
        properties: &[
            PropertyDef { name: "only_unused", kind: "BoolProperty", args: &[("name", "'Only Unused'"), ("description", "'Only unused (Fake User only) actions get considered'"), ("default", "True")] },
        ],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "_context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["bool(bpy.data.actions)"],
                layout: &[],
                checks: &[], assignments: &[],
                returns: &["bool(bpy.data.actions)"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "has_fcurves", args: &["action: bpy.types.Action"], decorators: &["staticmethod"],
                doc: "", return_annotation: "bool",
                calls: &[],
                layout: &[],
                checks: &[("assert", "strip.type == 'KEYFRAME'"), ("strip.type", "Eq 'KEYFRAME'"), ("if", "channelbag.fcurves")], assignments: &[("for layer", "action.layers"), ("for strip", "layer.strips"), ("for channelbag", "strip.channelbags")],
                returns: &["True", "False"], raises: &[], control_flow: &["for layer in action.layers", "for strip in layer.strips", "for channelbag in strip.channelbags", "if channelbag.fcurves"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "self.has_fcurves(action)",
                    "action.user_clear()",
                    "self.report({'INFO'}, rpt_('Removed {:d} empty and/or fake-user only Actions').format(removed))",
                    "rpt_('Removed {:d} empty and/or fake-user only Actions').format(removed)",
                    "rpt_('Removed {:d} empty and/or fake-user only Actions')",
                ],
                layout: &[],
                checks: &[
                    ("if", "self.only_unused is False or (action.use_fake_user and action.users == 1)"),
                    ("self.only_unused", "Is False"),
                    ("action.users", "Eq 1"),
                    ("if", "not self.has_fcurves(action)"),
                ], assignments: &[("removed", "0"), ("for action", "bpy.data.actions"), ("removed Add", "1")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for action in bpy.data.actions", "if self.only_unused is False or (action.use_fake_user and action.users == 1)", "if not self.has_fcurves(action)"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ARMATURE_OT_copy_bone_color_to_selected", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Copy the bone color of the active bone to all selected bones",
        bl_idname: "armature.copy_bone_color_to_selected", bl_label: "Copy Colors to Selected", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", "Copy the bone color of the active bone to all selected bones"),
            ("bl_idname", "'armature.copy_bone_color_to_selected'"),
            ("bl_label", "'Copy Colors to Selected'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
            ("_bone_type_enum", concat!("[('EDIT', 'Bone', 'Copy Bone colors from the active bone to all selected bones'), ('POSE', 'Pose Bone', ", "'Copy Pose Bone colors from the active pose bone to all selected pose bones')]")),
            ("bone_type: EnumProperty(name='Type', items=_bone_type_enum)", ""),
        ],
        properties: &[
            PropertyDef { name: "bone_type", kind: "EnumProperty", args: &[("name", "'Type'"), ("items", "_bone_type_enum")] },
        ],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[("context.mode", "In {'EDIT_ARMATURE', 'POSE'}")], assignments: &[],
                returns: &["context.mode in {'EDIT_ARMATURE', 'POSE'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "self.report({'ERROR'}, 'Go to pose mode to copy pose bone colors')",
                    "self.report({'ERROR'}, rpt_('Cannot do anything in mode {!r}').format(context.mode))",
                    "rpt_('Cannot do anything in mode {!r}').format(context.mode)",
                    "rpt_('Cannot do anything in mode {!r}')",
                    "self.report({'ERROR'}, 'No active bone to copy from')",
                    "self.report({'ERROR'}, 'No selected bones to copy to')",
                    "enumerate(bones_dest)",
                    "getattr(bone_source.color.custom, custom_field)",
                    "setattr(bone_dest.color.custom, custom_field, color)",
                    "self.report({'INFO'}, rpt_('Bone colors were synced; for {:d} bones this will not be visible due to pose bone color overrides').format(num_pose_color_overrides))",
                    "rpt_('Bone colors were synced; for {:d} bones this will not be visible due to pose bone color overrides').format(num_pose_color_overrides)",
                    "rpt_('Bone colors were synced; for {:d} bones this will not be visible due to pose bone color overrides')",
                ],
                layout: &[],
                checks: &[
                    ("if", "not bone_source"),
                    ("if", "not bones_dest"),
                    ("if", "self.bone_type == 'EDIT' and pose_bones_to_check"),
                    ("self.bone_type", "Eq 'EDIT'"),
                    ("if", "pose_bone.color.palette != 'DEFAULT'"),
                    ("pose_bone.color.palette", "NotEq 'DEFAULT'"),
                    ("if", "num_pose_color_overrides"),
                ], assignments: &[
                    ("bone_source", "context.active_bone"),
                    ("bones_dest", "context.selected_bones"),
                    ("pose_bones_to_check", "[]"),
                    ("bone_source", "context.active_pose_bone"),
                    ("bones_dest", "context.selected_pose_bones"),
                    ("pose_bones_to_check", "[]"),
                    ("bone_source", "context.active_bone"),
                    ("pose_bones_to_check", "context.selected_pose_bones"),
                    ("bones_dest", "[posebone.bone for posebone in pose_bones_to_check]"),
                    ("num_pose_color_overrides", "0"),
                    ("for (index, bone_dest)", "enumerate(bones_dest)"),
                    ("bone_dest.color.palette", "bone_source.color.palette"),
                    ("for custom_field", "('normal', 'select', 'active')"),
                    ("color", "getattr(bone_source.color.custom, custom_field)"),
                    ("pose_bone", "pose_bones_to_check[index]"),
                    ("num_pose_color_overrides Add", "1"),
                ],
                returns: &["{'OPERATOR_CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &[
                    "match (self.bone_type, context.mode)",
                    "case ['POSE', 'EDIT_ARMATURE']",
                    "case ['EDIT', 'EDIT_ARMATURE']",
                    "case ['POSE', 'POSE']",
                    "case ['EDIT', 'POSE']",
                    "case _",
                    "if not bone_source",
                    "if not bones_dest",
                    "for (index, bone_dest) in enumerate(bones_dest)",
                    "for custom_field in ('normal', 'select', 'active')",
                    "if self.bone_type == 'EDIT' and pose_bones_to_check",
                    "if pose_bone.color.palette != 'DEFAULT'",
                    "if num_pose_color_overrides",
                ],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ARMATURE_OT_collection_show_all", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Show all bone collections",
        bl_idname: "armature.collection_show_all", bl_label: "Show All", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("__doc__", "Show all bone collections"), ("bl_idname", "'armature.collection_show_all'"), ("bl_label", "'Show All'"), ("bl_options", "{'REGISTER', 'UNDO'}")],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["_armature_from_context(context)"],
                layout: &[],
                checks: &[("_armature_from_context(context)", "IsNot None")], assignments: &[],
                returns: &["_armature_from_context(context) is not None"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["_armature_from_context(context)"],
                layout: &[],
                checks: &[], assignments: &[("arm", "_armature_from_context(context)"), ("for bcoll", "arm.collections_all"), ("bcoll.is_visible", "True")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for bcoll in arm.collections_all"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ARMATURE_OT_collection_unsolo_all", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Clear the 'solo' setting on all bone collections",
        bl_idname: "armature.collection_unsolo_all", bl_label: "Un-solo All", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", "Clear the 'solo' setting on all bone collections"),
            ("bl_idname", "'armature.collection_unsolo_all'"),
            ("bl_label", "'Un-solo All'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["_armature_from_context(context)", "cls.poll_message_set(\"None of the bone collections is marked 'solo'\")"],
                layout: &[],
                checks: &[("if", "not armature"), ("if", "not armature.collections.is_solo_active")], assignments: &[("armature", "_armature_from_context(context)")],
                returns: &["False", "False", "True"], raises: &[], control_flow: &["if not armature", "if not armature.collections.is_solo_active"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["_armature_from_context(context)"],
                layout: &[],
                checks: &[], assignments: &[("arm", "_armature_from_context(context)"), ("for bcoll", "arm.collections_all"), ("bcoll.is_solo", "False")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for bcoll in arm.collections_all"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ARMATURE_OT_collection_remove_unused", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Remove all bone collections that have neither bones nor children. This is done recursively, so bone collections that only have unused children are also removed",
        bl_idname: "armature.collection_remove_unused", bl_label: "Remove Unused Bone Collections", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", "Remove all bone collections that have neither bones nor children. This is done recursively, so bone collections that only have unused children are also removed"),
            ("bl_idname", "'armature.collection_remove_unused'"),
            ("bl_label", "'Remove Unused Bone Collections'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["_armature_from_context(context)", "len(armature.collections)"],
                layout: &[],
                checks: &[("if", "not armature"), ("len(armature.collections)", "Gt 0")], assignments: &[("armature", "_armature_from_context(context)")],
                returns: &["False", "len(armature.collections) > 0"], raises: &[], control_flow: &["if not armature"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "self.execute_edit_mode(context)",
                    "_armature_from_context(context)",
                    "len(bcoll.bones_recursive)",
                    "self.report({'INFO'}, 'All bone collections are in use')",
                    "self.remove_bcolls(armature, bcolls_to_remove)",
                ],
                layout: &[],
                checks: &[("if", "context.mode == 'EDIT_ARMATURE'"), ("context.mode", "Eq 'EDIT_ARMATURE'"), ("len(bcoll.bones_recursive)", "Eq 0"), ("if", "not bcolls_to_remove")], assignments: &[("armature", "_armature_from_context(context)"), ("bcolls_to_remove", "{bcoll for bcoll in armature.collections_all if len(bcoll.bones_recursive) == 0}")],
                returns: &["self.execute_edit_mode(context)", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if context.mode == 'EDIT_ARMATURE'", "if not bcolls_to_remove"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute_edit_mode", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "_armature_from_context(context)",
                    "self.visit(root, bcolls_with_bones, bcolls_to_remove)",
                    "self.report({'INFO'}, 'All bone collections are in use')",
                    "self.remove_bcolls(armature, bcolls_to_remove)",
                ],
                layout: &[],
                checks: &[("if", "not bcolls_to_remove")], assignments: &[
                    ("armature", "_armature_from_context(context)"),
                    ("bcolls_with_bones", "{bcoll for ebone in armature.edit_bones for bcoll in ebone.collections}"),
                    ("bcolls_to_remove", "[]"),
                    ("for root", "armature.collections"),
                ],
                returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["for root in armature.collections", "if not bcolls_to_remove"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "visit", args: &["self", "bcoll", "bcolls_with_bones", "bcolls_to_remove"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["self.visit(child, bcolls_with_bones, bcolls_to_remove)", "bcolls_to_remove.append(bcoll)"],
                layout: &[],
                checks: &[("bcoll", "In bcolls_with_bones"), ("if", "not has_bones")], assignments: &[
                    ("has_bones", "bcoll in bcolls_with_bones"),
                    ("for child", "bcoll.children"),
                    ("child_has_bones", "self.visit(child, bcolls_with_bones, bcolls_to_remove)"),
                    ("has_bones", "has_bones or child_has_bones"),
                ],
                returns: &["has_bones"], raises: &[], control_flow: &["for child in bcoll.children", "if not has_bones"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "remove_bcolls", args: &["self", "armature", "bcolls_to_remove"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "len(armature.collections_all)",
                    "len(bcolls_to_remove)",
                    "reversed(list(bcolls_to_remove))",
                    "list(bcolls_to_remove)",
                    "armature.collections.remove(bcoll)",
                    "self.report({'INFO'}, rpt_('Removed {:d} of {:d} bone collections').format(num_bcolls_to_remove, num_bcolls_before_removal))",
                    "rpt_('Removed {:d} of {:d} bone collections').format(num_bcolls_to_remove, num_bcolls_before_removal)",
                    "rpt_('Removed {:d} of {:d} bone collections')",
                ],
                layout: &[],
                checks: &[], assignments: &[("num_bcolls_before_removal", "len(armature.collections_all)"), ("num_bcolls_to_remove", "len(bcolls_to_remove)"), ("for bcoll", "reversed(list(bcolls_to_remove))")],
                returns: &[], raises: &[], control_flow: &["for bcoll in reversed(list(bcolls_to_remove))"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ANIM_OT_slot_new_for_id", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: concat!("Create a new Action Slot for an ID.\n\nNote that _which_ ID should get this slot must be set in the 'animated_id' ", "context pointer, using:\n\n>>> layout.context_pointer_set(\"animated_id\", ", "animated_id)\n\nWhen the ID already has a slot assigned, the newly-created slot will be\nnamed after it (ensuring ", "uniqueness with a numerical suffix) and any\nanimation data of the assigned slot will be duplicated for the new ", "slot."),
        bl_idname: "anim.slot_new_for_id", bl_label: "New Slot", bl_description: "Create a new action slot for this data-block, to hold its animation",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", concat!("Create a new Action Slot for an ID.\n\nNote that _which_ ID should get this slot must be set in the 'animated_id' ", "context pointer, using:\n\n>>> layout.context_pointer_set(\"animated_id\", ", "animated_id)\n\nWhen the ID already has a slot assigned, the newly-created slot will be\nnamed after it (ensuring ", "uniqueness with a numerical suffix) and any\nanimation data of the assigned slot will be duplicated for the new ", "slot.")),
            ("bl_idname", "'anim.slot_new_for_id'"),
            ("bl_label", "'New Slot'"),
            ("bl_description", "'Create a new action slot for this data-block, to hold its animation'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &[
                    "getattr(context, 'animated_id', None)",
                    "cls.poll_message_set('An action slot can only be created when an action is assigned')",
                    "cls.poll_message_set('Creating a new Slot is not possible on a linked Action')",
                ],
                layout: &[],
                checks: &[
                    ("if", "not animated_id"),
                    ("if", "not animated_id.animation_data or not animated_id.animation_data.action"),
                    ("if", "not animated_id.animation_data.action.is_editable"),
                ], assignments: &[("animated_id", "getattr(context, 'animated_id', None)")],
                returns: &["False", "False", "False", "True"], raises: &[], control_flow: &[
                    "if not animated_id",
                    "if not animated_id.animation_data or not animated_id.animation_data.action",
                    "if not animated_id.animation_data.action.is_editable",
                ],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["adt.action_slot.duplicate()", "adt.action.slots.new(animated_id.id_type, slot_name)"],
                layout: &[],
                checks: &[("if", "adt.action_slot")], assignments: &[
                    ("animated_id", "context.animated_id"),
                    ("adt", "animated_id.animation_data"),
                    ("slot", "adt.action_slot.duplicate()"),
                    ("slot_name", "adt.last_slot_identifier[2:] or animated_id.name"),
                    ("slot", "adt.action.slots.new(animated_id.id_type, slot_name)"),
                    ("adt.action_slot", "slot"),
                ],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if adt.action_slot"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ANIM_OT_slot_unassign_from_id", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: concat!("Un-assign the assigned Action Slot from an ID.\n\nNote that _which_ ID should get this slot unassigned must be set ", "in the\n\"animated_id\" context pointer, using:\n\n>>> layout.context_pointer_set(\"animated_id\", animated_id)"),
        bl_idname: "anim.slot_unassign_from_id", bl_label: "Unassign Slot", bl_description: "Un-assign the action slot, effectively making this data-block non-animated",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", concat!("Un-assign the assigned Action Slot from an ID.\n\nNote that _which_ ID should get this slot unassigned must be set ", "in the\n\"animated_id\" context pointer, using:\n\n>>> layout.context_pointer_set(\"animated_id\", animated_id)")),
            ("bl_idname", "'anim.slot_unassign_from_id'"),
            ("bl_label", "'Unassign Slot'"),
            ("bl_description", "'Un-assign the action slot, effectively making this data-block non-animated'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["getattr(context, 'animated_id', None)", "cls.poll_message_set('This data-block has no Action slot assigned')"],
                layout: &[],
                checks: &[("if", "not animated_id"), ("if", "not animated_id.animation_data or not animated_id.animation_data.action_slot")], assignments: &[("animated_id", "getattr(context, 'animated_id', None)")],
                returns: &["False", "False", "True"], raises: &[], control_flow: &["if not animated_id", "if not animated_id.animation_data or not animated_id.animation_data.action_slot"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[],
                layout: &[],
                checks: &[], assignments: &[("animated_id", "context.animated_id"), ("animated_id.animation_data.action_slot", "None")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "generic_slot_unassign_mixin", bases: &[], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("context_property_name", "''")],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["getattr(context, cls.context_property_name, None)", "cls.poll_message_set('No Action slot is assigned, so there is nothing to un-assign')"],
                layout: &[],
                checks: &[("if", "not slot_user"), ("if", "not slot_user.action_slot")], assignments: &[("slot_user", "getattr(context, cls.context_property_name, None)")],
                returns: &["False", "False", "True"], raises: &[], control_flow: &["if not slot_user", "if not slot_user.action_slot"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &["getattr(context, self.context_property_name, None)"],
                layout: &[],
                checks: &[], assignments: &[("slot_user", "getattr(context, self.context_property_name, None)"), ("slot_user.action_slot", "None")],
                returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
    ClassDef {
        name: "ANIM_OT_slot_unassign_from_nla_strip", bases: &["generic_slot_unassign_mixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: concat!("Un-assign the assigned Action Slot from an NLA strip.\n\nNote that _which_ NLA strip should get this slot unassigned ", "must be set in\nthe \"nla_strip\" context pointer, using:\n\n>>> layout.context_pointer_set(\"nla_strip\", nla_strip)"),
        bl_idname: "anim.slot_unassign_from_nla_strip", bl_label: "Unassign Slot", bl_description: "Un-assign the action slot from this NLA strip, effectively making it non-animated",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", concat!("Un-assign the assigned Action Slot from an NLA strip.\n\nNote that _which_ NLA strip should get this slot unassigned ", "must be set in\nthe \"nla_strip\" context pointer, using:\n\n>>> layout.context_pointer_set(\"nla_strip\", nla_strip)")),
            ("bl_idname", "'anim.slot_unassign_from_nla_strip'"),
            ("bl_label", "'Unassign Slot'"),
            ("bl_description", "'Un-assign the action slot from this NLA strip, effectively making it non-animated'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
            ("context_property_name", "'nla_strip'"),
        ],
        properties: &[],
        methods: &[],
        nested_classes: &[],
    },
    ClassDef {
        name: "ANIM_OT_slot_unassign_from_constraint", bases: &["generic_slot_unassign_mixin", "Operator"], decorators: &[],
        keywords: &[],
        doc: concat!("Un-assign the assigned Action Slot from an Action constraint.\n\nNote that _which_ constraint should get this slot ", "unassigned must be set in\nthe \"constraint\" context pointer, using:\n\n>>> layout.context_pointer_set(\"constraint\", ", "constraint)"),
        bl_idname: "anim.slot_unassign_from_constraint", bl_label: "Unassign Slot", bl_description: "Un-assign the action slot from this constraint",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("__doc__", concat!("Un-assign the assigned Action Slot from an Action constraint.\n\nNote that _which_ constraint should get this slot ", "unassigned must be set in\nthe \"constraint\" context pointer, using:\n\n>>> layout.context_pointer_set(\"constraint\", ", "constraint)")),
            ("bl_idname", "'anim.slot_unassign_from_constraint'"),
            ("bl_label", "'Unassign Slot'"),
            ("bl_description", "'Un-assign the action slot from this constraint'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
            ("context_property_name", "'constraint'"),
        ],
        properties: &[],
        methods: &[],
        nested_classes: &[],
    },
    ClassDef {
        name: "ANIM_OT_version_bone_hide_property", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "anim.version_bone_hide_property", bl_label: "Version Bone Hide Property", bl_description: "Moves any F-Curves for the `hide` property of selected armatures into the action of the object. This will only operate on the first layer and strip of the action",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[
            ("bl_idname", "'anim.version_bone_hide_property'"),
            ("bl_label", "'Version Bone Hide Property'"),
            ("bl_description", "'Moves any F-Curves for the `hide` property of selected armatures into the action of the object. This will only operate on the first layer and strip of the action'"),
            ("bl_options", "{'REGISTER', 'UNDO'}"),
        ],
        properties: &[],
        methods: &[
            MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
                doc: "", return_annotation: "",
                calls: &["len(context.selected_objects)", "cls.poll_message_set('No objects selected')"],
                layout: &[],
                checks: &[("if", "len(context.selected_objects) == 0"), ("len(context.selected_objects)", "Eq 0")], assignments: &[],
                returns: &["False", "True"], raises: &[], control_flow: &["if len(context.selected_objects) == 0"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "find_property_fcurves", args: &["channelbag"], decorators: &["staticmethod"],
                doc: "", return_annotation: "",
                calls: &["fcurve.data_path.startswith('bones[')", "fcurve.data_path.endswith('].hide')", "fcurves.append(fcurve)"],
                layout: &[],
                checks: &[("if", "fcurve.data_path.startswith('bones[') and fcurve.data_path.endswith('].hide')")], assignments: &[("fcurves", "[]"), ("for fcurve", "channelbag.fcurves")],
                returns: &["fcurves"], raises: &[], control_flow: &["for fcurve in channelbag.fcurves", "if fcurve.data_path.startswith('bones[') and fcurve.data_path.endswith('].hide')"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
            MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
                doc: "", return_annotation: "",
                calls: &[
                    "anim_utils.animdata_get_channelbag_for_assigned_slot(armature.animation_data)",
                    "selected_armatures.append(arm_ob)",
                    "self.report({'WARNING'}, rpt_('No animated armatures selected'))",
                    "rpt_('No animated armatures selected')",
                    "self.report({'WARNING'}, rpt_('Not all armature objects have an action and slot assigned'))",
                    "rpt_('Not all armature objects have an action and slot assigned')",
                    "anim_utils.action_get_channelbag_for_slot(arm_adt.action, arm_adt.action_slot)",
                    "self.find_property_fcurves(armature_channelbag)",
                    "anim_utils.action_ensure_channelbag_for_slot(ob_adt.action, ob_adt.action_slot)",
                    "ob_channelbag.fcurves.find(new_path)",
                    "ob_channelbag.fcurves.new_from_fcurve(fcurve, data_path=new_path)",
                    "modified_armatures.append(arm_ob)",
                    "self.report({'WARNING'}, rpt_('No armature animation was modified'))",
                    "rpt_('No armature animation was modified')",
                    "self.report({'INFO'}, rpt_('Modified the animation of {:d} armatures').format(len(modified_armatures)))",
                    "rpt_('Modified the animation of {:d} armatures').format(len(modified_armatures))",
                    "rpt_('Modified the animation of {:d} armatures')",
                    "len(modified_armatures)",
                    "area.tag_redraw()",
                ],
                layout: &[],
                checks: &[
                    ("if", "arm_ob.type != 'ARMATURE' or not arm_ob.data"),
                    ("arm_ob.type", "NotEq 'ARMATURE'"),
                    ("if", "not assigned_channelbag"),
                    ("if", "not selected_armatures"),
                    ("if", "warn and (not ob_adt or not ob_adt.action or (not ob_adt.action_slot))"),
                    ("assert", "arm_adt is not None"),
                    ("arm_adt", "IsNot None"),
                    ("if", "not armature_channelbag"),
                    ("if", "not fcurves"),
                    ("if", "ob_channelbag.fcurves.find(new_path)"),
                    ("if", "not modified_armatures"),
                ], assignments: &[
                    ("selected_armatures", "[]"),
                    ("for arm_ob", "context.selected_objects"),
                    ("armature", "arm_ob.data"),
                    ("assigned_channelbag", "anim_utils.animdata_get_channelbag_for_assigned_slot(armature.animation_data)"),
                    ("warn", "True"),
                    ("modified_armatures", "[]"),
                    ("for arm_ob", "selected_armatures"),
                    ("ob_adt", "arm_ob.animation_data"),
                    ("arm_adt", "arm_ob.data.animation_data"),
                    ("warn", "False"),
                    ("armature_channelbag", "anim_utils.action_get_channelbag_for_slot(arm_adt.action, arm_adt.action_slot)"),
                    ("fcurves", "self.find_property_fcurves(armature_channelbag)"),
                    ("ob_channelbag", "anim_utils.action_ensure_channelbag_for_slot(ob_adt.action, ob_adt.action_slot)"),
                    ("for fcurve", "fcurves"),
                    ("new_path", "'pose.' + fcurve.data_path"),
                    ("for screen", "bpy.data.screens"),
                    ("for area", "screen.areas"),
                ],
                returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &[
                    "for arm_ob in context.selected_objects",
                    "if arm_ob.type != 'ARMATURE' or not arm_ob.data",
                    "continue",
                    "if not assigned_channelbag",
                    "continue",
                    "if not selected_armatures",
                    "for arm_ob in selected_armatures",
                    "if warn and (not ob_adt or not ob_adt.action or (not ob_adt.action_slot))",
                    "continue",
                    "if not armature_channelbag",
                    "continue",
                    "if not fcurves",
                    "continue",
                    "for fcurve in fcurves",
                    "if ob_channelbag.fcurves.find(new_path)",
                    "continue",
                    "if not modified_armatures",
                    "for screen in bpy.data.screens",
                    "for area in screen.areas",
                ],
                other_statements: &["from bpy_extras import anim_utils"],
                nested_functions: &[],
                nested_methods: &[] },
        ],
        nested_classes: &[],
    },
];
pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "_armature_from_context", args: &["context"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["getattr(context, 'armature', None)"],
        layout: &[],
        checks: &[("if", "pin_armature"), ("if", "ob and ob.type == 'ARMATURE'"), ("ob.type", "Eq 'ARMATURE'")], assignments: &[("pin_armature", "getattr(context, 'armature', None)"), ("ob", "context.object")],
        returns: &["pin_armature", "ob.data", "None"], raises: &[], control_flow: &["if pin_armature", "if ob and ob.type == 'ARMATURE'"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &[
    "ANIM_OT_keying_set_export",
    "NLA_OT_bake",
    "ClearUselessActions",
    "ARMATURE_OT_copy_bone_color_to_selected",
    "ARMATURE_OT_collection_show_all",
    "ARMATURE_OT_collection_unsolo_all",
    "ARMATURE_OT_collection_remove_unused",
    "ANIM_OT_slot_new_for_id",
    "ANIM_OT_slot_unassign_from_id",
    "ANIM_OT_slot_unassign_from_nla_strip",
    "ANIM_OT_slot_unassign_from_constraint",
    "ANIM_OT_version_bone_hide_property",
];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[
    ("classes", concat!("(ANIM_OT_keying_set_export, NLA_OT_bake, ClearUselessActions, ARMATURE_OT_copy_bone_color_to_selected, ", "ARMATURE_OT_collection_show_all, ARMATURE_OT_collection_unsolo_all, ARMATURE_OT_collection_remove_unused, ", "ANIM_OT_slot_new_for_id, ANIM_OT_slot_unassign_from_id, ANIM_OT_slot_unassign_from_nla_strip, ", "ANIM_OT_slot_unassign_from_constraint, ANIM_OT_version_bone_hide_property)")),
];
pub const MODULE_ASSIGNMENTS: &[(&str, &str)] = &[
    ("classes", concat!("(ANIM_OT_keying_set_export, NLA_OT_bake, ClearUselessActions, ARMATURE_OT_copy_bone_color_to_selected, ", "ARMATURE_OT_collection_show_all, ARMATURE_OT_collection_unsolo_all, ARMATURE_OT_collection_remove_unused, ", "ANIM_OT_slot_new_for_id, ANIM_OT_slot_unassign_from_id, ANIM_OT_slot_unassign_from_nla_strip, ", "ANIM_OT_slot_unassign_from_constraint, ANIM_OT_version_bone_hide_property)")),
];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[
    ("import", "from __future__ import annotations"),
    ("import", "import bpy"),
    ("import", "from bpy.types import Operator"),
    ("import", "from bpy.props import IntProperty, BoolProperty, EnumProperty, StringProperty"),
    ("import", "from bpy.app.translations import pgettext_rpt as rpt_, contexts as i18n_contexts"),
    ("class", "ANIM_OT_keying_set_export"),
    ("class", "NLA_OT_bake"),
    ("class", "ClearUselessActions"),
    ("class", "ARMATURE_OT_copy_bone_color_to_selected"),
    ("function", "_armature_from_context"),
    ("class", "ARMATURE_OT_collection_show_all"),
    ("class", "ARMATURE_OT_collection_unsolo_all"),
    ("class", "ARMATURE_OT_collection_remove_unused"),
    ("class", "ANIM_OT_slot_new_for_id"),
    ("class", "ANIM_OT_slot_unassign_from_id"),
    ("class", "generic_slot_unassign_mixin"),
    ("class", "ANIM_OT_slot_unassign_from_nla_strip"),
    ("class", "ANIM_OT_slot_unassign_from_constraint"),
    ("class", "ANIM_OT_version_bone_hide_property"),
    ("assign", "classes"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 13); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ANIM_OT_keying_set_export"); assert!(class_by_name("ANIM_OT_keying_set_export").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "ANIM_OT_version_bone_hide_property"); }
    #[test] fn first_function() { assert_eq!(FUNCTIONS[0].name, "_armature_from_context"); assert!(function_by_name("_armature_from_context").is_some()); }
    #[test] fn last_function() { assert_eq!(FUNCTIONS[FUNCTIONS.len() - 1].name, "_armature_from_context"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("anim.keying_set_export").map(|c| c.name), Some("ANIM_OT_keying_set_export")); assert_eq!(operator_idnames().len(), 12); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 17); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 28); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 12); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn module_assignments_count() { assert_eq!(MODULE_ASSIGNMENTS.len(), 1); }
    #[test] fn script_calls_count() { assert_eq!(SCRIPT_CALLS.len(), 0); }
    #[test] fn top_level_count() { assert_eq!(TOP_LEVEL.len(), 20); assert_eq!(top_level_kinds().len(), 20); }
    #[test] fn apply_assignments() { let mut host = std::collections::HashMap::new(); assert_eq!(apply_module_assignments(&mut host), 1); assert!(host.len() <= 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/anim.py"); assert_eq!(ORIGINAL_LINES, 836); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
