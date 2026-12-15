//! Rust mirror of upstream `blender_project.cc` (commit 7d892b4e): the
//! single active Blender project, its variables, path templating helpers
//! and the recent-projects list.
//!
//! Omitted (named): purging project-defined asset libraries from the global
//! preferences on clear, persisting recents to the recents TOML file (the
//! list logic itself is implemented over an in-memory store), and the full
//! path-template grammar (only `{project_root}` and `{variable}` substitution
//! plus brace escaping are modelled). Project variables are backed by a
//! value enum instead of an embedded `IDProperty`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender_project.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 679;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: preferences asset-library purge, recents file persistence and full \
     path-template grammar omitted";

use std::path::Path;
use std::sync::{OnceLock, RwLock};

pub const BLENDER_PROJECT_CONFIG_DIR: &str = ".blender_project";
pub const BLENDER_PROJECT_CONFIG_FILE: &str = "project.toml";
/// `sizeof(IDProperty::name)` minus the NUL terminator.
pub const PROJECT_VARIABLE_NAME_MAX: usize = 63;

/// `ProjectVariableType`; discriminants reuse `eIDPropertyType` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum ProjectVariableType {
    String = 0,
    Int = 1,
    Float = 2,
}

/// `ProjectVariableStringSubtype`; discriminants reuse `PropertySubType`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum ProjectVariableStringSubtype {
    #[default]
    None = 0,
    Filepath = 1,
}

#[derive(Clone, Debug, PartialEq)]
enum VariableValue {
    String(Vec<u8>),
    Int(i32),
    Float(f32),
}

/// `bke::ProjectVariable`: a named, typed value shared across a project.
/// String values are byte strings because file paths may not be valid UTF-8.
#[derive(Clone, Debug, PartialEq)]
pub struct ProjectVariable {
    name: String,
    value: VariableValue,
    string_subtype: ProjectVariableStringSubtype,
    description: String,
}

impl ProjectVariable {
    pub fn new(name: &str, var_type: ProjectVariableType) -> Self {
        let value = match var_type {
            ProjectVariableType::String => VariableValue::String(Vec::new()),
            ProjectVariableType::Int => VariableValue::Int(0),
            ProjectVariableType::Float => VariableValue::Float(0.0),
        };
        Self {
            name: name.to_owned(),
            value,
            string_subtype: ProjectVariableStringSubtype::None,
            description: String::new(),
        }
    }

    pub fn name_get(&self) -> &str {
        &self.name
    }

    pub fn type_get(&self) -> ProjectVariableType {
        match self.value {
            VariableValue::String(_) => ProjectVariableType::String,
            VariableValue::Int(_) => ProjectVariableType::Int,
            VariableValue::Float(_) => ProjectVariableType::Float,
        }
    }

    pub fn string_subtype_get(&self) -> ProjectVariableStringSubtype {
        self.string_subtype
    }

    pub fn string_subtype_set(&mut self, subtype: ProjectVariableStringSubtype) {
        debug_assert_eq!(self.type_get(), ProjectVariableType::String);
        self.string_subtype = subtype;
        if subtype == ProjectVariableStringSubtype::None {
            // Unlike paths, plain strings must be valid UTF-8: strip the
            // invalid bytes (BLI_str_utf8_invalid_strip).
            if let VariableValue::String(bytes) = &mut self.value {
                *bytes = strip_invalid_utf8(bytes);
            }
        }
    }

    /// Raw bytes of a string value (empty for other types).
    pub fn value_string_bytes_get(&self) -> &[u8] {
        match &self.value {
            VariableValue::String(bytes) => bytes,
            _ => &[],
        }
    }

    pub fn value_string_get(&self) -> String {
        String::from_utf8_lossy(self.value_string_bytes_get()).into_owned()
    }

    pub fn value_int_get(&self) -> i32 {
        match self.value {
            VariableValue::Int(v) => v,
            _ => 0,
        }
    }

    pub fn value_float_get(&self) -> f32 {
        match self.value {
            VariableValue::Float(v) => v,
            _ => 0.0,
        }
    }

    pub fn value_set_string(&mut self, value: &[u8]) {
        if let VariableValue::String(bytes) = &mut self.value {
            *bytes = value.to_vec();
        }
    }

    pub fn value_set_int(&mut self, value: i32) {
        if let VariableValue::Int(v) = &mut self.value {
            *v = value;
        }
    }

    pub fn value_set_float(&mut self, value: f32) {
        if let VariableValue::Float(v) = &mut self.value {
            *v = value;
        }
    }

    pub fn description_get(&self) -> &str {
        &self.description
    }

    pub fn description_set(&mut self, description: &str) {
        self.description = description.to_owned();
    }
}

/// Remove bytes that are not part of a valid UTF-8 sequence.
pub fn strip_invalid_utf8(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut rest = bytes;
    loop {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                out.extend_from_slice(valid.as_bytes());
                return out;
            }
            Err(err) => {
                let valid_up_to = err.valid_up_to();
                out.extend_from_slice(&rest[..valid_up_to]);
                let skip = err.error_len().unwrap_or(rest.len() - valid_up_to);
                rest = &rest[valid_up_to + skip..];
                if rest.is_empty() {
                    return out;
                }
            }
        }
    }
}

/// Substitute `_` for every byte that is not valid UTF-8 (used for labels).
pub fn substitute_invalid_utf8(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut rest = bytes;
    loop {
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                out.push_str(valid);
                return out;
            }
            Err(err) => {
                let valid_up_to = err.valid_up_to();
                // SAFETY of unwrap: valid_up_to is a char boundary by contract.
                out.push_str(std::str::from_utf8(&rest[..valid_up_to]).unwrap_or(""));
                out.push('_');
                let skip = err.error_len().unwrap_or(rest.len() - valid_up_to);
                rest = &rest[valid_up_to + skip..];
                if rest.is_empty() {
                    return out;
                }
            }
        }
    }
}

/// `ensure_is_valid_project_variable_name`: non-empty, not starting with a
/// digit, only `[A-Za-z0-9_]` (every other byte becomes `_`).
pub fn ensure_is_valid_project_variable_name(name: &str) -> String {
    let mut bytes: Vec<u8> = name.bytes().collect();
    if bytes.is_empty() {
        bytes.push(b'_');
    }
    if bytes[0].is_ascii_digit() {
        bytes[0] = b'_';
    }
    for byte in &mut bytes {
        if !(byte.is_ascii_alphanumeric() || *byte == b'_') {
            *byte = b'_';
        }
    }
    // All bytes are ASCII now.
    String::from_utf8(bytes).unwrap_or_default()
}

/// `is_valid_project_variable_name`.
pub fn is_valid_project_variable_name(name: &str) -> bool {
    name == ensure_is_valid_project_variable_name(name)
}

/// `bke::BlenderProject`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderProject {
    name: String,
    root_path: String,
    ocio_config_path: Vec<u8>,
    splash_image_path: Vec<u8>,
    pub variables: Vec<ProjectVariable>,
    pub active_variable_index: i32,
    pub active_asset_library_index: i32,
    /// Unsaved changes; a fresh project is dirty by definition.
    pub is_dirty: bool,
}

impl BlenderProject {
    pub fn new() -> Self {
        Self {
            is_dirty: true,
            ..Default::default()
        }
    }

    pub fn set_name(&mut self, name: &str) {
        debug_assert!(!name.is_empty());
        self.name = name.to_owned();
        self.is_dirty = true;
    }

    pub fn set_root_path(&mut self, root_path: &str) {
        debug_assert!(!root_path.is_empty());
        self.root_path = root_path.to_owned();
        self.is_dirty = true;
    }

    pub fn set_ocio_config_path(&mut self, path: &[u8]) {
        self.ocio_config_path = path.to_vec();
        self.is_dirty = true;
    }

    pub fn set_splash_image_path(&mut self, path: &[u8]) {
        self.splash_image_path = path.to_vec();
        self.is_dirty = true;
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_root_path(&self) -> &str {
        &self.root_path
    }

    pub fn get_ocio_config_path(&self) -> &[u8] {
        &self.ocio_config_path
    }

    pub fn get_splash_image_path(&self) -> &[u8] {
        &self.splash_image_path
    }

    /// `find_variable_index`: identity lookup, -1 when not present.
    pub fn find_variable_index(&self, var: *const ProjectVariable) -> i32 {
        for (index, variable) in self.variables.iter().enumerate() {
            if std::ptr::eq(variable, var) {
                return index as i32;
            }
        }
        -1
    }

    /// `new_variable`: sanitise the name, append, then rename to also make
    /// it unique. Returns the new variable's index.
    pub fn new_variable(&mut self, name: &str, var_type: ProjectVariableType) -> usize {
        let new_name = ensure_is_valid_project_variable_name(name);
        self.variables.push(ProjectVariable::new("", var_type));
        let index = self.variables.len() - 1;
        self.rename_variable(index as i32, &new_name);
        self.is_dirty = true;
        index
    }

    /// `remove_variable`: returns the removed index, or -1.
    pub fn remove_variable(&mut self, var: *const ProjectVariable) -> i32 {
        let index = self.find_variable_index(var);
        if index == -1 {
            return -1;
        }
        self.variables.remove(index as usize);
        if self.active_variable_index > index {
            self.active_variable_index -= 1;
        }
        self.active_variable_index = self
            .active_variable_index
            .min(self.variables.len() as i32 - 1);
        self.is_dirty = true;
        index
    }

    /// `move_variable`: rotate the variable from one index to another.
    pub fn move_variable(&mut self, from_index: i32, to_index: i32) {
        debug_assert!(from_index >= 0 && (from_index as usize) < self.variables.len());
        debug_assert!(to_index >= 0 && (to_index as usize) < self.variables.len());
        if from_index == to_index
            || from_index < 0
            || to_index < 0
            || from_index as usize >= self.variables.len()
            || to_index as usize >= self.variables.len()
        {
            return;
        }
        let variable = self.variables.remove(from_index as usize);
        self.variables.insert(to_index as usize, variable);
        self.is_dirty = true;
    }

    /// `rename_variable`: sanitise, then uniquify with `_001`, `_002`, ...
    /// suffixes (`BLI_uniquename_cb`), fitting the fixed name buffer.
    pub fn rename_variable(&mut self, variable_index: i32, name: &str) {
        if variable_index < 0 || variable_index as usize >= self.variables.len() {
            return;
        }
        let base = ensure_is_valid_project_variable_name(name);
        let is_used = |candidate: &str, variables: &[ProjectVariable]| {
            variables.iter().enumerate().any(|(i, var)| {
                i as i32 != variable_index && var.name_get() == candidate
            })
        };
        let mut candidate = truncate_name(&base, PROJECT_VARIABLE_NAME_MAX);
        if is_used(&candidate, &self.variables) {
            // BLI_uniquename_cb increments an existing `_NNN` suffix
            // instead of appending another one.
            let (stem, mut counter) = split_numeric_suffix(&base);
            loop {
                counter += 1;
                let suffix = format!("_{counter:03}");
                let keep = PROJECT_VARIABLE_NAME_MAX.saturating_sub(suffix.len());
                candidate = format!("{}{}", truncate_name(stem, keep), suffix);
                if !is_used(&candidate, &self.variables) {
                    break;
                }
            }
        }
        self.variables[variable_index as usize].name = candidate;
    }
}

/// Split a trailing `_NNN` uniquifier suffix, returning (stem, number).
/// Without such a suffix the number is 0, so the first candidate is `_001`.
fn split_numeric_suffix(name: &str) -> (&str, u32) {
    let bytes = name.as_bytes();
    if bytes.len() > 4
        && bytes[bytes.len() - 4] == b'_'
        && bytes[bytes.len() - 3..].iter().all(|b| b.is_ascii_digit())
    {
        let number: u32 = name[bytes.len() - 3..].parse().unwrap_or(0);
        return (&name[..bytes.len() - 4], number);
    }
    (name, 0)
}

fn truncate_name(name: &str, max: usize) -> String {
    name.chars().take(max).collect()
}

/* ------------------------------------------------------------------ */
/* Global project singleton, guarded by a shared mutex upstream.       */

fn get_project() -> &'static RwLock<Option<BlenderProject>> {
    static PROJECT: OnceLock<RwLock<Option<BlenderProject>>> = OnceLock::new();
    PROJECT.get_or_init(|| RwLock::new(None))
}

/// `with_blender_project_read_lock`.
pub fn with_blender_project_read_lock<R>(lambda: impl FnOnce() -> R) -> R {
    let _guard = get_project().read().unwrap_or_else(|e| e.into_inner());
    lambda()
}

/// `with_blender_project_write_lock`.
pub fn with_blender_project_write_lock<R>(lambda: impl FnOnce() -> R) -> R {
    let _guard = get_project().write().unwrap_or_else(|e| e.into_inner());
    lambda()
}

/// `BKE_blender_project_read_callback`: the project is only visible when the
/// current file is part of a project.
pub fn bke_blender_project_read_callback<R>(
    is_part_of_project: bool,
    lambda: impl FnOnce(Option<&BlenderProject>) -> R,
) -> R {
    let guard = get_project().read().unwrap_or_else(|e| e.into_inner());
    if !is_part_of_project {
        return lambda(None);
    }
    lambda(guard.as_ref())
}

/// `BKE_blender_project_write_callback`.
pub fn bke_blender_project_write_callback<R>(
    is_part_of_project: bool,
    lambda: impl FnOnce(Option<&mut BlenderProject>) -> R,
) -> R {
    let mut guard = get_project().write().unwrap_or_else(|e| e.into_inner());
    if !is_part_of_project {
        return lambda(None);
    }
    lambda(guard.as_mut())
}

/// Whether an active project exists and is visible to this file
/// (`BKE_blender_project_get(...) != nullptr`).
pub fn bke_blender_project_exists(is_part_of_project: bool) -> bool {
    bke_blender_project_read_callback(is_part_of_project, |project| project.is_some())
}

/// `BKE_blender_project_init`.
pub fn bke_blender_project_init(name: &str, root_path: &str) -> bool {
    if name.is_empty() || root_path.is_empty() {
        return false;
    }
    bke_blender_project_clear();
    let mut guard = get_project().write().unwrap_or_else(|e| e.into_inner());
    let mut project = BlenderProject::new();
    project.set_name(name);
    project.set_root_path(root_path);
    *guard = Some(project);
    true
}

/// `BKE_blender_project_clear`. (Upstream also removes project-defined asset
/// libraries from the preferences; omitted, see module docs.)
pub fn bke_blender_project_clear() {
    let mut guard = get_project().write().unwrap_or_else(|e| e.into_inner());
    *guard = None;
}

/// `BKE_is_path_inside_blender_project`: walk up from `path` looking for a
/// `.blender_project` directory; returns the project root or empty.
pub fn bke_is_path_inside_blender_project(path: &str) -> String {
    let path_ref = Path::new(path);
    let mut current: &Path = if path_ref.is_file() {
        path_ref.parent().unwrap_or(path_ref)
    } else {
        // Also used for paths that do not exist yet: check parents then.
        path_ref
    };
    loop {
        if current.join(BLENDER_PROJECT_CONFIG_DIR).is_dir() {
            return current.to_string_lossy().trim_end_matches('/').to_owned();
        }
        match current.parent() {
            Some(parent) if parent != current => current = parent,
            _ => return String::new(),
        }
    }
}

/// `BKE_blender_project_dir_is_project`.
pub fn bke_blender_project_dir_is_project(path: &str) -> bool {
    Path::new(path).join(BLENDER_PROJECT_CONFIG_DIR).is_dir()
}

/// `BKE_blender_project_refresh`: re-detect the project for a newly loaded
/// file. `init_from_root` stands in for the config loader in
/// `blender_project_config.cc`.
pub fn bke_blender_project_refresh<F>(
    is_part_of_project: bool,
    filepath: &str,
    mut init_from_root: F,
) where
    F: FnMut(&str) -> bool,
{
    if filepath.is_empty() {
        return;
    }
    let new_root_path = bke_is_path_inside_blender_project(filepath);
    if new_root_path.is_empty() {
        bke_blender_project_clear();
        return;
    }
    let same = bke_blender_project_read_callback(is_part_of_project, |project| {
        project.map(|p| p.get_root_path() == new_root_path).unwrap_or(false)
    });
    if same {
        return;
    }
    bke_blender_project_clear();
    init_from_root(&new_root_path);
}

/* ------------------------------------------------------------------ */
/* Path templating.                                                    */

fn is_blend_relative(path: &str) -> bool {
    path.starts_with("//")
}

fn is_absolute(path: &str) -> bool {
    path.starts_with('/') || (path.len() > 2 && path.as_bytes()[1] == b':')
}

/// Escape braces so a literal path survives template substitution
/// (`BKE_path_template_escape`).
pub fn path_template_escape(path: &str) -> String {
    path.replace('{', "{{").replace('}', "}}")
}

/// `BKE_blender_project_path_make_relative`.
pub fn bke_blender_project_path_make_relative(
    path: &str,
    path_is_template: bool,
    project: &BlenderProject,
) -> String {
    let path_escaped = if path_is_template {
        path.to_owned()
    } else {
        path_template_escape(path)
    };
    // Blend-file-relative or non-absolute paths are kept unchanged.
    if is_blend_relative(path) || !is_absolute(path) {
        return path_escaped;
    }
    let root = if path_is_template {
        path_template_escape(project.get_root_path())
    } else {
        project.get_root_path().to_owned()
    };
    let root_trimmed = root.trim_end_matches('/');
    let Some(rest) = path.strip_prefix(root_trimmed) else {
        return path_escaped;
    };
    if rest.is_empty() || rest == "/" {
        return "{project_root}".to_owned();
    }
    let Some(relative) = rest.strip_prefix('/') else {
        // e.g. root "/a/proj" vs path "/a/project/x": not inside.
        return path_escaped;
    };
    let relative = relative.replace('\\', "/");
    let relative_escaped = if path_is_template {
        relative
    } else {
        path_template_escape(&relative)
    };
    format!("{{project_root}}/{relative_escaped}")
}

/// `BKE_blender_project_path_resolve`: substitute `{project_root}` and
/// `{variable_name}`; unknown templates, blend-relative and non-absolute
/// results resolve to empty.
pub fn bke_blender_project_path_resolve(path: &str, project: &BlenderProject) -> String {
    let mut expanded = String::with_capacity(path.len());
    let mut rest = path;
    while let Some(open) = rest.find('{') {
        expanded.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        if let Some(stripped) = after.strip_prefix('{') {
            expanded.push('{');
            rest = stripped;
            continue;
        }
        let Some(close) = after.find('}') else {
            return String::new();
        };
        let name = &after[..close];
        if name == "project_root" {
            expanded.push_str(project.get_root_path());
        } else if let Some(var) = project.variables.iter().find(|v| v.name_get() == name) {
            expanded.push_str(&var.value_string_get());
        } else {
            return String::new();
        }
        rest = &after[close + 1..];
    }
    expanded.push_str(rest);
    if is_blend_relative(&expanded) || !is_absolute(&expanded) {
        return String::new();
    }
    expanded
}

/* ------------------------------------------------------------------ */
/* Recent projects (list logic; file persistence omitted).             */

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentProject {
    pub path: String,
    pub name: String,
}

fn recent_store() -> &'static RwLock<Vec<RecentProject>> {
    static RECENTS: OnceLock<RwLock<Vec<RecentProject>>> = OnceLock::new();
    RECENTS.get_or_init(|| RwLock::new(Vec::new()))
}

/// `BKE_blender_project_recent_get`: entries without a path are skipped, a
/// missing name falls back to the folder name, labels are made valid UTF-8.
pub fn bke_blender_project_recent_get() -> Vec<RecentProject> {
    let guard = recent_store().read().unwrap_or_else(|e| e.into_inner());
    guard
        .iter()
        .filter(|project| !project.path.is_empty())
        .map(|project| {
            let name = if project.name.is_empty() {
                project
                    .path
                    .trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap_or("")
                    .to_owned()
            } else {
                project.name.clone()
            };
            RecentProject {
                path: project.path.clone(),
                name: substitute_invalid_utf8(name.as_bytes()),
            }
        })
        .collect()
}

fn recent_projects_set(projects: Vec<RecentProject>) {
    let mut guard = recent_store().write().unwrap_or_else(|e| e.into_inner());
    if *guard != projects {
        *guard = projects;
    }
}

/// `BKE_blender_project_recent_update`: move the active project to the front,
/// de-duplicated by path, capped at `recent_files` entries.
pub fn bke_blender_project_recent_update(is_part_of_project: bool, recent_files: usize) {
    let active = bke_blender_project_read_callback(is_part_of_project, |project| {
        project.map(|p| RecentProject {
            path: p.get_root_path().trim_end_matches('/').to_owned(),
            name: p.get_name().to_owned(),
        })
    });
    let Some(active) = active else {
        return;
    };
    let mut projects = bke_blender_project_recent_get();
    projects.retain(|project| project.path != active.path);
    projects.insert(0, active);
    projects.truncate(recent_files);
    recent_projects_set(projects);
}

/// `BKE_blender_project_recent_clear`.
pub fn bke_blender_project_recent_clear(only_missing: bool) {
    let mut projects = bke_blender_project_recent_get();
    projects.retain(|project| {
        only_missing && bke_blender_project_dir_is_project(&project.path)
    });
    recent_projects_set(projects);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variable_names_sanitised_and_uniquified() {
        let mut project = BlenderProject::new();
        let a = project.new_variable("MyVar", ProjectVariableType::String);
        let b = project.new_variable("MyVar", ProjectVariableType::Int);
        let c = project.new_variable("9lives!", ProjectVariableType::Float);
        assert_eq!(project.variables[a].name_get(), "MyVar");
        assert_eq!(project.variables[b].name_get(), "MyVar_001");
        assert_eq!(project.variables[c].name_get(), "_lives_");
        assert!(is_valid_project_variable_name("MyVar_001"));
        assert!(!is_valid_project_variable_name(""));
        assert!(!is_valid_project_variable_name("9x"));
        project.rename_variable(b as i32, "MyVar");
        assert_eq!(project.variables[b].name_get(), "MyVar_001");
    }

    #[test]
    fn variable_values_and_subtype() {
        let mut var = ProjectVariable::new("Path", ProjectVariableType::String);
        var.value_set_string(b"/tmp/Caf\xe9");
        var.string_subtype_set(ProjectVariableStringSubtype::Filepath);
        assert_eq!(var.value_string_bytes_get(), b"/tmp/Caf\xe9");
        // Switching back to a plain string strips invalid UTF-8.
        var.string_subtype_set(ProjectVariableStringSubtype::None);
        assert_eq!(var.value_string_get(), "/tmp/Caf");
        let mut int_var = ProjectVariable::new("N", ProjectVariableType::Int);
        int_var.value_set_int(42);
        assert_eq!(int_var.value_int_get(), 42);
        assert_eq!(int_var.value_float_get(), 0.0);
    }

    #[test]
    fn move_and_remove_variable() {
        let mut project = BlenderProject::new();
        for name in ["A", "B", "C"] {
            project.new_variable(name, ProjectVariableType::Int);
        }
        project.move_variable(0, 2);
        let names: Vec<&str> = project.variables.iter().map(|v| v.name_get()).collect();
        assert_eq!(names, vec!["B", "C", "A"]);
        project.active_variable_index = 2;
        let ptr = &project.variables[0] as *const ProjectVariable;
        assert_eq!(project.remove_variable(ptr), 0);
        assert_eq!(project.active_variable_index, 1);
        assert_eq!(project.variables.len(), 2);
    }

    #[test]
    fn path_make_relative_and_resolve() {
        let mut project = BlenderProject::new();
        project.set_name("P");
        project.set_root_path("/path/to/project");
        assert_eq!(
            bke_blender_project_path_make_relative("/path/to/project", false, &project),
            "{project_root}"
        );
        assert_eq!(
            bke_blender_project_path_make_relative("/path/to/project/assets", false, &project),
            "{project_root}/assets"
        );
        assert_eq!(
            bke_blender_project_path_make_relative("/path/to/project_final", false, &project),
            "/path/to/project_final"
        );
        assert_eq!(
            bke_blender_project_path_make_relative("//assets", false, &project),
            "//assets"
        );
        assert_eq!(
            bke_blender_project_path_resolve("{project_root}/assets", &project),
            "/path/to/project/assets"
        );
        assert_eq!(bke_blender_project_path_resolve("{unknown}/x", &project), "");
        assert_eq!(bke_blender_project_path_resolve("relative/x", &project), "");
    }
}
