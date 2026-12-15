//! Rust data-model equivalent of upstream Blender script `scripts/startup/bl_operators/screen_play_rendered_anim.py`.
//! Registration records, property declarations, draw layout trees (in
//! source order, with full call arguments), poll comparisons and call
//! sequences are preserved as data over local stand-in types; no Blender
//! host is required.

pub const ORIGINAL_PATH: &str = "scripts/startup/bl_operators/screen_play_rendered_anim.py";
pub const ORIGINAL_LINES: u32 = 291;
pub const STATUS: &str = "written-partial: bpy runtime/host objects, RNA registration and operator execution not modelled; registration/property/layout/call/check/assignment tables extracted in full as data over stand-ins";
pub const MODULE_DOC: &str = "";
pub const IMPORTS: &[&str] = &["bpy", "bpy.types: Operator", "bpy.app.translations: pgettext_rpt as rpt_", "guess_player_path: sys", "guess_player_path: os", "guess_player_path: winreg", "PlayRenderedAnim.execute: os", "PlayRenderedAnim.execute: subprocess", "PlayRenderedAnim.execute: shlex: quote", "PlayRenderedAnim.execute: gpu"];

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
        name: "PlayRenderedAnim", bases: &["Operator"], decorators: &[],
        keywords: &[],
        doc: "Play back rendered frames/movies using an external player",
        bl_idname: "render.play_rendered_anim", bl_label: "Play Rendered Animation", bl_description: "",
        bl_space_type: "", bl_region_type: "",
        bl_context: "", bl_category: "",
        bl_parent_id: "", bl_options: &["REGISTER"],
        attrs: &[("__doc__", "Play back rendered frames/movies using an external player"), ("bl_idname", "'render.play_rendered_anim'"), ("bl_label", "'Play Rendered Animation'"), ("bl_options", "{'REGISTER'}")],
        properties: &[],
        methods: &[
        MethodDef { name: "_frame_path_with_number_char", args: &["rd", "ch", "**kwargs"], decorators: &["staticmethod"],
            doc: "", return_annotation: "",
            calls: &["rd.frame_path(frame=0, **kwargs)", "rd.frame_path(frame=-1, **kwargs)", "len(file_b)", "len(file_a)", "range(len(file_a))", "len(file_a)", "range(-1, -(len(file_a) + 1), -1)", "len(file_a)", "len(file_a)"],
            layout: &[],
            checks: &[("assert", "len(file_b) == len(file_a) + 1"), ("if", "file_a[number_beg] != file_b[number_beg]"), ("if", "file_a[number_end] != file_b[number_end]")], assignments: &[("file_a", "rd.frame_path(frame=0, **kwargs)"), ("file_b", "rd.frame_path(frame=-1, **kwargs)"), ("for number_beg", "range(len(file_a))"), ("for number_end", "range(-1, -(len(file_a) + 1), -1)"), ("number_end +=", "len(file_a) + 1")],
            returns: &["file_a[:number_beg] + ch * (number_end - number_beg) + file_a[number_end:]"], raises: &[], control_flow: &["for number_beg in range(len(file_a))", "if file_a[number_beg] != file_b[number_beg]", "break", "for number_end in range(-1, -(len(file_a) + 1), -1)", "if file_a[number_end] != file_b[number_end]", "break"],
            other_statements: &["assert len(file_b) == len(file_a) + 1"],
            nested_functions: &[],
            nested_methods: &[] },
        MethodDef { name: "execute", args: &["self", "context"], decorators: &[],
            doc: "", return_annotation: "",
            calls: &["guess_player_path(preset)", "PlayRenderedAnim._frame_path_with_number_char(rd, '#', view=view_suffix)", "bpy.path.abspath(file)", "rd.frame_path(frame=scene.frame_start, preview=scene.use_preview_range, view=view_suffix)", "bpy.path.abspath(file)", "os.path.exists(file)", "rpt_('File {!r} not found').format(file)", "rpt_('File {!r} not found')", "self.report({'WARNING'}, err_msg)", "rd.frame_path(frame=scene.frame_start, preview=False, view=view_suffix)", "bpy.path.abspath(file)", "rpt_('File {!r} not found').format(file)", "rpt_('File {!r} not found')", "os.path.exists(file)", "self.report({'WARNING'}, err_msg)", "gpu.platform.backend_type_get()", "cmd.extend(['--gpu-backend', gpu_backend.lower()])", "gpu_backend.lower()", "str(rd.fps)", "str(rd.fps_base)", "str(frame_start)", "str(frame_end)", "str(scene.frame_step)", "str(prefs.system.memory_cache_limit)", "cmd.extend(opts)", "str(fps_final)", "str(frame_start)", "str(frame_end)", "str(scene.frame_current)", "str(fps_final)", "str(fps_final)", "str(frame_start)", "str(frame_end)", "str(scene.frame_current)", "cmd.extend(opts)", "'{:d}-{:d}'.format(scene.frame_start, scene.frame_end)", "cmd.extend(opts)", "str(rd.fps)", "file.replace('#', '', file.count('#') - 1)", "file.count('#')", "'{:d}-{:d}'.format(frame_start, frame_end)", "opts.append(file)", "cmd.extend(opts)", "opts.append(file)", "file.replace('#', '?')", "'fps={:.4f}'.format(fps_final)", "cmd.extend(opts)", "cmd.append(file)", "print('Executing command:\\n ', ' '.join((quote(c) for c in cmd)))", "' '.join((quote(c) for c in cmd))", "quote(c)", "os.environ.copy()", "env_copy.pop('OCIO', None)", "subprocess.Popen(cmd, env=env_copy)", "rpt_(\"Couldn't run external animation player with command {!r}\\n{:s}\").format(cmd, str(ex))", "rpt_(\"Couldn't run external animation player with command {!r}\\n{:s}\")", "str(ex)", "self.report({'ERROR'}, err_msg)"],
            layout: &[],
            checks: &[("if", "rd.use_multiview and views_format == 'INDIVIDUAL'"), ("if", "preset == 'CUSTOM'"), ("if", "is_movie is False and preset in {'FRAMECYCLER', 'RV', 'MPLAYER'}"), ("if", "not os.path.exists(file)"), ("if", "scene.use_preview_range and (not path_valid)"), ("if", "not os.path.exists(file)"), ("if", "scene.use_preview_range"), ("if", "preset == 'INTERNAL'"), ("if", "gpu_backend not in {'NONE', 'UNKNOWN'}"), ("if", "preset == 'DJV'"), ("if", "found_version >= (3, 4, 0)"), ("if", "found_version >= (3, 0, 0)"), ("if", "preset == 'FRAMECYCLER'"), ("if", "preset == 'RV'"), ("if", "scene.use_preview_range"), ("if", "preset == 'MPLAYER'"), ("if", "is_movie"), ("if", "remove_OCIO_env")], assignments: &[("for c", "cmd"), ("scene", "context.scene"), ("rd", "scene.render"), ("prefs", "context.preferences"), ("fps_final", "rd.fps / rd.fps_base"), ("preset", "prefs.filepaths.animation_player_preset"), ("is_movie", "rd.is_movie_format"), ("views_format", "rd.image_settings.views_format"), ("view_suffix", "rd.views.active.file_suffix"), ("view_suffix", "''"), ("found_version", "(0, 0, 0)"), ("player_path", "prefs.filepaths.animation_player"), ("(player_path, found_version)", "guess_player_path(preset)"), ("file", "PlayRenderedAnim._frame_path_with_number_char(rd, '#', view=view_suffix)"), ("file", "bpy.path.abspath(file)"), ("path_valid", "True"), ("file", "rd.frame_path(frame=scene.frame_start, preview=scene.use_preview_range, view=view_suffix)"), ("file", "bpy.path.abspath(file)"), ("err_msg", "rpt_('File {!r} not found').format(file)"), ("path_valid", "False"), ("file", "rd.frame_path(frame=scene.frame_start, preview=False, view=view_suffix)"), ("file", "bpy.path.abspath(file)"), ("err_msg", "rpt_('File {!r} not found').format(file)"), ("remove_OCIO_env", "False"), ("cmd", "[player_path]"), ("frame_start", "scene.frame_preview_start"), ("frame_end", "scene.frame_preview_end"), ("frame_start", "scene.frame_start"), ("frame_end", "scene.frame_end"), ("gpu_backend", "gpu.platform.backend_type_get()"), ("opts", "['-a', '-f', str(rd.fps), str(rd.fps_base), '-s', str(frame_start), '-e', str(frame_end), '-j', str(scene.frame_step), '-c', str(prefs.system.memory_cache_limit), file]"), ("opts", "[file, '-speed', str(fps_final), '-in', str(frame_start), '-out', str(frame_end), '-seek', str(scene.frame_current), '-timeUnits', 'Frames']"), ("opts", "[file, '-speed', str(fps_final)]"), ("remove_OCIO_env", "True"), ("opts", "[file, '-speed', str(fps_final), '-in_out', str(frame_start), str(frame_end), '-frame', str(scene.frame_current), '-time_units', 'Frames']"), ("opts", "[file, '{:d}-{:d}'.format(scene.frame_start, scene.frame_end)]"), ("opts", "['-fps', str(rd.fps), '-play']"), ("opts +=", "[file.replace('#', '', file.count('#') - 1), '{:d}-{:d}'.format(frame_start, frame_end)]"), ("opts", "[]"), ("opts +=", "['mf://' + file.replace('#', '?'), '-mf', 'fps={:.4f}'.format(fps_final)]"), ("opts +=", "['-loop', '0', '-really-quiet', '-fs']"), ("env_copy", "os.environ.copy()"), ("ex", "except Exception"), ("err_msg", "rpt_(\"Couldn't run external animation player with command {!r}\\n{:s}\").format(cmd, str(ex))")],
            returns: &["{'CANCELLED'}", "{'FINISHED'}"], raises: &[], control_flow: &["if rd.use_multiview and views_format == 'INDIVIDUAL'", "if preset == 'CUSTOM'", "if is_movie is False and preset in {'FRAMECYCLER', 'RV', 'MPLAYER'}", "if not os.path.exists(file)", "if scene.use_preview_range and (not path_valid)", "if not os.path.exists(file)", "if scene.use_preview_range", "if preset == 'INTERNAL'", "if gpu_backend not in {'NONE', 'UNKNOWN'}", "if preset == 'DJV'", "if found_version >= (3, 4, 0)", "if found_version >= (3, 0, 0)", "if preset == 'FRAMECYCLER'", "if preset == 'RV'", "if scene.use_preview_range", "if preset == 'MPLAYER'", "if is_movie", "try", "if remove_OCIO_env", "except Exception as ex"],
            other_statements: &["import os", "import subprocess", "from shlex import quote", "import gpu", "del gpu, gpu_backend"],
            nested_functions: &[],
            nested_methods: &[] },
        ],
    },
];

pub const FUNCTIONS: &[MethodDef] = &[
    MethodDef { name: "guess_player_path", args: &["preset"], decorators: &[],
        doc: "", return_annotation: "",
        calls: &["os.path.exists(djv3_path)", "os.path.exists(djv2_path)", "winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_base, 0, winreg.KEY_READ)", "winreg.EnumKey(base_key, index)", "extract_version(subkey_name)", "winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_path, 0, winreg.KEY_READ)", "winreg.QueryValue(regkey, None)", "winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_path, 0, winreg.KEY_READ)", "winreg.QueryValue(regkey, None)", "reg_value.strip()", "reg_value.find(binary)", "len(binary)"],
        layout: &[],
        checks: &[("if", "preset == 'INTERNAL'"), ("if", "preset == 'DJV'"), ("if", "sys.platform == 'linux'"), ("if", "sys.platform == 'darwin'"), ("if", "os.path.exists(djv3_path)"), ("if", "os.path.exists(djv2_path)"), ("if", "sys.platform == 'win32'"), ("while", "True"), ("if", "(version := extract_version(subkey_name)) is not None"), ("if", "best_version is None or version > best_version"), ("if", "best_subkey is not None"), ("if", "not reg_value"), ("if", "reg_value"), ("if", "found_version > (2, 0, 0)"), ("if", "index > 0"), ("if", "preset == 'FRAMECYCLER'"), ("if", "preset == 'RV'"), ("if", "preset == 'MPLAYER'")], assignments: &[("found_version", "(0, 0, 0)"), ("player_path", "'djv'"), ("found_version", "(3, 4, 0)"), ("djv3_path", "'/Applications/DJV.app/Contents/MacOS/DJV'"), ("djv2_path", "'/Applications/DJV2.app/Contents/Resources/bin/djv'"), ("player_path", "djv3_path"), ("found_version", "(3, 4, 0)"), ("player_path", "djv2_path"), ("found_version", "(2, 0, 0)"), ("reg_value", "None"), ("reg_base", "'SOFTWARE\\\\WOW6432Node\\\\Grizzly Peak 3D'"), ("base_key", "winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_base, 0, winreg.KEY_READ)"), ("best_version", "None"), ("best_subkey", "None"), ("index", "0"), ("subkey_name", "winreg.EnumKey(base_key, index)"), ("index +=", "1"), ("version", "extract_version(subkey_name)"), ("best_subkey", "subkey_name"), ("best_version", "version"), ("found_version", "version"), ("reg_path", "reg_base + '\\\\' + best_subkey"), ("regkey", "winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_path, 0, winreg.KEY_READ)"), ("reg_value", "winreg.QueryValue(regkey, None)"), ("reg_path", "'SOFTWARE\\\\Classes\\\\djv\\\\shell\\\\open\\\\command'"), ("regkey", "winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_path, 0, winreg.KEY_READ)"), ("reg_value", "winreg.QueryValue(regkey, None)"), ("found_version", "(2, 0, 0)"), ("player_path", "reg_value.strip() + '\\\\bin\\\\djv.exe'"), ("binary", "'djv.exe'"), ("index", "reg_value.find(binary)"), ("player_path", "reg_value[:index + len(binary)]"), ("player_path", "'framecycler'"), ("player_path", "'rv'"), ("player_path", "'mplayer'"), ("player_path", "''")],
        returns: &["(bpy.app.binary_path, found_version)", "(player_path, found_version)"], raises: &[], control_flow: &["if preset == 'INTERNAL'", "if preset == 'DJV'", "if sys.platform == 'linux'", "if sys.platform == 'darwin'", "if os.path.exists(djv3_path)", "if os.path.exists(djv2_path)", "if sys.platform == 'win32'", "try", "with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_base, 0, winreg.KEY_READ) as base_key", "while True", "try", "except OSError", "break", "if (version := extract_version(subkey_name)) is not None", "if best_version is None or version > best_version", "if best_subkey is not None", "with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_path, 0, winreg.KEY_READ) as regkey", "except OSError", "pass", "if not reg_value", "try", "with winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, reg_path, 0, winreg.KEY_READ) as regkey", "except OSError", "pass", "if reg_value", "if found_version > (2, 0, 0)", "if index > 0", "if preset == 'FRAMECYCLER'", "if preset == 'RV'", "if preset == 'MPLAYER'"],
        other_statements: &["import sys", "import os", "import winreg"],
        nested_functions: &["extract_version"],
        nested_methods: &[
            MethodDef { name: "extract_version", args: &["key_name"], decorators: &[],
                doc: "Given a key_name like \"key name 3.3.4\" extract version as (3, 3, 4)", return_annotation: "",
                calls: &["key_name.rsplit(' ', 1)", "len(parts)", "tuple((int(x) for x in parts[1].split('.')))", "int(x)", "parts[1].split('.')"],
                layout: &[],
                checks: &[("if", "len(parts) == 2")], assignments: &[("for x", "parts[1].split('.')"), ("version", "None"), ("parts", "key_name.rsplit(' ', 1)"), ("version", "tuple((int(x) for x in parts[1].split('.')))")],
                returns: &["version"], raises: &[], control_flow: &["if len(parts) == 2", "try", "except ValueError", "pass"],
                other_statements: &[],
                nested_functions: &[],
                nested_methods: &[] },
        ] },
];
pub const REGISTERED_CLASSES: &[&str] = &["PlayRenderedAnim"];
pub const MENU_HOOKS: &[(&str, &str)] = &[];
pub const CONSTANTS: &[(&str, &str)] = &[("classes", "(PlayRenderedAnim,)")];
pub const SCRIPT_CALLS: &[&str] = &[];
pub const TOP_LEVEL: &[(&str, &str)] = &[("import", "import bpy"), ("import", "from bpy.types import Operator"), ("import", "from bpy.app.translations import pgettext_rpt as rpt_"), ("function", "guess_player_path"), ("class", "PlayRenderedAnim"), ("assign", "classes")];

#[cfg(test)]
mod tests {
    use super::*;

    #[test] fn class_count() { assert_eq!(CLASSES.len(), 1); }
    #[test] fn function_count() { assert_eq!(FUNCTIONS.len(), 1); }
    #[test] fn first_class() { assert_eq!(CLASSES[0].name, "PlayRenderedAnim"); assert!(class_by_name("PlayRenderedAnim").is_some()); }
    #[test] fn last_class() { assert_eq!(CLASSES[CLASSES.len() - 1].name, "PlayRenderedAnim"); }
    #[test] fn idname_lookup() { assert_eq!(class_by_idname("render.play_rendered_anim").map(|c| c.name), Some("PlayRenderedAnim")); assert_eq!(operator_idnames().len(), 1); }
    #[test] fn layout_count() { assert_eq!(layout_node_count(), 0); }
    #[test] fn property_count_matches() { assert_eq!(property_count(), 0); }
    #[test] fn method_count_matches() { assert_eq!(method_count(), 3); }
    #[test] fn registered_count() { assert_eq!(REGISTERED_CLASSES.len(), 1); }
    #[test] fn constants_count() { assert_eq!(CONSTANTS.len(), 1); }
    #[test] fn layout_ops_have_targets() { for t in layout_operator_targets() { assert!(!t.is_empty()); } }
    #[test] fn original_identity() { assert_eq!(ORIGINAL_PATH, "scripts/startup/bl_operators/screen_play_rendered_anim.py"); assert_eq!(ORIGINAL_LINES, 291); }
    #[test] fn status_written() { assert!(STATUS.starts_with("written")); }
}
