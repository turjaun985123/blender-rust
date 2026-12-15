//! Completer for import statements (from IPython's ipy_completers).
//! Filesystem listing is real (std::fs); importing live modules to list
//! their attributes is a stand-in callback.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_console_utils/autocomplete/complete_import.py";
pub const ORIGINAL_LINES: u32 = 180;
pub const STATUS: &str = "written-partial: live module import/dir() for attribute completion (callback)";
pub const TIMEOUT_STORAGE: u64 = 3;
pub const TIMEOUT_GIVEUP: u64 = 20;
/// module_list(path): importable module names in a folder (or .egg listing
/// supplied by caller via `egg_files`).
pub fn module_list(path: &std::path::Path) -> Vec<String> {
    let mut folder_list: Vec<String> = Vec::new();
    if path.is_dir() {
        if let Ok(entries) = std::fs::read_dir(path) {
            for e in entries.flatten() {
                folder_list.push(e.file_name().to_string_lossy().into_owned());
            }
        }
    }
    filter_module_files(path, folder_list)
}
pub fn filter_module_files(path: &std::path::Path, folder_list: Vec<String>) -> Vec<String> {
    folder_list.into_iter()
        .filter(|p| {
            path.join(p).join("__init__.py").exists()
                || [".py", ".so"].iter().any(|ext| p.ends_with(ext))
                || [".pyc", ".pyo", ".pyd"].iter().any(|ext| p.ends_with(ext))
        })
        .map(|p| {
            let base = std::path::Path::new(&p).file_name()
                .map(|s| s.to_string_lossy().into_owned()).unwrap_or(p);
            base.split('.').next().unwrap_or("").to_string()
        })
        .collect()
}
/// Root-module cache with the original timeout policy.
#[derive(Default)]
pub struct RootModules { pub cached: Option<Vec<String>> }
impl RootModules {
    pub fn get(&mut self, sys_path: &[std::path::PathBuf], builtin: &[String],
               loaded: &[String], elapsed: &dyn Fn() -> f64) -> Vec<String> {
        if let Some(c) = &self.cached { return c.clone(); }
        let mut modules: Vec<String> = Vec::new();
        let mut store = false;
        for path in sys_path {
            modules.extend(module_list(path));
            if elapsed() >= TIMEOUT_STORAGE as f64 && !store { store = true; }
            if elapsed() > TIMEOUT_GIVEUP as f64 {
                self.cached = Some(Vec::new());
                return Vec::new();
            }
        }
        modules.extend(builtin.iter().cloned());
        modules.extend(loaded.iter().cloned());
        modules.sort();
        modules.dedup();
        modules.retain(|m| m != "__init__");
        if store { self.cached = Some(modules.clone()); }
        modules
    }
}
pub fn filter_prefix(names: Vec<String>, prefix: &str) -> Vec<String> {
    names.into_iter().filter(|n| n.starts_with(prefix)).collect()
}
/// try_import stand-in result: attributes of a module.
#[derive(Clone, Debug, Default)]
pub struct ModuleAttrs {
    pub attrs: Vec<String>,
    pub all: Vec<String>,
    /// Directory of the package __init__, if it is a package.
    pub package_dir: Option<std::path::PathBuf>,
    pub has_file: bool,
    pub file_is_init: bool,
    /// attr -> is-module, for only_modules filtering.
    pub is_module: std::collections::HashMap<String, bool>,
}
pub fn try_import<F: Fn(&str) -> Option<ModuleAttrs>>(
    import: &F, module: &str, only_modules: bool,
) -> Vec<String> {
    let Some(m) = import(module) else { return Vec::new() };
    let is_importable = |attr: &str| -> bool {
        if only_modules { m.is_module.get(attr).copied().unwrap_or(false) }
        else { !(attr.starts_with("__") && attr.ends_with("__")) }
    };
    let mut completion_list: Vec<String> = Vec::new();
    if !m.has_file || !only_modules || m.file_is_init {
        completion_list = m.attrs.iter().filter(|a| is_importable(a)).cloned().collect();
    }
    completion_list.extend(m.all.iter().cloned());
    if m.has_file && m.file_is_init {
        if let Some(dir) = &m.package_dir {
            completion_list.extend(module_list(dir));
        }
    }
    completion_list.sort();
    completion_list.dedup();
    completion_list.retain(|c| c != "__init__");
    completion_list
}
/// complete(line) with root modules and importer supplied.
pub fn complete<F: Fn(&str) -> Option<ModuleAttrs>>(
    line: &str, root_modules: &[String], import: &F,
) -> Vec<String> {
    let words: Vec<&str> = line.split(' ').collect();
    if words.len() == 3 && words[0] == "from" {
        return vec!["import ".to_string()];
    }
    if words.len() < 3 && (words[0] == "import" || words[0] == "from") {
        if words.len() == 1 { return root_modules.to_vec(); }
        let module_parts: Vec<&str> = words[1].split('.').collect();
        if module_parts.len() < 2 {
            return filter_prefix(root_modules.to_vec(), words[words.len() - 1]);
        }
        let parent = module_parts[..module_parts.len() - 1].join(".");
        let completion_list = try_import(import, &parent, true);
        let prefixed: Vec<String> = completion_list.iter()
            .map(|el| format!("{}.{}", module_parts[..module_parts.len() - 1].join("."), el))
            .collect();
        return filter_prefix(prefixed, words[words.len() - 1]);
    }
    if words.len() >= 3 && words[0] == "from" {
        return filter_prefix(try_import(import, words[1], false), words[words.len() - 1]);
    }
    Vec::new()
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn import_completion() {
        let roots = vec!["weakref".to_string(), "os".to_string()];
        let import = |_: &str| None;
        assert_eq!(complete("import weak", &roots, &import), vec!["weakref"]);
        assert_eq!(complete("from weakref ", &roots, &import), vec!["import "]);
        assert!(complete("import invalid_module ", &roots, &import).is_empty());
    } }
