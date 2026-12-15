//! Rust stand-in conversion of upstream Blender test `tests/python/bl_load_py_modules.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_load_py_modules.py";
pub const ORIGINAL_LINES: u32 = 216;
pub const STATUS: &str = "written-partial: importing every shipped Python module replaced by module-discovery stand-in";

use std::collections::BTreeMap;
pub const EXCLUDE_MODULE_PATHS: &[&str] =
    &["_bl_i18n_utils", "_bl_previews_utils", "cycles", "bl_pkg/tests"];
/// Recursive module discovery over a virtual file tree:
/// paths are '/'-separated; a directory with __init__.py is a package.
pub fn module_names_recursive(files: &[&str], dir: &str, parent: Option<&str>)
    -> Vec<(String,String)> {
    let is_package = files.contains(&format!("{dir}/__init__.py").as_str());
    let mut out = Vec::new();
    let prefix = format!("{dir}/");
    let mut entries: Vec<&str> = files.iter()
        .filter_map(|f| f.strip_prefix(&prefix))
        .map(|rest| rest.split('/').next().unwrap()).collect();
    entries.sort(); entries.dedup();
    for name in entries {
        if name.starts_with('.') || name.starts_with('_') { continue; }
        let full = format!("{dir}/{name}");
        if files.iter().any(|f| f.starts_with(&format!("{full}/"))) {
            let subparent = match parent {
                None => name.to_string(), Some(p) => format!("{p}.{name}") };
            out.extend(module_names_recursive(files, &full, Some(&subparent)));
        } else if name.ends_with(".py") && !is_package {
            let sub = &name[..name.len()-3];
            let module = match parent {
                None => sub.to_string(), Some(p) => format!("{p}.{sub}") };
            out.push((module, full));
        }
    }
    out
}
pub fn source_list<'a>(files: &[&'a str], path: &str) -> Vec<&'a str> {
    files.iter().copied()
        .filter(|f| f.starts_with(path))
        .filter(|f| !f.split('/').any(|c| c.starts_with('.') && c.len() > 1))
        .filter(|f| f.ends_with(".py"))
        .collect()
}
/// Every source file must be loaded, except presets/templates/excluded.
pub fn unloaded_sources<'a>(sources: &[&'a str], loaded: &[&str]) -> Vec<&'a str> {
    const IGNORE: &[&str] = &["/presets/","/templates_osl/","/templates_py/",
                               "/bl_app_templates_system/"];
    sources.iter().copied()
        .filter(|f| !loaded.contains(f))
        .filter(|f| !IGNORE.iter().any(|i| f.contains(i)))
        .filter(|f| !EXCLUDE_MODULE_PATHS.iter().any(|e|
            f.contains(&format!("/{e}/")) || f.ends_with(&format!("/{e}.py"))))
        .collect()
}
/// Duplicate module names across script paths are an error.
pub fn check_duplicates(modules: &[(String,String)]) -> Result<(), String> {
    let mut seen: BTreeMap<&str,&str> = BTreeMap::new();
    for (name, path) in modules {
        if EXCLUDE_MODULE_PATHS.contains(&name.as_str()) { continue; }
        if let Some(prev) = seen.insert(name, path) {
            return Err(format!("Module found twice {name:?} ({path} vs {prev})"));
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    const FILES: &[&str] = &[
        "scripts/startup/bl_ui/__init__.py",
        "scripts/startup/bl_ui/space_view3d.py",
        "scripts/modules/bpy_types.py",
        "scripts/modules/_private.py",
        "scripts/modules/addon_utils.py",
        "scripts/presets/keyconfig/blender.py",
    ];
    #[test] fn recursive_discovery_skips_private_and_packages() {
        let mods = module_names_recursive(FILES, "scripts/modules", None);
        let names: Vec<_> = mods.iter().map(|(n,_)| n.as_str()).collect();
        assert_eq!(names, vec!["addon_utils", "bpy_types"]);
    }
    #[test] fn source_list_skips_dot_dirs() {
        let files = ["a/.git/x.py", "a/mod.py", "a/readme.txt"];
        assert_eq!(source_list(&files, "a"), vec!["a/mod.py"]);
    }
    #[test] fn unloaded_sources_ignores_presets_and_excluded() {
        let sources = vec!["s/presets/p.py", "s/cycles.py", "s/real.py", "s/loaded.py"];
        assert_eq!(unloaded_sources(&sources, &["s/loaded.py"]), vec!["s/real.py"]);
    }
    #[test] fn duplicate_module_is_error() {
        let mods = vec![("mod".into(), "a/mod.py".into()),
                        ("mod".into(), "b/mod.py".into())];
        assert!(check_duplicates(&mods).unwrap_err().contains("found twice"));
        assert!(check_duplicates(&mods[..1]).is_ok());
    }
}
