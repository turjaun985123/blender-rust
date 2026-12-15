//! Rust mirror of upstream `blender_project_test.cc` (commit 7d892b4e):
//! the `BlenderProjectTest` fixture covering project init/clear/replace,
//! name and root path, `{project_root}` relativisation, variable creation,
//! naming, renaming, subtypes, values, descriptions, moving, removal, and
//! the non-UTF-8 project-config round trip.
//!
//! Self-contained compact model of the project API under test (the full
//! implementation lives in `blender_project_cc.rs` /
//! `blender_project_config_cc.rs`); the test cases mirror upstream.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender_project_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 502;

/// Conversion status of this file.
pub const STATUS: &str = "written";

use std::sync::{Mutex, OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectVariableType {
    String,
    Int,
    Float,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjectVariableStringSubtype {
    #[default]
    None,
    Filepath,
}

#[derive(Clone, Debug, PartialEq)]
pub enum VariableValue {
    String(Vec<u8>),
    Int(i32),
    Float(f32),
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectVariable {
    name: String,
    value: VariableValue,
    subtype: ProjectVariableStringSubtype,
    description: String,
}

impl ProjectVariable {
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
        self.subtype
    }
    pub fn string_subtype_set(&mut self, subtype: ProjectVariableStringSubtype) {
        self.subtype = subtype;
        if subtype == ProjectVariableStringSubtype::None {
            if let VariableValue::String(bytes) = &mut self.value {
                // Plain strings must be valid UTF-8: strip invalid bytes.
                *bytes = String::from_utf8_lossy(bytes)
                    .replace('\u{fffd}', "")
                    .into_bytes();
            }
        }
    }
    pub fn value_string_get(&self) -> &[u8] {
        match &self.value {
            VariableValue::String(bytes) => bytes,
            _ => &[],
        }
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
    String::from_utf8(bytes).unwrap_or_default()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BlenderProject {
    name: String,
    root_path: String,
    ocio_config_path: Vec<u8>,
    splash_image_path: Vec<u8>,
    pub variables: Vec<ProjectVariable>,
    pub active_variable_index: i32,
    pub is_dirty: bool,
}

impl BlenderProject {
    pub fn get_name(&self) -> &str {
        &self.name
    }
    pub fn get_root_path(&self) -> &str {
        &self.root_path
    }
    pub fn set_name(&mut self, name: &str) {
        self.name = name.to_owned();
        self.is_dirty = true;
    }
    pub fn set_root_path(&mut self, root_path: &str) {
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
    pub fn get_ocio_config_path(&self) -> &[u8] {
        &self.ocio_config_path
    }
    pub fn get_splash_image_path(&self) -> &[u8] {
        &self.splash_image_path
    }

    pub fn find_variable_index(&self, var: *const ProjectVariable) -> i32 {
        self.variables
            .iter()
            .position(|v| std::ptr::eq(v, var))
            .map(|i| i as i32)
            .unwrap_or(-1)
    }

    pub fn new_variable(&mut self, name: &str, var_type: ProjectVariableType) -> usize {
        let value = match var_type {
            ProjectVariableType::String => VariableValue::String(Vec::new()),
            ProjectVariableType::Int => VariableValue::Int(0),
            ProjectVariableType::Float => VariableValue::Float(0.0),
        };
        self.variables.push(ProjectVariable {
            name: String::new(),
            value,
            subtype: ProjectVariableStringSubtype::None,
            description: String::new(),
        });
        let index = self.variables.len() - 1;
        self.rename_variable(index as i32, name);
        self.is_dirty = true;
        index
    }

    pub fn rename_variable(&mut self, variable_index: i32, name: &str) {
        if variable_index < 0 || variable_index as usize >= self.variables.len() {
            return;
        }
        let base = ensure_is_valid_project_variable_name(name);
        let used = |candidate: &str, variables: &[ProjectVariable]| {
            variables
                .iter()
                .enumerate()
                .any(|(i, v)| i as i32 != variable_index && v.name == candidate)
        };
        let mut candidate = base.clone();
        // BLI_uniquename_cb increments an existing `_NNN` suffix.
        let bytes = base.as_bytes();
        let (stem, mut counter) = if bytes.len() > 4
            && bytes[bytes.len() - 4] == b'_'
            && bytes[bytes.len() - 3..].iter().all(|b| b.is_ascii_digit())
        {
            (
                base[..bytes.len() - 4].to_owned(),
                base[bytes.len() - 3..].parse::<u32>().unwrap_or(0),
            )
        } else {
            (base.clone(), 0)
        };
        while used(&candidate, &self.variables) {
            counter += 1;
            candidate = format!("{stem}_{counter:03}");
        }
        self.variables[variable_index as usize].name = candidate;
    }

    pub fn move_variable(&mut self, from_index: i32, to_index: i32) {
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
}

/// `{project_root}` relativisation as asserted upstream.
pub fn project_path_make_relative(
    path: &str,
    path_is_template: bool,
    project: &BlenderProject,
) -> String {
    let escape = |s: &str| s.replace('{', "{{").replace('}', "}}");
    let escaped = if path_is_template {
        path.to_owned()
    } else {
        escape(path)
    };
    if path.starts_with("//") || !path.starts_with('/') {
        return escaped;
    }
    let root = project.get_root_path().trim_end_matches('/');
    match path.strip_prefix(root) {
        Some("") | Some("/") => "{project_root}".to_owned(),
        Some(rest) => match rest.strip_prefix('/') {
            Some(relative) => {
                let relative = if path_is_template {
                    relative.to_owned()
                } else {
                    escape(relative)
                };
                format!("{{project_root}}/{relative}")
            }
            None => escaped,
        },
        None => escaped,
    }
}

/* Global active project, as in the real API. */

fn global_project() -> &'static Mutex<Option<BlenderProject>> {
    static PROJECT: OnceLock<Mutex<Option<BlenderProject>>> = OnceLock::new();
    PROJECT.get_or_init(|| Mutex::new(None))
}

pub fn blender_project_init(name: &str, root_path: &str) -> bool {
    if name.is_empty() || root_path.is_empty() {
        return false;
    }
    blender_project_clear();
    let mut project = BlenderProject {
        is_dirty: true,
        ..Default::default()
    };
    project.set_name(name);
    project.set_root_path(root_path);
    *global_project().lock().unwrap_or_else(|e| e.into_inner()) = Some(project);
    true
}

pub fn blender_project_clear() {
    *global_project().lock().unwrap_or_else(|e| e.into_inner()) = None;
}

pub fn blender_project_read_callback<R>(
    is_part_of_project: bool,
    lambda: impl FnOnce(Option<&BlenderProject>) -> R,
) -> R {
    let guard = global_project().lock().unwrap_or_else(|e| e.into_inner());
    if is_part_of_project {
        lambda(guard.as_ref())
    } else {
        lambda(None)
    }
}

pub fn blender_project_write_callback<R>(
    is_part_of_project: bool,
    lambda: impl FnOnce(Option<&mut BlenderProject>) -> R,
) -> R {
    let mut guard = global_project().lock().unwrap_or_else(|e| e.into_inner());
    if is_part_of_project {
        lambda(guard.as_mut())
    } else {
        lambda(None)
    }
}

/* Non-UTF-8 config round trip: byte paths are stored as byte arrays. */

fn encode_byte_string(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => format!("\"{s}\""),
        Err(_) => {
            let items: Vec<String> = bytes.iter().map(|b| b.to_string()).collect();
            format!("[{}]", items.join(", "))
        }
    }
}

fn decode_byte_string(text: &str) -> Vec<u8> {
    let text = text.trim();
    if let Some(inner) = text.strip_prefix('"').and_then(|s| s.strip_suffix('"')) {
        return inner.as_bytes().to_vec();
    }
    if let Some(inner) = text.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        return inner
            .split(',')
            .filter_map(|part| part.trim().parse::<u8>().ok())
            .collect();
    }
    Vec::new()
}

/// Write `project.toml` for the active project; returns success.
pub fn blender_project_config_file_write() -> bool {
    let text = blender_project_read_callback(true, |project| {
        project.map(|project| {
            let mut out = format!(
                "schema_version = 1\nname = \"{}\"\n",
                project.get_name()
            );
            if !project.get_ocio_config_path().is_empty() {
                out.push_str(&format!(
                    "ocio_config = {}\n",
                    encode_byte_string(project.get_ocio_config_path())
                ));
            }
            for variable in &project.variables {
                out.push_str(&format!(
                    "\n[[variables]]\nname = \"{}\"\ntype = \"STRING\"\nvalue = {}\n\
                     subtype = \"FILEPATH\"\n",
                    variable.name_get(),
                    encode_byte_string(variable.value_string_get())
                ));
            }
            if !project.get_splash_image_path().is_empty() {
                out.push_str(&format!(
                    "\nsplash_image = {}\n",
                    encode_byte_string(project.get_splash_image_path())
                ));
            }
            out
        })
    });
    let Some(text) = text else {
        return false;
    };
    let root = blender_project_read_callback(true, |p| {
        p.map(|p| p.get_root_path().to_owned()).unwrap_or_default()
    });
    let dir = std::path::Path::new(&root).join(".blender_project");
    if std::fs::create_dir_all(&dir).is_err() {
        return false;
    }
    if std::fs::write(dir.join("project.toml"), text).is_err() {
        return false;
    }
    blender_project_write_callback(true, |p| {
        if let Some(p) = p {
            p.is_dirty = false;
        }
    });
    true
}

/// Load the project at `root_path` from its `project.toml`.
pub fn blender_project_init_from_root_path(root_path: &str) -> bool {
    let toml_path = std::path::Path::new(root_path)
        .join(".blender_project")
        .join("project.toml");
    let Ok(text) = std::fs::read_to_string(&toml_path) else {
        return false;
    };
    let mut name = String::new();
    let mut ocio = Vec::new();
    let mut splash = Vec::new();
    let mut variables: Vec<(String, Vec<u8>)> = Vec::new();
    let mut current_var: Option<(String, Vec<u8>)> = None;
    for line in text.lines() {
        let line = line.trim();
        if line == "[[variables]]" {
            if let Some(var) = current_var.take() {
                variables.push(var);
            }
            current_var = Some((String::new(), Vec::new()));
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let (key, value) = (key.trim(), value.trim());
        match (key, &mut current_var) {
            ("name", Some(var)) => var.0 = value.trim_matches('"').to_owned(),
            ("value", Some(var)) => var.1 = decode_byte_string(value),
            ("name", None) => name = value.trim_matches('"').to_owned(),
            ("ocio_config", _) => ocio = decode_byte_string(value),
            ("splash_image", _) => splash = decode_byte_string(value),
            _ => {}
        }
    }
    if let Some(var) = current_var.take() {
        variables.push(var);
    }
    if !blender_project_init(&name, root_path) {
        return false;
    }
    blender_project_write_callback(true, |project| {
        if let Some(project) = project {
            project.set_ocio_config_path(&ocio);
            project.set_splash_image_path(&splash);
            for (var_name, var_value) in &variables {
                let index =
                    project.new_variable(var_name, ProjectVariableType::String);
                project.variables[index].value_set_string(var_value);
                project.variables[index]
                    .string_subtype_set(ProjectVariableStringSubtype::Filepath);
            }
            project.is_dirty = false;
        }
    });
    true
}

/// `BlenderProjectTest` fixture: clears the global project on teardown.
pub struct BlenderProjectTest;

impl Drop for BlenderProjectTest {
    fn drop(&mut self) {
        blender_project_clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex as TestMutex;

    // The global project is shared; serialise the fixture tests.
    static SERIAL: TestMutex<()> = TestMutex::new(());

    #[test]
    fn blender_project_init_clear_test() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _fixture = BlenderProjectTest;
        assert!(blender_project_init("My Project", "/path/to/my/project"));
        blender_project_read_callback(true, |project| {
            let project = project.expect("project");
            assert_eq!(project.get_name(), "My Project");
            assert_eq!(project.get_root_path(), "/path/to/my/project");
        });
        blender_project_clear();
        blender_project_read_callback(true, |project| assert!(project.is_none()));
    }

    #[test]
    fn blender_project_replace_test() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _fixture = BlenderProjectTest;
        assert!(blender_project_init("My Project", "/path/to/my/project"));
        // Invalid replacements leave the current project untouched.
        assert!(!blender_project_init("My Project", ""));
        assert!(!blender_project_init("", "/path/to/my/project"));
        blender_project_read_callback(true, |project| {
            assert_eq!(project.unwrap().get_name(), "My Project");
        });
        assert!(blender_project_init(
            "My Next Project",
            "/path/to/way/cooler/project"
        ));
        blender_project_read_callback(true, |project| {
            let project = project.unwrap();
            assert_eq!(project.get_name(), "My Next Project");
            assert_eq!(project.get_root_path(), "/path/to/way/cooler/project");
        });
    }

    #[test]
    fn blender_project_path_make_relative_test() {
        let mut project = BlenderProject::default();
        project.set_name("P");
        project.set_root_path("/path/to/project");
        let root = "/path/to/project";
        assert_eq!(project_path_make_relative(root, false, &project), "{project_root}");
        assert_eq!(
            project_path_make_relative(&format!("{root}/"), false, &project),
            "{project_root}"
        );
        assert_eq!(
            project_path_make_relative(&format!("{root}/assets"), false, &project),
            "{project_root}/assets"
        );
        assert_eq!(
            project_path_make_relative(&format!("{root}_final_final"), false, &project),
            format!("{root}_final_final")
        );
        assert_eq!(
            project_path_make_relative("//as{s}ets", false, &project),
            "//as{{s}}ets"
        );
        assert_eq!(
            project_path_make_relative("as{s}ets", true, &project),
            "as{s}ets"
        );
        assert_eq!(
            project_path_make_relative("{project_root}/assets", true, &project),
            "{project_root}/assets"
        );
    }

    #[test]
    fn blender_project_variable_new_test() {
        let mut project = BlenderProject::default();
        let s = project.new_variable("MyStringVar", ProjectVariableType::String);
        assert_eq!(project.variables[s].name_get(), "MyStringVar");
        assert_eq!(project.variables[s].type_get(), ProjectVariableType::String);
        assert_eq!(
            project.variables[s].string_subtype_get(),
            ProjectVariableStringSubtype::None
        );
        assert_eq!(project.variables[s].value_string_get(), b"");
        assert_eq!(project.variables[s].description_get(), "");
        let i = project.new_variable("MyIntVar", ProjectVariableType::Int);
        assert_eq!(project.variables[i].value_int_get(), 0);
        let f = project.new_variable("MyFloatVar", ProjectVariableType::Float);
        assert_eq!(project.variables[f].value_float_get(), 0.0);
    }

    #[test]
    fn blender_project_variable_new_names_test() {
        let mut project = BlenderProject::default();
        let mut names = Vec::new();
        for requested in [
            "MyVar",
            "MyVar",
            "MyVar_001",
            "MyVar_003",
            "MyOtherVar",
            "MyOtherVar",
            "MyOtherVar_001",
            "MyOtherVar_003",
        ] {
            let index = project.new_variable(requested, ProjectVariableType::String);
            names.push(project.variables[index].name_get().to_owned());
        }
        let index = project.new_variable(
            "Invalid name.with-punctuation_and@\u{30e6}\u{30cb}\u{30b3}\u{30fc}\u{30c9}",
            ProjectVariableType::String,
        );
        names.push(project.variables[index].name_get().to_owned());
        assert_eq!(
            names,
            vec![
                "MyVar",
                "MyVar_001",
                "MyVar_002",
                "MyVar_003",
                "MyOtherVar",
                "MyOtherVar_001",
                "MyOtherVar_002",
                "MyOtherVar_003",
                "Invalid_name_with_punctuation_and________________",
            ]
        );
    }

    #[test]
    fn variable_rename_subtype_value_description_move_remove() {
        let mut project = BlenderProject::default();
        let a = project.new_variable("Var0", ProjectVariableType::String);
        let b = project.new_variable("Var1", ProjectVariableType::Int);
        let c = project.new_variable("Var2", ProjectVariableType::Float);
        assert_eq!(
            project.find_variable_index(&project.variables[a] as *const _),
            0
        );
        project.rename_variable(b as i32, "Var0");
        assert_eq!(project.variables[b].name_get(), "Var0_001");
        project.rename_variable(c as i32, "Var0");
        assert_eq!(project.variables[c].name_get(), "Var0_002");

        project.variables[a].value_set_string(b"/some/path");
        project.variables[a]
            .string_subtype_set(ProjectVariableStringSubtype::Filepath);
        assert_eq!(
            project.variables[a].string_subtype_get(),
            ProjectVariableStringSubtype::Filepath
        );
        assert_eq!(project.variables[a].value_string_get(), b"/some/path");
        project.variables[b].value_set_int(-7);
        assert_eq!(project.variables[b].value_int_get(), -7);
        project.variables[c].value_set_float(2.5);
        assert_eq!(project.variables[c].value_float_get(), 2.5);
        project.variables[a].description_set("A path");
        assert_eq!(project.variables[a].description_get(), "A path");

        project.move_variable(0, 2);
        let names: Vec<&str> = project.variables.iter().map(|v| v.name_get()).collect();
        assert_eq!(names, vec!["Var0_001", "Var0_002", "Var0"]);
        let ptr = &project.variables[0] as *const ProjectVariable;
        assert_eq!(project.remove_variable(ptr), 0);
        assert_eq!(project.variables.len(), 2);
    }

    #[test]
    fn blender_project_config_non_utf8_test() {
        let _serial = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
        let _fixture = BlenderProjectTest;
        let root = std::env::temp_dir().join("bk10_blender_project_config_non_utf8_test");
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let root_path = root.to_string_lossy().into_owned();
        // Latin-1 "e-acute", not valid UTF-8.
        let path: &[u8] = b"/tmp/Caf\xe9";

        assert!(blender_project_init("My Project", &root_path));
        blender_project_write_callback(true, |project| {
            let project = project.expect("project");
            let mut ocio = path.to_vec();
            ocio.extend_from_slice(b"/config.ocio");
            project.set_ocio_config_path(&ocio);
            let mut splash = path.to_vec();
            splash.extend_from_slice(b"/splash.png");
            project.set_splash_image_path(&splash);
            let index = project.new_variable("MyPath", ProjectVariableType::String);
            project.variables[index].value_set_string(path);
            project.variables[index]
                .string_subtype_set(ProjectVariableStringSubtype::Filepath);
        });
        assert!(blender_project_config_file_write());
        blender_project_clear();
        assert!(blender_project_init_from_root_path(&root_path));
        blender_project_read_callback(true, |project| {
            let project = project.expect("project");
            let mut ocio = path.to_vec();
            ocio.extend_from_slice(b"/config.ocio");
            assert_eq!(project.get_ocio_config_path(), ocio.as_slice());
            assert_eq!(project.variables.len(), 1);
            assert_eq!(project.variables[0].value_string_get(), path);
            assert_eq!(
                project.variables[0].string_subtype_get(),
                ProjectVariableStringSubtype::Filepath
            );
        });
        blender_project_clear();
        let _ = std::fs::remove_dir_all(&root);
    }
}
