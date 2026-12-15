//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/image.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/image.py";
pub const ORIGINAL_LINES: u32 = 326;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: FileHandler, Operator, OperatorFileListElement", "bpy.props: BoolProperty, CollectionProperty, StringProperty", "bpy.app.translations: pgettext_rpt as rpt_", "EditExternally._editor_guess: sys", "EditExternally.execute: os", "EditExternally.execute: subprocess", "EditExternally.execute: traceback", "EditExternally.invoke: os", "ProjectEdit.execute: os", "IMAGE_OT_open_images.execute: re", "IMAGE_OT_open_images.execute: os"];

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
        name: "EditExternally", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Edit image in an external application",
        bl_idname: "image.external_edit", bl_label: "Image Edit Externally", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[("__doc__", "Edit image in an external application"), ("bl_idname", "'image.external_edit'"), ("bl_label", "'Image Edit Externally'"), ("bl_options", "{'REGISTER'}"), ("filepath: StringProperty(subtype='FILE_PATH')", "")],
        properties: &[
            PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'")] },
        ],
        methods: &[
        MethodDef { name: "_editor_guess", args: &["context"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &["image_editor.rstrip('\\\\')"],
            layout: &[],
            checks: &[("if", "not image_editor"), ("if", "sys.platform[:3] == 'win'"), ("if", "sys.platform == 'darwin'"), ("if", "sys.platform == 'darwin'")], assignments: &[("image_editor", "context.preferences.filepaths.image_editor"), ("image_editor", "['start']"), ("image_editor", "['open']"), ("image_editor", "['gimp']"), ("image_editor", "['open', '-a', image_editor]"), ("image_editor", "[image_editor]")],
            returns: &["image_editor"], raises: &[], control_flow: &["if not image_editor", "if sys.platform[:3] == 'win'", "if sys.platform == 'darwin'", "if sys.platform == 'darwin'"],
            other_statements: &["import sys"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, 'Image path not set')", "os.path.exists(filepath)", "os.path.isfile(filepath)", "self.report({'ERROR'}, rpt_('Image path {!r} not found, image may be packed or unsaved').format(filepath))", "rpt_('Image path {!r} not found, image may be packed or unsaved').format(filepath)", "rpt_('Image path {!r} not found, image may be packed or unsaved')", "self._editor_guess(context)", "subprocess.Popen(cmd)", "traceback.print_exc()", "self.report({'ERROR'}, 'Image editor could not be launched, ensure that the path in User Preferences > File Paths > Applications > Image Editor is valid, and Blender has rights to launch it')"],
            layout: &[],
            checks: &[("if", "not filepath"), ("if", "not os.path.exists(filepath) or not os.path.isfile(filepath)")], assignments: &[("filepath", "self.filepath"), ("cmd", "self._editor_guess(context) + [filepath]")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not filepath", "if not os.path.exists(filepath) or not os.path.isfile(filepath)", "try", "except Exception"],
            other_statements: &["import os", "import subprocess", "import traceback"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.report({'ERROR'}, 'Context incorrect, image not found')", "self.report({'ERROR'}, 'Image is packed, unpack before editing')", "image.filepath_from_user(image_user=sd.image_user)", "bpy.path.abspath(filepath, library=image.library)", "os.path.normpath(filepath)", "self.execute(context)"],
            layout: &[],
            checks: &[("if", "image.packed_file"), ("if", "sd.type == 'IMAGE_EDITOR'")], assignments: &[("sd", "context.space_data"), ("image", "sd.image"), ("filepath", "image.filepath_from_user(image_user=sd.image_user)"), ("filepath", "image.filepath"), ("filepath", "bpy.path.abspath(filepath, library=image.library)"), ("self.filepath", "os.path.normpath(filepath)")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["try", "except AttributeError", "if image.packed_file", "if sd.type == 'IMAGE_EDITOR'"],
            other_statements: &["import os"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ProjectEdit", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Edit a snapshot of the 3D Viewport in an external image editor",
        bl_idname: "image.project_edit", bl_label: "Project Edit", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[("__doc__", "Edit a snapshot of the 3D Viewport in an external image editor"), ("bl_idname", "'image.project_edit'"), ("bl_label", "'Project Edit'"), ("bl_options", "{'REGISTER'}"), ("_proj_hack", "['']")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.ops.paint.image_from_view()", "self.report({'ERROR'}, str(ex))", "str(ex)", "self.report({'ERROR'}, 'Could not make new image')", "os.path.basename(bpy.data.filepath)", "os.path.splitext(filepath)", "os.path.join(bpy.app.tempdir, 'project_edit')", "bpy.path.clean_name(obj.name)", "os.path.exists(bpy.path.abspath(filepath_final))", "bpy.path.abspath(filepath_final)", "'{:03d}.{:s}'.format(i, ext)", "bpy.path.basename(filepath_final)", "image_new.save()", "bpy.path.abspath(filepath_final)", "bpy.ops.image.external_edit(filepath=filepath_final)", "self.report({'ERROR'}, str(ex))", "str(ex)"],
            layout: &[],
            checks: &[("if", "not image.tag"), ("if", "not image_new"), ("if", "image_new.is_float"), ("if", "bpy.data.is_saved"), ("if", "obj"), ("while", "os.path.exists(bpy.path.abspath(filepath_final))")], assignments: &[("for image", "bpy.data.images"), ("image.tag", "True"), ("ex", "except RuntimeError"), ("image_new", "None"), ("for image", "bpy.data.images"), ("image_new", "image"), ("(file_format, ext)", "('OPEN_EXR', 'exr')"), ("(file_format, ext)", "('PNG', 'png')"), ("filepath", "os.path.basename(bpy.data.filepath)"), ("filepath", "os.path.splitext(filepath)[0]"), ("filepath", "'//' + filepath"), ("filepath", "os.path.join(bpy.app.tempdir, 'project_edit')"), ("obj", "context.object"), ("filepath +=", "'_' + bpy.path.clean_name(obj.name)"), ("filepath_final", "filepath + '.' + ext"), ("i", "0"), ("filepath_final", "filepath + '{:03d}.{:s}'.format(i, ext)"), ("i +=", "1"), ("image_new.name", "bpy.path.basename(filepath_final)"), ("ProjectEdit._proj_hack[0]", "image_new.name"), ("image_new.filepath_raw", "filepath_final"), ("image_new.file_format", "file_format"), ("filepath_final", "bpy.path.abspath(filepath_final)"), ("ex", "except RuntimeError")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["for image in bpy.data.images", "try", "except RuntimeError as ex", "for image in bpy.data.images", "if not image.tag", "break", "if not image_new", "if image_new.is_float", "if bpy.data.is_saved", "if obj", "while os.path.exists(bpy.path.abspath(filepath_final))", "try", "except RuntimeError as ex"],
            other_statements: &["import os"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ProjectApply", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Project edited image back onto the object",
        bl_idname: "image.project_apply", bl_label: "Project Apply", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[("__doc__", "Project edited image back onto the object"), ("bl_idname", "'image.project_apply'"), ("bl_label", "'Project Apply'"), ("bl_options", "{'REGISTER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.data.images.get((image_name, None))", "self.report({'ERROR'}, rpt_(\"Could not find image '{:s}'\").format(image_name))", "rpt_(\"Could not find image '{:s}'\").format(image_name)", "rpt_(\"Could not find image '{:s}'\")", "image.reload()", "bpy.ops.paint.project_image(image=image_name)"],
            layout: &[],
            checks: &[("if", "image is None")], assignments: &[("image_name", "ProjectEdit._proj_hack[0]"), ("image", "bpy.data.images.get((image_name, None))")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if image is None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "IMAGE_OT_open_images", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "image.open_images", bl_label: "Open Images", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER", "UNDO"],
        attrs: &[("bl_idname", "'image.open_images'"), ("bl_label", "'Open Images'"), ("bl_options", "{'REGISTER', 'UNDO'}"), ("directory: StringProperty(subtype='FILE_PATH', options={'SKIP_SAVE', 'HIDDEN'})", ""), ("files: CollectionProperty(type=OperatorFileListElement, options={'SKIP_SAVE', 'HIDDEN'})", ""), ("relative_path: BoolProperty(name='Relative Path', default=True)", ""), ("use_sequence_detection: BoolProperty(name='Detect Sequence', default=True)", ""), ("use_udim_detection: BoolProperty(name='Detect UDIM', default=True)", "")],
        properties: &[
            PropertyDef { name: "directory", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'"), ("options", "{'SKIP_SAVE', 'HIDDEN'}")] },
            PropertyDef { name: "files", kind: "CollectionProperty", args: &[("type", "OperatorFileListElement"), ("options", "{'SKIP_SAVE', 'HIDDEN'}")] },
            PropertyDef { name: "relative_path", kind: "BoolProperty", args: &[("name", "'Relative Path'"), ("default", "True")] },
            PropertyDef { name: "use_sequence_detection", kind: "BoolProperty", args: &[("name", "'Detect Sequence'"), ("default", "True")] },
            PropertyDef { name: "use_udim_detection", kind: "BoolProperty", args: &[("name", "'Detect UDIM'"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.area and context.area.type == 'IMAGE_EDITOR'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["len(self.files)", "re.compile('(' + '|'.join([re.escape(ext) for ext in bl_file_extensions_image_movie]) + ')$', re.IGNORECASE)", "'|'.join([re.escape(ext) for ext in bl_file_extensions_image_movie])", "re.escape(ext)", "re.compile('(\\\\d+)(\\\\.[\\\\w\\\\d]+)$')", "regex_extension.search(file.name)", "regex_sequence.search(file.name)", "files.append(file.name)", "len(file.name)", "len(match.group(0))", "match.group(0)", "match.group(2)", "len(match.group(1))", "match.group(1)", "test_seq['files'].append(file.name)", "sequences.append(seq)", "os.path.join(self.directory, file)", "bpy.ops.image.open(filepath=filepath, relative_path=self.relative_path)", "seq['files'].sort()", "os.path.join(self.directory, seq['files'][0])", "bpy.ops.image.open(filepath=filepath, directory=self.directory, files=files, use_sequence_detection=self.use_sequence_detection, use_udim_detecting=self.use_udim_detection, relative_path=self.relative_path)", "len(files)", "'{:s}{:s}{:s}'.format(seq['prefix'], '#' * seq['frame_size'], seq['ext'])"],
            layout: &[],
            checks: &[("if", "not self.directory or len(self.files) == 0"), ("if", "not regex_extension.search(file.name)"), ("if", "not (match and (self.use_sequence_detection or self.use_udim_detection))"), ("if", "test_seq['prefix'] == seq['prefix'] and test_seq['ext'] == seq['ext'] and (test_seq['frame_size'] == seq['frame_size'])"), ("if", "seq"), ("if", "len(files) > 1 and self.use_sequence_detection and (not is_tiled)")], assignments: &[("for ext", "bl_file_extensions_image_movie"), ("for file", "seq['files']"), ("files", "[]"), ("sequences", "[]"), ("regex_extension", "re.compile('(' + '|'.join([re.escape(ext) for ext in bl_file_extensions_image_movie]) + ')$', re.IGNORECASE)"), ("regex_sequence", "re.compile('(\\\\d+)(\\\\.[\\\\w\\\\d]+)$')"), ("for file", "self.files"), ("match", "regex_sequence.search(file.name)"), ("seq", "{'prefix': file.name[:len(file.name) - len(match.group(0))], 'ext': match.group(2), 'frame_size': len(match.group(1)), 'files': [file.name]}"), ("for test_seq", "sequences"), ("seq", "None"), ("for file", "files"), ("filepath", "os.path.join(self.directory, file)"), ("for seq", "sequences"), ("filepath", "os.path.join(self.directory, seq['files'][0])"), ("files", "[{'name': file} for file in seq['files']]"), ("is_tiled", "context.edit_image.source == 'TILED'"), ("context.edit_image.name", "'{:s}{:s}{:s}'.format(seq['prefix'], '#' * seq['frame_size'], seq['ext'])")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not self.directory or len(self.files) == 0", "for file in self.files", "if not regex_extension.search(file.name)", "continue", "if not (match and (self.use_sequence_detection or self.use_udim_detection))", "continue", "for test_seq in sequences", "if test_seq['prefix'] == seq['prefix'] and test_seq['ext'] == seq['ext'] and (test_seq['frame_size'] == seq['frame_size'])", "break", "if seq", "for file in files", "for seq in sequences", "if len(files) > 1 and self.use_sequence_detection and (not is_tiled)"],
            other_statements: &["import re", "import os"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "IMAGE_FH_drop_handler", bases: &["FileHandler"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "IMAGE_FH_drop_handler", bl_label: "Open images", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'IMAGE_FH_drop_handler'"), ("bl_label", "'Open images'"), ("bl_import_operator", "'image.open_images'"), ("bl_file_extensions", "';'.join(bl_file_extensions_image_movie)")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll_drop", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.area is not None and context.area.type == 'IMAGE_EDITOR' and (context.region is not None) and (context.region.type == 'WINDOW')"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[];
pub const REGISTERED_CLASSES: &[&str] = &["EditExternally", "ProjectApply", "IMAGE_OT_open_images", "IMAGE_FH_drop_handler", "ProjectEdit"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("bl_file_extensions_image_movie", "(*bpy.path.extensions_image, *bpy.path.extensions_movie)"), ("classes", "(EditExternally, ProjectApply, IMAGE_OT_open_images, IMAGE_FH_drop_handler, ProjectEdit)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import FileHandler, Operator, OperatorFileListElement"), ("import", "from bpy.props import BoolProperty, CollectionProperty, StringProperty"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_"), ("class", "EditExternally"), ("class", "ProjectEdit"), ("class", "ProjectApply"), ("assign", "bl_file_extensions_image_movie"), ("class", "IMAGE_OT_open_images"), ("class", "IMAGE_FH_drop_handler"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 5); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 0); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "EditExternally"); assert!(class_by_name("EditExternally").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "IMAGE_FH_drop_handler"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("image.external_edit").map(|c| c.name), Some("EditExternally")); assert_eq!(operator_idnames().len(), 5); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 6); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 8); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 5); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 2); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/image.py"); assert_eq!(ORIGINAL_LINES, 326); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
