//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/userpref.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/userpref.py";
pub const ORIGINAL_LINES: u32 = 1351;
pub const STATUS: &str = "written-partial: draw/poll/execute bodies captured as layout/call/check/assignment data, not executable host behaviour; bpy host objects not modelled";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator, OperatorFileListElement", "bpy.props: BoolProperty, EnumProperty, IntProperty, StringProperty, CollectionProperty", "bpy.app.translations: pgettext_iface as iface_, pgettext_tip as rpt_", "_zipfile_root_namelist: os", "_module_filesystem_remove: os", "_module_filesystem_remove: shutil", "_module_filesystem_remove: addon_utils", "PREFERENCES_OT_copy_prev.previous_version: os", "PREFERENCES_OT_copy_prev.poll: os", "PREFERENCES_OT_copy_prev.execute: shutil", "PREFERENCES_OT_keyconfig_test.execute: bpy_extras: keyconfig_utils", "PREFERENCES_OT_keyconfig_import._preset_prevent_name_collision: os", "PREFERENCES_OT_keyconfig_import._preset_prevent_name_collision: bpy.utils: is_path_builtin", "PREFERENCES_OT_keyconfig_import.execute: shutil", "PREFERENCES_OT_keyconfig_import.execute: os.path: basename", "PREFERENCES_OT_keyconfig_export.execute: bl_keymap_utils.io: keyconfig_export_as_data", "PREFERENCES_OT_keyconfig_export.invoke: os", "PREFERENCES_OT_addon_enable.execute: addon_utils", "PREFERENCES_OT_addon_enable.execute.err_cb: traceback", "PREFERENCES_OT_addon_disable.execute: addon_utils", "PREFERENCES_OT_addon_disable.execute.err_cb: traceback", "PREFERENCES_OT_theme_install.execute: os", "PREFERENCES_OT_theme_install.execute: shutil", "PREFERENCES_OT_theme_install.execute: traceback", "PREFERENCES_OT_addon_refresh.execute: addon_utils", "PREFERENCES_OT_addon_install.execute: addon_utils", "PREFERENCES_OT_addon_install.execute: traceback", "PREFERENCES_OT_addon_install.execute: zipfile", "PREFERENCES_OT_addon_install.execute: shutil", "PREFERENCES_OT_addon_install.execute: os", "PREFERENCES_OT_addon_remove.path_from_addon: os", "PREFERENCES_OT_addon_remove.path_from_addon: addon_utils", "PREFERENCES_OT_addon_remove.execute: addon_utils", "PREFERENCES_OT_addon_remove.execute: os", "PREFERENCES_OT_addon_remove.execute: shutil", "PREFERENCES_OT_addon_expand.execute: addon_utils", "PREFERENCES_OT_addon_show.execute: addon_utils", "PREFERENCES_OT_app_template_install.execute: traceback", "PREFERENCES_OT_app_template_install.execute: zipfile", "PREFERENCES_OT_app_template_install.execute: os", "PREFERENCES_OT_studiolight_install.execute: os", "PREFERENCES_OT_studiolight_install.execute: shutil", "PREFERENCES_OT_studiolight_new.execute: os", "PREFERENCES_OT_studiolight_uninstall.execute: os", "PREFERENCES_OT_script_directory_new.execute: os"];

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
        name: "PREFERENCES_OT_keyconfig_activate", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keyconfig_activate", bl_label: "Activate Keyconfig", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'preferences.keyconfig_activate'"), ("bl_label", "'Activate Keyconfig'"), ("filepath", "StringProperty(subtype='FILE_PATH')")],
        properties: &[PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["bpy.utils.keyconfig_set"],
            layout: &[],
            checks: &[("if", "bpy.utils.keyconfig_set(self.filepath, report=self.report)")], assignments: &[],
            returns: &["{'FINISHED'}", "{'CANCELLED'}"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_copy_prev", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.copy_prev", bl_label: "Copy Previous Settings", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Copy settings from previous version"), ("bl_idname", "'preferences.copy_prev'"), ("bl_label", "'Copy Previous Settings'")],
        properties: &[],
        methods: &[
        MethodDef { name: "_old_version_path", args: &["cls", "version"], decorators: &["classmethod"],
            calls: &["bpy.utils.resource_path"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["bpy.utils.resource_path('USER', major=version[0], minor=version[1])"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "previous_version", args: &["cls"], decorators: &["classmethod"],
            calls: &["os.path.isdir", "cls._old_version_path", "tuple"],
            layout: &[],
            checks: &[("while", "True"), ("version_old[1]", "GtE 0"), ("if", "os.path.isdir(cls._old_version_path(version_old))"), ("version_new[0]", "Eq version_old[0]")], assignments: &[("MAX_MINOR_VERSION_FOR_PREVIOUS_MAJOR_LOOKUP", "10"), ("version_new", "bpy.app.version[:2]"), ("version_old", "[version_new[0], version_new[1] - 1]"), ("version_old[1] Sub", "1"), ("version_old[0] Sub", "1"), ("version_old[1]", "MAX_MINOR_VERSION_FOR_PREVIOUS_MAJOR_LOOKUP")],
            returns: &["tuple(version_old)", "None"], raises: &[], control_flow: &["while", "while", "if", "if", "break"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_old_path", args: &["cls"], decorators: &["classmethod"],
            calls: &["cls.previous_version", "cls._old_version_path"],
            layout: &[],
            checks: &[], assignments: &[("version_old", "cls.previous_version()")],
            returns: &["cls._old_version_path(version_old) if version_old else None"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "_new_path", args: &["cls"], decorators: &["classmethod"],
            calls: &["bpy.utils.resource_path"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["bpy.utils.resource_path('USER')"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "poll", args: &["cls", "_context"], decorators: &["classmethod"],
            calls: &["cls._old_path", "cls._new_path", "os.path.normpath", "bpy.utils.user_resource", "os.path.normpath", "os.path.join", "os.path.isdir", "os.path.isdir", "os.path.join", "os.path.join", "os.path.isfile", "os.path.isfile"],
            layout: &[],
            checks: &[("if", "not old"), ("userconfig_path", "NotEq new_userconfig_path"), ("if", "os.path.isdir(old) and (not os.path.isdir(new))")], assignments: &[("old", "cls._old_path()"), ("new", "cls._new_path()"), ("userconfig_path", "os.path.normpath(bpy.utils.user_resource('CONFIG'))"), ("new_userconfig_path", "os.path.normpath(os.path.join(new, 'config'))"), ("old_userpref", "os.path.join(old, 'config', 'userpref.blend')"), ("new_userpref", "os.path.join(new, 'config', 'userpref.blend')")],
            returns: &["False", "False", "True", "os.path.isfile(old_userpref) and (not os.path.isfile(new_userpref))"], raises: &[], control_flow: &["if", "if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["shutil.copytree", "self._old_path", "self._new_path", "bpy.ops.wm.read_userpref", "bpy.ops.wm.read_history", "bpy.ops.wm.operator_presets_cleanup", "bpy.ops.wm.read_homefile", "self.report"],
            layout: &[],
            checks: &[("bpy.data.is_saved", "Is bpy.data.is_dirty; Is False")], assignments: &[],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_keyconfig_test", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keyconfig_test", bl_label: "Test Key Configuration for Conflicts", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Test key configuration for conflicts"), ("bl_idname", "'preferences.keyconfig_test'"), ("bl_label", "'Test Key Configuration for Conflicts'")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["keyconfig_utils.keyconfig_test", "print"],
            layout: &[],
            checks: &[("if", "keyconfig_utils.keyconfig_test(kc)")], assignments: &[("wm", "context.window_manager"), ("kc", "wm.keyconfigs.default")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_keyconfig_import", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keyconfig_import", bl_label: "Import Key Configuration...", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Import key configuration from a Python script"), ("bl_idname", "'preferences.keyconfig_import'"), ("bl_label", "'Import Key Configuration...'"), ("filepath", "StringProperty(subtype='FILE_PATH', default='keymap.py')"), ("filter_folder", "BoolProperty(name='Filter folders', default=True, options={'HIDDEN'})"), ("filter_text", "BoolProperty(name='Filter text', default=True, options={'HIDDEN'})"), ("filter_python", "BoolProperty(name='Filter Python', default=True, options={'HIDDEN'})"), ("keep_original", "BoolProperty(name='Keep Original', description='Keep original file after copying to configuration folder', default=True)")],
        properties: &[PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'"), ("default", "'keymap.py'")] }, PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("name", "'Filter folders'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_text", kind: "BoolProperty", args: &[("name", "'Filter text'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_python", kind: "BoolProperty", args: &[("name", "'Filter Python'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "keep_original", kind: "BoolProperty", args: &[("name", "'Keep Original'"), ("description", "'Keep original file after copying to configuration folder'"), ("default", "True")] }],
        methods: &[
        MethodDef { name: "_preset_prevent_name_collision", args: &["cls", "config_name"], decorators: &["classmethod"],
            calls: &["bpy.utils.user_resource", "os.path.join", "os.path.splitext", "bpy.utils.preset_find", "is_path_builtin", "'{:s} (User){:s}'.format", "os.path.join"],
            layout: &[],
            checks: &[("if", "preset_path is not None and is_path_builtin(preset_path)"), ("preset_path", "IsNot None")], assignments: &[("path", "bpy.utils.user_resource('SCRIPTS', path=os.path.join('presets', 'keyconfig'), create=True)"), ("config_name_final", "config_name"), ("(config_name_noext, config_name_ext)", "os.path.splitext(config_name)"), ("preset_path", "bpy.utils.preset_find(config_name_noext, 'keyconfig', ext='.py')"), ("config_name_final", "'{:s} (User){:s}'.format(config_name_noext, config_name_ext)")],
            returns: &["os.path.join(path, config_name_final)"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["self.report", "basename", "self._preset_prevent_name_collision", "shutil.copy", "shutil.move", "self.report", "rpt_('Installing keymap failed: {:s}').format", "rpt_", "str", "bpy.utils.keyconfig_set"],
            layout: &[],
            checks: &[("if", "not self.filepath"), ("if", "self.keep_original"), ("if", "bpy.utils.keyconfig_set(path, report=self.report)")], assignments: &[("config_name", "basename(self.filepath)"), ("path", "self._preset_prevent_name_collision(config_name)")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}", "{'CANCELLED'}"], raises: &[], control_flow: &["if", "try", "if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.fileselect_add"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_keyconfig_export", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keyconfig_export", bl_label: "Export Key Configuration...", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Export key configuration to a Python script"), ("bl_idname", "'preferences.keyconfig_export'"), ("bl_label", "'Export Key Configuration...'"), ("all", "BoolProperty(name='All Keymaps', default=False, description='Write all keymaps (not just user modified)')"), ("filepath", "StringProperty(subtype='FILE_PATH', default='')"), ("filter_folder", "BoolProperty(name='Filter folders', default=True, options={'HIDDEN'})"), ("filter_text", "BoolProperty(name='Filter text', default=True, options={'HIDDEN'})"), ("filter_python", "BoolProperty(name='Filter Python', default=True, options={'HIDDEN'})")],
        properties: &[PropertyDef { name: "all", kind: "BoolProperty", args: &[("name", "'All Keymaps'"), ("default", "False"), ("description", "'Write all keymaps (not just user modified)'")] }, PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'"), ("default", "''")] }, PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("name", "'Filter folders'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_text", kind: "BoolProperty", args: &[("name", "'Filter text'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_python", kind: "BoolProperty", args: &[("name", "'Filter Python'"), ("default", "True"), ("options", "{'HIDDEN'}")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["Exception", "self.filepath.endswith", "keyconfig_export_as_data"],
            layout: &[],
            checks: &[("if", "not self.filepath"), ("if", "not self.filepath.endswith('.py')")], assignments: &[("self.filepath Add", "'.py'"), ("wm", "context.window_manager")],
            returns: &["{'FINISHED'}"], raises: &["Exception('Filepath not set')"], control_flow: &["if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["os.path.join", "os.path.expanduser", "bpy.path.display_name_to_filepath", "wm.fileselect_add"],
            layout: &[],
            checks: &[("if", "not self.filepath")], assignments: &[("wm", "context.window_manager"), ("self.filepath", "os.path.join(os.path.expanduser('~'), bpy.path.display_name_to_filepath(wm.keyconfigs.active.name) + '.py')")],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_keymap_restore", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keymap_restore", bl_label: "Restore Key Map(s)", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Restore key map(s)"), ("bl_idname", "'preferences.keymap_restore'"), ("bl_label", "'Restore Key Map(s)'"), ("all", "BoolProperty(name='All Keymaps', description='Restore all keymaps to default')")],
        properties: &[PropertyDef { name: "all", kind: "BoolProperty", args: &[("name", "'All Keymaps'"), ("description", "'Restore all keymaps to default'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["km.restore_to_default", "km.restore_to_default"],
            layout: &[],
            checks: &[("if", "self.all")], assignments: &[("wm", "context.window_manager"), ("for km", "wm.keyconfigs.user.keymaps"), ("km", "context.keymap"), ("context.preferences.is_dirty", "True")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if", "for"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_keyitem_restore", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keyitem_restore", bl_label: "Restore Key Map Item", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Restore key map item"), ("bl_idname", "'preferences.keyitem_restore'"), ("bl_label", "'Restore Key Map Item'"), ("item_id", "IntProperty(name='Item Identifier', description='Identifier of the item to restore')")],
        properties: &[PropertyDef { name: "item_id", kind: "IntProperty", args: &[("name", "'Item Identifier'"), ("description", "'Identifier of the item to restore'")] }],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["getattr"],
            layout: &[],
            checks: &[], assignments: &[("keymap", "getattr(context, 'keymap', None)")],
            returns: &["keymap"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["km.keymap_items.from_id", "km.restore_item_to_default"],
            layout: &[],
            checks: &[("if", "not kmi.is_user_defined and kmi.is_user_modified")], assignments: &[("km", "context.keymap"), ("kmi", "km.keymap_items.from_id(self.item_id)"), ("context.preferences.is_dirty", "True")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_keyitem_add", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keyitem_add", bl_label: "Add Key Map Item", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Add key map item"), ("bl_idname", "'preferences.keyitem_add'"), ("bl_label", "'Add Key Map Item'")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["km.keymap_items.new_modal", "km.keymap_items.new"],
            layout: &[],
            checks: &[("if", "km.is_modal"), ("context.space_data.filter_text", "NotEq ''")], assignments: &[("km", "context.keymap"), ("context.space_data.filter_text", "''"), ("km.show_expanded_items", "True"), ("km.show_expanded_children", "True"), ("context.preferences.is_dirty", "True")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_keyitem_remove", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keyitem_remove", bl_label: "Remove Key Map Item", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Remove key map item"), ("bl_idname", "'preferences.keyitem_remove'"), ("bl_label", "'Remove Key Map Item'"), ("item_id", "IntProperty(name='Item Identifier', description='Identifier of the item to remove')")],
        properties: &[PropertyDef { name: "item_id", kind: "IntProperty", args: &[("name", "'Item Identifier'"), ("description", "'Identifier of the item to remove'")] }],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &["hasattr"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["hasattr(context, 'keymap')"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["km.keymap_items.from_id", "km.keymap_items.remove"],
            layout: &[],
            checks: &[], assignments: &[("km", "context.keymap"), ("kmi", "km.keymap_items.from_id(self.item_id)"), ("context.preferences.is_dirty", "True")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_keyconfig_remove", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.keyconfig_remove", bl_label: "Remove Key Config", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Remove key config"), ("bl_idname", "'preferences.keyconfig_remove'"), ("bl_label", "'Remove Key Config'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager"), ("keyconf", "wm.keyconfigs.active")],
            returns: &["keyconf and keyconf.is_user_defined"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["wm.keyconfigs.remove"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager"), ("keyconfig", "wm.keyconfigs.active")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_addon_enable", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.addon_enable", bl_label: "Enable Add-on", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Turn on this add-on"), ("bl_idname", "'preferences.addon_enable'"), ("bl_label", "'Enable Add-on'"), ("module", "StringProperty(name='Module', description='Module name of the add-on to enable')")],
        properties: &[PropertyDef { name: "module", kind: "StringProperty", args: &[("name", "'Module'"), ("description", "'Module name of the add-on to enable'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["_wm_wait_cursor", "addon_utils.enable", "addon_utils.module_bl_info", "bl_info.get", "self.report", "rpt_('This script was written for Blender version {:d}.{:d}.{:d} and might not function (correctly), though it is enabled').format", "rpt_", "self.report", "_wm_wait_cursor"],
            layout: &[],
            checks: &[("if", "cursor_set"), ("if", "mod"), ("info_ver", "Gt bpy.app.version"), ("if", "err_str"), ("if", "cursor_set")], assignments: &[("err_str", "''"), ("cursor_set", "self.options.is_invoke"), ("module_name", "self.module"), ("mod", "addon_utils.enable(module_name, default_set=True, handle_error=err_cb)"), ("bl_info", "addon_utils.module_bl_info(mod)"), ("info_ver", "bl_info.get('blender', (0, 0, 0))"), ("result", "{'FINISHED'}"), ("result", "{'CANCELLED'}")],
            returns: &["result"], raises: &[], control_flow: &["if", "if", "if", "if", "if"],
            nested_functions: &["err_cb"],
            nested_methods: &[
                MethodDef { name: "err_cb", args: &["ex"], decorators: &[],
                    calls: &["traceback.print_exc", "str"],
                    layout: &[],
                    checks: &[], assignments: &[("nonlocal", "err_str"), ("err_str", "str(ex)")],
                    returns: &[], raises: &[], control_flow: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
            ] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_addon_disable", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.addon_disable", bl_label: "Disable Add-on", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Turn off this add-on"), ("bl_idname", "'preferences.addon_disable'"), ("bl_label", "'Disable Add-on'"), ("module", "StringProperty(name='Module', description='Module name of the add-on to disable')")],
        properties: &[PropertyDef { name: "module", kind: "StringProperty", args: &[("name", "'Module'"), ("description", "'Module name of the add-on to disable'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["_wm_wait_cursor", "addon_utils.disable", "self.report", "_wm_wait_cursor"],
            layout: &[],
            checks: &[("if", "cursor_set"), ("if", "err_str"), ("if", "cursor_set")], assignments: &[("err_str", "''"), ("cursor_set", "self.options.is_invoke"), ("module_name", "self.module")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if", "if", "if"],
            nested_functions: &["err_cb"],
            nested_methods: &[
                MethodDef { name: "err_cb", args: &["ex"], decorators: &[],
                    calls: &["traceback.format_exc", "print"],
                    layout: &[],
                    checks: &[], assignments: &[("nonlocal", "err_str"), ("err_str", "traceback.format_exc()")],
                    returns: &[], raises: &[], control_flow: &[],
                    nested_functions: &[],
                    nested_methods: &[] },
            ] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_theme_install", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.theme_install", bl_label: "Install Theme...", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Load and apply a Blender XML theme file"), ("bl_idname", "'preferences.theme_install'"), ("bl_label", "'Install Theme...'"), ("overwrite", "BoolProperty(name='Overwrite', description='Remove existing theme file if exists', default=True)"), ("filepath", "StringProperty(subtype='FILE_PATH')"), ("filter_folder", "BoolProperty(name='Filter folders', default=True, options={'HIDDEN'})"), ("filter_glob", "StringProperty(default='*.xml', options={'HIDDEN'})")],
        properties: &[PropertyDef { name: "overwrite", kind: "BoolProperty", args: &[("name", "'Overwrite'"), ("description", "'Remove existing theme file if exists'"), ("default", "True")] }, PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'")] }, PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("name", "'Filter folders'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_glob", kind: "StringProperty", args: &[("default", "'*.xml'"), ("options", "{'HIDDEN'}")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["bpy.utils.user_resource", "os.path.join", "self.report", "os.path.join", "os.path.basename", "os.path.exists", "self.report", "rpt_('File already installed to {!r}').format", "rpt_", "shutil.copyfile", "bpy.ops.script.execute_preset", "traceback.print_exc"],
            layout: &[],
            checks: &[("if", "not path_themes"), ("if", "not self.overwrite"), ("if", "os.path.exists(path_dest)")], assignments: &[("xmlfile", "self.filepath"), ("path_themes", "bpy.utils.user_resource('SCRIPTS', path=os.path.join('presets', 'interface_theme'), create=True)"), ("path_dest", "os.path.join(path_themes, os.path.basename(xmlfile))")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if", "if", "if", "try"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.fileselect_add"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_addon_refresh", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.addon_refresh", bl_label: "Refresh", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Scan add-on directories for new modules"), ("bl_idname", "'preferences.addon_refresh'"), ("bl_label", "'Refresh'")],
        properties: &[],
        methods: &[
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["addon_utils.modules_refresh"],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_addon_install", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.addon_install", bl_label: "Install Add-on", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Install an add-on"), ("bl_idname", "'preferences.addon_install'"), ("bl_label", "'Install Add-on'"), ("overwrite", "BoolProperty(name='Overwrite', description='Remove existing add-ons with the same ID', default=True)"), ("enable_on_install", "BoolProperty(name='Enable on Install', description='Enable after installing', default=False)"), ("target", "EnumProperty(name='Target Path', items=_target_path_items)"), ("filepath", "StringProperty(subtype='FILE_PATH')"), ("filter_folder", "BoolProperty(name='Filter folders', default=True, options={'HIDDEN'})"), ("filter_python", "BoolProperty(name='Filter Python', default=True, options={'HIDDEN'})"), ("filter_glob", "StringProperty(default='*.py;*.zip', options={'HIDDEN'})")],
        properties: &[PropertyDef { name: "overwrite", kind: "BoolProperty", args: &[("name", "'Overwrite'"), ("description", "'Remove existing add-ons with the same ID'"), ("default", "True")] }, PropertyDef { name: "enable_on_install", kind: "BoolProperty", args: &[("name", "'Enable on Install'"), ("description", "'Enable after installing'"), ("default", "False")] }, PropertyDef { name: "target", kind: "EnumProperty", args: &[("name", "'Target Path'"), ("items", "_target_path_items")] }, PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'")] }, PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("name", "'Filter folders'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_python", kind: "BoolProperty", args: &[("name", "'Filter Python'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_glob", kind: "StringProperty", args: &[("default", "'*.py;*.zip'"), ("options", "{'HIDDEN'}")] }],
        methods: &[
        MethodDef { name: "_target_path_items", args: &["_self", "context"], decorators: &[],
            calls: &["enumerate"],
            layout: &[],
            checks: &[("context", "Is None")], assignments: &[("default_item", "('DEFAULT', 'Default', '')"), ("paths", "context.preferences.filepaths"), ("script_directories_items", "[(item.name, item.name, '') for index, item in enumerate(paths.script_directories) if item.directory]")],
            returns: &["(default_item,)", "(default_item, None, *script_directories_items) if script_directories_items else (default_item,)"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["bpy.utils.user_resource", "os.path.join", "self.report", "os.path.isdir", "os.makedirs", "traceback.print_exc", "os.path.dirname", "addon_utils.paths", "os.path.samefile", "self.report", "rpt_('Source file is in the add-on search path: {!r}').format", "rpt_", "addon_utils.modules", "zipfile.is_zipfile", "zipfile.ZipFile", "traceback.print_exc", "_zipfile_root_namelist", "self.report", "rpt_", "_module_filesystem_remove", "os.path.join", "os.path.basename", "os.path.exists", "self.report", "rpt_('File already installed to {!r}').format", "rpt_", "file_to_extract.extractall", "traceback.print_exc", "os.path.join", "os.path.basename", "_module_filesystem_remove", "os.path.basename", "os.path.exists", "self.report", "rpt_('File already installed to {!r}').format", "rpt_", "shutil.copyfile", "traceback.print_exc", "addon_utils.modules", "addons_new.discard", "addon_utils.disable", "addon_utils.modules", "addon_utils.module_bl_info", "bpy.utils.refresh_script_paths", "addon_utils.modules", "bpy.ops.preferences.addon_enable", "rpt_('Modules Installed ({:s}) from {!r} into {!r}').format", "rpt_", "', '.join", "sorted", "print", "self.report"],
            layout: &[],
            checks: &[("self.target", "Eq 'DEFAULT'"), ("script_directory.name", "Eq self.target"), ("if", "not path_addons"), ("if", "not os.path.isdir(path_addons)"), ("if", "os.path.samefile(pyfile_dir, addon_path)"), ("if", "zipfile.is_zipfile(pyfile)"), ("'__init__.py'", "In file_to_extract_root"), ("if", "self.overwrite"), ("if", "os.path.exists(path_dest)"), ("if", "self.overwrite"), ("if", "os.path.exists(path_dest)"), ("mod.__name__", "In addons_new"), ("if", "self.enable_on_install"), ("mod.__name__", "In addons_new")], assignments: &[("pyfile", "self.filepath"), ("path_addons", "bpy.utils.user_resource('SCRIPTS', path='addons', create=True)"), ("paths", "context.preferences.filepaths"), ("for script_directory", "paths.script_directories"), ("path_addons", "os.path.join(script_directory.directory, 'addons')"), ("addon_path", "''"), ("pyfile_dir", "os.path.dirname(pyfile)"), ("for addon_path", "addon_utils.paths()"), ("del", "addon_path"), ("del", "pyfile_dir"), ("addons_old", "{mod.__name__ for mod in addon_utils.modules()}"), ("file_to_extract", "zipfile.ZipFile(pyfile, 'r')"), ("file_to_extract_root", "_zipfile_root_namelist(file_to_extract)"), ("for f", "file_to_extract_root"), ("path_dest", "os.path.join(path_addons, os.path.basename(f))"), ("path_dest", "os.path.join(path_addons, os.path.basename(pyfile))"), ("addons_new", "{mod.__name__ for mod in addon_utils.modules()} - addons_old"), ("for new_addon", "addons_new"), ("for mod", "addon_utils.modules(refresh=False)"), ("bl_info", "addon_utils.module_bl_info(mod)"), ("context.preferences.view.show_addons_enabled_only", "False"), ("context.window_manager.addon_filter", "'All'"), ("context.window_manager.addon_search", "bl_info['name']"), ("for mod", "addon_utils.modules(refresh=False)"), ("msg", "rpt_('Modules Installed ({:s}) from {!r} into {!r}').format(', '.join(sorted(addons_new)), pyfile, path_addons)")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if", "for", "if", "break", "if", "if", "try", "for", "if", "if", "try", "if", "if", "for", "if", "try", "if", "if", "try", "for", "for", "if", "break", "if", "for", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.fileselect_add"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_addon_remove", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.addon_remove", bl_label: "Remove Add-on", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Delete the add-on from the file system"), ("bl_idname", "'preferences.addon_remove'"), ("bl_label", "'Remove Add-on'"), ("module", "StringProperty(name='Module', description='Module name of the add-on to remove')")],
        properties: &[PropertyDef { name: "module", kind: "StringProperty", args: &[("name", "'Module'"), ("description", "'Module name of the add-on to remove'")] }],
        methods: &[
        MethodDef { name: "path_from_addon", args: &["module"], decorators: &["staticmethod"],
            calls: &["addon_utils.modules", "os.path.exists", "os.path.splitext", "os.path.basename", "os.path.dirname"],
            layout: &[],
            checks: &[("mod.__name__", "Eq module"), ("if", "os.path.exists(filepath)"), ("os.path.splitext(os.path.basename(filepath))[0]", "Eq '__init__'")], assignments: &[("for mod", "addon_utils.modules()"), ("filepath", "mod.__file__")],
            returns: &["(os.path.dirname(filepath), True)", "(filepath, False)", "(None, False)"], raises: &[], control_flow: &["for", "if", "if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["PREFERENCES_OT_addon_remove.path_from_addon", "self.report", "rpt_('Add-on path {!r} could not be found').format", "rpt_", "addon_utils.disable", "os.path.islink", "shutil.rmtree", "os.remove", "os.path.exists", "addon_utils.stale_pending_stage_paths", "os.path.dirname", "addon_utils.modules_refresh", "context.area.tag_redraw"],
            layout: &[],
            checks: &[("path", "Is None"), ("if", "isdir and (not os.path.islink(path))"), ("if", "os.path.exists(path)")], assignments: &[("(path, isdir)", "PREFERENCES_OT_addon_remove.path_from_addon(self.module)")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if", "if", "try", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["self.layout.label", "iface_('Remove Add-on: {!r}?').format", "iface_", "PREFERENCES_OT_addon_remove.path_from_addon", "self.layout.label", "iface_('Path: {!r}').format", "iface_"],
            layout: &[
                LayoutNode { kind: "label", receiver: "self.layout", target: "", text: "iface_('Remove Add-on: {!r}?').format(self.module)", icon: "", args: "(text=iface_('Remove Add-on: {!r}?').format(self.module), translate=False)" },
                LayoutNode { kind: "label", receiver: "self.layout", target: "", text: "iface_('Path: {!r}').format(path)", icon: "", args: "(text=iface_('Path: {!r}').format(path), translate=False)" },
            ],
            checks: &[], assignments: &[("(path, _isdir)", "PREFERENCES_OT_addon_remove.path_from_addon(self.module)")],
            returns: &[], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.invoke_props_dialog"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["wm.invoke_props_dialog(self, width=600)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_addon_expand", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.addon_expand", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL"],
        attrs: &[("__doc__", "Display information and preferences for this add-on"), ("bl_idname", "'preferences.addon_expand'"), ("bl_label", "''"), ("bl_options", "{'INTERNAL'}"), ("module", "StringProperty(name='Module', description='Module name of the add-on to expand')")],
        properties: &[PropertyDef { name: "module", kind: "StringProperty", args: &[("name", "'Module'"), ("description", "'Module name of the add-on to expand'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["addon_utils.modules", "addon_utils.addons_fake_modules.get", "addon_utils.module_bl_info"],
            layout: &[],
            checks: &[("mod", "IsNot None")], assignments: &[("addon_module_name", "self.module"), ("_modules", "addon_utils.modules(refresh=False)"), ("mod", "addon_utils.addons_fake_modules.get(addon_module_name)"), ("bl_info", "addon_utils.module_bl_info(mod)"), ("bl_info['show_expanded']", "not bl_info['show_expanded']")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_addon_show", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.addon_show", bl_label: "", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["INTERNAL"],
        attrs: &[("__doc__", "Show add-on preferences"), ("bl_idname", "'preferences.addon_show'"), ("bl_label", "''"), ("bl_options", "{'INTERNAL'}"), ("module", "StringProperty(name='Module', description='Module name of the add-on to expand')")],
        properties: &[PropertyDef { name: "module", kind: "StringProperty", args: &[("name", "'Module'"), ("description", "'Module name of the add-on to expand'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["addon_utils.modules", "addon_utils.addons_fake_modules.get", "addon_utils.module_bl_info", "bpy.ops.screen.userpref_show"],
            layout: &[],
            checks: &[("mod", "IsNot None"), ("'PREFERENCES'", "NotIn (area.type for area in context.screen.areas)")], assignments: &[("addon_module_name", "self.module"), ("_modules", "addon_utils.modules(refresh=False)"), ("mod", "addon_utils.addons_fake_modules.get(addon_module_name)"), ("bl_info", "addon_utils.module_bl_info(mod)"), ("bl_info['show_expanded']", "True"), ("context.preferences.active_section", "'ADDONS'"), ("context.preferences.view.show_addons_enabled_only", "False"), ("context.window_manager.addon_filter", "'All'"), ("context.window_manager.addon_search", "bl_info['name']")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_app_template_install", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.app_template_install", bl_label: "Install Template from File...", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Install an application template"), ("bl_idname", "'preferences.app_template_install'"), ("bl_label", "'Install Template from File...'"), ("overwrite", "BoolProperty(name='Overwrite', description='Remove existing template with the same ID', default=True)"), ("filepath", "StringProperty(subtype='FILE_PATH')"), ("filter_folder", "BoolProperty(name='Filter folders', default=True, options={'HIDDEN'})"), ("filter_glob", "StringProperty(default='*.zip', options={'HIDDEN'})")],
        properties: &[PropertyDef { name: "overwrite", kind: "BoolProperty", args: &[("name", "'Overwrite'"), ("description", "'Remove existing template with the same ID'"), ("default", "True")] }, PropertyDef { name: "filepath", kind: "StringProperty", args: &[("subtype", "'FILE_PATH'")] }, PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("name", "'Filter folders'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_glob", kind: "StringProperty", args: &[("default", "'*.zip'"), ("options", "{'HIDDEN'}")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "_context"], decorators: &[],
            calls: &["bpy.utils.user_resource", "os.path.join", "self.report", "os.path.isdir", "os.makedirs", "traceback.print_exc", "set", "os.listdir", "zipfile.is_zipfile", "zipfile.ZipFile", "traceback.print_exc", "_zipfile_root_namelist", "_module_filesystem_remove", "os.path.join", "os.path.basename", "os.path.exists", "self.report", "rpt_('File already installed to {!r}').format", "rpt_", "file_to_extract.extractall", "traceback.print_exc", "self.report", "rpt_('Expected a zip-file {!r}').format", "rpt_", "set", "os.listdir", "bpy.utils.refresh_script_paths", "rpt_('Template Installed ({:s}) from {!r} into {!r}').format", "rpt_", "', '.join", "sorted", "print", "self.report"],
            layout: &[],
            checks: &[("if", "not path_app_templates"), ("if", "not os.path.isdir(path_app_templates)"), ("if", "zipfile.is_zipfile(filepath)"), ("if", "self.overwrite"), ("if", "os.path.exists(path_dest)")], assignments: &[("filepath", "self.filepath"), ("path_app_templates", "bpy.utils.user_resource('SCRIPTS', path=os.path.join('startup', 'bl_app_templates_user'), create=True)"), ("app_templates_old", "set(os.listdir(path_app_templates))"), ("file_to_extract", "zipfile.ZipFile(filepath, 'r')"), ("file_to_extract_root", "_zipfile_root_namelist(file_to_extract)"), ("for f", "file_to_extract_root"), ("path_dest", "os.path.join(path_app_templates, os.path.basename(f))"), ("app_templates_new", "set(os.listdir(path_app_templates)) - app_templates_old"), ("msg", "rpt_('Template Installed ({:s}) from {!r} into {!r}').format(', '.join(sorted(app_templates_new)), filepath, path_app_templates)")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if", "if", "try", "if", "try", "if", "for", "if", "try"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.fileselect_add"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_studiolight_install", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.studiolight_install", bl_label: "Install Light", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Install a user defined light"), ("bl_idname", "'preferences.studiolight_install'"), ("bl_label", "'Install Light'"), ("files", "CollectionProperty(name='File Path', type=OperatorFileListElement)"), ("directory", "StringProperty(subtype='DIR_PATH')"), ("filter_folder", "BoolProperty(name='Filter Folders', default=True, options={'HIDDEN'})"), ("filter_glob", "StringProperty(default='*.png;*.jpg;*.hdr;*.exr', options={'HIDDEN', 'SKIP_SAVE'})"), ("type", "EnumProperty(name='Type', items=(('MATCAP', 'MatCap', 'Install custom MatCaps'), ('WORLD', 'World', 'Install custom HDRIs'), ('STUDIO', 'Studio', 'Install custom Studio Lights')), update=update_type)")],
        properties: &[PropertyDef { name: "files", kind: "CollectionProperty", args: &[("name", "'File Path'"), ("type", "OperatorFileListElement")] }, PropertyDef { name: "directory", kind: "StringProperty", args: &[("subtype", "'DIR_PATH'")] }, PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("name", "'Filter Folders'"), ("default", "True"), ("options", "{'HIDDEN'}")] }, PropertyDef { name: "filter_glob", kind: "StringProperty", args: &[("default", "'*.png;*.jpg;*.hdr;*.exr'"), ("options", "{'HIDDEN', 'SKIP_SAVE'}")] }, PropertyDef { name: "type", kind: "EnumProperty", args: &[("name", "'Type'"), ("items", "(('MATCAP', 'MatCap', 'Install custom MatCaps'), ('WORLD', 'World', 'Install custom HDRIs'), ('STUDIO', 'Studio', 'Install custom Studio Lights'))"), ("update", "update_type")] }],
        methods: &[
        MethodDef { name: "update_type", args: &["self", "context"], decorators: &[],
            calls: &[],
            layout: &[],
            checks: &[("self.type", "Eq 'STUDIO'"), ("filter_glob", "Eq self.filter_glob"), ("if", "space_data is not None and space_data.type == 'FILE_BROWSER'"), ("space_data", "IsNot None"), ("space_data.type", "Eq 'FILE_BROWSER'")], assignments: &[("filter_glob", "'*.sl' if self.type == 'STUDIO' else '*.png;*.jpg;*.hdr;*.exr'"), ("self.filter_glob", "filter_glob"), ("space_data", "context.space_data"), ("space_data.params.filter_glob", "filter_glob")],
            returns: &[""], raises: &[], control_flow: &["if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["os.path.join", "self.type.lower", "bpy.utils.user_resource", "self.report", "os.path.join", "shutil.copy", "rpt_('Unable to copy {!r}: {:s}').format", "rpt_", "str", "print", "self.report", "prefs.studio_lights.load", "os.path.join", "rpt_('StudioLight Installed {!r} into {!r}').format", "rpt_", "', '.join", "print", "self.report"],
            layout: &[],
            checks: &[("if", "not path_studiolights"), ("installed", "Eq 0")], assignments: &[("prefs", "context.preferences"), ("path_studiolights", "os.path.join('studiolights', self.type.lower())"), ("path_studiolights", "bpy.utils.user_resource('DATAFILES', path=path_studiolights, create=True)"), ("installed", "0"), ("for e", "self.files"), ("filepath", "os.path.join(self.directory, e.name)"), ("msg", "rpt_('Unable to copy {!r}: {:s}').format(e.name, str(ex))"), ("installed Add", "1"), ("msg", "rpt_('StudioLight Installed {!r} into {!r}').format(', '.join((e.name for e in self.files)), path_studiolights)")],
            returns: &["{'CANCELLED'}", "{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if", "for", "try", "continue", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.fileselect_add"],
            layout: &[],
            checks: &[("self.type", "Eq 'STUDIO'")], assignments: &[("wm", "context.window_manager"), ("self.filter_glob", "'*.sl'")],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_studiolight_new", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.studiolight_new", bl_label: "Save Custom Studio Light", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Save custom studio light from the studio light editor settings"), ("bl_idname", "'preferences.studiolight_new'"), ("bl_label", "'Save Custom Studio Light'"), ("filename", "StringProperty(name='Name', default='StudioLight', subtype='FILE_NAME')"), ("ask_override", "False")],
        properties: &[PropertyDef { name: "filename", kind: "StringProperty", args: &[("name", "'Name'"), ("default", "'StudioLight'"), ("subtype", "'FILE_NAME'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["bpy.path.ensure_ext", "bpy.utils.user_resource", "os.path.join", "self.report", "os.path.join", "os.path.isfile", "wm.invoke_props_dialog", "bpy.ops.preferences.studiolight_uninstall", "prefs.studio_lights.new", "rpt_('StudioLight Installed {!r} into {!r}').format", "rpt_", "str", "print", "self.report"],
            layout: &[],
            checks: &[("if", "not path_studiolights"), ("if", "os.path.isfile(filepath_final)"), ("if", "not self.ask_override"), ("studio_light.name", "Eq filename")], assignments: &[("prefs", "context.preferences"), ("wm", "context.window_manager"), ("filename", "bpy.path.ensure_ext(self.filename, '.sl')"), ("path_studiolights", "bpy.utils.user_resource('DATAFILES', path=os.path.join('studiolights', 'studio'), create=True)"), ("filepath_final", "os.path.join(path_studiolights, filename)"), ("self.ask_override", "True"), ("for studio_light", "prefs.studio_lights"), ("msg", "rpt_('StudioLight Installed {!r} into {!r}').format(self.filename, str(path_studiolights))")],
            returns: &["{'CANCELLED'}", "wm.invoke_props_dialog(self, width=320)", "{'FINISHED'}"], raises: &[], control_flow: &["if", "if", "if", "for", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "draw", args: &["self", "_context"], decorators: &[],
            calls: &["layout.label", "layout.prop"],
            layout: &[
                LayoutNode { kind: "label", receiver: "layout", target: "", text: "Warning, file already exists. Overwrite existing file?", icon: "", args: "(text='Warning, file already exists. Overwrite existing file?')" },
                LayoutNode { kind: "prop", receiver: "layout", target: "", text: "", icon: "", args: "(self, 'filename')" },
            ],
            checks: &[("if", "self.ask_override")], assignments: &[("layout", "self.layout")],
            returns: &[], raises: &[], control_flow: &["if"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.invoke_props_dialog"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["wm.invoke_props_dialog(self, width=320)"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_studiolight_uninstall", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.studiolight_uninstall", bl_label: "Uninstall Studio Light", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Delete Studio Light"), ("bl_idname", "'preferences.studiolight_uninstall'"), ("bl_label", "'Uninstall Studio Light'"), ("index", "IntProperty()")],
        properties: &[PropertyDef { name: "index", kind: "IntProperty", args: &[] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["os.path.exists", "os.unlink", "prefs.studio_lights.remove"],
            layout: &[],
            checks: &[("studio_light.index", "Eq self.index"), ("if", "filepath and os.path.exists(filepath)")], assignments: &[("prefs", "context.preferences"), ("for studio_light", "prefs.studio_lights"), ("filepath", "studio_light.path")],
            returns: &["{'FINISHED'}", "{'CANCELLED'}"], raises: &[], control_flow: &["for", "if", "if"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_studiolight_copy_settings", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.studiolight_copy_settings", bl_label: "Copy Studio Light Settings", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Copy Studio Light settings to the Studio Light editor"), ("bl_idname", "'preferences.studiolight_copy_settings'"), ("bl_label", "'Copy Studio Light Settings'"), ("index", "IntProperty()")],
        properties: &[PropertyDef { name: "index", kind: "IntProperty", args: &[] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["zip"],
            layout: &[
                LayoutNode { kind: "set:direction", receiver: "sys_light", target: "direction", text: "", icon: "", args: "light.direction" },
            ],
            checks: &[("studio_light.index", "Eq self.index")], assignments: &[("prefs", "context.preferences"), ("system", "prefs.system"), ("for studio_light", "prefs.studio_lights"), ("system.light_ambient", "studio_light.light_ambient"), ("for (sys_light, light)", "zip(system.solid_lights, studio_light.solid_lights)"), ("sys_light.use", "light.use"), ("sys_light.diffuse_color", "light.diffuse_color"), ("sys_light.specular_color", "light.specular_color"), ("sys_light.smooth", "light.smooth"), ("sys_light.direction", "light.direction")],
            returns: &["{'FINISHED'}", "{'CANCELLED'}"], raises: &[], control_flow: &["for", "if", "for"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_script_directory_new", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.script_directory_add", bl_label: "Add Python Script Directory", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'preferences.script_directory_add'"), ("bl_label", "'Add Python Script Directory'"), ("directory", "StringProperty(subtype='DIR_PATH')"), ("filter_folder", "BoolProperty(name='Filter Folders', default=True, options={'HIDDEN'})")],
        properties: &[PropertyDef { name: "directory", kind: "StringProperty", args: &[("subtype", "'DIR_PATH'")] }, PropertyDef { name: "filter_folder", kind: "BoolProperty", args: &[("name", "'Filter Folders'"), ("default", "True"), ("options", "{'HIDDEN'}")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["script_directories.new", "os.path.basename", "self.directory.rstrip"],
            layout: &[],
            checks: &[("assert", "context.preferences.is_dirty is True"), ("context.preferences.is_dirty", "Is True")], assignments: &[("script_directories", "context.preferences.filepaths.script_directories"), ("new_dir", "script_directories.new()"), ("new_dir.directory", "self.directory"), ("new_dir.name", "os.path.basename(self.directory.rstrip(os.sep))")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "invoke", args: &["self", "context", "_event"], decorators: &[],
            calls: &["wm.fileselect_add"],
            layout: &[],
            checks: &[], assignments: &[("wm", "context.window_manager")],
            returns: &["{'RUNNING_MODAL'}"], raises: &[], control_flow: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "PREFERENCES_OT_script_directory_remove", bases: &["Operator"], decorators: &[],
        keywords: &[],
        bl_idname: "preferences.script_directory_remove", bl_label: "Remove Python Script Directory", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("bl_idname", "'preferences.script_directory_remove'"), ("bl_label", "'Remove Python Script Directory'"), ("index", "IntProperty(name='Index', description='Index of the script directory to remove')")],
        properties: &[PropertyDef { name: "index", kind: "IntProperty", args: &[("name", "'Index'"), ("description", "'Index of the script directory to remove'")] }],
        methods: &[
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            calls: &["enumerate", "script_directories.remove"],
            layout: &[],
            checks: &[("search_index", "Eq self.index"), ("assert", "context.preferences.is_dirty is True"), ("context.preferences.is_dirty", "Is True")], assignments: &[("script_directories", "context.preferences.filepaths.script_directories"), ("for (search_index, script_directory)", "enumerate(script_directories)")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &["for", "if", "break"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "_zipfile_root_namelist", args: &["file_to_extract"], decorators: &[],
        calls: &["file_to_extract.namelist", "os.path.normpath", "root_paths.append"],
        layout: &[],
        checks: &[("os.sep", "NotIn f")], assignments: &[("root_paths", "[]"), ("for f", "file_to_extract.namelist()"), ("f", "os.path.normpath(f)")],
        returns: &["root_paths"], raises: &[], control_flow: &["for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_module_filesystem_remove", args: &["path_base", "filenames"], decorators: &[],
        calls: &["(filename_only := os.path.splitext(filename)[0]).isidentifier", "os.path.splitext", "os.listdir", "os.path.splitext", "os.path.join", "os.path.isdir", "os.path.islink", "shutil.rmtree", "os.remove", "os.path.exists", "paths_stale.append", "addon_utils.stale_pending_stage_paths"],
        layout: &[],
        checks: &[("f_base", "In module_names"), ("if", "os.path.isdir(f_full) and (not os.path.islink(f_full))"), ("if", "os.path.exists(f_full)"), ("if", "paths_stale")], assignments: &[("module_names", "{filename_only for filename in filenames if (filename_only := os.path.splitext(filename)[0]).isidentifier()}"), ("filename_only", "os.path.splitext(filename)[0]"), ("paths_stale", "[]"), ("for f", "os.listdir(path_base)"), ("f_base", "os.path.splitext(f)[0]"), ("f_full", "os.path.join(path_base, f)")],
        returns: &[], raises: &[], control_flow: &["for", "if", "if", "try", "if", "if"],
        nested_functions: &[],
        nested_methods: &[] },
    MethodDef { name: "_wm_wait_cursor", args: &["value"], decorators: &[],
        calls: &["window.cursor_modal_set", "window.cursor_modal_restore"],
        layout: &[],
        checks: &[("if", "value")], assignments: &[("for wm", "bpy.data.window_managers"), ("for window", "wm.windows")],
        returns: &[], raises: &[], control_flow: &["for", "for", "if"],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["PREFERENCES_OT_addon_disable", "PREFERENCES_OT_addon_enable", "PREFERENCES_OT_addon_expand", "PREFERENCES_OT_addon_install", "PREFERENCES_OT_addon_refresh", "PREFERENCES_OT_addon_remove", "PREFERENCES_OT_addon_show", "PREFERENCES_OT_app_template_install", "PREFERENCES_OT_copy_prev", "PREFERENCES_OT_keyconfig_activate", "PREFERENCES_OT_keyconfig_export", "PREFERENCES_OT_keyconfig_import", "PREFERENCES_OT_keyconfig_remove", "PREFERENCES_OT_keyconfig_test", "PREFERENCES_OT_keyitem_add", "PREFERENCES_OT_keyitem_remove", "PREFERENCES_OT_keyitem_restore", "PREFERENCES_OT_keymap_restore", "PREFERENCES_OT_theme_install", "PREFERENCES_OT_studiolight_install", "PREFERENCES_OT_studiolight_new", "PREFERENCES_OT_studiolight_uninstall", "PREFERENCES_OT_studiolight_copy_settings", "PREFERENCES_OT_script_directory_new", "PREFERENCES_OT_script_directory_remove"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(PREFERENCES_OT_addon_disable, PREFERENCES_OT_addon_enable, PREFERENCES_OT_addon_expand, PREFERENCES_OT_addon_install, PREFERENCES_OT_addon_refresh, PREFERENCES_OT_addon_remove, PREFERENCES_OT_addon_show, PREFERENCES_OT_app_template_install, PREFERENCES_OT_copy_prev, PREFERENCES_OT_keyconfig_activate, PREFERENCES_OT_keyconfig_export, PREFERENCES_OT_keyconfig_import, PREFERENCES_OT_keyconfig_remove, PREFERENCES_OT_keyconfig_test, PREFERENCES_OT_keyitem_add, PREFERENCES_OT_keyitem_remove, PREFERENCES_OT_keyitem_restore, PREFERENCES_OT_keymap_restore, PREFERENCES_OT_theme_install, PREFERENCES_OT_studiolight_install, PREFERENCES_OT_studiolight_new, PREFERENCES_OT_studiolight_uninstall, PREFERENCES_OT_studiolight_copy_settings, PREFERENCES_OT_script_directory_new, PREFERENCES_OT_script_directory_remove)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator, OperatorFileListElement"), ("import", "from bpy.props import BoolProperty, EnumProperty, IntProperty, StringProperty, CollectionProperty"), ("import", "from bpy.app.translations import pgettext_iface as iface_, pgettext_tip as rpt_"), ("function", "_zipfile_root_namelist"), ("function", "_module_filesystem_remove"), ("function", "_wm_wait_cursor"), ("class", "PREFERENCES_OT_keyconfig_activate"), ("class", "PREFERENCES_OT_copy_prev"), ("class", "PREFERENCES_OT_keyconfig_test"), ("class", "PREFERENCES_OT_keyconfig_import"), ("class", "PREFERENCES_OT_keyconfig_export"), ("class", "PREFERENCES_OT_keymap_restore"), ("class", "PREFERENCES_OT_keyitem_restore"), ("class", "PREFERENCES_OT_keyitem_add"), ("class", "PREFERENCES_OT_keyitem_remove"), ("class", "PREFERENCES_OT_keyconfig_remove"), ("class", "PREFERENCES_OT_addon_enable"), ("class", "PREFERENCES_OT_addon_disable"), ("class", "PREFERENCES_OT_theme_install"), ("class", "PREFERENCES_OT_addon_refresh"), ("class", "PREFERENCES_OT_addon_install"), ("class", "PREFERENCES_OT_addon_remove"), ("class", "PREFERENCES_OT_addon_expand"), ("class", "PREFERENCES_OT_addon_show"), ("class", "PREFERENCES_OT_app_template_install"), ("class", "PREFERENCES_OT_studiolight_install"), ("class", "PREFERENCES_OT_studiolight_new"), ("class", "PREFERENCES_OT_studiolight_uninstall"), ("class", "PREFERENCES_OT_studiolight_copy_settings"), ("class", "PREFERENCES_OT_script_directory_new"), ("class", "PREFERENCES_OT_script_directory_remove"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 25); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 3); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PREFERENCES_OT_keyconfig_activate"); assert!(class_by_name("PREFERENCES_OT_keyconfig_activate").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "PREFERENCES_OT_script_directory_remove"); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 5); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 45); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 25); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/userpref.py"); assert_eq!(ORIGINAL_LINES, 1351); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
