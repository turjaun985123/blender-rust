//! Conversion of upstream Blender file `source/blender/python/intern/bpy.cc` (commit 7d892b4e).
//! Python bridge logic over stand-in RNA/DNA records; the CPython C-API
//! runtime itself is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy.cc";
pub const ORIGINAL_LINES: u32 = 863;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/module/type creation, GIL, refcounting); BKE appdir/bpath engines, BLI string flip/escape, RNA enum/context tables, WM capabilities";

pub const MODULE_NAME: &str = "_bpy";
pub const METHODS: &[&str] = &[
    "script_paths", "blend_paths", "flip_name", "user_resource", "system_resource",
    "resource_path", "escape_identifier", "unescape_identifier", "context_members",
    "rna_enum_items_static", "_driver_secure_code_test", "_ghost_backend", "_wm_capabilities",
];
/// Submodules/attrs attached by `BPy_init_modules`, in order.
pub const INIT_ATTRS: &[&str] = &[
    "types", "data", "props", "ops", "app", "_utils_units", "_utils_previews",
    "msgbus", "context",
];
pub const TYPE_ATTRS: &[&str] = &["GeometrySet", "InlineShaderNodes", "BlendDataPathMeta"];
pub const CONTEXT_MEMBER_GROUPS: &[&str] = &[
    "buttons", "clip", "file", "image", "node", "screen", "sequencer", "text", "view3d",
];
pub const WM_CAPABILITY_KEYS: &[&str] = &["TRACKPAD_PHYSICAL_DIRECTION", "KEYBOARD_HYPER_KEY"];
pub const WM_CAPABILITIES_CACHE_ATTR: &str = "_wm_capabilities_";
/// `script_paths`: (system, user), empty string when not found.
pub fn script_paths(system: Option<String>, user: Option<String>) -> (String, String) {
    (system.unwrap_or_default(), user.unwrap_or_default())
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BlendPathsOptions { pub absolute: bool, pub packed: bool, pub local: bool }
pub const BLEND_PATHS_KEYWORDS: &[&str] = &["absolute", "packed", "local"];
/// Flag bits mirror BKE_BPATH_FOREACH_PATH_* selection (stand-in values).
pub const BPATH_ABSOLUTE: u32 = 1;
pub const BPATH_SKIP_PACKED: u32 = 2;
pub const BPATH_SKIP_LINKED: u32 = 4;
pub fn blend_paths_flag(o: BlendPathsOptions) -> u32 {
    let mut flag = 0;
    if o.absolute { flag |= BPATH_ABSOLUTE; }
    if !o.packed { flag |= BPATH_SKIP_PACKED; }
    if o.local { flag |= BPATH_SKIP_LINKED; }
    flag
}
/// `flip_name` core (BLI_string_flip_side_name shape): flip the first
/// left/right token; optionally strip a trailing `.###` digit suffix.
pub fn flip_name(name: &str, strip_digits: bool) -> String {
    let mut base = name.to_string();
    if strip_digits {
        if let Some(dot) = base.rfind('.') {
            if base[dot + 1..].chars().all(|c| c.is_ascii_digit()) && dot + 1 < base.len() {
                base.truncate(dot);
            }
        }
    }
    for (from, to) in [("Left", "Right"), ("Right", "Left"), ("left", "right"),
                       ("right", "left"), (".L", ".R"), (".R", ".L"),
                       ("_L", "_R"), ("_R", "_L")] {
        if let Some(pos) = base.find(from) {
            base.replace_range(pos..pos + from.len(), to);
            break;
        }
    }
    base
}
/// Resource lookups return "" when the folder is not found.
pub fn resource_or_empty(path: Option<String>) -> String { path.unwrap_or_default() }
pub const USER_RESOURCE_KEYWORDS: &[&str] = &["type", "path"];
pub const RESOURCE_PATH_KEYWORDS: &[&str] = &["type", "major", "minor"];
/// `escape_identifier` (BLI_str_escape shape): backslash-escape quotes and
/// backslashes for animation paths; unchanged input returned as-is upstream.
pub fn escape_identifier(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        if c == '"' || c == '\\' { out.push('\\'); }
        out.push(c);
    }
    out
}
pub fn unescape_identifier(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some(next) => out.push(next),
                None => out.push('\\'),
            }
        } else { out.push(c); }
    }
    out
}
/// `_wm_capabilities`: cached on the module after first computation.
pub fn wm_capabilities(flag: u32, bits: &[u32]) -> Vec<(&'static str, bool)> {
    WM_CAPABILITY_KEYS.iter().zip(bits.iter())
        .map(|(k, b)| (*k, flag & b != 0)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn basics() {
        assert_eq!(METHODS.len(), 13);
        assert_eq!(script_paths(None, Some("u".into())), ("".into(), "u".into()));
        assert_eq!(blend_paths_flag(BlendPathsOptions::default()), BPATH_SKIP_PACKED);
        assert_eq!(flip_name("Arm.Left.001", true), "Arm.Right");
        assert_eq!(unescape_identifier(&escape_identifier("a\"b\\c")), "a\"b\\c");
    }
}
