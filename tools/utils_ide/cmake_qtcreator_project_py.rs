//! Rust conversion of upstream Blender tool `tools/utils_ide/cmake_qtcreator_project.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/cmake_qtcreator_project.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 192;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: source-tree walk, project_info cmake queries and Qt Creator file writes recorded as actions, not executed";

use std::collections::BTreeSet;

pub const PROJECT_NAME_DEFAULT: &str = "Unknown";

pub fn quote_define(define: &str) -> String {
    if define.trim().contains(' ') { format!("\"{define}\"") } else { define.to_string() }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    WriteFile { path: String, contents: String },
    /// Write only when the file does not already exist.
    WriteFileIfMissing { path: String, contents: String },
    Print(String),
}

fn is_c_header(path: &str) -> bool {
    [".h", ".hpp", ".hxx", ".hh"].iter().any(|e| path.ends_with(e))
}

fn dirname(path: &str) -> &str {
    path.rsplit_once('/').map(|(d, _)| d).unwrap_or("")
}

/// Inputs gathered by `project_info` for the main project.
pub struct MainInputs {
    pub project_dir: String,
    pub files_rel: Vec<String>,
    pub includes: Vec<String>,
    pub defines: Vec<(String, String)>,
    pub compiler_defines: Vec<String>,
    pub cmake_project_name: Option<String>,
    pub simple_projectfile: bool,
    pub custom_config: Option<String>,
    pub windows: bool,
}

pub fn create_qtc_project_main(name: &str, inputs: &MainInputs) -> Vec<Action> {
    let mut files_rel = inputs.files_rel.clone();
    files_rel.sort();
    let dir = &inputs.project_dir;
    let mut actions = Vec::new();
    if inputs.simple_projectfile {
        let project_name = if name.is_empty() { PROJECT_NAME_DEFAULT } else { name };
        let file_name = project_name.to_lowercase();
        actions.push(Action::WriteFile {
            path: format!("{dir}/{file_name}.files"), contents: files_rel.join("\n") });
        let includes: BTreeSet<&str> = files_rel.iter()
            .filter(|f| is_c_header(f)).map(|f| dirname(f)).collect();
        actions.push(Action::WriteFile {
            path: format!("{dir}/{file_name}.includes"),
            contents: includes.into_iter().collect::<Vec<_>>().join("\n") });
        actions.push(Action::WriteFile {
            path: format!("{dir}/{file_name}.creator"), contents: "[General]\n".into() });
        actions.push(Action::WriteFileIfMissing {
            path: format!("{dir}/{file_name}.config"),
            contents: "// ADD PREDEFINED MACROS HERE!\n".into() });
        actions.push(Action::Print(format!(
            "Blender project file written to: {dir}/{file_name}.creator")));
        return actions;
    }
    let mut includes: BTreeSet<String> = inputs.includes.iter().cloned().collect();
    for f in &files_rel {
        if is_c_header(f) { includes.insert(dirname(f).to_string()); }
    }
    let project_name = if !name.is_empty() { name.to_string() }
        else { inputs.cmake_project_name.clone()
            .unwrap_or_else(|| PROJECT_NAME_DEFAULT.to_string()) };
    let file_name = project_name.to_lowercase();
    actions.push(Action::WriteFile {
        path: format!("{dir}/{file_name}.files"), contents: files_rel.join("\n") });
    actions.push(Action::WriteFile {
        path: format!("{dir}/{file_name}.includes"),
        contents: includes.into_iter().collect::<Vec<_>>().join("\n") });
    actions.push(Action::WriteFile {
        path: format!("{dir}/{file_name}.creator"), contents: "[General]\n".into() });
    let mut config = format!("// ADD PREDEFINED MACROS TO {file_name}_custom.config!\n");
    if let Some(custom) = &inputs.custom_config {
        config.push_str(custom);
        config.push('\n');
    }
    let mut defines_final: Vec<String> = inputs.defines.iter()
        .map(|(k, v)| format!("#define {k} {}", quote_define(v))).collect();
    if !inputs.windows { defines_final.extend(inputs.compiler_defines.iter().cloned()); }
    config.push_str(&defines_final.join("\n"));
    actions.push(Action::WriteFile {
        path: format!("{dir}/{file_name}.config"), contents: config });
    actions.push(Action::Print(format!(
        "Blender project file written to: {dir}/{file_name}.creator")));
    actions
}

pub fn create_qtc_project_python(name: &str, project_dir: &str,
                                 files_rel: &[String],
                                 cmake_project_name: Option<&str>) -> Vec<Action> {
    let mut files_rel = files_rel.to_vec();
    files_rel.sort();
    let base = if !name.is_empty() { name }
        else { cmake_project_name.unwrap_or(PROJECT_NAME_DEFAULT) };
    let file_name = format!("{base}_Python").to_lowercase();
    vec![
        Action::WriteFile { path: format!("{project_dir}/{file_name}.files"),
                            contents: files_rel.join("\n") },
        Action::WriteFile { path: format!("{project_dir}/{file_name}.creator"),
                            contents: "[General]\n".into() },
        Action::WriteFileIfMissing { path: format!("{project_dir}/{file_name}.config"),
            contents: "// ADD PREDEFINED MACROS HERE!\n".into() },
        Action::Print(format!(
            "Python project file written to:  {project_dir}/{file_name}.creator")),
    ]
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Args { pub name: String, pub build_dir: String }

pub fn argparse_create(args: &[String]) -> Result<Args, String> {
    let mut parsed = Args::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-n" | "--name" => { i += 1; parsed.name = args.get(i).cloned()
                .ok_or("--name requires a value")?; }
            "-b" | "--build-dir" => { i += 1; parsed.build_dir = args.get(i).cloned()
                .ok_or("--build-dir requires a value")?; }
            other => return Err(format!("unrecognized argument: {other}")),
        }
        i += 1;
    }
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn main_project() {
        assert_eq!(quote_define("/opt/my dir"), "\"/opt/my dir\"");
        let inputs = MainInputs {
            project_dir: "/build".into(),
            files_rel: vec!["../src/b.h".into(), "../src/a.c".into()],
            includes: vec!["/usr/include".into()],
            defines: vec![("PREFIX".into(), "/opt".into())],
            compiler_defines: vec!["#define __linux__ 1".into()],
            cmake_project_name: Some("Blender".into()),
            simple_projectfile: false, custom_config: None, windows: false,
        };
        let actions = create_qtc_project_main("", &inputs);
        assert!(actions.iter().any(|a| matches!(a,
            Action::WriteFile { path, contents }
            if path == "/build/blender.config" && contents.contains("#define PREFIX /opt"))));
        assert_eq!(argparse_create(&["-b".into(), "/build".into()]).unwrap().build_dir, "/build");
    }
}
