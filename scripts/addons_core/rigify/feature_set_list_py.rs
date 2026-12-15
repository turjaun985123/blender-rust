//! Converted from upstream Blender Python (see `ORIGINAL_PATH`).
//! Discovery and archive logic modelled; bpy operators and
//! Python imports are the named omission.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/feature_set_list.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 357;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy operator/file-dialog and Python module import omitted (discovery, naming, archive verification and install/remove validation logic modelled)";

use std::collections::BTreeSet;

pub const DEFAULT_NAME: &str = "rigify";
/// Promoted feature sets: (name, author, description, warning, link).
pub const PROMOTED_FEATURE_SETS: &[(&str, &str, &str, Option<&str>, &str)] = &[
    ("Experimental Rigs by Alexander Gavrilov", "Alexander Gavrilov",
     "Experimental and/or niche rigs made by a Rigify maintainer.\nIncludes a BlenRig-like spine, Body IK (knee & elbow IK), jiggles, skin transforms, etc.",
     None, "https://github.com/angavrilov/angavrilov-rigs"),
    ("Cessen's Rigify Extensions", "Nathan Vegdahl",
     "Collection of original legacy Rigify rigs minimally ported to the modern Rigify",
     Some("This feature set is maintained at the bare minimal level"),
     "https://github.com/cessen/cessen_rigify_ext"),
];

/// `get_install_path`: None when missing and not creating.
pub fn get_install_path(install_path: &str, exists: bool, create: bool)
    -> Option<String> {
    if !exists && !create { None } else { Some(install_path.to_string()) }
}

/// Installed module names from a directory listing: non-hidden
/// directories other than the default name, in listing order.
pub fn installed_modules_names(entries: &[(&str, bool)]) -> Vec<String> {
    entries.iter()
        .filter(|(name, is_dir)| !name.is_empty() && !name.starts_with('.')
            && *name != DEFAULT_NAME && *is_dir)
        .map(|(name, _)| name.to_string()).collect()
}

/// Enabled names: installed order filtered to enabled preferences.
pub fn enabled_modules_names(installed: &[String],
                             prefs: &[(&str, bool)]) -> Vec<String> {
    let enabled: BTreeSet<&str> = prefs.iter().filter(|(_, on)| *on)
        .map(|(name, _)| *name).collect();
    installed.iter().filter(|n| enabled.contains(n.as_str())).cloned().collect()
}

/// Module name for a repository link, when known and non-empty.
pub fn find_module_name_by_link(link: &str,
                                prefs: &[(&str, &str)]) -> Option<String> {
    if link.is_empty() { return None; }
    prefs.iter().find(|(_, l)| *l == link)
        .and_then(|(module, _)| if module.is_empty() { None }
            else { Some(module.to_string()) })
}

/// Dotted module path for a feature set (`NAME_PREFIX` + name).
pub fn module_path(name_prefix: &[&str], feature_set: &str) -> String {
    let mut parts: Vec<&str> = name_prefix.to_vec();
    parts.push(feature_set);
    parts.join(".")
}

/// `get_dir_path`: filesystem dir and module path parts.
pub fn get_dir_path(install_path: &str, name_prefix: &[&str],
                    feature_set: &str, extra: &[&str]) -> (String, Vec<String>) {
    let mut dir = format!("{}/{}", install_path.trim_end_matches('/'), feature_set);
    let mut parts: Vec<String> = name_prefix.iter().map(|s| s.to_string()).collect();
    parts.push(feature_set.to_string());
    for item in extra {
        dir.push('/');
        dir.push_str(item);
        parts.push(item.to_string());
    }
    (dir, parts)
}

/// UI name: rigify_info name when present, else directory name with
/// `[_.-]` as spaces, digit-space-digit restored to a dot, title-cased.
pub fn get_ui_name(feature_set: &str, info_name: Option<&str>) -> String {
    if let Some(name) = info_name { return name.to_string(); }
    let spaced: String = feature_set.chars()
        .map(|c| if matches!(c, '_' | '.' | '-') { ' ' } else { c }).collect();
    let chars: Vec<char> = spaced.chars().collect();
    let mut dotted = String::new();
    for (i, c) in chars.iter().enumerate() {
        if *c == ' ' && i > 0 && i + 1 < chars.len()
            && chars[i - 1].is_ascii_digit() && chars[i + 1].is_ascii_digit() {
            dotted.push('.');
        } else { dotted.push(*c); }
    }
    dotted.split(' ').map(|word| {
        let mut cs = word.chars();
        match cs.next() {
            Some(first) => first.to_uppercase().collect::<String>()
                + &cs.as_str().to_lowercase(),
            None => String::new(),
        }
    }).collect::<Vec<_>>().join(" ")
}

/// Feature-set enum items: all, built-in, then enabled sets.
pub fn feature_set_items(enabled: &[String],
                         ui_name: &dyn Fn(&str) -> String)
    -> Vec<(String, String, String)> {
    let mut items = vec![
        ("all".into(), "All".into(),
         "All installed feature sets and rigs bundled with Rigify".into()),
        ("rigify".into(), "Rigify Built-in".into(),
         "Rigs bundled with Rigify".into()),
    ];
    for name in enabled {
        let ui = ui_name(name);
        items.push((name.clone(), ui.clone(), ui));
    }
    items
}

/// `verify_feature_set_archive` over zip entry names: single root
/// directory, `__init__.py` at its top, and a rigs/metarigs package
/// init below it.
pub fn verify_feature_set_archive(names: &[&str])
    -> (Option<String>, bool, bool) {
    let mut dirname: Option<String> = None;
    let mut init_found = false;
    let mut data_found = false;
    for name in names {
        let parts: Vec<&str> = name.split(['/', '\\']).collect();
        match &dirname {
            None => dirname = Some(parts[0].to_string()),
            Some(current) if current != parts[0] => {
                return (None, init_found, data_found);
            }
            _ => {}
        }
        if parts.len() == 2 && parts[1] == "__init__.py" { init_found = true; }
        if parts.len() > 2 && (parts[1] == "rigs" || parts[1] == "metarigs")
            && parts[parts.len() - 1] == "__init__.py" {
            data_found = true;
        }
    }
    (dirname, init_found, data_found)
}

/// Add-feature-set operator descriptor.
pub const ADD_OPERATOR: (&str, &str, &str, &[&str]) = (
    "wm.rigify_add_feature_set", "Add External Feature Set",
    "Add external feature set (rigs, metarigs, ui templates)",
    &["REGISTER", "UNDO", "INTERNAL"]);
pub const ADD_FILTER_GLOB: &str = "*.zip";
pub const REMOVE_OPERATOR: (&str, &str, &str, &[&str]) = (
    "wm.rigify_remove_feature_set", "Remove External Feature Set",
    "Remove external feature set (rigs, metarigs, ui templates)",
    &["REGISTER", "UNDO", "INTERNAL"]);

/// Validation outcome for installing an archive.
#[derive(Debug, Clone, PartialEq)]
pub enum InstallPlan {
    /// Extract, rename root to the fixed name when needed, refresh
    /// preferences, register the set, update external rigs, select it.
    Install { base_dirname: String, fixed_dirname: String },
    Cancelled(String),
}

pub fn plan_install(names: &[&str], existing_dirs: &[&str]) -> InstallPlan {
    let (dirname, init_found, data_found) = verify_feature_set_archive(names);
    let Some(base_dirname) = dirname else {
        return InstallPlan::Cancelled(
            "The feature set archive must contain one base directory".into());
    };
    let fixed_dirname: String = base_dirname.chars()
        .map(|c| if c == '.' || c == '-' { '_' } else { c }).collect();
    let valid_identifier = fixed_dirname.chars().next()
        .map(|c| c.is_ascii_alphabetic()).unwrap_or(false)
        && fixed_dirname.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if !valid_identifier {
        return InstallPlan::Cancelled(format!(
            "The feature set archive base directory name is not a valid identifier: '{}'",
            base_dirname));
    }
    if fixed_dirname == DEFAULT_NAME {
        return InstallPlan::Cancelled(format!(
            "The name '{}' is not allowed for feature sets", DEFAULT_NAME));
    }
    if !init_found || !data_found {
        return InstallPlan::Cancelled(
            "The feature set archive has no rigs or metarigs, or is missing __init__.py"
                .into());
    }
    for name in [&base_dirname, &fixed_dirname] {
        if existing_dirs.contains(&name.as_str()) {
            return InstallPlan::Cancelled(format!(
                "Feature set directory already exists: '{}'", name));
        }
    }
    InstallPlan::Install { base_dirname, fixed_dirname }
}

/// Remove plan steps: unregister when enabled, delete the folder,
/// remove the preference entry, refresh, update rigs, step the active
/// index back by one.
pub fn remove_steps(enabled: bool, module_name: &str) -> Vec<String> {
    let mut steps = Vec::new();
    if enabled {
        steps.push(format!("call_register_function({}, do_register=False)", module_name));
    }
    steps.push(format!("rmtree(install_path/{}) if exists", module_name));
    steps.push("feature_set_list.remove(active_idx)".into());
    steps.push("refresh_installed_feature_sets()".into());
    steps.push("update_external_rigs()".into());
    steps.push("active_feature_set_index -= 1".into());
    steps
}

/// Safe call outcome description (`call_function_safe`): missing
/// module/function or exception yields None, optionally marking the
/// feature set as having exceptions (register path only).
pub fn call_register_function_name(do_register: bool) -> &'static str {
    if do_register { "register" } else { "unregister" }
}

pub const CLASSES: &[&str] =
    &["DATA_OT_rigify_add_feature_set", "DATA_OT_rigify_remove_feature_set"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn archive_verification_and_install() {
        let names = ["my-rigs/__init__.py", "my-rigs/rigs/__init__.py",
                     "my-rigs/rigs/arm.py"];
        assert_eq!(verify_feature_set_archive(&names),
            (Some("my-rigs".into()), true, true));
        match plan_install(&names, &[]) {
            InstallPlan::Install { fixed_dirname, .. } =>
                assert_eq!(fixed_dirname, "my_rigs"),
            InstallPlan::Cancelled(msg) => panic!("{}", msg),
        }
        assert!(matches!(plan_install(&["a/__init__.py", "b/rigs/__init__.py"], &[]),
            InstallPlan::Cancelled(_)));
    }
    #[test]
    fn ui_names() {
        assert_eq!(get_ui_name("my_rigs-1-2", None), "My Rigs 1.2");
        assert_eq!(get_ui_name("x", Some("Fancy")), "Fancy");
    }
}
