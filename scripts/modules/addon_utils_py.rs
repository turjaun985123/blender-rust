//! Rust conversion of upstream Blender file `scripts/modules/addon_utils.py`.
//! Add-on/extension discovery, enable/disable, stale-file and extension
//! compatibility-cache logic over stand-ins.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/addon_utils.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2018;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy preferences/app/handlers, Python import/reload, bl_pkg manifest/wheel machinery, pickle cache IO and stale-file manager omitted (stand-in modules/repos/filesystem hooks); discovery, enable/disable, bl_info, stale, compat-cache and repo-sync decision logic implemented";

pub const ALL: &[&str] = &[
    "paths", "modules", "check", "check_extension", "enable", "disable",
    "disable_all", "reset_all", "module_bl_info", "extensions_refresh",
    "stale_pending_remove_paths", "stale_pending_stage_paths",
];

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub const STALE_FILENAME: &str = ".~stale~";
pub const EXT_BASE_PKG_IDNAME: &str = "bl_ext";
pub const EXT_BASE_PKG_IDNAME_WITH_DOT: &str = "bl_ext.";
pub const EXT_MANIFEST_FILENAME_TOML: &str = "blender_manifest.toml";

/// Hidden core add-ons (not shown in UI, no saved preferences).
pub const ADDONS_HIDDEN_CORE: &[&str] = &[
    "bl_pkg", "io_anim_bvh", "io_curve_svg", "io_mesh_uv_layout", "io_scene_fbx",
];

#[derive(Debug, Clone, PartialEq)]
pub enum BlInfoValue {
    Str(String), Version(Vec<u32>), Bool(bool), None,
}

pub type BlInfo = HashMap<String, BlInfoValue>;

pub fn bl_info_basis() -> BlInfo {
    HashMap::from([
        ("name".into(), BlInfoValue::Str(String::new())),
        ("author".into(), BlInfoValue::Str(String::new())),
        ("version".into(), BlInfoValue::Version(Vec::new())),
        ("blender".into(), BlInfoValue::Version(Vec::new())),
        ("location".into(), BlInfoValue::Str(String::new())),
        ("description".into(), BlInfoValue::Str(String::new())),
        ("doc_url".into(), BlInfoValue::Str(String::new())),
        ("support".into(), BlInfoValue::Str("COMMUNITY".into())),
        ("category".into(), BlInfoValue::Str(String::new())),
        ("warning".into(), BlInfoValue::Str(String::new())),
        ("show_expanded".into(), BlInfoValue::Bool(false)),
    ])
}

/// Stand-in Python module (fake or loaded).
#[derive(Debug, Clone, Default)]
pub struct AddonModule {
    pub name: String,
    pub file: Option<String>,
    pub time: f64,
    pub file_manifest: Option<String>,
    pub time_manifest: f64,
    pub bl_info: Option<BlInfo>,
    /// `None` = attribute missing (name collision warning in `check`).
    pub addon_enabled: Option<bool>,
    pub addon_persistent: bool,
    pub register_error: Option<String>,
    pub unregister_error: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ExtensionRepo {
    pub module: String,
    pub directory: String,
    pub enabled: bool,
    pub source: String, // e.g. "SYSTEM" / "USER"
    pub pointer: usize,
}

/// Global module state (upstream module-level variables + preferences).
#[derive(Debug, Default)]
pub struct AddonUtilsState {
    pub error_encoding: bool,
    pub error_duplicates: Vec<(String, String, String)>,
    pub addons_fake_modules: HashMap<String, AddonModule>,
    pub extensions_incompatible: HashMap<(String, String), String>,
    pub extensions_warnings: HashMap<String, Vec<String>>,
    pub preferences_addons: Vec<String>, // addon.module list, ordered
    pub repos: Vec<ExtensionRepo>,
    pub sys_modules: HashMap<String, AddonModule>,
    pub sys_path: Vec<String>,
    pub script_paths: Vec<String>,
    pub debug_python: bool,
    pub modules_is_first: bool,
    pub warnings_is_first: bool,
    pub ext_idmap_pair: (HashMap<usize, String>, HashMap<usize, String>),
    pub ext_module_handle: Option<ModuleHandle>,
    pub log: Vec<String>,
}

impl AddonUtilsState {
    pub fn new() -> Self {
        AddonUtilsState { modules_is_first: true, warnings_is_first: true, ..Default::default() }
    }
}

/// Junction module handle stand-in: repo module id -> directory.
#[derive(Debug, Clone, Default)]
pub struct ModuleHandle {
    pub submodules: Vec<(String, String)>, // (module_id, dirpath), ordered
    pub registered: bool,
}

impl ModuleHandle {
    pub fn register_module(&mut self) { self.registered = true; }
    pub fn submodule_items(&self) -> &[(String, String)] { &self.submodules }
    pub fn register_submodule(&mut self, module_id: &str, dirpath: &str) {
        self.submodules.push((module_id.into(), dirpath.into()));
    }
    pub fn unregister_submodule(&mut self, module_id: &str) {
        self.submodules.retain(|(id, _)| id != module_id);
    }
    pub fn rename_submodule(&mut self, prev: &str, next: &str) {
        for (id, _) in &mut self.submodules {
            if id == prev { *id = next.into(); }
        }
    }
    pub fn rename_directory(&mut self, module_id: &str, dirpath: &str) {
        for (id, dir) in &mut self.submodules {
            if id == module_id { *dir = dirpath.into(); }
        }
    }
}

// Paths --------------------------------------------------------------------

/// `paths`: bundled `addons_core` first, then `addons` per script path.
/// `is_dir` stands in for `os.path.isdir`.
pub fn paths(state: &mut AddonUtilsState, is_dir: &dyn Fn(&Path) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    for (i, p) in state.script_paths.clone().iter().enumerate() {
        let addon_dir = Path::new(p).join(if i == 0 { "addons_core" } else { "addons" });
        if is_dir(&addon_dir) {
            out.push(addon_dir.to_string_lossy().into_owned());
        } else if i == 0 {
            state.log.push(format!("Internal error: {} was not found!", addon_dir.display()));
        }
    }
    out
}

/// `_paths_with_extension_repos`: `(path, package)` pairs.
pub fn paths_with_extension_repos(state: &mut AddonUtilsState,
    is_dir: &dyn Fn(&Path) -> bool) -> Vec<(String, String)> {
    let mut addon_paths: Vec<(String, String)> =
        paths(state, is_dir).into_iter().map(|p| (p, String::new())).collect();
    for repo in &state.repos {
        if !repo.enabled || !is_dir(Path::new(&repo.directory)) { continue; }
        addon_paths.push((repo.directory.clone(),
            format!("{EXT_BASE_PKG_IDNAME}.{}", repo.module)));
    }
    addon_paths
}

// Fake modules -------------------------------------------------------------

/// Extract a `bl_info = {...}` literal's simple key/value pairs from
/// source text (ast.literal_eval stand-in for the common shapes).
pub fn parse_bl_info_literal(source: &str) -> Option<BlInfo> {
    let start = source.find("bl_info")?;
    let rest = &source[start..];
    let open = rest.find('{')?;
    let mut depth = 0i32;
    let mut end = None;
    for (i, c) in rest[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => { depth -= 1; if depth == 0 { end = Some(open + i); break; } }
            _ => {}
        }
    }
    let body = &rest[open + 1..end?];
    let mut info = BlInfo::new();
    for part in split_top_level(body) {
        let Some((key, value)) = part.split_once(':') else { continue };
        let key = key.trim().trim_matches(['"', '\'']).to_string();
        let value = value.trim();
        let parsed = if value.starts_with('"') || value.starts_with('\'') {
            BlInfoValue::Str(value.trim_matches(['"', '\'']).to_string())
        } else if value == "True" {
            BlInfoValue::Bool(true)
        } else if value == "False" {
            BlInfoValue::Bool(false)
        } else if value.starts_with('(') {
            BlInfoValue::Version(value.trim_matches(['(', ')', ' '])
                .split(',').filter_map(|v| v.trim().parse().ok()).collect())
        } else {
            continue;
        };
        info.insert(key, parsed);
    }
    Some(info)
}

fn split_top_level(body: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for c in body.chars() {
        match quote {
            Some(q) => {
                current.push(c);
                if c == q { quote = None; }
            }
            None => match c {
                '"' | '\'' => { quote = Some(c); current.push(c); }
                '(' | '[' | '{' => { depth += 1; current.push(c); }
                ')' | ']' | '}' => { depth -= 1; current.push(c); }
                ',' if depth == 0 => { parts.push(std::mem::take(&mut current)); }
                _ => current.push(c),
            },
        }
    }
    if !current.trim().is_empty() { parts.push(current); }
    parts
}

/// Speedy scan: lines from `bl_info` until the first blank line.
pub fn speedy_bl_info_source(content: &str) -> Option<String> {
    let mut lines = Vec::new();
    let mut started = false;
    for line in content.lines() {
        if !started {
            if line.starts_with("bl_info") { started = true; } else { continue; }
        }
        if line.trim_end().is_empty() { break; }
        lines.push(line);
    }
    if started { Some(lines.join("\n")) } else { None }
}

/// `_fake_module`. `read_file`/`mtime` are filesystem stand-ins;
/// extension modules delegate to the manifest path.
pub fn fake_module<F, M>(
    state: &mut AddonUtilsState,
    mod_name: &str,
    mod_path: &str,
    speedy: bool,
    read_file: &mut F,
    mtime: &M,
    manifest: Option<&HashMap<String, ManifestValue>>,
) -> Option<AddonModule>
where F: FnMut(&str) -> Result<String, String>, M: Fn(&str) -> f64 {
    if state.debug_python {
        state.log.push(format!("fake_module {mod_path} {mod_name}"));
    }
    if mod_name.starts_with(EXT_BASE_PKG_IDNAME_WITH_DOT) {
        return fake_module_from_extension(state, mod_name, mod_path, manifest, mtime);
    }
    let content = match read_file(mod_path) {
        Ok(c) => c,
        Err(ex) => {
            state.log.push(format!("Error opening file: {mod_path} {ex}"));
            return None;
        }
    };
    let data = if speedy {
        speedy_bl_info_source(&content).unwrap_or_default()
    } else {
        content
    };
    match parse_bl_info_literal(&data) {
        Some(bl_info) => Some(AddonModule {
            name: mod_name.into(), file: Some(mod_path.into()),
            time: mtime(mod_path), bl_info: Some(bl_info), ..Default::default()
        }),
        None => {
            state.log.push(format!(
                "Warning: add-on missing 'bl_info', this can cause poor performance!: {mod_path:?}"));
            None
        }
    }
}

/// `modules_refresh`. `module_names(path, package)` stands in for
/// `bpy.path.module_names`.
pub fn modules_refresh<F, M, N>(
    state: &mut AddonUtilsState,
    is_dir: &dyn Fn(&Path) -> bool,
    module_names: &N,
    read_file: &mut F,
    mtime: &M,
    manifest_for: &dyn Fn(&str, &str) -> Option<HashMap<String, ManifestValue>>,
) where
    F: FnMut(&str) -> Result<String, String>,
    M: Fn(&str) -> f64,
    N: Fn(&str, &str) -> Vec<(String, String)>,
{
    state.error_encoding = false;
    state.error_duplicates.clear();
    let mut modules_stale: HashSet<String> =
        state.addons_fake_modules.keys().cloned().collect();

    for (path, pkg_id) in paths_with_extension_repos(state, is_dir) {
        for (mod_name, mod_path) in module_names(&path, &pkg_id) {
            modules_stale.remove(&mod_name);
            let mut reload = false;
            if let Some(mod_) = state.addons_fake_modules.get(&mod_name).cloned() {
                if mod_.file.as_deref() != Some(mod_path.as_str()) {
                    state.log.push(format!(
                        "multiple addons with the same name:\n  {:?}\n  {:?}",
                        mod_.file, mod_path));
                    let name = match mod_.bl_info.as_ref().and_then(|i| i.get("name")) {
                        Some(BlInfoValue::Str(s)) => s.clone(),
                        _ => String::new(),
                    };
                    state.error_duplicates.push((
                        name, mod_.file.clone().unwrap_or_default(), mod_path.clone()));
                } else {
                    let (cached_time, metadata_path) = if pkg_id.is_empty() {
                        (mod_.time, mod_path.clone())
                    } else {
                        (mod_.time_manifest, mod_.file_manifest.clone().unwrap_or_default())
                    };
                    if cached_time != mtime(&metadata_path) {
                        state.log.push(format!(
                            "reloading addon meta-data: {mod_name} {metadata_path:?} (time-stamp change detected)"));
                        reload = true;
                    }
                }
            }
            if reload {
                state.addons_fake_modules.remove(&mod_name);
            }
            if !state.addons_fake_modules.contains_key(&mod_name) {
                let manifest = manifest_for(&mod_name, &mod_path);
                if let Some(module) = fake_module(state, &mod_name, &mod_path, true,
                    read_file, mtime, manifest.as_ref()) {
                    state.addons_fake_modules.insert(mod_name, module);
                }
            }
        }
    }
    for stale in modules_stale {
        state.addons_fake_modules.remove(&stale);
    }
}

/// `modules`: refresh if needed, sort by (name casefold, module name).
pub fn modules<F, M, N>(
    state: &mut AddonUtilsState,
    refresh: bool,
    is_dir: &dyn Fn(&Path) -> bool,
    module_names: &N,
    read_file: &mut F,
    mtime: &M,
    manifest_for: &dyn Fn(&str, &str) -> Option<HashMap<String, ManifestValue>>,
) -> Vec<AddonModule>
where
    F: FnMut(&str) -> Result<String, String>,
    M: Fn(&str) -> f64,
    N: Fn(&str, &str) -> Vec<(String, String)>,
{
    if refresh || state.modules_is_first {
        modules_refresh(state, is_dir, module_names, read_file, mtime, manifest_for);
        state.modules_is_first = false;
    }
    let mut items: Vec<(String, AddonModule)> =
        state.addons_fake_modules.clone().into_iter().collect();
    items.sort_by(|a, b| {
        let name_of = |item: &(String, AddonModule)| match
            item.1.bl_info.as_ref().and_then(|i| i.get("name")) {
            Some(BlInfoValue::Str(s)) if !s.is_empty() => s.to_lowercase(),
            _ => item.0.to_lowercase(),
        };
        name_of(a).cmp(&name_of(b)).then_with(|| a.0.cmp(&b.0))
    });
    items.into_iter().map(|(_, m)| m).collect()
}

// Check / enable / disable -------------------------------------------------

pub fn check(state: &mut AddonUtilsState, module_name: &str) -> (bool, bool) {
    let mut loaded_default = state.preferences_addons.iter().any(|m| m == module_name);
    let mod_ = state.sys_modules.get(module_name);
    let mut loaded_state = match mod_ {
        None => false,
        Some(m) => match m.addon_enabled {
            Some(v) => v,
            None => {
                state.log.push(format!(
                    "Warning: addon-module {module_name} found module but without \
                     '__addon_enabled__' field, possible name collision from file: {:?}",
                    m.file.as_deref().unwrap_or("<unknown>")));
                false
            }
        },
    };
    if let Some(m) = mod_ {
        if m.addon_persistent { loaded_default = true; }
        let _ = &mut loaded_state;
    }
    (loaded_default, loaded_state)
}

pub fn check_extension(module_name: &str) -> bool {
    module_name.starts_with(EXT_BASE_PKG_IDNAME_WITH_DOT)
}

pub fn addon_ensure(state: &mut AddonUtilsState, module_name: &str) {
    if !state.preferences_addons.iter().any(|m| m == module_name) {
        state.preferences_addons.push(module_name.into());
    }
}

pub fn addon_remove(state: &mut AddonUtilsState, module_name: &str) {
    state.preferences_addons.retain(|m| m != module_name);
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EnableOptions {
    pub default_set: bool,
    pub persistent: bool,
    pub refresh_handled: bool,
}

/// Import stand-in result for `enable`.
pub enum ImportOutcome {
    Module(AddonModule),
    /// `(error_name, message)` — ImportError with `ex.name`.
    ImportError(Option<String>, String),
    Error(String),
}

/// `enable`. `import_module`, `reload_module`, `file_exists`, `mtime` and
/// `extensions_refresh` are caller hooks; owner-id handling is recorded in
/// the log (use_owner rule preserved).
#[allow(clippy::too_many_arguments)]
pub fn enable<I, R, X>(
    state: &mut AddonUtilsState,
    module_name: &str,
    opts: EnableOptions,
    import_module: &mut I,
    reload_module: &mut R,
    file_exists: &dyn Fn(&str) -> bool,
    mtime: &dyn Fn(&str) -> f64,
    extensions_refresh: &mut X,
) -> Option<String>
where
    I: FnMut(&str) -> ImportOutcome,
    R: FnMut(&mut AddonModule) -> Result<(), String>,
    X: FnMut(&mut AddonUtilsState, Option<&str>),
{
    let is_extension = check_extension(module_name);
    if is_extension {
        if !opts.refresh_handled {
            extensions_refresh(state, Some(module_name));
        }
        if !state.extensions_incompatible.is_empty() {
            let rest = &module_name[EXT_BASE_PKG_IDNAME_WITH_DOT.len()..];
            let (repo, pkg) = match rest.split_once('.') {
                Some((r, p)) => (r.to_string(), p.to_string()),
                None => (rest.to_string(), String::new()),
            };
            if let Some(error) = state.extensions_incompatible.get(&(repo, pkg)).cloned() {
                state.log.push(format!("Extension {module_name} is incompatible ({error})"));
                return None;
            }
        }
    }

    // Reload if mtime changed; unregister first if enabled.
    let mut mod_file: Option<String> = None;
    if let Some(existing) = state.sys_modules.get(module_name).cloned() {
        if let Some(file) = &existing.file {
            if file_exists(file) {
                mod_file = Some(file.clone());
                if existing.addon_enabled == Some(true) {
                    let mut m = existing.clone();
                    if let Err(ex) = unregister_module(&mut m) {
                        state.log.push(format!("Exception in module unregister(): {file}"));
                        state.log.push(format!("traceback: {ex}"));
                        if is_extension && !opts.refresh_handled {
                            extensions_refresh(state, None);
                        }
                        return None;
                    }
                }
                if let Some(m) = state.sys_modules.get_mut(module_name) {
                    m.addon_enabled = Some(false);
                }
                if existing.time != mtime(file) {
                    state.log.push(format!("module changed on disk: {file:?} reloading..."));
                    let mut m = state.sys_modules.get(module_name).cloned().unwrap();
                    match reload_module(&mut m) {
                        Ok(()) => {
                            m.addon_enabled = Some(false);
                            state.sys_modules.insert(module_name.into(), m);
                        }
                        Err(ex) => {
                            state.log.push(format!("traceback: {ex}"));
                            state.sys_modules.remove(module_name);
                            if is_extension && !opts.refresh_handled {
                                extensions_refresh(state, None);
                            }
                            return None;
                        }
                    }
                }
            }
        }
    }

    if opts.default_set {
        addon_ensure(state, module_name);
    }

    // 1) import (inside RestrictBlend upstream).
    let mut module = match import_module(module_name) {
        ImportOutcome::Module(m) => m,
        ImportOutcome::ImportError(name, message) => {
            let msg = if name.as_deref() == Some(module_name) {
                format!("Add-on not loaded: \"{module_name}\", cause: {message}")
            } else if is_extension
                && name.as_ref().map(|n| module_name.starts_with(&format!("{n}."))).unwrap_or(false) {
                let repo_id = module_name[EXT_BASE_PKG_IDNAME_WITH_DOT.len()..]
                    .rsplit_once('.').map(|(r, _)| r.to_string()).unwrap_or_default();
                match state.repos.iter().find(|r| r.module == repo_id) {
                    None => format!(
                        "Add-on not loaded: \"{module_name}\", cause: extension repository \"{repo_id}\" doesn't exist"),
                    Some(repo) if !repo.enabled => format!(
                        "Add-on not loaded: \"{module_name}\", cause: extension repository \"{repo_id}\" is disabled"),
                    Some(_) => format!("Add-on not loaded: \"{module_name}\", cause: {message}"),
                }
            } else {
                message
            };
            // Default handle_error: short print for "Add-on " ImportErrors.
            if msg.starts_with("Add-on ") {
                state.log.push(msg);
            } else {
                state.log.push(format!("traceback: {msg}"));
            }
            if opts.default_set { addon_remove(state, module_name); }
            if is_extension && !opts.refresh_handled { extensions_refresh(state, None); }
            return None;
        }
        ImportOutcome::Error(ex) => {
            state.log.push(format!("traceback: {ex}"));
            if opts.default_set { addon_remove(state, module_name); }
            if is_extension && !opts.refresh_handled { extensions_refresh(state, None); }
            return None;
        }
    };
    if module.file.is_none() {
        state.log.push(format!(
            "Add-on not loaded: \"{module_name}\", cause: module loaded with no associated file, aborting!"));
        if opts.default_set { addon_remove(state, module_name); }
        if is_extension && !opts.refresh_handled { extensions_refresh(state, None); }
        return None;
    }
    mod_file = module.file.clone();
    module.time = mtime(mod_file.as_deref().unwrap());
    module.addon_enabled = Some(false);

    if is_extension {
        if let Some(bl_info) = &module.bl_info {
            if !bl_info.contains_key("_init") && state.debug_python {
                state.log.push(format!(
                    "Add-on \"{module_name}\" has a \"bl_info\" which will be ignored in favor of \"{EXT_MANIFEST_FILENAME_TOML}\""));
            }
        }
        module.bl_info = None;
    }

    // 2/3) register with owner id (core add-ons unconditionally enabled).
    let use_owner = is_extension || !ADDONS_HIDDEN_CORE.contains(&module_name);
    state.log.push(format!("owner_id={}", if use_owner { module_name } else { "" }));
    if let Some(ex) = &module.register_error {
        state.log.push(format!("Exception in module register(): {}",
            mod_file.as_deref().unwrap_or(module_name)));
        state.log.push(format!("traceback: {ex}"));
        state.sys_modules.remove(module_name);
        if opts.default_set { addon_remove(state, module_name); }
        if is_extension && !opts.refresh_handled { extensions_refresh(state, None); }
        return None;
    }

    module.addon_enabled = Some(true);
    module.addon_persistent = opts.persistent;
    if state.debug_python {
        state.log.push(format!("\taddon_utils.enable {}", module.name));
    }
    state.sys_modules.insert(module_name.into(), module);
    Some(module_name.into())
}

fn unregister_module(module: &mut AddonModule) -> Result<(), String> {
    match &module.unregister_error {
        Some(ex) => Err(ex.clone()),
        None => Ok(()),
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct DisableOptions {
    pub default_set: bool,
    pub refresh_handled: bool,
}

pub fn disable<X>(state: &mut AddonUtilsState, module_name: &str,
    opts: DisableOptions, extensions_refresh: &mut X)
where X: FnMut(&mut AddonUtilsState, Option<&str>) {
    let present = state.sys_modules.contains_key(module_name);
    let enabled = state.sys_modules.get(module_name)
        .map(|m| m.addon_enabled != Some(false)).unwrap_or(false);
    if present && enabled {
        let mut module = state.sys_modules.get(module_name).cloned().unwrap();
        module.addon_enabled = Some(false);
        module.addon_persistent = false;
        if let Err(ex) = unregister_module(&mut module) {
            state.log.push(format!("Exception in module unregister(): {:?}",
                module.file.as_deref().unwrap_or(module_name)));
            state.log.push(format!("traceback: {ex}"));
        }
        state.sys_modules.insert(module_name.into(), module);
    } else {
        state.log.push(format!("addon_utils.disable: {module_name} not {}",
            if !present { "loaded" } else { "enabled" }));
    }
    if opts.default_set {
        addon_remove(state, module_name);
    }
    if !opts.refresh_handled {
        extensions_refresh(state, None);
    }
    if state.debug_python {
        state.log.push(format!("\taddon_utils.disable {module_name}"));
    }
}

/// `reset_all` decision pass: returns `(module, action)` where action is
/// "enable"/"disable"/"reload"/"pass" per module, applying check logic.
pub fn reset_all_plan(
    state: &mut AddonUtilsState,
    discovered: &[(String, String)], // (mod_name, pkg_id)
    reload_scripts: bool,
) -> Vec<(String, &'static str)> {
    state.modules_is_first = true;
    state.addons_fake_modules.clear();
    let mut plan = Vec::new();
    for (mod_name, pkg_id) in discovered {
        let _ = pkg_id;
        let (is_enabled, is_loaded) = check(state, mod_name);
        if reload_scripts && state.sys_modules.contains_key(mod_name) {
            plan.push((mod_name.clone(), "reload"));
        }
        if is_enabled == is_loaded {
            plan.push((mod_name.clone(), "pass"));
        } else if is_enabled {
            plan.push((mod_name.clone(), "enable"));
        } else {
            state.log.push(format!("\taddon_utils.reset_all unloading {mod_name}"));
            plan.push((mod_name.clone(), "disable"));
        }
    }
    plan
}

pub fn disable_all<X>(state: &mut AddonUtilsState, extensions_refresh: &mut X)
where X: FnMut(&mut AddonUtilsState, Option<&str>) {
    // Collect first (dict may change while disabling); direct __dict__
    // access upstream avoids third-party __getattr__.
    let addon_modules: Vec<String> = state.sys_modules.iter()
        .filter(|(_, m)| m.addon_enabled == Some(true))
        .map(|(name, _)| name.clone()).collect();
    for mod_name in addon_modules {
        if state.sys_modules.get(&mod_name)
            .map(|m| m.addon_enabled == Some(true)).unwrap_or(false) {
            disable(state, &mod_name,
                DisableOptions { default_set: false, refresh_handled: true },
                extensions_refresh);
        }
    }
}

// bl_info ------------------------------------------------------------------

pub fn blender_manual_url_prefix(language_code: &str, version: (u32, u32)) -> String {
    format!("https://docs.blender.org/manual/{language_code}/{}.{}", version.0, version.1)
}

/// Strip maintainer e-mail: `re.sub(r"\s*<.*?>", "", author)`.
pub fn strip_author_email(author: &str) -> String {
    let mut out = String::new();
    let mut chars = author.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '<' {
            // Drop preceding whitespace already emitted.
            while out.ends_with(|ch: char| ch.is_whitespace()) { out.pop(); }
            for inner in chars.by_ref() {
                if inner == '>' { break; }
            }
        } else {
            out.push(c);
        }
    }
    out
}

pub fn module_bl_info(
    state: &mut AddonUtilsState,
    module: &mut AddonModule,
    info_basis: Option<BlInfo>,
    manifest: Option<&HashMap<String, ManifestValue>>,
    manual_language_code: &str,
    blender_version: (u32, u32),
) -> BlInfo {
    let basis = info_basis.unwrap_or_else(bl_info_basis);
    let mut addon_info = module.bl_info.clone().unwrap_or_default();
    if addon_info.contains_key("_init") {
        return addon_info;
    }
    if addon_info.is_empty() {
        if module.name.starts_with(EXT_BASE_PKG_IDNAME_WITH_DOT) {
            let (info, filepath_toml) = bl_info_from_extension(
                state, &module.name, module.file.as_deref().unwrap_or(""), manifest);
            match info {
                Some(info) => addon_info = info,
                None => {
                    state.log.push(format!(
                        "module_bl_info: failed to extract meta-data from {filepath_toml}"));
                    addon_info = BlInfo::new();
                }
            }
        }
        module.bl_info = Some(addon_info.clone());
    }
    for (key, value) in &basis {
        addon_info.entry(key.clone()).or_insert_with(|| value.clone());
    }
    if matches!(addon_info.get("name"), Some(BlInfoValue::Str(s)) if s.is_empty())
        || !addon_info.contains_key("name") {
        addon_info.insert("name".into(), BlInfoValue::Str(module.name.clone()));
    }
    if let Some(BlInfoValue::Str(doc_url)) = addon_info.get("doc_url").cloned() {
        if doc_url.contains("{BLENDER_MANUAL_URL}") {
            addon_info.insert("doc_url".into(), BlInfoValue::Str(doc_url.replace(
                "{BLENDER_MANUAL_URL}",
                &blender_manual_url_prefix(manual_language_code, blender_version))));
        }
    }
    if let Some(BlInfoValue::Str(author)) = addon_info.get("author").cloned() {
        addon_info.insert("author".into(), BlInfoValue::Str(strip_author_email(&author)));
    }
    addon_info.insert("_init".into(), BlInfoValue::None);
    module.bl_info = Some(addon_info.clone());
    addon_info
}

// Stale file handling --------------------------------------------------------

pub fn stale_pending_filepath(config_dir: &str) -> PathBuf {
    Path::new(config_dir).join("stale-pending")
}

/// `_stale_file_directory_iter`.
pub fn stale_file_directory_iter(
    state: &AddonUtilsState,
    addon_paths: &[String],
    extensions_dir: &str,
    app_templates_user_dir: &str,
) -> Vec<String> {
    let mut out: Vec<String> = state.repos.iter()
        .filter(|r| r.enabled && r.source != "SYSTEM")
        .map(|r| r.directory.clone()).collect();
    // Skip addons_core (first path).
    out.extend(addon_paths.iter().skip(1).cloned());
    out.push(Path::new(extensions_dir).join(".local").to_string_lossy().into_owned());
    out.push(app_templates_user_dir.to_string());
    out
}

/// Stale-files state stand-in (`StaleFiles`).
#[derive(Debug, Default, Clone)]
pub struct StaleFiles {
    pub base_directory: String,
    pub stale_filename: String,
    pub debug: bool,
    pub paths: Vec<String>,
    pub modified: bool,
}

impl StaleFiles {
    pub fn new(base_directory: &str, debug: bool) -> Self {
        StaleFiles { base_directory: base_directory.into(),
            stale_filename: STALE_FILENAME.into(), debug, ..Default::default() }
    }
    pub fn is_empty(&self) -> bool { self.paths.is_empty() }
    pub fn is_modified(&self) -> bool { self.modified }
    /// Only paths within the base directory may be staged (data-loss guard).
    pub fn state_load_add_and_store(&mut self, paths: &[String]) -> bool {
        let mut changed = false;
        for path in paths {
            if Path::new(path).starts_with(&self.base_directory)
                && !self.paths.contains(path) {
                self.paths.push(path.clone());
                changed = true;
            }
        }
        self.modified = changed;
        changed
    }
    pub fn state_load_remove_and_store(&mut self, paths: &[String]) -> bool {
        let before = self.paths.len();
        self.paths.retain(|p| !paths.contains(p));
        self.modified = self.paths.len() != before;
        self.modified
    }
    pub fn state_remove_all(&mut self, remove: &dyn Fn(&str) -> bool) {
        self.paths.retain(|p| !remove(p));
        self.modified = true;
    }
}

pub fn stale_pending_stage_paths(
    state: &mut AddonUtilsState,
    path_base: &str,
    paths: &[String],
    handle: &mut StaleFiles,
) -> bool {
    if handle.state_load_add_and_store(paths) {
        // Force clearing stale files on next restart.
        state.log.push("stale-pending staged".into());
        true
    } else {
        false
    }
}

pub fn stale_pending_remove_paths(
    _state: &mut AddonUtilsState,
    _path_base: &str,
    paths: &[String],
    handle: &mut StaleFiles,
) -> bool {
    handle.state_load_remove_and_store(paths)
}

// Extension compat cache -----------------------------------------------------

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CompatCache {
    pub blender_id: String,
    /// `(repo_module, pkg_id, manifest_time, manifest_size)`.
    pub filesystem: Vec<(String, String, f64, u64)>,
    pub incompatible: HashMap<(String, String), String>,
}

pub fn extension_repos_module_to_directory_map(state: &AddonUtilsState)
    -> HashMap<String, String> {
    state.repos.iter().filter(|r| r.enabled)
        .map(|r| (r.module.clone(), r.directory.clone())).collect()
}

pub fn extension_compat_cache_update_needed(
    state: &AddonUtilsState,
    cache: &CompatCache,
    blender_id: &str,
    extensions_enabled: &HashSet<(String, String)>,
    stat: &dyn Fn(&Path) -> Option<(f64, u64)>,
    print_debug: &mut Option<&mut dyn FnMut(String)>,
) -> bool {
    let mut debug = |msg: String| {
        if let Some(f) = print_debug.as_deref_mut() { f(msg); }
    };
    if cache.blender_id != blender_id {
        debug("blender changed".into());
        return true;
    }
    if cache.filesystem.len() != extensions_enabled.len() {
        debug(format!("length changes ({} -> {}).",
            cache.filesystem.len(), extensions_enabled.len()));
        return true;
    }
    let repos = extension_repos_module_to_directory_map(state);
    for (repo_module, pkg_id, cache_time, cache_size) in &cache.filesystem {
        if !extensions_enabled.contains(&(repo_module.clone(), pkg_id.clone())) {
            debug(format!("\"{repo_module}.{pkg_id}\" no longer enabled."));
            return true;
        }
        let manifest = repos.get(repo_module)
            .map(|dir| Path::new(dir).join(pkg_id).join(EXT_MANIFEST_FILENAME_TOML));
        let (test_time, test_size) = manifest.as_ref()
            .and_then(|p| stat(p)).unwrap_or((0.0, 0));
        if *cache_time != test_time {
            debug(format!("\"{repo_module}.{pkg_id}\" time changed ({cache_time} -> {test_time})."));
            return true;
        }
        if *cache_size != test_size {
            debug(format!("\"{repo_module}.{pkg_id}\" size changed ({cache_size} -> {test_size})."));
            return true;
        }
    }
    false
}

/// `_extension_compat_cache_create`; `compatible_or_error` stands in for
/// `bl_pkg.manifest_compatible_with_wheel_data_or_error`.
pub fn extension_compat_cache_create(
    state: &AddonUtilsState,
    blender_id: &str,
    extensions_enabled: &HashSet<(String, String)>,
    stat: &dyn Fn(&Path) -> Option<(f64, u64)>,
    compatible_or_error: &dyn Fn(&Path, &str, &str, &str) -> Option<String>,
) -> CompatCache {
    let repos = extension_repos_module_to_directory_map(state);
    let mut cache = CompatCache { blender_id: blender_id.into(), ..Default::default() };
    let mut sorted: Vec<_> = extensions_enabled.iter().collect();
    sorted.sort();
    for (repo_module, pkg_id) in sorted {
        let repo_directory = repos.get(repo_module).cloned().unwrap_or_default();
        let manifest = if repo_directory.is_empty() {
            None
        } else {
            Some(Path::new(&repo_directory).join(pkg_id).join(EXT_MANIFEST_FILENAME_TOML))
        };
        let (test_time, test_size) = match manifest.as_ref().and_then(|p| stat(p)) {
            Some((time, size)) => {
                if let Some(error) = compatible_or_error(
                    manifest.as_ref().unwrap(), repo_module, pkg_id, &repo_directory) {
                    cache.incompatible.insert((repo_module.clone(), pkg_id.clone()), error);
                }
                (time, size)
            }
            None => (0.0, 0),
        };
        cache.filesystem.push((repo_module.clone(), pkg_id.clone(), test_time, test_size));
    }
    cache
}

/// Enabled extension `(repo_module, pkg_id)` set from preferences + pending.
pub fn extensions_enabled_set(state: &AddonUtilsState, pending: Option<&[String]>)
    -> HashSet<(String, String)> {
    let mut out = HashSet::new();
    let mut add = |module_name: &str| {
        if check_extension(module_name) {
            let rest = &module_name[EXT_BASE_PKG_IDNAME_WITH_DOT.len()..];
            let (repo, pkg) = match rest.split_once('.') {
                Some((r, p)) => (r.to_string(), p.to_string()),
                None => (rest.to_string(), String::new()),
            };
            out.insert((repo, pkg));
        }
    };
    for module in &state.preferences_addons { add(module); }
    if let Some(pending) = pending {
        for module in pending { add(module); }
    }
    out
}

// Extension manifest / bl_info ------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum ManifestValue { Str(String), Other }

pub fn version_int_left_digits(x: &str) -> u32 {
    let digits: String = x.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().unwrap_or(0)
}

pub fn bl_info_from_extension(
    state: &mut AddonUtilsState,
    _mod_name: &str,
    mod_path: &str,
    manifest: Option<&HashMap<String, ManifestValue>>,
) -> (Option<BlInfo>, String) {
    let filepath_toml = Path::new(mod_path).parent()
        .map(|p| p.join(EXT_MANIFEST_FILENAME_TOML).to_string_lossy().into_owned())
        .unwrap_or_else(|| EXT_MANIFEST_FILENAME_TOML.into());
    let Some(data) = manifest else {
        state.log.push(format!(
            "Warning: add-on missing manifest, this can cause poor performance!: {filepath_toml:?}"));
        return (None, filepath_toml);
    };
    let mut bl_info = bl_info_basis();
    let get_str = |key: &str| match data.get(key) {
        Some(ManifestValue::Str(s)) => Some(s.clone()),
        _ => None,
    };
    // name (required string)
    match get_str("name") {
        Some(v) => { bl_info.insert("name".into(), BlInfoValue::Str(v)); }
        None => {
            state.log.push(format!("Error: missing \"name\" in {filepath_toml}"));
            return (None, filepath_toml);
        }
    }
    // version (required semver-ish; third component left-digits)
    match get_str("version") {
        Some(v) => {
            let parts: Vec<&str> = v.splitn(3, '.').collect();
            let mut version = Vec::new();
            let mut ok = true;
            for (i, part) in parts.iter().enumerate() {
                if i < 2 {
                    match part.parse::<u32>() {
                        Ok(n) => version.push(n),
                        Err(_) => { ok = false; break; }
                    }
                } else {
                    version.push(version_int_left_digits(part));
                }
            }
            if !ok {
                state.log.push(format!(
                    "Error: \"version\" is not a semantic version (X.Y.Z) in {filepath_toml}"));
                return (None, filepath_toml);
            }
            bl_info.insert("version".into(), BlInfoValue::Version(version));
        }
        None => {
            state.log.push(format!("Error: missing \"version\" in {filepath_toml}"));
            return (None, filepath_toml);
        }
    }
    // blender_version_min (required)
    match get_str("blender_version_min") {
        Some(v) => {
            let parsed: Result<Vec<u32>, _> =
                v.split('.').map(|p| p.parse::<u32>()).collect();
            match parsed {
                Ok(version) => { bl_info.insert("blender".into(), BlInfoValue::Version(version)); }
                Err(ex) => {
                    state.log.push(format!("Error: {ex} in \"blender_version_min\" {filepath_toml}"));
                    return (None, filepath_toml);
                }
            }
        }
        None => {
            state.log.push(format!("Error: missing \"blender_version_min\" in {filepath_toml}"));
            return (None, filepath_toml);
        }
    }
    // tagline (warning only)
    match get_str("tagline") {
        Some(v) => { bl_info.insert("description".into(), BlInfoValue::Str(v)); }
        None => state.log.push(format!("Warning: missing \"tagline\" in {filepath_toml}")),
    }
    // maintainer (required)
    match get_str("maintainer") {
        Some(v) => { bl_info.insert("author".into(), BlInfoValue::Str(v)); }
        None => {
            state.log.push(format!("Error: missing \"author\" in {filepath_toml}"));
            return (None, filepath_toml);
        }
    }
    bl_info.insert("category".into(), BlInfoValue::Str("Development".into()));
    (Some(bl_info), filepath_toml)
}

pub fn fake_module_from_extension(
    state: &mut AddonUtilsState,
    mod_name: &str,
    mod_path: &str,
    manifest: Option<&HashMap<String, ManifestValue>>,
    mtime: &dyn Fn(&str) -> f64,
) -> Option<AddonModule> {
    let (bl_info, filepath_toml) = bl_info_from_extension(state, mod_name, mod_path, manifest);
    let bl_info = bl_info?;
    Some(AddonModule {
        name: mod_name.into(),
        file: Some(mod_path.into()),
        time: mtime(mod_path),
        file_manifest: Some(filepath_toml.clone()),
        time_manifest: mtime(&filepath_toml),
        bl_info: Some(bl_info),
        ..Default::default()
    })
}

pub fn extension_module_name_decompose(package: &str) -> Result<(String, String), String> {
    if !package.starts_with(EXT_BASE_PKG_IDNAME_WITH_DOT) {
        return Err("The \"package\" does not name an extension".into());
    }
    let rest = &package[EXT_BASE_PKG_IDNAME_WITH_DOT.len()..];
    let (repo_module, pkg_idname) = match rest.split_once('.') {
        Some((r, p)) => (r, p),
        None => (rest, ""),
    };
    if repo_module.is_empty() || pkg_idname.is_empty() {
        return Err("The \"package\" is expected to be a module name containing 3 components".into());
    }
    if pkg_idname.contains('.') {
        return Err(format!(
            "The \"package\" is expected to be a module name containing 3 components, found {}",
            pkg_idname.matches('.').count() + 3));
    }
    let is_identifier = |s: &str| {
        !s.is_empty()
            && s.chars().next().map(|c| c.is_alphabetic() || c == '_').unwrap_or(false)
            && s.chars().all(|c| c.is_alphanumeric() || c == '_')
    };
    if !is_identifier(repo_module) || !is_identifier(pkg_idname) {
        return Err("The \"package\" contains non-identifier characters".into());
    }
    Ok((repo_module.into(), pkg_idname.into()))
}

pub fn extension_preferences_idmap(state: &AddonUtilsState)
    -> (HashMap<usize, String>, HashMap<usize, String>) {
    let mut enabled = HashMap::new();
    let mut disabled = HashMap::new();
    for repo in &state.repos {
        if repo.enabled {
            enabled.insert(repo.pointer, repo.module.clone());
        } else {
            disabled.insert(repo.pointer, repo.module.clone());
        }
    }
    (enabled, disabled)
}

pub fn extension_dirpath_from_preferences(state: &AddonUtilsState) -> HashMap<String, String> {
    state.repos.iter().filter(|r| r.enabled)
        .map(|r| (r.module.clone(), r.directory.clone())).collect()
}

pub fn extension_dirpath_from_handle(handle: &ModuleHandle) -> HashMap<String, String> {
    handle.submodules.iter().cloned().collect()
}

// Repo sync ------------------------------------------------------------------

#[derive(Debug, Default, Clone, PartialEq)]
pub struct RepoSyncPlan {
    pub submodules_add: Vec<(String, String)>,
    pub submodules_del: Vec<String>,
    pub submodules_rename_module: Vec<(String, String)>,
    pub submodules_rename_dirpath: Vec<(String, String)>,
    pub submodules_del_disabled: Vec<String>,
    pub submodules_rename_module_disabled: Vec<(String, String)>,
}

/// Diff computation of `_initialize_extension_repos_post`.
pub fn extension_repos_diff(
    repos_info_prev: &HashMap<String, String>,
    repos_info_next: &HashMap<String, String>,
    idmap_prev: &HashMap<usize, String>,
    idmap_prev_disabled: &HashMap<usize, String>,
    idmap_next: &HashMap<usize, String>,
    idmap_next_disabled: &HashMap<usize, String>,
    do_addons: bool,
) -> RepoSyncPlan {
    let mut plan = RepoSyncPlan::default();
    let idmap_prev: HashMap<usize, String> = idmap_prev.iter()
        .filter(|(_, module_id)| repos_info_prev.contains_key(*module_id))
        .map(|(k, v)| (*k, v.clone())).collect();
    let next_reverse: HashMap<&String, &usize> =
        idmap_next.iter().map(|(k, v)| (v, k)).collect();

    let mut renamed_prev: HashSet<String> = HashSet::new();
    let mut renamed_next: HashSet<String> = HashSet::new();
    for (module_id_next, dirpath_next) in repos_info_next {
        let Some(repo_id) = next_reverse.get(module_id_next) else { continue };
        let Some(module_id_prev) = idmap_prev.get(repo_id) else { continue };
        if module_id_next != module_id_prev {
            plan.submodules_rename_module
                .push((module_id_prev.clone(), module_id_next.clone()));
            renamed_prev.insert(module_id_prev.clone());
            renamed_next.insert(module_id_next.clone());
        }
        if repos_info_prev.get(module_id_prev) != Some(dirpath_next) {
            plan.submodules_rename_dirpath
                .push((module_id_next.clone(), dirpath_next.clone()));
        }
    }
    for (module_id, dirpath) in repos_info_next {
        if !repos_info_prev.contains_key(module_id) && !renamed_next.contains(module_id) {
            plan.submodules_add.push((module_id.clone(), dirpath.clone()));
        }
    }
    for module_id in repos_info_prev.keys() {
        if !repos_info_next.contains_key(module_id) && !renamed_prev.contains(module_id) {
            plan.submodules_del.push(module_id.clone());
        }
    }
    if do_addons {
        for (repo_id_prev, module_id_prev) in idmap_prev_disabled {
            if !idmap_next_disabled.contains_key(repo_id_prev)
                && !idmap_next.contains_key(repo_id_prev) {
                plan.submodules_del_disabled.push(module_id_prev.clone());
            }
        }
        for (repo_id_next, module_id_next) in idmap_next_disabled {
            if let Some(module_id_prev) = idmap_prev_disabled.get(repo_id_next) {
                if module_id_next != module_id_prev {
                    plan.submodules_rename_module_disabled
                        .push((module_id_prev.clone(), module_id_next.clone()));
                }
            }
        }
    }
    plan.submodules_add.sort();
    plan.submodules_del.sort();
    plan.submodules_rename_module.sort();
    plan.submodules_rename_dirpath.sort();
    plan.submodules_del_disabled.sort();
    plan.submodules_rename_module_disabled.sort();
    plan
}

/// Apply a sync plan to the module handle (post addons-prepare step).
pub fn apply_repo_sync(handle: &mut ModuleHandle, plan: &RepoSyncPlan) {
    for module_id in &plan.submodules_del {
        handle.unregister_submodule(module_id);
    }
    for (module_id, dirpath) in &plan.submodules_add {
        handle.register_submodule(module_id, dirpath);
    }
    for (prev, next) in &plan.submodules_rename_module {
        handle.rename_submodule(prev, next);
    }
    for (module_id, dirpath) in &plan.submodules_rename_dirpath {
        handle.rename_directory(module_id, dirpath);
    }
}

/// `_initialize_extensions_site_packages` path computation.
pub fn extensions_site_packages_path(extensions_directory: &str, python_version: (u32, u32))
    -> PathBuf {
    Path::new(extensions_directory).join(".local").join("lib")
        .join(format!("python{}.{}", python_version.0, python_version.1))
        .join("site-packages")
}

pub fn is_first_reset(state: &mut AddonUtilsState) {
    state.warnings_is_first = true;
    state.modules_is_first = true;
}

/// `_extensions_warnings_get` policy check over stand-in module files:
/// extension top-level modules loaded by other modules / sys.path entries
/// inside extension directories.
pub fn extensions_warnings_compute(
    modules: &[(String, String)], // (module_name, module_file)
    sys_path: &[String],
    dirs_skip_expected: &[String],
) -> HashMap<String, Vec<String>> {
    let mut warnings: HashMap<String, Vec<String>> = HashMap::new();
    let mut extensions_directory_map: HashMap<String, String> = HashMap::new();
    let mut modules_other: Vec<(String, String)> = Vec::new();

    for (module_name, module_file) in modules {
        if module_name == "__main__" || module_file.is_empty() { continue; }
        if dirs_skip_expected.iter().any(|d| module_file.starts_with(d)) { continue; }
        if module_name.starts_with(EXT_BASE_PKG_IDNAME_WITH_DOT) {
            if module_name[EXT_BASE_PKG_IDNAME_WITH_DOT.len()..].contains('.') {
                if module_name.matches('.').count() > 2 { continue; }
                let dir = Path::new(module_file).parent()
                    .map(|p| format!("{}/", p.display())).unwrap_or_default();
                extensions_directory_map.insert(module_name.clone(), dir);
            }
        } else {
            modules_other.push((module_name.clone(), module_file.clone()));
        }
    }

    if !extensions_directory_map.is_empty() {
        for (other_name, other_file) in &modules_other {
            for (module_name, module_dirpath) in &extensions_directory_map {
                if other_file.starts_with(module_dirpath) {
                    warnings.entry(module_name.clone()).or_default().push(format!(
                        "Policy violation with top level module: {other_name}"));
                    break;
                }
            }
        }
        for path in sys_path {
            if dirs_skip_expected.iter().any(|d| path.starts_with(d)) { continue; }
            for (module_name, module_dirpath) in &extensions_directory_map {
                let trimmed = module_dirpath.trim_end_matches('/');
                if path == trimmed || path.starts_with(module_dirpath) {
                    let rel = path.strip_prefix(trimmed).unwrap_or(path)
                        .trim_start_matches('/');
                    warnings.entry(module_name.clone()).or_default().push(format!(
                        "Policy violation with sys.path: ./{rel}"));
                    break;
                }
            }
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> HashMap<String, ManifestValue> {
        HashMap::from([
            ("name".into(), ManifestValue::Str("My Ext".into())),
            ("version".into(), ManifestValue::Str("1.2.3-beta".into())),
            ("blender_version_min".into(), ManifestValue::Str("4.2.0".into())),
            ("tagline".into(), ManifestValue::Str("Does things".into())),
            ("maintainer".into(), ManifestValue::Str("Jane <jane@example.com>".into())),
        ])
    }

    #[test]
    fn bl_info_parse_and_basis() {
        let src = "bl_info = {\n    \"name\": \"Test\",\n    \"version\": (1, 0),\n}\n\nimport bpy\n";
        let info = parse_bl_info_literal(&speedy_bl_info_source(src).unwrap()).unwrap();
        assert_eq!(info["name"], BlInfoValue::Str("Test".into()));
        assert_eq!(info["version"], BlInfoValue::Version(vec![1, 0]));
        assert_eq!(strip_author_email("Jane <jane@example.com>"), "Jane");
        assert_eq!(version_int_left_digits("3-beta"), 3);
    }

    #[test]
    fn extension_bl_info() {
        let mut state = AddonUtilsState::new();
        let (info, _) = bl_info_from_extension(&mut state,
            "bl_ext.repo.my_ext", "/repos/repo/my_ext/__init__.py", Some(&manifest()));
        let info = info.unwrap();
        assert_eq!(info["version"], BlInfoValue::Version(vec![1, 2, 3]));
        assert_eq!(info["category"], BlInfoValue::Str("Development".into()));
        assert_eq!(extension_module_name_decompose("bl_ext.repo.my_ext").unwrap(),
            ("repo".into(), "my_ext".into()));
        assert!(extension_module_name_decompose("bl_ext.repo").is_err());
        assert!(check_extension("bl_ext.repo.my_ext"));
    }

    #[test]
    fn enable_disable_check() {
        let mut state = AddonUtilsState::new();
        let mut import = |name: &str| ImportOutcome::Module(AddonModule {
            name: name.into(), file: Some(format!("/addons/{name}.py")), ..Default::default()
        });
        let mut reload = |_: &mut AddonModule| Ok(());
        let mut refresh = |_: &mut AddonUtilsState, _: Option<&str>| {};
        let enabled = enable(&mut state, "my_addon",
            EnableOptions { default_set: true, persistent: false, refresh_handled: true },
            &mut import, &mut reload, &|_| true, &|_| 1.0, &mut refresh);
        assert_eq!(enabled.as_deref(), Some("my_addon"));
        assert_eq!(check(&mut state, "my_addon"), (true, true));
        disable(&mut state, "my_addon",
            DisableOptions { default_set: true, refresh_handled: true }, &mut refresh);
        assert_eq!(check(&mut state, "my_addon"), (false, false));
    }

    #[test]
    fn compat_cache_and_repo_diff() {
        let mut state = AddonUtilsState::new();
        state.repos.push(ExtensionRepo { module: "repo".into(),
            directory: "/repos/repo".into(), enabled: true, ..Default::default() });
        let enabled: HashSet<(String, String)> =
            HashSet::from([("repo".into(), "my_ext".into())]);
        let cache = extension_compat_cache_create(&state, "blender-4.2", &enabled,
            &|_| Some((10.0, 100)), &|_, _, _, _| None);
        assert!(cache.incompatible.is_empty());
        let mut debug = None;
        assert!(!extension_compat_cache_update_needed(&state, &cache, "blender-4.2",
            &enabled, &|_| Some((10.0, 100)), &mut debug));
        assert!(extension_compat_cache_update_needed(&state, &cache, "blender-4.3",
            &enabled, &|_| Some((10.0, 100)), &mut debug));

        let plan = extension_repos_diff(
            &HashMap::from([("old".into(), "/old".into())]),
            &HashMap::from([("new".into(), "/new".into())]),
            &HashMap::from([(1usize, "old".into())]),
            &HashMap::new(),
            &HashMap::from([(1usize, "new".into())]),
            &HashMap::new(),
            true,
        );
        assert_eq!(plan.submodules_rename_module, [("old".into(), "new".into())]);
    }

    #[test]
    fn stale_guard() {
        let mut handle = StaleFiles::new("/ext/repo", false);
        assert!(handle.state_load_add_and_store(&["/ext/repo/pkg/file.dll".into()]));
        assert!(!handle.state_load_add_and_store(&["/etc/passwd".into()]));
        assert_eq!(handle.paths.len(), 1);
    }
}
