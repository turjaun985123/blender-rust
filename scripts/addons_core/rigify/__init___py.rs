//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Module load order, preference/property tables and registration
//! sequences are extracted as data; bpy RNA property registration,
//! dynamic parameter definition and layout drawing are the named
//! omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/__init__.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 936;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy RNA/AddonPreferences registration, dynamic rig parameters and layout drawing omitted (full load-order, property, theme and registration tables plus sync/validation logic modelled)";

use std::collections::{BTreeMap, BTreeSet};

/// `bl_info` table.
pub const BL_INFO: &[(&str, &str)] = &[
    ("name", "Rigify"),
    ("version", "(0, 6, 10)"),
    ("author", "Blender Foundation"),
    ("blender", "(4, 0, 0)"),
    ("description", "Automatic rigging from building-block components"),
    ("location", "Armature properties, Bone properties, View3d tools panel, Armature Add menu"),
    ("doc_url", "{BLENDER_MANUAL_URL}/addons/rigging/rigify/index.html"),
    ("support", "OFFICIAL"),
    ("category", "Rigging"),
];

/// Core module load/reload order (dependency order; `utils` excepted).
pub const INITIAL_LOAD_ORDER: &[&str] = &[
    "utils.errors",
    "utils.misc",
    "utils.rig",
    "utils.naming",
    "utils.bones",
    "utils.collections",
    "utils.layers",
    "utils.widgets",
    "utils.widgets_basic",
    "utils.widgets_special",
    "utils",
    "utils.mechanism",
    "utils.animation",
    "utils.metaclass",
    "utils.objects",
    "feature_sets",
    "rigs",
    "rigs.utils",
    "base_rig",
    "base_generate",
    "feature_set_list",
    "rig_lists",
    "metarig_menu",
    "rig_ui_template",
    "utils.action_layers",
    "generate",
    "rot_mode",
    "operators",
    "ui",
];

/// Modules imported into the package namespace after loading.
pub const PACKAGE_IMPORTS: &[&str] = &[
    "utils", "base_rig", "base_generate", "rig_ui_template",
    "feature_set_list", "rig_lists", "generate", "ui", "metarig_menu",
    "operators",
];

/// Loaded submodules of the package from a module registry listing.
pub fn get_loaded_modules(package: &str, registry: &[String]) -> Vec<String> {
    let prefix = format!("{}.", package);
    registry.iter().filter(|n| n.starts_with(&prefix)).cloned().collect()
}

/// Reload plan: drop loaded modules not in the reload list, then
/// reload the list in order.
pub fn reload_plan(package: &str, registry: &[String],
                   reload_list: &[String]) -> Vec<String> {
    let fixed: BTreeSet<&str> = reload_list.iter().map(|s| s.as_str()).collect();
    let mut steps: Vec<String> = get_loaded_modules(package, registry).into_iter()
        .filter(|n| !fixed.contains(n.as_str()))
        .map(|n| format!("del sys.modules[{}]", n)).collect();
    steps.extend(reload_list.iter().map(|n| format!("reload {}", n)));
    steps
}

/// `compare_module_list`: equality ignoring the `utils` module, whose
/// position is inconsistent upstream. (Upstream removes it from both
/// lists, raising when absent; here absence simply compares as-is.)
pub fn compare_module_list(package: &str, a: &[String], b: &[String]) -> bool {
    let utils = format!("{}.utils", package);
    let strip = |list: &[String]| list.iter()
        .filter(|n| *n != &utils).cloned().collect::<Vec<_>>();
    strip(a) == strip(b)
}

/// Expected loaded list after importing the i-th module: the first
/// max(11, i+1) names (utils submodules arrive with the first import).
pub fn expected_load_prefix(names: &[String], i: usize) -> Vec<String> {
    names[..usize::max(11, i + 1).min(names.len())].to_vec()
}

/// `load_rigs`: internal rigs, then metarig menu init. Runs at import.
pub const LOAD_RIGS_STEPS: &[&str] =
    &["rig_lists.get_internal_rigs()", "metarig_menu.init_metarig_menu()"];

/// `RigifyFeatureSets` property group fields; `enabled` defaults true
/// and its update toggles registration plus external rig reload.
pub const FEATURE_SET_FIELDS: &[&str] =
    &["name", "module_name", "link", "has_errors", "has_exceptions", "enabled"];

/// Feature-set list row rendering decision.
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureSetRow {
    pub label: String,
    pub icon: &'static str,
    pub alert: bool,
    pub row_enabled: bool,
    pub checkbox_icon: Option<&'static str>,
}
pub fn feature_set_row(name: &str, module_name: &str, has_errors: bool,
                       has_exceptions: bool, enabled: bool) -> FeatureSetRow {
    if module_name.is_empty() {
        return FeatureSetRow { label: format!("{} (not installed)", name),
            icon: "URL", alert: false, row_enabled: false, checkbox_icon: None };
    }
    let (icon, alert) = if has_errors || has_exceptions {
        ("ERROR", true)
    } else { ("BLANK1", false) };
    FeatureSetRow { label: name.to_string(), icon, alert,
        row_enabled: enabled,
        checkbox_icon: Some(if enabled { "CHECKBOX_HLT" } else { "CHECKBOX_DEHLT" }) }
}

/// One preferences feature-set entry for refresh synchronisation.
#[derive(Debug, Clone, PartialEq)]
pub struct FeatureSetEntry {
    pub name: String,
    pub module_name: String,
    pub link: String,
    pub has_errors: bool,
    pub has_exceptions: bool,
    pub enabled: bool,
}

/// `refresh_installed_feature_sets` synchronisation: drop entries
/// whose module vanished, add entries for newly installed modules,
/// apply info name/link, recompute errors (exceptions reset), and add
/// dummy entries for promoted sets not already linked.
/// `info` maps module name to (name, link, has_error).
pub fn refresh_feature_sets(entries: &[FeatureSetEntry],
                            installed_modules: &[String],
                            ui_name: &dyn Fn(&str) -> String,
                            info: &dyn Fn(&str) -> (Option<String>, Option<String>, bool),
                            promoted: &[(&str, &str)]) -> Vec<FeatureSetEntry> {
    let mut out: Vec<FeatureSetEntry> = entries.iter()
        .filter(|e| installed_modules.contains(&e.module_name)).cloned().collect();
    for module in installed_modules {
        if !out.iter().any(|e| &e.module_name == module) {
            out.push(FeatureSetEntry { name: ui_name(module),
                module_name: module.clone(), link: String::new(),
                has_errors: false, has_exceptions: false, enabled: true });
        }
    }
    for entry in &mut out {
        let (name, link, error) = info(&entry.module_name);
        if let Some(name) = name { entry.name = name; }
        if let Some(link) = link { entry.link = link; }
        entry.has_errors = error;
        entry.has_exceptions = false;
    }
    let used_links: BTreeSet<String> = out.iter().map(|e| e.link.clone()).collect();
    for (name, link) in promoted {
        if !used_links.contains(*link) {
            out.push(FeatureSetEntry { name: name.to_string(),
                module_name: String::new(), link: link.to_string(),
                has_errors: false, has_exceptions: false, enabled: true });
        }
    }
    out
}

/// `check_feature_set_error`: Blender version too old, or a dependency
/// link with no installed module. Returns (has_error, messages).
pub fn check_feature_set_error(required_blender: Option<&[i32]>,
                               blender_version: &[i32],
                               dependencies: &[String],
                               dependency_installed: &dyn Fn(&str) -> bool)
    -> (bool, Vec<String>) {
    let mut error = false;
    let mut messages = Vec::new();
    if let Some(required) = required_blender {
        if required > blender_version {
            error = true;
            messages.push(format!(
                "This feature set requires Blender {} or newer to work properly.",
                required.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(".")));
        }
    }
    for dep in dependencies {
        if !dependency_installed(dep) {
            error = true;
            messages.push(format!(
                "This feature set depends on the following feature set to work properly: {}",
                dep));
        }
    }
    (error, messages)
}

/// Preferences draw structure.
pub const PREFS_DRAW: &[&str] = &[
    "label Feature Sets:",
    "operator wm.rigify_add_feature_set (Install Feature Set from File..., FILEBROWSER)",
    "template_list RIGIFY_UL_FeatureSets rigify_feature_sets/active_feature_set_index",
    "clamp active index into bounds",
    "draw_feature_set_prefs for the active entry",
];

/// Feature-set prefs detail rows in draw order (split factor 0.15):
/// errors, exception note, description lines, author, version,
/// warning, internet links (Repository/Documentation/Report a Bug),
/// module file, Remove button.
pub const FEATURE_SET_PREFS_ROWS: &[&str] = &[
    "Error: (version/dependency)", "Error: failed to load correctly",
    "Description:", "Author:", "Version:", "Warning:",
    "Internet: Repository | Documentation | Report a Bug",
    "File:", "operator wm.rigify_remove_feature_set (Remove, CANCEL)",
];

/// Colour set property group defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct RigifyColorSet {
    pub name: String,
    pub active: [f32; 3],
    pub normal: [f32; 3],
    pub select: [f32; 3],
    pub standard_colors_lock: bool,
}
impl Default for RigifyColorSet {
    fn default() -> Self {
        Self { name: " ".into(), active: [1.0; 3], normal: [1.0; 3],
            select: [1.0; 3], standard_colors_lock: true }
    }
}
/// `apply`: CUSTOM palette with gamma-corrected colours.
pub fn apply_color_set(set: &RigifyColorSet,
                       gamma_correct: &dyn Fn([f32; 3]) -> [f32; 3])
    -> (&'static str, [f32; 3], [f32; 3], [f32; 3]) {
    ("CUSTOM", gamma_correct(set.normal), gamma_correct(set.select),
     gamma_correct(set.active))
}

/// Selection colours defaults.
pub const SELECTION_COLORS: ([f32; 3], [f32; 3]) =
    ([0.314, 0.784, 1.0], [0.549, 1.0, 1.0]);

/// Bone-collection reference name logic (`uid` -1 means unset).
#[derive(Debug, Clone, PartialEq)]
pub struct CollectionReference {
    pub uid: i32,
    pub stored_name: String,
}
impl CollectionReference {
    pub fn name_get(&self, resolved: Option<&str>) -> String {
        if let Some(name) = resolved { return name.to_string(); }
        if self.uid >= 0 {
            if self.stored_name.is_empty() { "?".into() }
            else { self.stored_name.clone() }
        } else { String::new() }
    }
    /// Setting an empty name clears; a known collection name sets it;
    /// anything else triggers a resolve-update.
    pub fn name_set_action(&self, new_val: &str,
                           known_collections: &[&str]) -> &'static str {
        if new_val.is_empty() { "set_collection(None)" }
        else if known_collections.contains(&new_val) { "set_collection(found)" }
        else { "find_collection(update=True)" }
    }
}

/// Parameter update callback guard: re-entrant calls are dropped, and
/// only the active pose bone owning the params dispatches to its rig.
pub fn parameter_update_dispatch(in_update: bool, bone_matches: bool,
                                 rig_known: bool, has_callback: bool) -> bool {
    !in_update && bone_matches && rig_known && has_callback
}

/// Initial parameter table entry.
pub const PARAMETER_TABLE_BASE: &[(&str, &str)] = &[("name", "DEFAULT StringProperty")];

/// `format_property_spec`: `Callback(k=v, ...)` rendering.
pub fn format_property_spec(callback: &str, params: &[(&str, &str)]) -> String {
    let inner: Vec<String> = params.iter()
        .map(|(k, v)| format!("{}={}", k, v)).collect();
    format!("{}({})", callback, inner.join(", "))
}

/// Parameter validator decision for one definition.
#[derive(Debug, Clone, PartialEq)]
pub enum ParameterDefinition {
    /// Not a deferred property: warn and ignore.
    Invalid(String),
    /// Accepted; `redefined` carries the previous rig when the spec
    /// differs from the table entry. Update callback injected except
    /// for collection properties; `poll` stripped before comparison.
    Accepted { redefined_from: Option<String>, inject_update: bool },
}
pub fn validate_parameter(rig_name: &str, name: &str, is_deferred: bool,
                          is_collection: bool,
                          table: &BTreeMap<String, (String, String)>,
                          new_spec: &str) -> ParameterDefinition {
    if !is_deferred {
        return ParameterDefinition::Invalid(format!(
            "!!! RIGIFY RIG {}: INVALID DEFINITION FOR RIG PARAMETER {}",
            rig_name, name));
    }
    let redefined_from = table.get(name)
        .filter(|(_, spec)| spec != new_spec)
        .map(|(rig, _)| rig.clone());
    ParameterDefinition::Accepted { redefined_from,
        inject_update: !is_collection }
}

pub const CLASSES: &[&str] = &[
    "RigifyName",
    "RigifyParameters",
    "RigifyBoneCollectionReference",
    "RigifyColorSet",
    "RigifySelectionColors",
    "RIGIFY_UL_FeatureSets",
    "RigifyFeatureSets",
    "RigifyPreferences",
];

/// Theme enum items for `rigify_theme_to_add`.
pub const THEME_ITEMS: &[(&str, &str)] = &[
    ("THEME01", "Theme 01"), ("THEME02", "Theme 02"), ("THEME03", "Theme 03"),
    ("THEME04", "Theme 04"), ("THEME05", "Theme 05"), ("THEME06", "Theme 06"),
    ("THEME07", "Theme 07"), ("THEME08", "Theme 08"), ("THEME09", "Theme 09"),
    ("THEME10", "Theme 10"), ("THEME11", "Theme 11"), ("THEME12", "Theme 12"),
    ("THEME13", "Theme 13"), ("THEME14", "Theme 14"), ("THEME15", "Theme 15"),
    ("THEME16", "Theme 16"), ("THEME17", "Theme 17"), ("THEME18", "Theme 18"),
    ("THEME19", "Theme 19"), ("THEME20", "Theme 20"),
];

/// RNA properties registered in `register_rna_properties`:
/// (owner type, attribute, kind, notable default/notes).
pub const RNA_PROPERTIES: &[(&str, &str, &str, &str)] = &[
    ("Armature", "active_feature_set", "EnumProperty", "items=feature_set_items"),
    ("PoseBone", "rigify_type", "StringProperty", ""),
    ("PoseBone", "rigify_parameters", "PointerProperty", "RigifyParameters"),
    ("Armature", "rigify_colors", "CollectionProperty", "RigifyColorSet"),
    ("Armature", "rigify_selection_colors", "PointerProperty", "RigifySelectionColors"),
    ("Armature", "rigify_colors_index", "IntProperty", "default -1"),
    ("Armature", "rigify_colors_lock", "BoolProperty", "default True"),
    ("Armature", "rigify_theme_to_add", "EnumProperty", "THEME01..THEME20"),
    ("WindowManager", "rigify_collection", "EnumProperty", "All"),
    ("WindowManager", "rigify_widgets", "CollectionProperty", "RigifyName"),
    ("WindowManager", "rigify_types", "CollectionProperty", "RigifyName"),
    ("WindowManager", "rigify_active_type", "IntProperty", ""),
    ("Armature", "rigify_force_widget_update", "BoolProperty", "default False"),
    ("Armature", "rigify_mirror_widgets", "BoolProperty", "default True"),
    ("Armature", "rigify_widgets_collection", "PointerProperty", "Collection"),
    ("Armature", "rigify_rig_basename", "StringProperty", "default ''"),
    ("Armature", "rigify_target_rig", "PointerProperty",
     "Object, poll armature and not self"),
    ("Armature", "rigify_rig_ui", "PointerProperty", "Text"),
    ("Armature", "rigify_finalize_script", "PointerProperty", "Text"),
    ("WindowManager", "rigify_transfer_only_selected", "BoolProperty", "default True"),
    ("BoneCollection", "rigify_uid", "IntProperty", "default -1"),
    ("BoneCollection", "rigify_ui_row", "IntProperty", "default 0, min 0"),
    ("BoneCollection", "rigify_ui_title", "StringProperty", ""),
    ("BoneCollection", "rigify_sel_set", "BoolProperty", "default False"),
    ("BoneCollection", "rigify_color_set_id", "IntProperty", "default 0, min 0"),
    ("BoneCollection", "rigify_ui_title_name", "StringProperty", "get/set ui title"),
    ("BoneCollection", "rigify_color_set_name", "StringProperty",
     "get/set/search color set"),
    ("Object", "rigify_owner_rig", "PointerProperty", "Object"),
];
/// Use-time properties (also registered separately so generated rigs
/// work without the addon): BoneCollection rigify_ui_row/ui_title.
pub const USETIME_PROPERTIES: &[(&str, &str)] = &[
    ("rigify_ui_row", "IntProperty default 0 min 0"),
    ("rigify_ui_title", "StringProperty"),
];
/// Properties actually deleted by `unregister_rna_properties`.
/// Upstream leaves several registered (mirror widgets, widgets
/// collection, rig basename, finalize script, WindowManager widgets,
/// ui_row/ui_title via the use-time pair, and the load_post
/// versioning handler) — recorded here faithfully.
pub const RNA_PROPERTIES_DELETED: &[(&str, &str)] = &[
    ("PoseBone", "rigify_type"), ("PoseBone", "rigify_parameters"),
    ("Armature", "active_feature_set"), ("Armature", "rigify_colors"),
    ("Armature", "rigify_selection_colors"), ("Armature", "rigify_colors_index"),
    ("Armature", "rigify_colors_lock"), ("Armature", "rigify_theme_to_add"),
    ("Armature", "rigify_force_widget_update"), ("Armature", "rigify_target_rig"),
    ("Armature", "rigify_rig_ui"),
    ("WindowManager", "rigify_collection"), ("WindowManager", "rigify_types"),
    ("WindowManager", "rigify_active_type"),
    ("WindowManager", "rigify_transfer_only_selected"),
    ("BoneCollection", "rigify_uid"), ("BoneCollection", "rigify_ui_title_name"),
    ("BoneCollection", "rigify_sel_set"), ("BoneCollection", "rigify_color_set_id"),
    ("BoneCollection", "rigify_color_set_name"),
    ("Object", "rigify_owner_rig"),
];

/// UI-title get/set: empty stored title falls back to collection name;
/// setting the collection name stores empty.
pub fn ui_title_get(stored: &str, collection_name: &str) -> String {
    if stored.is_empty() { collection_name.to_string() } else { stored.to_string() }
}
pub fn ui_title_set(new_val: &str, collection_name: &str) -> String {
    if new_val == collection_name { String::new() } else { new_val.to_string() }
}

/// Colour-set name get/set by 1-based id; out of range shows `? idx`.
pub fn color_set_name_get(id: i32, set_names: &[&str]) -> String {
    if id <= 0 { return String::new(); }
    if (id as usize) <= set_names.len() { set_names[id as usize - 1].to_string() }
    else { format!("? {}", id) }
}
pub fn color_set_id_set(new_val: &str, set_names: &[&str], current: i32) -> i32 {
    if new_val.is_empty() { return 0; }
    set_names.iter().position(|n| *n == new_val)
        .map(|i| i as i32 + 1).unwrap_or(current)
}

/// Register sequence.
pub fn register_steps() -> Vec<String> {
    let mut steps = vec![
        "ui.register()".into(), "feature_set_list.register()".into(),
        "metarig_menu.register()".into(), "operators.register()".into(),
    ];
    steps.extend(CLASSES.iter().map(|c| format!("register_class {}", c)));
    steps.extend([
        "register_usetime_properties()", "register_rna_properties()",
        "prefs.register_feature_sets(True)", "prefs.update_external_rigs()",
        "register_rig_parameters()",
    ].into_iter().map(|s| s.to_string()));
    steps
}

/// Unregister sequence (classes in declaration order, parameters
/// cleared, submodules in operators/metarig_menu/ui/feature_set_list
/// order).
pub fn unregister_steps() -> Vec<String> {
    let mut steps = vec!["prefs.register_feature_sets(False)".into(),
        "unregister_rna_properties()".into(),
        "unregister_usetime_properties()".into()];
    steps.extend(CLASSES.iter().map(|c| format!("unregister_class {}", c)));
    steps.extend([
        "clear_rigify_parameters()", "operators.unregister()",
        "metarig_menu.unregister()", "ui.unregister()",
        "feature_set_list.unregister()",
    ].into_iter().map(|s| s.to_string()));
    steps
}

/// `register_rig_parameters`: per rig, add_parameters through the
/// validator (class or module level); failures print tracebacks and
/// raise at the end.
pub const REGISTER_RIG_PARAMETERS_ERROR: &str =
    "There was an issue registering at least one Rigify rig type, check the terminal for errors";

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn load_order_and_compare() {
        assert_eq!(INITIAL_LOAD_ORDER.len(), 29);
        assert_eq!(INITIAL_LOAD_ORDER[0], "utils.errors");
        let a = vec!["rigify.utils".into(), "rigify.ui".into()];
        let b = vec!["rigify.ui".into(), "rigify.utils".into()];
        assert!(compare_module_list("rigify", &a, &b));
    }
    #[test]
    fn refresh_syncs_entries() {
        let entries = vec![FeatureSetEntry { name: "Old".into(),
            module_name: "gone".into(), link: String::new(),
            has_errors: false, has_exceptions: true, enabled: true }];
        let out = refresh_feature_sets(&entries, &["new_set".to_string()],
            &|m| m.to_string(), &|_| (None, None, false),
            &[("Promoted", "https://example.invalid")]);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].module_name, "new_set");
        assert_eq!(out[1].module_name, "");
    }
    #[test]
    fn color_set_name_roundtrip() {
        let names = ["Root", "IK"];
        assert_eq!(color_set_name_get(2, &names), "IK");
        assert_eq!(color_set_name_get(5, &names), "? 5");
        assert_eq!(color_set_id_set("IK", &names, 0), 2);
        assert_eq!(color_set_id_set("", &names, 2), 0);
    }
}
