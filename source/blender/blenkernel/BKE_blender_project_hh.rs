//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blender_project.hh` (commit 7d892b4e).
//! Blender projects: variables, root path, recent projects.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blender_project.hh";
pub const ORIGINAL_LINES: u32 = 491;
pub const STATUS: &str = "written-partial: project config is a line-based stand-in for the TOML/JSON project file; recent projects kept in memory, locks are no-ops (single-threaded reduction)";

use std::cell::RefCell;
use std::path::{Path, PathBuf};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ProjectVariableType {
    String = 0,
    Int = 1,
    Float = 2,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjectVariableStringSubtype {
    #[default]
    None,
    FilePath,
    DirPath,
}
#[derive(Clone, Debug, PartialEq)]
pub enum ProjectVariableValue {
    String(String),
    Int(i32),
    Float(f32),
}
/// One project variable (IDProperty-backed upstream).
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectVariable {
    name: String,
    var_type: ProjectVariableType,
    string_subtype: ProjectVariableStringSubtype,
    value: ProjectVariableValue,
    description: String,
}
impl ProjectVariable {
    pub fn new(name: impl Into<String>, var_type: ProjectVariableType) -> Self {
        let value = match var_type {
            ProjectVariableType::String => ProjectVariableValue::String(String::new()),
            ProjectVariableType::Int => ProjectVariableValue::Int(0),
            ProjectVariableType::Float => ProjectVariableValue::Float(0.0),
        };
        Self { name: name.into(), var_type, string_subtype: Default::default(),
            value, description: String::new() }
    }
    pub fn name_get(&self) -> &str { &self.name }
    pub fn type_get(&self) -> ProjectVariableType { self.var_type }
    pub fn string_subtype_get(&self) -> ProjectVariableStringSubtype { self.string_subtype }
    pub fn string_subtype_set(&mut self, subtype: ProjectVariableStringSubtype) {
        self.string_subtype = subtype;
    }
    pub fn value_string_get(&self) -> &str {
        match &self.value {
            ProjectVariableValue::String(value) => value,
            _ => "",
        }
    }
    pub fn value_int_get(&self) -> i32 {
        match self.value {
            ProjectVariableValue::Int(value) => value,
            ProjectVariableValue::Float(value) => value as i32,
            _ => 0,
        }
    }
    pub fn value_float_get(&self) -> f32 {
        match self.value {
            ProjectVariableValue::Float(value) => value,
            ProjectVariableValue::Int(value) => value as f32,
            _ => 0.0,
        }
    }
    pub fn value_set_string(&mut self, value: &str) {
        self.value = ProjectVariableValue::String(value.to_owned());
        self.var_type = ProjectVariableType::String;
    }
    pub fn value_set_int(&mut self, value: i32) {
        self.value = ProjectVariableValue::Int(value);
        self.var_type = ProjectVariableType::Int;
    }
    pub fn value_set_float(&mut self, value: f32) {
        self.value = ProjectVariableValue::Float(value);
        self.var_type = ProjectVariableType::Float;
    }
    pub fn description_get(&self) -> &str { &self.description }
    pub fn description_set(&mut self, description: &str) {
        self.description = description.to_owned();
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderProject {
    name: String,
    root_path: String,
    ocio_config_path: String,
    splash_image_path: String,
    pub variables: Vec<ProjectVariable>,
}
impl BlenderProject {
    pub fn set_name(&mut self, name: &str) { self.name = name.to_owned(); }
    pub fn set_root_path(&mut self, root_path: &str) { self.root_path = root_path.to_owned(); }
    pub fn set_ocio_config_path(&mut self, path: &str) { self.ocio_config_path = path.to_owned(); }
    pub fn set_splash_image_path(&mut self, path: &str) { self.splash_image_path = path.to_owned(); }
    pub fn get_name(&self) -> &str { &self.name }
    pub fn get_root_path(&self) -> &str { &self.root_path }
    pub fn get_ocio_config_path(&self) -> &str { &self.ocio_config_path }
    pub fn get_splash_image_path(&self) -> &str { &self.splash_image_path }
    pub fn find_variable_index(&self, var_name: &str) -> i32 {
        self.variables.iter().position(|v| v.name == var_name)
            .map(|i| i as i32).unwrap_or(-1)
    }
    /// Create a variable; returns its index. Name is made valid and unique.
    pub fn new_variable(&mut self, name: &str, var_type: ProjectVariableType) -> usize {
        let mut valid = ensure_is_valid_project_variable_name(name);
        if self.find_variable_index(&valid) >= 0 {
            for i in 1..1000 {
                let candidate = format!("{valid}_{i}");
                if self.find_variable_index(&candidate) < 0 { valid = candidate; break; }
            }
        }
        self.variables.push(ProjectVariable::new(valid, var_type));
        self.variables.len() - 1
    }
    pub fn remove_variable(&mut self, var_name: &str) -> i32 {
        let index = self.find_variable_index(var_name);
        if index >= 0 { self.variables.remove(index as usize); }
        index
    }
    pub fn move_variable(&mut self, from_index: usize, to_index: usize) {
        if from_index >= self.variables.len() || to_index >= self.variables.len() { return; }
        let variable = self.variables.remove(from_index);
        self.variables.insert(to_index, variable);
    }
    pub fn rename_variable(&mut self, variable_index: usize, name: &str) {
        if let Some(variable) = self.variables.get_mut(variable_index) {
            variable.name = ensure_is_valid_project_variable_name(name);
        }
    }
    pub fn variable(&self, name: &str) -> Option<&ProjectVariable> {
        self.variables.iter().find(|v| v.name == name)
    }
}
#[derive(Clone, Debug, Default)]
pub struct Main { pub filepath: String }
thread_local! {
    static PROJECT: RefCell<Option<BlenderProject>> = const { RefCell::new(None) };
    static RECENT: RefCell<Vec<RecentProject>> = const { RefCell::new(Vec::new()) };
}
pub fn with_blender_project_read_lock<T>(lambda: impl FnOnce() -> T) -> T { lambda() }
pub fn with_blender_project_write_lock<T>(lambda: impl FnOnce() -> T) -> T { lambda() }
/// Variable names: alphanumeric + underscore, not starting with a digit.
pub fn is_valid_project_variable_name(name: &str) -> bool {
    !name.is_empty()
        && !name.chars().next().unwrap().is_ascii_digit()
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
pub fn ensure_is_valid_project_variable_name(name: &str) -> String {
    let mut out: String = name.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    if out.is_empty() || out.chars().next().unwrap().is_ascii_digit() {
        out = format!("_{out}");
    }
    out
}
/// Relative path inside the current project, or empty when outside.
pub fn bke_is_path_inside_blender_project(path: &str) -> String {
    PROJECT.with(|project| {
        let project = project.borrow();
        match project.as_ref() {
            Some(project) => Path::new(path).strip_prefix(&project.root_path)
                .map(|rel| rel.to_string_lossy().into_owned())
                .unwrap_or_default(),
            None => String::new(),
        }
    })
}
pub fn bke_blender_project_get(_bmain: &Main) -> Option<BlenderProject> {
    PROJECT.with(|project| project.borrow().clone())
}
pub fn bke_blender_project_read_callback<T>(
    _bmain: &Main, lambda: impl FnOnce(Option<&BlenderProject>) -> T,
) -> T {
    PROJECT.with(|project| lambda(project.borrow().as_ref()))
}
pub fn bke_blender_project_write_callback<T>(
    _bmain: &Main, lambda: impl FnOnce(Option<&mut BlenderProject>) -> T,
) -> T {
    PROJECT.with(|project| lambda(project.borrow_mut().as_mut()))
}
pub fn bke_blender_project_init(name: &str, root_path: &str) -> bool {
    if root_path.is_empty() { return false; }
    let mut project = BlenderProject::default();
    project.set_name(name);
    project.set_root_path(root_path);
    PROJECT.with(|slot| *slot.borrow_mut() = Some(project));
    true
}
/// Refresh the project from the blend-file location: walk up looking
/// for a project directory.
pub fn bke_blender_project_refresh(_bmain: &mut Main, filepath: &str) {
    let mut dir = Path::new(filepath).parent().map(Path::to_path_buf);
    while let Some(current) = dir {
        if bke_blender_project_dir_is_project(&current.to_string_lossy()) {
            let name = current.file_name().map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            bke_blender_project_init(&name, &current.to_string_lossy());
            return;
        }
        dir = current.parent().map(Path::to_path_buf);
    }
}
pub fn bke_blender_project_clear() {
    PROJECT.with(|slot| *slot.borrow_mut() = None);
}
/// Make `path` relative to the project root (`//` prefix upstream).
pub fn bke_blender_project_path_make_relative(path: &str, project: &BlenderProject) -> String {
    match Path::new(path).strip_prefix(&project.root_path) {
        Ok(rel) => format!("//{}", rel.to_string_lossy()),
        Err(_) => path.to_owned(),
    }
}
/// Resolve a project-relative path, expanding `${variable}` references.
pub fn bke_blender_project_path_resolve(path: &str, project: &BlenderProject) -> String {
    let mut resolved = path.to_owned();
    for variable in &project.variables {
        let token = format!("${{{}}}", variable.name);
        let value = match &variable.value {
            ProjectVariableValue::String(value) => value.clone(),
            ProjectVariableValue::Int(value) => value.to_string(),
            ProjectVariableValue::Float(value) => value.to_string(),
        };
        resolved = resolved.replace(&token, &value);
    }
    if let Some(rel) = resolved.strip_prefix("//") {
        PathBuf::from(&project.root_path).join(rel).to_string_lossy().into_owned()
    } else {
        resolved
    }
}
pub fn bke_blender_project_config_autosave(bmain: &mut Main) {
    let _ = bke_blender_project_config_file_write(bmain);
}
/// Write the project config file into the root path.
pub fn bke_blender_project_config_file_write(_bmain: &mut Main) -> bool {
    PROJECT.with(|project| {
        let project = project.borrow();
        let Some(project) = project.as_ref() else { return false };
        let mut text = format!("name = {}\n", project.name);
        for variable in &project.variables {
            let value = match &variable.value {
                ProjectVariableValue::String(value) => value.clone(),
                ProjectVariableValue::Int(value) => value.to_string(),
                ProjectVariableValue::Float(value) => value.to_string(),
            };
            text.push_str(&format!("{} = {}\n", variable.name, value));
        }
        std::fs::write(Path::new(&project.root_path).join("blender_project.toml"), text).is_ok()
    })
}
pub fn bke_blender_project_init_from_root_path(
    _bmain: &mut Main, project_root_path: &str,
) -> bool {
    if !bke_blender_project_dir_is_project(project_root_path) { return false; }
    let name = Path::new(project_root_path).file_name()
        .map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    bke_blender_project_init(&name, project_root_path)
}
pub fn bke_blender_project_dir_is_project(path: &str) -> bool {
    Path::new(path).join("blender_project.toml").is_file()
        || Path::new(path).join(".blender_project").is_dir()
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentProject {
    pub name: String,
    pub root_path: String,
}
pub fn bke_blender_project_recent_get() -> Vec<RecentProject> {
    RECENT.with(|recent| recent.borrow().clone())
}
pub fn bke_blender_project_recent_update(_bmain: &Main) {
    PROJECT.with(|project| {
        if let Some(project) = project.borrow().as_ref() {
            RECENT.with(|recent| {
                let mut recent = recent.borrow_mut();
                recent.retain(|entry| entry.root_path != project.root_path);
                recent.insert(0, RecentProject {
                    name: project.name.clone(), root_path: project.root_path.clone(),
                });
                recent.truncate(10);
            });
        }
    });
}
pub fn bke_blender_project_recent_clear(only_missing: bool) {
    RECENT.with(|recent| {
        let mut recent = recent.borrow_mut();
        if only_missing {
            recent.retain(|entry| Path::new(&entry.root_path).is_dir());
        } else {
            recent.clear();
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn variables_and_paths() {
        assert!(is_valid_project_variable_name("render_path2"));
        assert!(!is_valid_project_variable_name("2bad"));
        assert_eq!(ensure_is_valid_project_variable_name("my var!"), "my_var_");
        let mut project = BlenderProject::default();
        project.set_name("Film");
        project.set_root_path("/proj/film");
        let i = project.new_variable("output dir", ProjectVariableType::String);
        project.variables[i].value_set_string("renders");
        assert_eq!(project.variable("output_dir").unwrap().value_string_get(), "renders");
        assert_eq!(
            bke_blender_project_path_resolve("//${output_dir}/a.png", &project),
            "/proj/film/renders/a.png");
        assert_eq!(
            bke_blender_project_path_make_relative("/proj/film/tex/a.png", &project),
            "//tex/a.png");
        project.move_variable(i, 0);
        assert_eq!(project.remove_variable("output_dir"), 0);
    }
}
