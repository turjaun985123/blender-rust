//! Rust conversion of upstream Blender file `scripts/modules/bl_app_template_utils.py`.
//! Like `addon_utils`, except only one app template is active at a time.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_app_template_utils.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 177;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy preferences/app, RestrictBlend and Python module import omitted (template modules are caller-supplied stand-ins); enable/disable/activate/reset logic implemented";

pub const ALL: &[&str] = &["activate", "import_from_path", "import_from_id", "reset"];

use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct TemplateModule {
    pub name: String,
    pub file: Option<String>,
    pub template_enabled: bool,
    pub register_error: Option<String>,
    pub unregister_error: Option<String>,
    pub register_calls: usize,
    pub unregister_calls: usize,
}

impl TemplateModule {
    pub fn new(name: &str) -> Self {
        TemplateModule { name: name.into(), file: None, template_enabled: false,
            register_error: None, unregister_error: None, register_calls: 0, unregister_calls: 0 }
    }
    fn register(&mut self) -> Result<(), String> {
        self.register_calls += 1;
        match &self.register_error { Some(e) => Err(e.clone()), None => Ok(()) }
    }
    fn unregister(&mut self) -> Result<(), String> {
        self.unregister_calls += 1;
        match &self.unregister_error { Some(e) => Err(e.clone()), None => Ok(()) }
    }
}

/// `_app_template["id"]` plus `_modules` (`None` = loaded, no module).
#[derive(Debug, Default)]
pub struct AppTemplateState {
    pub app_template_id: String,
    pub modules: HashMap<String, Option<TemplateModule>>,
    pub debug_python: bool,
    pub log: Vec<String>,
}

/// `Err((is_module_not_found, missing_name, message))`.
pub type ImportResult = Result<Option<TemplateModule>, (bool, String, String)>;

pub fn module_name_from_path(path: &str) -> Option<String> {
    let parts: Vec<&str> = path.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    if parts.len() < 2 { return None; }
    Some(format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1]))
}

pub fn import_from_path<F: FnMut(&str) -> ImportResult>(
    path: &str, ignore_not_found: bool, import: &mut F) -> ImportResult {
    let module_name = module_name_from_path(path)
        .ok_or_else(|| (false, String::new(), format!("bad template path {path:?}")))?;
    match import(&module_name) {
        Err((true, missing, _)) if ignore_not_found && missing == module_name => Ok(None),
        other => other,
    }
}

pub fn import_from_id<F, E>(template_id: &str, ignore_not_found: bool, paths: &[String],
    init_exists: &mut E, import: &mut F) -> ImportResult
where F: FnMut(&str) -> ImportResult, E: FnMut(&str) -> bool {
    let Some(path) = paths.first() else {
        if ignore_not_found { return Ok(None); }
        return Err((false, String::new(), format!("{template_id:?} template not found!")));
    };
    if ignore_not_found && !init_exists(path) { return Ok(None); }
    import_from_path(path, ignore_not_found, import)
}

/// `_enable`: import then register, undoing on failure.
pub fn enable<F, E>(state: &mut AppTemplateState, template_id: &str, ignore_not_found: bool,
    paths: &[String], init_exists: &mut E, import: &mut F) -> bool
where F: FnMut(&str) -> ImportResult, E: FnMut(&str) -> bool {
    let imported = import_from_id(template_id, ignore_not_found, paths, init_exists, import);
    let mut module = match imported {
        Ok(Some(m)) => m,
        Ok(None) => { state.modules.insert(template_id.into(), None); return false; }
        Err((_, _, msg)) => { state.log.push(format!("traceback: {msg}")); return false; }
    };
    module.template_enabled = false;
    if let Err(ex) = module.register() {
        state.log.push(format!("Exception in module register(): {:?}",
            module.file.as_deref().unwrap_or(template_id)));
        state.log.push(format!("traceback: {ex}"));
        state.modules.remove(template_id);
        return false;
    }
    module.template_enabled = true;
    if state.debug_python {
        state.log.push(format!("\tapp_template_utils.enable {}", module.name));
    }
    state.modules.insert(template_id.into(), Some(module));
    true
}

/// `_disable`.
pub fn disable(state: &mut AppTemplateState, template_id: &str) {
    match state.modules.get_mut(template_id) {
        Some(None) => { state.modules.remove(template_id); }
        Some(Some(module)) => {
            module.template_enabled = false;
            if let Err(ex) = module.unregister() {
                let file = module.file.clone().unwrap_or_else(|| template_id.into());
                state.log.push(format!("Exception in module unregister(): {file:?}"));
                state.log.push(format!("traceback: {ex}"));
            }
        }
        None => state.log.push(format!("\tapp_template_utils.disable: {template_id} not loaded.")),
    }
    if state.debug_python {
        state.log.push(format!("\tapp_template_utils.disable {template_id}"));
    }
}

pub fn activate<F, E>(state: &mut AppTemplateState, template_id: Option<&str>,
    reload_scripts: bool, paths_for: &dyn Fn(&str) -> Vec<String>,
    init_exists: &mut E, import: &mut F)
where F: FnMut(&str) -> ImportResult, E: FnMut(&str) -> bool {
    let prev = state.app_template_id.clone();
    let next = template_id.unwrap_or("");
    if !reload_scripts && prev == next { return; }
    if !prev.is_empty() { disable(state, &prev); }
    if !next.is_empty() {
        let paths = paths_for(next);
        enable(state, next, true, &paths, init_exists, import);
    }
    state.app_template_id = next.into();
}

pub fn reset<F, E>(state: &mut AppTemplateState, preference_template_id: &str,
    reload_scripts: bool, paths_for: &dyn Fn(&str) -> Vec<String>,
    init_exists: &mut E, import: &mut F)
where F: FnMut(&str) -> ImportResult, E: FnMut(&str) -> bool {
    if state.debug_python {
        state.log.push(format!("bl_app_template_utils.reset('{preference_template_id}')"));
    }
    activate(state, Some(preference_template_id), reload_scripts, paths_for, init_exists, import);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn module_name() {
        assert_eq!(module_name_from_path("/x/bl_app_templates_system/Video_Editing").as_deref(),
            Some("bl_app_templates_system.Video_Editing"));
        assert_eq!(module_name_from_path("only"), None);
    }
    #[test]
    fn activate_cycle() {
        let mut state = AppTemplateState::default();
        let paths_for = |id: &str| vec![format!("/templates/{id}")];
        let mut import = |name: &str| Ok(Some(TemplateModule::new(name)));
        let mut exists = |_: &str| true;
        activate(&mut state, Some("General"), false, &paths_for, &mut exists, &mut import);
        assert!(state.modules["General"].as_ref().unwrap().template_enabled);
        activate(&mut state, Some("General"), false, &paths_for, &mut exists, &mut import);
        assert_eq!(state.modules["General"].as_ref().unwrap().register_calls, 1);
        activate(&mut state, None, false, &paths_for, &mut exists, &mut import);
        assert_eq!(state.app_template_id, "");
        assert_eq!(state.modules["General"].as_ref().unwrap().unregister_calls, 1);
    }
    #[test]
    fn register_failure_undoes() {
        let mut state = AppTemplateState::default();
        let mut import = |name: &str| {
            let mut m = TemplateModule::new(name);
            m.register_error = Some("boom".into());
            Ok(Some(m))
        };
        let mut exists = |_: &str| true;
        assert!(!enable(&mut state, "Bad", true, &["/t/Bad".to_string()], &mut exists, &mut import));
        assert!(!state.modules.contains_key("Bad"));
    }
}
