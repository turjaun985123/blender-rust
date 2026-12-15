//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/presets.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/presets.py";
pub const ORIGINAL_LINES: u32 = 1101;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Menu, Operator, OperatorFileListElement, Panel, WindowManager", "bpy.props: BoolProperty, CollectionProperty, StringProperty", "bpy.app.translations: pgettext_rpt as rpt_, pgettext_data as data_", "bl_ui.utils: PresetPanel", "_is_path_readonly: bpy.utils: is_path_builtin, is_path_extension", "AddPresetBase.execute: os", "AddPresetBase.execute: _rna_xml as rna_xml", "AddPresetBase.execute: traceback", "ExecutePreset.execute: os.path: basename, splitext", "ExecutePreset.execute: _rna_xml as rna_xml", "SavePresetInterfaceTheme.execute: _rna_xml as rna_xml", "SavePresetInterfaceTheme.execute: traceback", "AddPresetOperator.operator_path: os", "WM_OT_operator_presets_cleanup._cleanup_preset: os", "WM_OT_operator_presets_cleanup._cleanup_preset: re", "WM_OT_operator_presets_cleanup._cleanup_operators_presets: os"];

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
        name: "AddPresetBase", bases: &[], decorators: &[],
        keywords: &[],
        doc: "Base preset class, only for subclassing\nsubclasses must define\n - preset_values\n - preset_subdir ",
        bl_idname: "", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL", "REGISTER"],
        attrs: &[("__doc__", "Base preset class, only for subclassing\nsubclasses must define\n - preset_values\n - preset_subdir "), ("bl_options", "{'REGISTER', 'INTERNAL'}"), ("name: StringProperty(name='Name', description='Name of the preset, used to make the path name', maxlen=64, options={'SKIP_SAVE'})", ""), ("remove_name: BoolProperty(default=False, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("remove_active: BoolProperty(default=False, options={'HIDDEN', 'SKIP_SAVE'})", "")],
        properties: &[
            PropertyDef { name: "name", kind: "StringProperty", args: &[("name", "'Name'"), ("description", "'Name of the preset, used to make the path name'"), ("maxlen", "64"), ("options", "{'SKIP_SAVE'}")] },
            PropertyDef { name: "remove_name", kind: "BoolProperty", args: &[("default", "False"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
            PropertyDef { name: "remove_active", kind: "BoolProperty", args: &[("default", "False"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
        ],
        methods: &[
        MethodDef { name: "as_filename", args: &["name"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &["name.strip()", "bpy.path.display_name_to_filepath(name)", "maketrans_init()", "name.translate(trans).strip('_')", "name.translate(trans)"],
            layout: &[],
            checks: &[], assignments: &[("name", "name.strip()"), ("name", "bpy.path.display_name_to_filepath(name)"), ("trans", "maketrans_init()")],
            returns: &["name.translate(trans).strip('_')"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &["maketrans_init"],
            nested_methods: &[
                MethodDef { name: "maketrans_init", args: &[], decorators: &[],
                    doc: "", return_annotation: "",
                    calls: &["getattr(cls, attr, None)", "str.maketrans({char: '_' for char in ' !@#$%^&*(){}:\";\\'[]<>,.\\\\/?'})", "setattr(cls, attr, trans)"],
                    layout: &[],
                    checks: &[("if", "trans is None")], assignments: &[("for char", "' !@#$%^&*(){}:\";\\'[]<>,.\\\\/?'"), ("cls", "AddPresetBase"), ("attr", "'_as_filename_trans'"), ("trans", "getattr(cls, attr, None)"), ("trans", "str.maketrans({char: '_' for char in ' !@#$%^&*(){}:\";\\'[]<>,.\\\\/?'})")],
                    returns: &["trans"], raises: &[], control_flow: &["if trans is None"],
                    other_statements: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
            ] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["hasattr(self, 'pre_cb')", "self.pre_cb(context)", "getattr(bpy.types, self.preset_menu)", "getattr(preset_menu_class, 'preset_type', None)", "self.name.strip()", "data_('New Preset')", "self.as_filename(name)", "os.path.join('presets', self.preset_subdir)", "bpy.utils.user_resource('SCRIPTS', path=target_path, create=True)", "self.report({'WARNING'}, 'Failed to create presets path')", "bpy.utils.preset_find(filename, self.preset_subdir, ext=ext)", "_is_path_readonly(target_path)", "self.report({'WARNING'}, 'Cannot create preset \"{:s}\", as the name already exists'.format(name))", "'Cannot create preset \"{:s}\", as the name already exists'.format(name)", "os.path.join(target_path, filename)", "hasattr(self, 'add')", "self.add(context, filepath)", "print('Writing Preset: {!r}'.format(filepath))", "'Writing Preset: {!r}'.format(filepath)", "rna_xml.xml_file_write(context, filepath, preset_menu_class.preset_xml_map)", "open(filepath, 'w', encoding='utf-8')", "file_preset.write('import bpy\\n')", "hasattr(self, 'preset_defines')", "exec(rna_path, namespace_globals, namespace_locals)", "file_preset.write('{:s}\\n'.format(rna_path))", "'{:s}\\n'.format(rna_path)", "file_preset.write('\\n')", "eval(rna_path, namespace_globals, namespace_locals)", "rna_recursive_attr_expand(value, rna_path, 1)", "bpy.path.display_name(filename)", "bpy.utils.preset_find(name, self.preset_subdir, ext=ext)", "bpy.utils.preset_find(name, self.preset_subdir, display_name=True, ext=ext)", "_is_path_readonly(filepath)", "self.report({'WARNING'}, 'Unable to remove default presets')", "hasattr(self, 'remove')", "self.remove(context, filepath)", "os.remove(filepath)", "self.report({'ERROR'}, rpt_('Unable to remove preset: {!r}').format(ex))", "rpt_('Unable to remove preset: {!r}').format(ex)", "rpt_('Unable to remove preset: {!r}')", "traceback.print_exc()", "_call_preset_cb(getattr(self, 'post_cb', None), context, filepath, deprecated='4.3')", "getattr(self, 'post_cb', None)"],
            layout: &[],
            checks: &[("if", "hasattr(self, 'pre_cb')"), ("if", "is_xml"), ("ifexp", "is_preset_add"), ("if", "is_preset_add"), ("if", "not name"), ("if", "name == wm.preset_name"), ("if", "not target_path"), ("if", "_is_path_readonly(target_path) or preset_filepath"), ("if", "hasattr(self, 'add')"), ("if", "is_xml"), ("if", "hasattr(self, 'preset_defines')"), ("if", "self.remove_active"), ("if", "not filepath"), ("if", "not filepath"), ("if", "_is_path_readonly(filepath)"), ("if", "hasattr(self, 'remove')")], assignments: &[("preset_menu_class", "getattr(bpy.types, self.preset_menu)"), ("is_xml", "getattr(preset_menu_class, 'preset_type', None) == 'XML'"), ("is_preset_add", "not (self.remove_name or self.remove_active)"), ("ext", "'.xml'"), ("ext", "'.py'"), ("name", "self.name.strip() if is_preset_add else self.name"), ("wm", "bpy.data.window_managers[0]"), ("wm.preset_name", "data_('New Preset')"), ("filename", "self.as_filename(name)"), ("target_path", "os.path.join('presets', self.preset_subdir)"), ("target_path", "bpy.utils.user_resource('SCRIPTS', path=target_path, create=True)"), ("preset_filepath", "bpy.utils.preset_find(filename, self.preset_subdir, ext=ext)"), ("filepath", "os.path.join(target_path, filename) + ext"), ("file_preset", "open(filepath, 'w', encoding='utf-8')"), ("namespace_globals", "{'bpy': bpy}"), ("namespace_locals", "{}"), ("for rna_path", "self.preset_defines"), ("for rna_path", "self.preset_values"), ("value", "eval(rna_path, namespace_globals, namespace_locals)"), ("preset_menu_class.bl_label", "bpy.path.display_name(filename)"), ("name", "preset_menu_class.bl_label"), ("filepath", "bpy.utils.preset_find(name, self.preset_subdir, ext=ext)"), ("filepath", "bpy.utils.preset_find(name, self.preset_subdir, display_name=True, ext=ext)"), ("ex", "except Exception"), ("preset_menu_class.bl_label", "'Presets'")],
            returns: &["{'FINISHED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if hasattr(self, 'pre_cb')", "if is_xml", "if is_preset_add", "if not name", "if name == wm.preset_name", "if not target_path", "if _is_path_readonly(target_path) or preset_filepath", "if hasattr(self, 'add')", "if is_xml", "with open(filepath, 'w', encoding='utf-8') as file_preset", "if hasattr(self, 'preset_defines')", "for rna_path in self.preset_defines", "for rna_path in self.preset_values", "if self.remove_active", "if not filepath", "if not filepath", "if _is_path_readonly(filepath)", "try", "if hasattr(self, 'remove')", "except Exception as ex"],
            other_statements: &["import os", "import _rna_xml as rna_xml", "import traceback"],
            nested_functions: &["rna_recursive_attr_expand"],
            nested_methods: &[
                MethodDef { name: "rna_recursive_attr_expand", args: &["value", "rna_path_step", "level"], decorators: &[],
                    doc: "", return_annotation: "",
                    calls: &["isinstance(value, bpy.types.PropertyGroup)", "value.bl_rna.properties.keys()", "properties_skip.add(sub_value_attr)", "getattr(value, sub_value_attr)", "rna_recursive_attr_expand(sub_value, '{:s}.{:s}'.format(rna_path_step, sub_value_attr), level)", "'{:s}.{:s}'.format(rna_path_step, sub_value_attr)", "type(value)", "file_preset.write('{:s}.clear()\\n'.format(rna_path_step))", "'{:s}.clear()\\n'.format(rna_path_step)", "file_preset.write('item_sub_{:d} = {:s}.add()\\n'.format(level, rna_path_step))", "'item_sub_{:d} = {:s}.add()\\n'.format(level, rna_path_step)", "rna_recursive_attr_expand(sub_value, 'item_sub_{:d}'.format(level), level + 1)", "'item_sub_{:d}'.format(level)", "file_preset.write('{:s} = {!r}\\n'.format(rna_path_step, value))", "'{:s} = {!r}\\n'.format(rna_path_step, value)"],
                    layout: &[],
                    checks: &[("if", "isinstance(value, bpy.types.PropertyGroup)"), ("if", "sub_value_attr in properties_skip"), ("if", "type(value).__name__ == 'bpy_prop_collection_idprop'")], assignments: &[("properties_skip", "{'rna_type'}"), ("for sub_value_attr", "value.bl_rna.properties.keys()"), ("sub_value", "getattr(value, sub_value_attr)"), ("for sub_value", "value"), ("value", "value[:]")],
                    returns: &[], raises: &[], control_flow: &["if isinstance(value, bpy.types.PropertyGroup)", "for sub_value_attr in value.bl_rna.properties.keys()", "if sub_value_attr in properties_skip", "continue", "if type(value).__name__ == 'bpy_prop_collection_idprop'", "for sub_value in value", "try", "except Exception", "pass"],
                    other_statements: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
            ] },
        MethodDef { name: "check", args: &["self", "_context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["self.as_filename(self.name.strip())", "self.name.strip()"],
            layout: &[],
            checks: &[], assignments: &[("self.name", "self.as_filename(self.name.strip())")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["wm.invoke_props_dialog(self)", "self.execute(context)"],
            layout: &[],
            checks: &[("if", "not (self.remove_active or self.remove_name)")], assignments: &[("wm", "context.window_manager")],
            returns: &["wm.invoke_props_dialog(self)", "self.execute(context)"], raises: &[], control_flow: &["if not (self.remove_active or self.remove_name)"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ExecutePreset", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Load a preset",
        bl_idname: "script.execute_preset", bl_label: "Execute a Python Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Load a preset"), ("bl_idname", "'script.execute_preset'"), ("bl_label", "'Execute a Python Preset'"), ("filepath: StringProperty(subtype='FILE_PATH', options={'SKIP_SAVE'})", ""), ("menu_idname: StringProperty(name='Menu ID Name', description='ID name of the menu this was called from', options={'SKIP_SAVE'})", "")],
        properties: &[
            PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'"), ("options", "{'SKIP_SAVE'}")] },
            PropertyDef { name: "menu_idname", kind: "StringProperty", args: &[("name", "'Menu ID Name'"), ("description", "'ID name of the menu this was called from'"), ("options", "{'SKIP_SAVE'}")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["getattr(bpy.types, self.menu_idname)", "bpy.path.display_name(basename(filepath), title_case=False)", "basename(filepath)", "splitext(filepath)[1].lower()", "splitext(filepath)", "self.report({'ERROR'}, rpt_('Unknown file type: {!r}').format(ext))", "rpt_('Unknown file type: {!r}').format(ext)", "rpt_('Unknown file type: {!r}')", "_call_preset_cb(getattr(preset_class, 'reset_cb', None), context, filepath)", "getattr(preset_class, 'reset_cb', None)", "bpy.utils.execfile(filepath)", "self.report({'ERROR'}, rpt_('Failed to execute the preset: {:s}').format(repr(ex)))", "rpt_('Failed to execute the preset: {:s}').format(repr(ex))", "rpt_('Failed to execute the preset: {:s}')", "repr(ex)", "getattr(preset_class, 'preset_xml_secure_types', None)", "rna_xml.xml_file_run(context, filepath, preset_xml_map, secure_types=preset_xml_secure_types)", "_call_preset_cb(getattr(preset_class, 'post_cb', None), context, filepath)", "getattr(preset_class, 'post_cb', None)"],
            layout: &[],
            checks: &[("if", "ext not in {'.py', '.xml'}"), ("if", "ext == '.py'"), ("if", "ext == '.xml'")], assignments: &[("filepath", "self.filepath"), ("preset_class", "getattr(bpy.types, self.menu_idname)"), ("preset_class.bl_label", "bpy.path.display_name(basename(filepath), title_case=False)"), ("ext", "splitext(filepath)[1].lower()"), ("ex", "except Exception"), ("preset_xml_map", "preset_class.preset_xml_map"), ("preset_xml_secure_types", "getattr(preset_class, 'preset_xml_secure_types', None)")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if ext not in {'.py', '.xml'}", "if ext == '.py'", "try", "except Exception as ex", "if ext == '.xml'"],
            other_statements: &["from os.path import basename, splitext", "import _rna_xml as rna_xml"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "AddPresetTextStripStyle", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a text strip style and layout preset",
        bl_idname: "sequencer.text_strip_style_preset_add", bl_label: "Add Text Strip Style Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a text strip style and layout preset"), ("bl_idname", "'sequencer.text_strip_style_preset_add'"), ("bl_label", "'Add Text Strip Style Preset'"), ("preset_menu", "'STRIP_PT_effect_text_style_presets'"), ("preset_defines", "['strip = bpy.context.active_strip']"), ("preset_subdir", "'sequencer/text_style'")],
        properties: &[],
        methods: &[
        MethodDef { name: "preset_values", args: &["self"], decorators: &["property"],
            doc: "", return_annotation: "",
            calls: &["preset_values.append('strip.font')"],
            layout: &[],
            checks: &[("if", "strip is not None and strip.font is not None")], assignments: &[("preset_values", "['strip.wrap_width', 'strip.use_bold', 'strip.use_italic', 'strip.font_size', 'strip.color', 'strip.use_outline', 'strip.outline_color', 'strip.outline_width', 'strip.use_shadow', 'strip.shadow_color', 'strip.shadow_angle', 'strip.shadow_offset', 'strip.shadow_blur', 'strip.use_box', 'strip.box_color', 'strip.box_margin', 'strip.box_roundness', 'strip.alignment_x', 'strip.anchor_x', 'strip.anchor_y', 'strip.location']"), ("strip", "bpy.context.active_strip")],
            returns: &["preset_values"], raises: &[], control_flow: &["if strip is not None and strip.font is not None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "AddPresetRender", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Render Preset",
        bl_idname: "render.preset_add", bl_label: "Add Render Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Render Preset"), ("bl_idname", "'render.preset_add'"), ("bl_label", "'Add Render Preset'"), ("preset_menu", "'RENDER_PT_format_presets'"), ("preset_defines", "['scene = bpy.context.scene']"), ("preset_values", "['scene.render.fps', 'scene.render.fps_base', 'scene.render.pixel_aspect_x', 'scene.render.pixel_aspect_y', 'scene.render.resolution_percentage', 'scene.render.resolution_x', 'scene.render.resolution_y']"), ("preset_subdir", "'render'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetCamera", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Camera Preset",
        bl_idname: "camera.preset_add", bl_label: "Add Camera Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Camera Preset"), ("bl_idname", "'camera.preset_add'"), ("bl_label", "'Add Camera Preset'"), ("preset_menu", "'CAMERA_PT_presets'"), ("preset_defines", "['cam = bpy.context.camera']"), ("preset_subdir", "'camera'"), ("use_focal_length: BoolProperty(name='Include Focal Length', description='Include focal length into the preset', options={'SKIP_SAVE'})", "")],
        properties: &[
            PropertyDef { name: "use_focal_length", kind: "BoolProperty", args: &[("name", "'Include Focal Length'"), ("description", "'Include focal length into the preset'"), ("options", "{'SKIP_SAVE'}")] },
        ],
        methods: &[
        MethodDef { name: "preset_values", args: &["self"], decorators: &["property"],
            doc: "", return_annotation: "",
            calls: &["preset_values.append('cam.lens')", "preset_values.append('cam.lens_unit')"],
            layout: &[],
            checks: &[("if", "self.use_focal_length")], assignments: &[("preset_values", "['cam.sensor_width', 'cam.sensor_height', 'cam.sensor_fit']")],
            returns: &["preset_values"], raises: &[], control_flow: &["if self.use_focal_length"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "AddPresetCameraSafeAreas", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Safe Areas Preset",
        bl_idname: "camera.safe_areas_preset_add", bl_label: "Add Safe Area Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Safe Areas Preset"), ("bl_idname", "'camera.safe_areas_preset_add'"), ("bl_label", "'Add Safe Area Preset'"), ("preset_menu", "'CAMERA_PT_safe_areas_presets'"), ("preset_defines", "['safe_areas = bpy.context.scene.safe_areas']"), ("preset_values", "['safe_areas.title', 'safe_areas.action', 'safe_areas.title_center', 'safe_areas.action_center']"), ("preset_subdir", "'safe_areas'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetCloth", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Cloth Preset",
        bl_idname: "cloth.preset_add", bl_label: "Add Cloth Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Cloth Preset"), ("bl_idname", "'cloth.preset_add'"), ("bl_label", "'Add Cloth Preset'"), ("preset_menu", "'CLOTH_PT_presets'"), ("preset_defines", "['cloth = bpy.context.cloth']"), ("preset_values", "['cloth.settings.quality', 'cloth.settings.mass', 'cloth.settings.air_damping', 'cloth.settings.bending_model', 'cloth.settings.tension_stiffness', 'cloth.settings.compression_stiffness', 'cloth.settings.shear_stiffness', 'cloth.settings.bending_stiffness', 'cloth.settings.tension_damping', 'cloth.settings.compression_damping', 'cloth.settings.shear_damping', 'cloth.settings.bending_damping', 'cloth.settings.use_internal_springs', 'cloth.settings.internal_spring_max_length', 'cloth.settings.internal_spring_max_diversion', 'cloth.settings.internal_spring_normal_check', 'cloth.settings.internal_tension_stiffness', 'cloth.settings.internal_compression_stiffness', 'cloth.settings.internal_tension_stiffness_max', 'cloth.settings.internal_compression_stiffness_max', 'cloth.settings.use_pressure', 'cloth.settings.uniform_pressure_force', 'cloth.settings.use_pressure_volume', 'cloth.settings.target_volume', 'cloth.settings.pressure_factor', 'cloth.settings.fluid_density']"), ("preset_subdir", "'cloth'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetFluid", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Fluid Preset",
        bl_idname: "fluid.preset_add", bl_label: "Add Fluid Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Fluid Preset"), ("bl_idname", "'fluid.preset_add'"), ("bl_label", "'Add Fluid Preset'"), ("preset_menu", "'FLUID_PT_presets'"), ("preset_defines", "['fluid = bpy.context.fluid']"), ("preset_values", "['fluid.domain_settings.viscosity_base', 'fluid.domain_settings.viscosity_exponent']"), ("preset_subdir", "'fluid'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetHairDynamics", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Hair Dynamics Preset",
        bl_idname: "particle.hair_dynamics_preset_add", bl_label: "Add Hair Dynamics Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Hair Dynamics Preset"), ("bl_idname", "'particle.hair_dynamics_preset_add'"), ("bl_label", "'Add Hair Dynamics Preset'"), ("preset_menu", "'PARTICLE_PT_hair_dynamics_presets'"), ("preset_defines", "['psys = bpy.context.particle_system', 'cloth = bpy.context.particle_system.cloth', 'settings = bpy.context.particle_system.cloth.settings', 'collision = bpy.context.particle_system.cloth.collision_settings']"), ("preset_subdir", "'hair_dynamics'"), ("preset_values", "['settings.quality', 'settings.mass', 'settings.bending_stiffness', 'psys.settings.bending_random', 'settings.bending_damping', 'settings.air_damping', 'settings.internal_friction', 'settings.density_target', 'settings.density_strength', 'settings.voxel_cell_size', 'settings.pin_stiffness']")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetTextEditor", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Text Editor Preset",
        bl_idname: "text_editor.preset_add", bl_label: "Add Text Editor Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Text Editor Preset"), ("bl_idname", "'text_editor.preset_add'"), ("bl_label", "'Add Text Editor Preset'"), ("preset_menu", "'USERPREF_PT_text_editor_presets'"), ("preset_defines", "['filepaths = bpy.context.preferences.filepaths']"), ("preset_values", "['filepaths.text_editor', 'filepaths.text_editor_args']"), ("preset_subdir", "'text_editor'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetTrackingCamera", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Tracking Camera Intrinsics Preset",
        bl_idname: "clip.camera_preset_add", bl_label: "Add Camera Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Tracking Camera Intrinsics Preset"), ("bl_idname", "'clip.camera_preset_add'"), ("bl_label", "'Add Camera Preset'"), ("preset_menu", "'CLIP_PT_camera_presets'"), ("preset_defines", "['camera = bpy.context.edit_movieclip.tracking.camera']"), ("preset_subdir", "'tracking_camera'"), ("use_focal_length: BoolProperty(name='Include Focal Length', description='Include focal length into the preset', options={'SKIP_SAVE'}, default=True)", "")],
        properties: &[
            PropertyDef { name: "use_focal_length", kind: "BoolProperty", args: &[("name", "'Include Focal Length'"), ("description", "'Include focal length into the preset'"), ("options", "{'SKIP_SAVE'}"), ("default", "True")] },
        ],
        methods: &[
        MethodDef { name: "preset_values", args: &["self"], decorators: &["property"],
            doc: "", return_annotation: "",
            calls: &["preset_values.append('camera.units')", "preset_values.append('camera.focal_length')"],
            layout: &[],
            checks: &[("if", "self.use_focal_length")], assignments: &[("preset_values", "['camera.sensor_width', 'camera.pixel_aspect', 'camera.k1', 'camera.k2', 'camera.k3']")],
            returns: &["preset_values"], raises: &[], control_flow: &["if self.use_focal_length"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "AddPresetTrackingTrackColor", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Clip Track Color Preset",
        bl_idname: "clip.track_color_preset_add", bl_label: "Add Track Color Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Clip Track Color Preset"), ("bl_idname", "'clip.track_color_preset_add'"), ("bl_label", "'Add Track Color Preset'"), ("preset_menu", "'CLIP_PT_track_color_presets'"), ("preset_defines", "['track = bpy.context.edit_movieclip.tracking.tracks.active']"), ("preset_values", "['track.color', 'track.use_custom_color']"), ("preset_subdir", "'tracking_track_color'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetTrackingSettings", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a motion tracking settings preset",
        bl_idname: "clip.tracking_settings_preset_add", bl_label: "Add Tracking Settings Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a motion tracking settings preset"), ("bl_idname", "'clip.tracking_settings_preset_add'"), ("bl_label", "'Add Tracking Settings Preset'"), ("preset_menu", "'CLIP_PT_tracking_settings_presets'"), ("preset_defines", "['settings = bpy.context.edit_movieclip.tracking.settings']"), ("preset_values", "['settings.default_correlation_min', 'settings.default_pattern_size', 'settings.default_search_size', 'settings.default_frames_limit', 'settings.default_pattern_match', 'settings.default_margin', 'settings.default_motion_model', 'settings.use_default_brute', 'settings.use_default_normalization', 'settings.use_default_mask', 'settings.use_default_red_channel', 'settings.use_default_green_channel', 'settings.use_default_blue_channel', 'settings.default_weight']"), ("preset_subdir", "'tracking_settings'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetEEVEERaytracing", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove an EEVEE ray-tracing preset",
        bl_idname: "render.eevee_raytracing_preset_add", bl_label: "Add Raytracing Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove an EEVEE ray-tracing preset"), ("bl_idname", "'render.eevee_raytracing_preset_add'"), ("bl_label", "'Add Raytracing Preset'"), ("preset_menu", "'RENDER_PT_eevee_raytracing_presets'"), ("preset_defines", "['eevee = bpy.context.scene.eevee', 'options = eevee.ray_tracing_options']"), ("preset_values", "['eevee.ray_tracing_method', 'options.resolution_scale', 'options.trace_max_roughness', 'options.screen_trace_quality', 'options.screen_trace_thickness', 'options.use_denoise', 'options.denoise_spatial', 'options.denoise_temporal', 'options.denoise_bilateral', 'eevee.fast_gi_method', 'eevee.fast_gi_resolution', 'eevee.fast_gi_ray_count', 'eevee.fast_gi_step_count', 'eevee.fast_gi_quality', 'eevee.fast_gi_distance', 'eevee.fast_gi_thickness_near', 'eevee.fast_gi_bias']"), ("preset_subdir", "'eevee/raytracing'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetColorManagementWhiteBalance", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a white balance preset",
        bl_idname: "render.color_management_white_balance_preset_add", bl_label: "Add White Balance Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a white balance preset"), ("bl_idname", "'render.color_management_white_balance_preset_add'"), ("bl_label", "'Add White Balance Preset'"), ("preset_menu", "'RENDER_PT_color_management_white_balance_presets'"), ("preset_defines", "['view_settings = bpy.context.scene.view_settings']"), ("preset_values", "['view_settings.white_balance_temperature', 'view_settings.white_balance_tint']"), ("preset_subdir", "'color_management/white_balance'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetNodeColor", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove a Node Color Preset",
        bl_idname: "node.node_color_preset_add", bl_label: "Add Node Color Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove a Node Color Preset"), ("bl_idname", "'node.node_color_preset_add'"), ("bl_label", "'Add Node Color Preset'"), ("preset_menu", "'NODE_PT_node_color_presets'"), ("preset_defines", "['node = bpy.context.active_node']"), ("preset_values", "['node.color', 'node.use_custom_color']"), ("preset_subdir", "'node_color'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetInterfaceTheme", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add a custom theme to the preset list",
        bl_idname: "wm.interface_theme_preset_add", bl_label: "Add Theme", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add a custom theme to the preset list"), ("bl_idname", "'wm.interface_theme_preset_add'"), ("bl_label", "'Add Theme'"), ("preset_menu", "'USERPREF_MT_interface_theme_presets'"), ("preset_subdir", "'interface_theme'")],
        properties: &[],
        methods: &[
        MethodDef { name: "post_cb", args: &["self", "context", "filepath"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("context.preferences.themes[0].filepath", "filepath")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "RemovePresetInterfaceTheme", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Remove a custom theme from the preset list",
        bl_idname: "wm.interface_theme_preset_remove", bl_label: "Remove Theme", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Remove a custom theme from the preset list"), ("bl_idname", "'wm.interface_theme_preset_remove'"), ("bl_label", "'Remove Theme'"), ("preset_menu", "'USERPREF_MT_interface_theme_presets'"), ("preset_subdir", "'interface_theme'"), ("remove_active: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'})", "")],
        properties: &[
            PropertyDef { name: "remove_active", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
        ],
        methods: &[
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["_is_path_readonly(filepath)", "self.report({'ERROR'}, 'Built-in themes cannot be removed')", "context.window_manager.invoke_confirm(self, event, title='Remove Custom Theme', confirm_text='Delete')"],
            layout: &[],
            checks: &[("if", "not filepath or _is_path_readonly(filepath)")], assignments: &[("filepath", "context.preferences.themes[0].filepath")],
            returns: &["{'CANCELLED'}", "context.window_manager.invoke_confirm(self, event, title='Remove Custom Theme', confirm_text='Delete')"], raises: &[], control_flow: &["if not filepath or _is_path_readonly(filepath)"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "post_cb", args: &["self", "context", "_filepath"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.ops.preferences.reset_default_theme()"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "SavePresetInterfaceTheme", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Save a custom theme in the preset list",
        bl_idname: "wm.interface_theme_preset_save", bl_label: "Save Theme", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Save a custom theme in the preset list"), ("bl_idname", "'wm.interface_theme_preset_save'"), ("bl_label", "'Save Theme'"), ("preset_menu", "'USERPREF_MT_interface_theme_presets'"), ("preset_subdir", "'interface_theme'"), ("remove_active: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'})", "")],
        properties: &[
            PropertyDef { name: "remove_active", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
        ],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["_is_path_readonly(filepath)", "self.report({'ERROR'}, 'Built-in themes cannot be overwritten')", "getattr(bpy.types, self.preset_menu)", "rna_xml.xml_file_write(context, filepath, preset_menu_class.preset_xml_map)", "self.report({'ERROR'}, rpt_('Unable to overwrite preset: {:s}').format(str(ex)))", "rpt_('Unable to overwrite preset: {:s}').format(str(ex))", "rpt_('Unable to overwrite preset: {:s}')", "str(ex)", "traceback.print_exc()"],
            layout: &[],
            checks: &[("if", "not filepath or _is_path_readonly(filepath)")], assignments: &[("filepath", "context.preferences.themes[0].filepath"), ("preset_menu_class", "getattr(bpy.types, self.preset_menu)"), ("ex", "except Exception"), ("context.preferences.themes[0].filepath", "filepath")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if not filepath or _is_path_readonly(filepath)", "try", "except Exception as ex"],
            other_statements: &["import _rna_xml as rna_xml", "import traceback"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["_is_path_readonly(filepath)", "self.report({'ERROR'}, 'Built-in themes cannot be overwritten')", "context.window_manager.invoke_confirm(self, event, title='Overwrite Custom Theme?', confirm_text='Save')"],
            layout: &[],
            checks: &[("if", "not filepath or _is_path_readonly(filepath)")], assignments: &[("filepath", "context.preferences.themes[0].filepath")],
            returns: &["{'CANCELLED'}", "context.window_manager.invoke_confirm(self, event, title='Overwrite Custom Theme?', confirm_text='Save')"], raises: &[], control_flow: &["if not filepath or _is_path_readonly(filepath)"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "AddPresetKeyconfig", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add a custom keymap configuration to the preset list",
        bl_idname: "wm.keyconfig_preset_add", bl_label: "Add Custom Keymap Configuration", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add a custom keymap configuration to the preset list"), ("bl_idname", "'wm.keyconfig_preset_add'"), ("bl_label", "'Add Custom Keymap Configuration'"), ("preset_menu", "'USERPREF_MT_keyconfigs'"), ("preset_subdir", "'keyconfig'")],
        properties: &[],
        methods: &[
        MethodDef { name: "add", args: &["self", "_context", "filepath"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.ops.preferences.keyconfig_export(filepath=filepath)", "bpy.utils.keyconfig_set(filepath)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "RemovePresetKeyconfig", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Remove a custom keymap configuration from the preset list",
        bl_idname: "wm.keyconfig_preset_remove", bl_label: "Remove Keymap Configuration", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Remove a custom keymap configuration from the preset list"), ("bl_idname", "'wm.keyconfig_preset_remove'"), ("bl_label", "'Remove Keymap Configuration'"), ("preset_menu", "'USERPREF_MT_keyconfigs'"), ("preset_subdir", "'keyconfig'"), ("remove_active: BoolProperty(default=True, options={'HIDDEN', 'SKIP_SAVE'})", "")],
        properties: &[
            PropertyDef { name: "remove_active", kind: "BoolProperty", args: &[("default", "True"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
        ],
        methods: &[
        MethodDef { name: "pre_cb", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["getattr(bpy.types, self.preset_menu)"],
            layout: &[],
            checks: &[], assignments: &[("keyconfigs", "bpy.context.window_manager.keyconfigs"), ("preset_menu_class", "getattr(bpy.types, self.preset_menu)"), ("preset_menu_class.bl_label", "keyconfigs.active.name")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "post_cb", args: &["self", "context", "_filepath"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["keyconfigs.remove(keyconfigs.active)"],
            layout: &[],
            checks: &[], assignments: &[("keyconfigs", "bpy.context.window_manager.keyconfigs")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "event"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.utils.preset_find(name, self.preset_subdir, ext='.py')", "_is_path_readonly(filepath)", "self.report({'ERROR'}, 'Built-in keymap configurations cannot be removed')", "context.window_manager.invoke_confirm(self, event, title='Remove Keymap Configuration', confirm_text='Delete')"],
            layout: &[],
            checks: &[("if", "not filepath or _is_path_readonly(filepath)")], assignments: &[("keyconfigs", "bpy.context.window_manager.keyconfigs"), ("name", "keyconfigs.active.name"), ("filepath", "bpy.utils.preset_find(name, self.preset_subdir, ext='.py')")],
            returns: &["{'CANCELLED'}", "context.window_manager.invoke_confirm(self, event, title='Remove Keymap Configuration', confirm_text='Delete')"], raises: &[], control_flow: &["if not filepath or _is_path_readonly(filepath)"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "AddPresetOperator", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove an Operator Preset",
        bl_idname: "wm.operator_preset_add", bl_label: "Operator Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove an Operator Preset"), ("bl_idname", "'wm.operator_preset_add'"), ("bl_label", "'Operator Preset'"), ("preset_menu", "'WM_MT_operator_presets'"), ("operator: StringProperty(name='Operator', maxlen=64, options={'HIDDEN', 'SKIP_SAVE'})", ""), ("preset_defines", "['op = bpy.context.active_operator']")],
        properties: &[
            PropertyDef { name: "operator", kind: "StringProperty", args: &[("name", "'Operator'"), ("maxlen", "64"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] },
        ],
        methods: &[
        MethodDef { name: "preset_subdir", args: &["self"], decorators: &["property"],
            doc: "", return_annotation: "",
            calls: &["AddPresetOperator.operator_path(self.operator)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["AddPresetOperator.operator_path(self.operator)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "preset_values", args: &["self"], decorators: &["property"],
            doc: "", return_annotation: "",
            calls: &["Operator.bl_rna.properties.keys()", "self.operator.split('_OT_', 1)", "getattr(getattr(bpy.ops, prefix.lower()), suffix)", "getattr(bpy.ops, prefix.lower())", "prefix.lower()", "op.get_rna_type()", "operator_rna.properties.items()", "ret.append('op.{:s}'.format(prop_id))", "'op.{:s}'.format(prop_id)"],
            layout: &[],
            checks: &[("if", "not prop.is_skip_preset"), ("if", "prop_id not in properties_blacklist")], assignments: &[("properties_blacklist", "Operator.bl_rna.properties.keys()"), ("(prefix, suffix)", "self.operator.split('_OT_', 1)"), ("op", "getattr(getattr(bpy.ops, prefix.lower()), suffix)"), ("operator_rna", "op.get_rna_type()"), ("ret", "[]"), ("for (prop_id, prop)", "operator_rna.properties.items()")],
            returns: &["ret"], raises: &[], control_flow: &["for (prop_id, prop) in operator_rna.properties.items()", "if not prop.is_skip_preset", "if prop_id not in properties_blacklist"],
            other_statements: &["del op"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "operator_path", args: &["operator"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &["operator.split('_OT_', 1)", "os.path.join('operator', '{:s}.{:s}'.format(prefix.lower(), suffix))", "'{:s}.{:s}'.format(prefix.lower(), suffix)", "prefix.lower()"],
            layout: &[],
            checks: &[], assignments: &[("(prefix, suffix)", "operator.split('_OT_', 1)")],
            returns: &["os.path.join('operator', '{:s}.{:s}'.format(prefix.lower(), suffix))"], raises: &[], control_flow: &[],
            other_statements: &["import os"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "WM_MT_operator_presets", bases: &["Menu"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "Operator Presets", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Operator Presets'"), ("preset_operator", "'script.execute_preset'")],
        properties: &[],
        methods: &[
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["layout.operator('wm.operator_defaults')", "layout.separator()", "Menu.draw_preset(self, context)"],
            layout: &[
                LayoutNode { kind: "operator", receiver: "layout", target: "wm.operator_defaults", text: "", icon: "", args: "'wm.operator_defaults'" },
                LayoutNode { kind: "separator", receiver: "layout", target: "", text: "", icon: "", args: "" },
            ],
            checks: &[], assignments: &[("self.operator", "context.active_operator.bl_idname"), ("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "preset_subdir", args: &["self"], decorators: &["property"],
            doc: "", return_annotation: "",
            calls: &["AddPresetOperator.operator_path(self.operator)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["AddPresetOperator.operator_path(self.operator)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "WM_PT_operator_presets", bases: &["PresetPanel", "Panel"], decorators: &[],
        keywords: &[],
        doc: "",
        bl_idname: "", bl_label: "Operator Presets", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_label", "'Operator Presets'"), ("preset_add_operator", "'wm.operator_preset_add'"), ("preset_operator", "'script.execute_preset'")],
        properties: &[],
        methods: &[
        MethodDef { name: "preset_subdir", args: &["self"], decorators: &["property"],
            doc: "", return_annotation: "",
            calls: &["AddPresetOperator.operator_path(self.operator)"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["AddPresetOperator.operator_path(self.operator)"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "preset_add_operator_properties", args: &["self"], decorators: &["property"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["{'operator': self.operator}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["PresetPanel.draw(self, context)"],
            layout: &[],
            checks: &[], assignments: &[("self.operator", "context.active_operator.bl_idname")],
            returns: &[], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "WM_OT_operator_presets_cleanup", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Remove outdated operator properties from presets that may cause problems",
        bl_idname: "wm.operator_presets_cleanup", bl_label: "Clean Up Operator Presets", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Remove outdated operator properties from presets that may cause problems"), ("bl_idname", "'wm.operator_presets_cleanup'"), ("bl_label", "'Clean Up Operator Presets'"), ("operator: StringProperty(name='operator')", ""), ("properties: CollectionProperty(name='properties', type=OperatorFileListElement)", "")],
        properties: &[
            PropertyDef { name: "operator", kind: "StringProperty", args: &[("name", "'operator'")] },
            PropertyDef { name: "properties", kind: "CollectionProperty", args: &[("name", "'properties'"), ("type", "OperatorFileListElement")] },
        ],
        methods: &[
        MethodDef { name: "_cleanup_preset", args: &["self", "filepath", "properties_exclude"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["os.path.isfile(filepath)", "os.path.splitext(filepath)[1].lower()", "os.path.splitext(filepath)", "open(filepath, 'r', encoding='utf-8')", "fh.read().splitlines(True)", "fh.read()", "re.compile('(' + '|'.join([re.escape('op.' + prop) for prop in properties_exclude]) + ')\\\\b')", "'|'.join([re.escape('op.' + prop) for prop in properties_exclude])", "re.escape('op.' + prop)", "len(lines_prev)", "regex_exclude.match(lines_prev[i])", "lines_next.append(lines_prev[i])", "lines_prev[i][m.end():].startswith('.clear()')", "m.end()", "len(lines_prev)", "lines_prev[i].startswith('op.')", "open(filepath, 'w', encoding='utf-8')", "fh.write(''.join(lines_next))", "''.join(lines_next)"],
            layout: &[],
            checks: &[("if", "not (os.path.isfile(filepath) and os.path.splitext(filepath)[1].lower() == '.py')"), ("if", "not lines_prev"), ("while", "i < len(lines_prev)"), ("if", "m is None"), ("if", "is_collection"), ("while", "i < len(lines_prev) and (not lines_prev[i].startswith('op.'))")], assignments: &[("for prop", "properties_exclude"), ("fh", "open(filepath, 'r', encoding='utf-8')"), ("lines_prev", "fh.read().splitlines(True)"), ("regex_exclude", "re.compile('(' + '|'.join([re.escape('op.' + prop) for prop in properties_exclude]) + ')\\\\b')"), ("lines_next", "[]"), ("i", "0"), ("m", "regex_exclude.match(lines_prev[i])"), ("i +=", "1"), ("is_collection", "lines_prev[i][m.end():].startswith('.clear()')"), ("i +=", "1"), ("i +=", "1"), ("fh", "open(filepath, 'w', encoding='utf-8')")],
            returns: &["", ""], raises: &[], control_flow: &["if not (os.path.isfile(filepath) and os.path.splitext(filepath)[1].lower() == '.py')", "with open(filepath, 'r', encoding='utf-8') as fh", "if not lines_prev", "while i < len(lines_prev)", "if m is None", "if is_collection", "while i < len(lines_prev) and (not lines_prev[i].startswith('op.'))", "with open(filepath, 'w', encoding='utf-8') as fh"],
            other_statements: &["import os", "import re"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_cleanup_operators_presets", args: &["self", "operators", "properties_exclude"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.utils.user_resource('SCRIPTS', path='presets', create=False)", "AddPresetOperator.operator_path(operator)", "os.path.join(base_preset_directory, operator_path)", "os.path.isdir(directory)", "os.listdir(directory)", "self._cleanup_preset(os.path.join(directory, filename), properties_exclude)", "os.path.join(directory, filename)"],
            layout: &[],
            checks: &[("if", "not base_preset_directory"), ("if", "not os.path.isdir(directory)")], assignments: &[("base_preset_directory", "bpy.utils.user_resource('SCRIPTS', path='presets', create=False)"), ("for operator", "operators"), ("operator_path", "AddPresetOperator.operator_path(operator)"), ("directory", "os.path.join(base_preset_directory, operator_path)"), ("for filename", "os.listdir(directory)")],
            returns: &[""], raises: &[], control_flow: &["if not base_preset_directory", "for operator in operators", "if not os.path.isdir(directory)", "continue", "for filename in os.listdir(directory)"],
            other_statements: &["import os"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["operators.append(self.operator)", "properties_exclude.append(prop.name)", "self._cleanup_operators_presets(operators, properties_exclude)"],
            layout: &[],
            checks: &[("if", "self.operator")], assignments: &[("properties_exclude", "[]"), ("operators", "[]"), ("for prop", "self.properties"), ("operators", "['WM_OT_alembic_export', 'WM_OT_alembic_import', 'WM_OT_obj_export', 'WM_OT_obj_import', 'WM_OT_ply_export', 'WM_OT_ply_import', 'WM_OT_stl_export', 'WM_OT_stl_import', 'WM_OT_usd_export', 'WM_OT_usd_import', 'EXPORT_SCENE_OT_fbx', 'IMPORT_SCENE_OT_fbx']"), ("properties_exclude", "['filepath', 'directory', 'files', 'filename']")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if self.operator", "for prop in self.properties"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "AddPresetGpencilBrush", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove Grease Pencil brush preset",
        bl_idname: "scene.gpencil_brush_preset_add", bl_label: "Add Grease Pencil Brush Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove Grease Pencil brush preset"), ("bl_idname", "'scene.gpencil_brush_preset_add'"), ("bl_label", "'Add Grease Pencil Brush Preset'"), ("preset_menu", "'VIEW3D_PT_gpencil_brush_presets'"), ("preset_defines", "['brush = bpy.context.tool_settings.gpencil_paint.brush', 'settings = brush.gpencil_settings']"), ("preset_values", "['settings.input_samples', 'settings.active_smooth_factor', 'settings.angle', 'settings.angle_factor', 'settings.use_settings_stabilizer', 'brush.smooth_stroke_radius', 'brush.smooth_stroke_factor', 'settings.pen_smooth_factor', 'settings.pen_smooth_steps', 'settings.pen_subdivision_steps', 'settings.use_settings_random', 'settings.random_pressure', 'settings.random_strength', 'settings.uv_random', 'settings.pen_jitter', 'settings.use_jitter_pressure', 'settings.use_trim']"), ("preset_subdir", "'gpencil_brush'")],
        properties: &[],
        methods: &[],
    },
    ClassDef {
        name: "AddPresetGpencilMaterial", bases: &["AddPresetBase", "Operator"], decorators: &[],
        keywords: &[],
        doc: "Add or remove Grease Pencil material preset",
        bl_idname: "scene.gpencil_material_preset_add", bl_label: "Add Grease Pencil Material Preset", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add or remove Grease Pencil material preset"), ("bl_idname", "'scene.gpencil_material_preset_add'"), ("bl_label", "'Add Grease Pencil Material Preset'"), ("preset_menu", "'MATERIAL_PT_gpencil_material_presets'"), ("preset_defines", "['material = bpy.context.object.active_material', 'gpcolor = material.grease_pencil']"), ("preset_values", "['gpcolor.mode', 'gpcolor.stroke_style', 'gpcolor.color', 'gpcolor.stroke_image', 'gpcolor.pixel_size', 'gpcolor.mix_stroke_factor', 'gpcolor.alignment_mode', 'gpcolor.alignment_rotation', 'gpcolor.fill_style', 'gpcolor.fill_color', 'gpcolor.fill_image', 'gpcolor.gradient_type', 'gpcolor.mix_color', 'gpcolor.mix_factor', 'gpcolor.flip', 'gpcolor.texture_offset', 'gpcolor.texture_scale', 'gpcolor.texture_angle', 'gpcolor.texture_clamp', 'gpcolor.mix_factor', 'gpcolor.show_stroke', 'gpcolor.show_fill']"), ("preset_subdir", "'gpencil_material'")],
        properties: &[],
        methods: &[],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "_call_preset_cb", args: &["fn", "context", "filepath", "*", "deprecated='4.2'"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["hasattr(fn, '__self__')", "getattr(getattr(fn, '__code__', None), 'co_argcount', None)", "getattr(fn, '__code__', None)", "print('Deprecated since Blender {:s}, a filepath argument should be included in: {!r}'.format(deprecated, fn))", "'Deprecated since Blender {:s}, a filepath argument should be included in: {!r}'.format(deprecated, fn)", "fn(*args)", "print('Internal error running', fn, str(ex))", "str(ex)"],
        layout: &[],
        checks: &[("if", "fn is None"), ("if", "hasattr(fn, '__self__')"), ("if", "fn_arg_count == 2 + args_offset")], assignments: &[("args_offset", "1"), ("args_offset", "0"), ("fn_arg_count", "getattr(getattr(fn, '__code__', None), 'co_argcount', None)"), ("args", "(context, filepath)"), ("args", "(context,)"), ("ex", "except Exception")],
        returns: &[""], raises: &[], control_flow: &["if fn is None", "if hasattr(fn, '__self__')", "if fn_arg_count == 2 + args_offset", "try", "except Exception as ex"],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_is_path_readonly", args: &["path"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["is_path_builtin(path)", "is_path_extension(path)"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["is_path_builtin(path) or is_path_extension(path)"], raises: &[], control_flow: &[],
        other_statements: &["from bpy.utils import is_path_builtin, is_path_extension"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["AddPresetCamera", "AddPresetCloth", "AddPresetFluid", "AddPresetHairDynamics", "AddPresetInterfaceTheme", "RemovePresetInterfaceTheme", "SavePresetInterfaceTheme", "AddPresetKeyconfig", "RemovePresetKeyconfig", "AddPresetNodeColor", "AddPresetOperator", "AddPresetTextStripStyle", "AddPresetRender", "AddPresetCameraSafeAreas", "AddPresetTextEditor", "AddPresetTrackingCamera", "AddPresetTrackingSettings", "AddPresetTrackingTrackColor", "AddPresetGpencilBrush", "AddPresetGpencilMaterial", "AddPresetEEVEERaytracing", "AddPresetColorManagementWhiteBalance", "ExecutePreset", "WM_MT_operator_presets", "WM_PT_operator_presets", "WM_OT_operator_presets_cleanup"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("WindowManager.preset_name", "StringProperty(name='Preset Name', description='Name for new preset', default=data_('New Preset'))"), ("classes", "(AddPresetCamera, AddPresetCloth, AddPresetFluid, AddPresetHairDynamics, AddPresetInterfaceTheme, RemovePresetInterfaceTheme, SavePresetInterfaceTheme, AddPresetKeyconfig, RemovePresetKeyconfig, AddPresetNodeColor, AddPresetOperator, AddPresetTextStripStyle, AddPresetRender, AddPresetCameraSafeAreas, AddPresetTextEditor, AddPresetTrackingCamera, AddPresetTrackingSettings, AddPresetTrackingTrackColor, AddPresetGpencilBrush, AddPresetGpencilMaterial, AddPresetEEVEERaytracing, AddPresetColorManagementWhiteBalance, ExecutePreset, WM_MT_operator_presets, WM_PT_operator_presets, WM_OT_operator_presets_cleanup)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Menu, Operator, OperatorFileListElement, Panel, WindowManager"), ("import", "from bpy.props import BoolProperty, CollectionProperty, StringProperty"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_, pgettext_data as data_"), ("import", "from bl_ui.utils import PresetPanel"), ("assign", "WindowManager.preset_name"), ("function", "_call_preset_cb"), ("function", "_is_path_readonly"), ("class", "AddPresetBase"), ("class", "ExecutePreset"), ("class", "AddPresetTextStripStyle"), ("class", "AddPresetRender"), ("class", "AddPresetCamera"), ("class", "AddPresetCameraSafeAreas"), ("class", "AddPresetCloth"), ("class", "AddPresetFluid"), ("class", "AddPresetHairDynamics"), ("class", "AddPresetTextEditor"), ("class", "AddPresetTrackingCamera"), ("class", "AddPresetTrackingTrackColor"), ("class", "AddPresetTrackingSettings"), ("class", "AddPresetEEVEERaytracing"), ("class", "AddPresetColorManagementWhiteBalance"), ("class", "AddPresetNodeColor"), ("class", "AddPresetInterfaceTheme"), ("class", "RemovePresetInterfaceTheme"), ("class", "SavePresetInterfaceTheme"), ("class", "AddPresetKeyconfig"), ("class", "RemovePresetKeyconfig"), ("class", "AddPresetOperator"), ("class", "WM_MT_operator_presets"), ("class", "WM_PT_operator_presets"), ("class", "WM_OT_operator_presets_cleanup"), ("class", "AddPresetGpencilBrush"), ("class", "AddPresetGpencilMaterial"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 27); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 2); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "AddPresetBase"); assert!(class_by_name("AddPresetBase").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "AddPresetGpencilMaterial"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("script.execute_preset").map(|c| c.name), Some("ExecutePreset")); assert_eq!(operator_idnames().len(), 24); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 2); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 13); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 30); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 26); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 2); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/presets.py"); assert_eq!(ORIGINAL_LINES, 1101); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
