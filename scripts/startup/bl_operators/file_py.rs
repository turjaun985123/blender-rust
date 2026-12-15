//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/file.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/file.py";
pub const ORIGINAL_LINES: u32 = 308;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator, OperatorFileListElement", "bpy.props: BoolProperty, CollectionProperty, StringProperty", "bpy.app.translations: pgettext_rpt as rpt_", "WM_OT_previews_batch_generate.execute: os", "WM_OT_previews_batch_generate.execute: subprocess", "WM_OT_previews_batch_generate.execute: _bl_previews_utils: bl_previews_render as preview_render", "WM_OT_previews_batch_clear.execute: os", "WM_OT_previews_batch_clear.execute: subprocess", "WM_OT_previews_batch_clear.execute: _bl_previews_utils: bl_previews_render as preview_render"];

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
        name: "WM_OT_previews_batch_generate", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Generate selected .blend file's previews",
        bl_idname: "wm.previews_batch_generate", bl_label: "Batch-Generate Previews", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[("__doc__", "Generate selected .blend file's previews"), ("bl_idname", "'wm.previews_batch_generate'"), ("bl_label", "'Batch-Generate Previews'"), ("bl_options", "{'REGISTER'}"), ("files: CollectionProperty(type=OperatorFileListElement, options={'HIDDEN', 'SKIP_SAVE'}, name='', description='Collection of file paths with common ``directory`` root')", ""), ("directory: StringProperty(maxlen=1024, subtype='FILE_PATH', options={'HIDDEN', 'SKIP_SAVE'}, name='', description='Root path of all files listed in ``files`` collection')", ""), ("filter_blender: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'}, name='', description='Show Blender files in the File Browser')", ""), ("filter_folder: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'}, name='', description='Show folders in the File Browser')", ""), ("use_scenes: BoolProperty(default=True, name='Scenes', description=\"Generate scenes' previews\")", ""), ("use_collections: BoolProperty(default=True, name='Collections', description=\"Generate collections' previews\")", ""), ("use_objects: BoolProperty(default=True, name='Objects', description=\"Generate objects' previews\")", ""), ("use_intern_data: BoolProperty(default=True, name='Materials & Textures', description=\"Generate 'internal' previews (materials, textures, images, etc.)\")", ""), ("use_trusted: BoolProperty(default=False, name='Trusted Blend Files', description='Enable Python evaluation for selected files')", ""), ("use_backups: BoolProperty(default=True, name='Save Backups', description='Keep a backup (.blend1) version of the files when saving with generated previews')", "")],
        properties: &[
            PropertyDef { name: "files", kind: "CollectionProperty", args: &[("type", "OperatorFileListElement"), ("options", "{'HIDDEN', 'SKIP_SAVE'}"), ("name", "''"), ("description", "'Collection of file paths with common ``directory`` root'")] },
            PropertyDef { name: "directory", kind: "StringProperty", args: &[("maxlen", "1024"), ("subtype", "'FILE_PATH'"), ("options", "{'HIDDEN', 'SKIP_SAVE'}"), ("name", "''"), ("description", "'Root path of all files listed in ``files`` collection'")] },
            PropertyDef { name: "filter_blender", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}"), ("name", "''"), ("description", "'Show Blender files in the File Browser'")] },
            PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}"), ("name", "''"), ("description", "'Show folders in the File Browser'")] },
            PropertyDef { name: "use_scenes", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Scenes'"), ("description", "\"Generate scenes' previews\"")] },
            PropertyDef { name: "use_collections", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Collections'"), ("description", "\"Generate collections' previews\"")] },
            PropertyDef { name: "use_objects", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Objects'"), ("description", "\"Generate objects' previews\"")] },
            PropertyDef { name: "use_intern_data", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Materials & Textures'"), ("description", "\"Generate 'internal' previews (materials, textures, images, etc.)\"")] },
            PropertyDef { name: "use_trusted", kind: "BoolProperty", args: &[("default", "False"), ("name", "'Trusted Blend Files'"), ("description", "'Enable Python evaluation for selected files'")] },
            PropertyDef { name: "use_backups", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Save Backups'"), ("description", "'Keep a backup (.blend1) version of the files when saving with generated previews'")] },
        ],
        methods: &[
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["context.window_manager.fileselect_add(self)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["context.window_manager.progress_begin(0, len(self.files))", "len(self.files)", "context.window_manager.progress_update(0)", "enumerate(self.files)", "os.path.join(self.directory, fn.name)", "cmd.append('--enable-autoexec')", "cmd.extend([blen_path, '--python', os.path.join(os.path.dirname(preview_render.__file__), 'bl_previews_render.py'), '--'])", "os.path.join(os.path.dirname(preview_render.__file__), 'bl_previews_render.py')", "os.path.dirname(preview_render.__file__)", "cmd.append('--no_scenes')", "cmd.append('--no_collections')", "cmd.append('--no_objects')", "cmd.append('--no_data_intern')", "cmd.append('--no_backups')", "subprocess.call(cmd)", "self.report({'ERROR'}, rpt_(\"Previews generation process failed for file '{:s}'!\").format(blen_path))", "rpt_(\"Previews generation process failed for file '{:s}'!\").format(blen_path)", "rpt_(\"Previews generation process failed for file '{:s}'!\")", "context.window_manager.progress_end()", "context.window_manager.progress_update(i + 1)", "context.window_manager.progress_end()"],
            layout: &[],
            checks: &[("if", "self.use_trusted"), ("if", "not self.use_scenes"), ("if", "not self.use_collections"), ("if", "not self.use_objects"), ("if", "not self.use_intern_data"), ("if", "not self.use_backups"), ("if", "subprocess.call(cmd)")], assignments: &[("for (i, fn)", "enumerate(self.files)"), ("blen_path", "os.path.join(self.directory, fn.name)"), ("cmd", "[bpy.app.binary_path, '--background', '--factory-startup']")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["for (i, fn) in enumerate(self.files)", "if self.use_trusted", "if not self.use_scenes", "if not self.use_collections", "if not self.use_objects", "if not self.use_intern_data", "if not self.use_backups", "if subprocess.call(cmd)"],
            other_statements: &["import os", "import subprocess", "from _bl_previews_utils import bl_previews_render as preview_render"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "WM_OT_previews_batch_clear", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Clear selected .blend file's previews",
        bl_idname: "wm.previews_batch_clear", bl_label: "Batch-Clear Previews", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[("__doc__", "Clear selected .blend file's previews"), ("bl_idname", "'wm.previews_batch_clear'"), ("bl_label", "'Batch-Clear Previews'"), ("bl_options", "{'REGISTER'}"), ("files: CollectionProperty(type=OperatorFileListElement, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("directory: StringProperty(maxlen=1024, subtype='FILE_PATH', options={'HIDDEN', 'SKIP_SAVE'})", ""), ("filter_blender: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("filter_folder: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("use_scenes: BoolProperty(default=True, name='Scenes', description=\"Clear scenes' previews\")", ""), ("use_collections: BoolProperty(default=True, name='Collections', description=\"Clear collections' previews\")", ""), ("use_objects: BoolProperty(default=True, name='Objects', description=\"Clear objects' previews\")", ""), ("use_intern_data: BoolProperty(default=True, name='Materials & Textures', description=\"Clear 'internal' previews (materials, textures, images, etc.)\")", ""), ("use_trusted: BoolProperty(default=False, name='Trusted Blend Files', description='Enable Python evaluation for selected files')", ""), ("use_backups: BoolProperty(default=True, name='Save Backups', description='Keep a backup (.blend1) version of the files when saving with cleared previews')", "")],
        properties: &[
            PropertyDef { name: "files", kind: "CollectionProperty", args: &[("type", "OperatorFileListElement"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "directory", kind: "StringProperty", args: &[("maxlen", "1024"), ("subtype", "'FILE_PATH'"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "filter_blender", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "use_scenes", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Scenes'"), ("description", "\"Clear scenes' previews\"")] },
            PropertyDef { name: "use_collections", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Collections'"), ("description", "\"Clear collections' previews\"")] },
            PropertyDef { name: "use_objects", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Objects'"), ("description", "\"Clear objects' previews\"")] },
            PropertyDef { name: "use_intern_data", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Materials & Textures'"), ("description", "\"Clear 'internal' previews (materials, textures, images, etc.)\"")] },
            PropertyDef { name: "use_trusted", kind: "BoolProperty", args: &[("default", "False"), ("name", "'Trusted Blend Files'"), ("description", "'Enable Python evaluation for selected files'")] },
            PropertyDef { name: "use_backups", kind: "BoolProperty", args: &[("default", "True"), ("name", "'Save Backups'"), ("description", "'Keep a backup (.blend1) version of the files when saving with cleared previews'")] },
        ],
        methods: &[
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["context.window_manager.fileselect_add(self)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["context.window_manager.progress_begin(0, len(self.files))", "len(self.files)", "context.window_manager.progress_update(0)", "enumerate(self.files)", "os.path.join(self.directory, fn.name)", "cmd.append('--enable-autoexec')", "cmd.extend([blen_path, '--python', os.path.join(os.path.dirname(preview_render.__file__), 'bl_previews_render.py'), '--', '--clear'])", "os.path.join(os.path.dirname(preview_render.__file__), 'bl_previews_render.py')", "os.path.dirname(preview_render.__file__)", "cmd.append('--no_scenes')", "cmd.append('--no_collections')", "cmd.append('--no_objects')", "cmd.append('--no_data_intern')", "cmd.append('--no_backups')", "subprocess.call(cmd)", "self.report({'ERROR'}, rpt_(\"Previews clear process failed for file '{:s}'!\").format(blen_path))", "rpt_(\"Previews clear process failed for file '{:s}'!\").format(blen_path)", "rpt_(\"Previews clear process failed for file '{:s}'!\")", "context.window_manager.progress_end()", "context.window_manager.progress_update(i + 1)", "context.window_manager.progress_end()"],
            layout: &[],
            checks: &[("if", "self.use_trusted"), ("if", "not self.use_scenes"), ("if", "not self.use_collections"), ("if", "not self.use_objects"), ("if", "not self.use_intern_data"), ("if", "not self.use_backups"), ("if", "subprocess.call(cmd)")], assignments: &[("for (i, fn)", "enumerate(self.files)"), ("blen_path", "os.path.join(self.directory, fn.name)"), ("cmd", "[bpy.app.binary_path, '--background', '--factory-startup']")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["for (i, fn) in enumerate(self.files)", "if self.use_trusted", "if not self.use_scenes", "if not self.use_collections", "if not self.use_objects", "if not self.use_intern_data", "if not self.use_backups", "if subprocess.call(cmd)"],
            other_statements: &["import os", "import subprocess", "from _bl_previews_utils import bl_previews_render as preview_render"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "WM_OT_blend_strings_utf8_validate", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Check and fix all strings in current .blend file to be valid UTF-8 Unicode (needed for some old, 2.4x area files)",
        bl_idname: "wm.blend_strings_utf8_validate", bl_label: "Validate .blend strings", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[("__doc__", "Check and fix all strings in current .blend file to be valid UTF-8 Unicode (needed for some old, 2.4x area files)"), ("bl_idname", "'wm.blend_strings_utf8_validate'"), ("bl_label", "'Validate .blend strings'"), ("bl_options", "{'REGISTER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "validate_strings", args: &["self", "item", "done_items"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["done_items.add(item)", "getattr(item, 'library', None)", "item.path_resolve(prop.identifier, False).as_bytes()", "item.path_resolve(prop.identifier, False)", "val_bytes.decode('utf-8', 'replace')", "val_utf8.encode('utf-8')", "print('found bad utf8 encoded string {!r}, fixing to {!r} ({!r})...'.format(val_bytes, val_bytes_valid, val_utf8))", "'found bad utf8 encoded string {!r}, fixing to {!r} ({!r})...'.format(val_bytes, val_bytes_valid, val_utf8)", "setattr(item, prop.identifier, val_utf8)", "getattr(item, prop.identifier)", "self.validate_strings(it, done_items)", "getattr(item, prop.identifier)", "self.validate_strings(it, done_items)"],
            layout: &[],
            checks: &[("if", "item is None"), ("if", "item in done_items"), ("if", "getattr(item, 'library', None) is not None"), ("if", "prop.identifier in {'bl_rna', 'rna_type'}"), ("if", "prop.is_readonly"), ("if", "prop.type == 'STRING'"), ("if", "val_bytes_valid != val_bytes"), ("if", "prop.type == 'POINTER'"), ("if", "prop.type == 'COLLECTION'")], assignments: &[("changed", "False"), ("for prop", "item.bl_rna.properties"), ("val_bytes", "item.path_resolve(prop.identifier, False).as_bytes()"), ("val_utf8", "val_bytes.decode('utf-8', 'replace')"), ("val_bytes_valid", "val_utf8.encode('utf-8')"), ("changed", "True"), ("it", "getattr(item, prop.identifier)"), ("changed |=", "self.validate_strings(it, done_items)"), ("for it", "getattr(item, prop.identifier)"), ("changed |=", "self.validate_strings(it, done_items)")],
            returns: &["False", "False", "False", "changed"], raises: &[], control_flow: &["if item is None", "if item in done_items", "if getattr(item, 'library', None) is not None", "for prop in item.bl_rna.properties", "if prop.identifier in {'bl_rna', 'rna_type'}", "continue", "if prop.is_readonly", "continue", "if prop.type == 'STRING'", "if val_bytes_valid != val_bytes", "if prop.type == 'POINTER'", "if prop.type == 'COLLECTION'", "for it in getattr(item, prop.identifier)"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["set()", "getattr(bpy.data, prop.identifier)", "self.validate_strings(it, done_items)", "self.report({'WARNING'}, \"Some strings were fixed, don't forget to save the .blend file to keep those changes\")"],
            layout: &[],
            checks: &[("if", "prop.type == 'COLLECTION'"), ("if", "changed")], assignments: &[("changed", "False"), ("done_items", "set()"), ("for prop", "bpy.data.bl_rna.properties"), ("for it", "getattr(bpy.data, prop.identifier)"), ("changed |=", "self.validate_strings(it, done_items)")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for prop in bpy.data.bl_rna.properties", "if prop.type == 'COLLECTION'", "for it in getattr(bpy.data, prop.identifier)", "if changed"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[];
pub const REGISTERED_CLASSES: &[&str] = &["WM_OT_previews_batch_clear", "WM_OT_previews_batch_generate", "WM_OT_blend_strings_utf8_validate"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(WM_OT_previews_batch_clear, WM_OT_previews_batch_generate, WM_OT_blend_strings_utf8_validate)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator, OperatorFileListElement"), ("import", "from bpy.props import BoolProperty, CollectionProperty, StringProperty"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_"), ("class", "WM_OT_previews_batch_generate"), ("class", "WM_OT_previews_batch_clear"), ("class", "WM_OT_blend_strings_utf8_validate"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 3); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "WM_OT_previews_batch_generate"); assert!(class_by_name("WM_OT_previews_batch_generate").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "WM_OT_blend_strings_utf8_validate"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("wm.previews_batch_generate").map(|c| c.name), Some("WM_OT_previews_batch_generate")); assert_eq!(operator_idnames().len(), 3); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 20); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 6); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 3); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/file.py"); assert_eq!(ORIGINAL_LINES, 308); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
