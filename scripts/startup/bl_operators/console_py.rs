//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/console.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/console.py";
pub const ORIGINAL_LINES: u32 = 156;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["__future__: annotations", "bpy", "bpy.types: Operator", "bpy.props: BoolProperty, StringProperty", "bpy.app.translations: contexts as i18n_contexts"];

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
        name: "ConsoleExec", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Execute the current console line as a Python expression",
        bl_idname: "console.execute", bl_label: "Console Execute", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["UNDO_GROUPED"],
        attrs: &[("__doc__", "Execute the current console line as a Python expression"), ("bl_idname", "'console.execute'"), ("bl_label", "'Console Execute'"), ("bl_options", "{'UNDO_GROUPED'}"), ("interactive: BoolProperty(options={'SKIP_SAVE'})", "")],
        properties: &[
            PropertyDef { name: "interactive", kind: "BoolProperty", args: &[("options", "{'SKIP_SAVE'}")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.area and context.area.type == 'CONSOLE'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["_lang_module_get(sc)", "getattr(module, 'execute', None)", "execute(context, self.interactive)", "print('Error: bpy.ops.console.execute_{:s} - not found'.format(sc.language))", "'Error: bpy.ops.console.execute_{:s} - not found'.format(sc.language)"],
            layout: &[],
            checks: &[("if", "execute is not None")], assignments: &[("sc", "context.space_data"), ("module", "_lang_module_get(sc)"), ("execute", "getattr(module, 'execute', None)")],
            returns: &["execute(context, self.interactive)", "{'FINISHED'}"], raises: &[], control_flow: &["if execute is not None"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ConsoleAutocomplete", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Evaluate the namespace up until the cursor and give a list of options or complete the name if there is only one",
        bl_idname: "console.autocomplete", bl_label: "Console Autocomplete", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Evaluate the namespace up until the cursor and give a list of options or complete the name if there is only one"), ("bl_idname", "'console.autocomplete'"), ("bl_label", "'Console Autocomplete'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.area and context.area.type == 'CONSOLE'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["_lang_module_get(sc)", "getattr(module, 'autocomplete', None)", "autocomplete(context)", "print('Error: bpy.ops.console.autocomplete_{:s} - not found'.format(sc.language))", "'Error: bpy.ops.console.autocomplete_{:s} - not found'.format(sc.language)"],
            layout: &[],
            checks: &[("if", "autocomplete")], assignments: &[("sc", "context.space_data"), ("module", "_lang_module_get(sc)"), ("autocomplete", "getattr(module, 'autocomplete', None)")],
            returns: &["autocomplete(context)", "{'FINISHED'}"], raises: &[], control_flow: &["if autocomplete"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ConsoleCopyAsScript", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Copy the console contents for use in a script",
        bl_idname: "console.copy_as_script", bl_label: "Copy to Clipboard (as Script)", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Copy the console contents for use in a script"), ("bl_idname", "'console.copy_as_script'"), ("bl_label", "'Copy to Clipboard (as Script)'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.area and context.area.type == 'CONSOLE'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["_lang_module_get(sc)", "getattr(module, 'copy_as_script', None)", "copy_as_script(context)", "print('Error: copy_as_script - not found for {!r}'.format(sc.language))", "'Error: copy_as_script - not found for {!r}'.format(sc.language)"],
            layout: &[],
            checks: &[("if", "copy_as_script")], assignments: &[("sc", "context.space_data"), ("module", "_lang_module_get(sc)"), ("copy_as_script", "getattr(module, 'copy_as_script', None)")],
            returns: &["copy_as_script(context)", "{'FINISHED'}"], raises: &[], control_flow: &["if copy_as_script"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ConsoleBanner", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Print a message when the terminal initializes",
        bl_idname: "console.banner", bl_label: "Console Banner", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Print a message when the terminal initializes"), ("bl_idname", "'console.banner'"), ("bl_label", "'Console Banner'")],
        properties: &[],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.area and context.area.type == 'CONSOLE'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["_lang_module_get(sc)", "getattr(module, 'banner', None)", "banner(context)", "print('Error: bpy.ops.console.banner_{:s} - not found'.format(sc.language))", "'Error: bpy.ops.console.banner_{:s} - not found'.format(sc.language)"],
            layout: &[],
            checks: &[("if", "not sc.language"), ("if", "banner")], assignments: &[("sc", "context.space_data"), ("sc.language", "'python'"), ("module", "_lang_module_get(sc)"), ("banner", "getattr(module, 'banner', None)")],
            returns: &["banner(context)", "{'FINISHED'}"], raises: &[], control_flow: &["if not sc.language", "if banner"],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
    ClassDef {
        name: "ConsoleLanguage", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Set the current language for this console",
        bl_idname: "console.language", bl_label: "Console Language", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &[],
        attrs: &[("__doc__", "Set the current language for this console"), ("bl_idname", "'console.language'"), ("bl_label", "'Console Language'"), ("language: StringProperty(name='Language', translation_context=i18n_contexts.editor_python_console, maxlen=32)", "")],
        properties: &[
            PropertyDef { name: "language", kind: "StringProperty", args: &[("name", "'Language'"), ("translation_context", "i18n_contexts.editor_python_console"), ("maxlen", "32")] },
        ],
        methods: &[
        MethodDef { name: "poll", args: &["cls", "context"], decorators: &["classmethod"],
            doc: "", return_annotation: "",
            calls: &[],
            layout: &[],
            checks: &[], assignments: &[],
            returns: &["context.area and context.area.type == 'CONSOLE'"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["bpy.ops.console.banner()", "bpy.ops.console.history_append(text='', current_character=0, remove_duplicates=True)"],
            layout: &[],
            checks: &[], assignments: &[("sc", "context.space_data"), ("sc.language", "self.language")],
            returns: &["{'FINISHED'}"], raises: &[], control_flow: &[],
            other_statements: &[],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "_lang_module_get", args: &["sc"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["__import__('_console_' + sc.language, level=0)"],
        layout: &[],
        checks: &[], assignments: &[],
        returns: &["__import__('_console_' + sc.language, level=0)"], raises: &[], control_flow: &[],
        other_statements: &[],
        nested_functions: &[],
        nested_methods: &[] },
];
pub const REGISTERED_CLASSES: &[&str] = &["ConsoleAutocomplete", "ConsoleBanner", "ConsoleCopyAsScript", "ConsoleExec", "ConsoleLanguage"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(ConsoleAutocomplete, ConsoleBanner, ConsoleCopyAsScript, ConsoleExec, ConsoleLanguage)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "from __future__ import annotations"), ("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.props import BoolProperty, StringProperty"), ("import", "from bpy.app.translations import contexts as i18n_contexts"), ("function", "_lang_module_get"), ("class", "ConsoleExec"), ("class", "ConsoleAutocomplete"), ("class", "ConsoleCopyAsScript"), ("class", "ConsoleBanner"), ("class", "ConsoleLanguage"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 5); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "ConsoleExec"); assert!(class_by_name("ConsoleExec").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "ConsoleLanguage"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("console.execute").map(|c| c.name), Some("ConsoleExec")); assert_eq!(operator_idnames().len(), 5); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 2); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 11); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 5); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/console.py"); assert_eq!(ORIGINAL_LINES, 156); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
