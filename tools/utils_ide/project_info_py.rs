//! Rust conversion of upstream Blender tool `tools/utils_ide/project_info.py`.
//!
//! Tool logic is implemented as pure functions where possible;
//! subprocess, filesystem, network, GUI and Blender-runtime effects are
//! recorded as action values for a caller to perform, and any such
//! omission is named in [`STATUS`].

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "tools/utils_ide/project_info.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 240;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: filesystem walk, cmake Eclipse-generator subprocess, compiler-defines subprocess and temp files recorded as actions, not executed";

pub const SIMPLE_PROJECTFILE: bool = false;

fn extension(filename: &str) -> &str {
    let name = filename.rsplit('/').next().unwrap_or(filename);
    match name.rfind('.') {
        Some(i) if i > 0 => &name[i..],
        _ => "",
    }
}

pub fn is_cmake(filename: &str) -> bool {
    extension(filename) == ".cmake" || filename.ends_with("CMakeLists.txt")
}
pub fn is_c_header(filename: &str) -> bool {
    matches!(extension(filename), ".h" | ".hpp" | ".hxx" | ".hh")
}
pub fn is_py(filename: &str) -> bool { extension(filename) == ".py" }
pub fn is_glsl(filename: &str) -> bool { extension(filename) == ".glsl" }
pub fn is_c(filename: &str) -> bool {
    matches!(extension(filename),
        ".c" | ".cpp" | ".cxx" | ".m" | ".mm" | ".rc" | ".cc" | ".inl" | ".osl")
}
pub fn is_c_any(filename: &str) -> bool { is_c(filename) || is_c_header(filename) }
pub fn is_project_file(filename: &str) -> bool {
    is_c_any(filename) || is_cmake(filename) || is_glsl(filename)
}

/// Filter a walked listing: skip hidden directory components, apply check.
pub fn source_list(entries: &[String], check: impl Fn(&str) -> bool) -> Vec<String> {
    entries.iter()
        .filter(|p| !p.split('/').any(|part| part.starts_with('.')) && check(p))
        .cloned().collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    CheckFileExists(String),
    RunCommand(Vec<String>),
    ReadFile(String),
    Print(String),
}

/// `init`: pick the build dir containing CMakeCache.txt, else fail.
pub fn init(cmake_path: &str, cwd: &str, cache_exists: impl Fn(&str) -> bool)
    -> Result<String, Vec<Action>>
{
    let mut path = cmake_path.to_string();
    if path.is_empty() || !cache_exists(&format!("{path}/CMakeCache.txt")) {
        path = cwd.to_string();
    }
    if !cache_exists(&format!("{path}/CMakeCache.txt")) {
        return Err(vec![Action::Print(format!(
            "CMakeCache.txt not found in {path:?} or {cwd:?}\n    \
             Pass CMake build dir as an argument, or run from that dir, aborting"))]);
    }
    Ok(path)
}

/// Value of a CMakeCache.txt variable (`NAME:TYPE=value`).
pub fn cmake_cache_var(cache_contents: &str, var: &str) -> Option<String> {
    for line in cache_contents.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("//") || line.starts_with('#') { continue; }
        if line.split(':').next() == Some(var) {
            return line.split_once('=').map(|(_, v)| v.to_string());
        }
    }
    None
}

pub fn project_name_get(cache_contents: &str) -> Option<String> {
    cmake_cache_var(cache_contents, "CMAKE_PROJECT_NAME")
}

/// Eclipse generator name for a make program, or an error message.
pub fn eclipse_generator(make_exe_basename: &str, windows: bool) -> Result<&'static str, String> {
    if windows { return Err("Error: win32 is not supported".to_string()); }
    if make_exe_basename.starts_with("make") || make_exe_basename.starts_with("gmake") {
        Ok("Eclipse CDT4 - Unix Makefiles")
    } else if make_exe_basename.starts_with("ninja") {
        Ok("Eclipse CDT4 - Ninja")
    } else {
        Err(format!("Unknown make program {make_exe_basename:?}"))
    }
}

/// Parse `.cproject` XML text for pathentry includes/defines, scoped to
/// the CDT core settings storage as in the original.
pub fn parse_cproject(xml: &str) -> (Vec<String>, Vec<(String, String)>) {
    let (mut includes, mut defines) = (Vec::new(), Vec::new());
    if !xml.contains("org.eclipse.cdt.core.settings") { return (includes, defines); }
    for entry in xml.split("<pathentry").skip(1) {
        let attr = |name: &str| -> Option<String> {
            let pat = format!("{name}=\"");
            entry.split(&pat).nth(1)
                .and_then(|rest| rest.split('"').next())
                .map(|v| v.replace("&quot;", "\""))
        };
        match attr("kind").as_deref() {
            Some("mac") => {
                if let (Some(n), Some(v)) = (attr("name"), attr("value")) {
                    defines.push((n, v));
                }
            }
            Some("inc") => {
                if let Some(inc) = attr("include") { includes.push(inc); }
            }
            _ => {}
        }
    }
    (includes, defines)
}

/// Plan for `cmake_advanced_info`.
pub fn advanced_info_plan(cmake_dir: &str, cache_contents: &str, windows: bool) -> Vec<Action> {
    let make_exe = match cmake_cache_var(cache_contents, "CMAKE_MAKE_PROGRAM") {
        Some(m) => m,
        None => return vec![Action::Print(
            "Make command not found: CMAKE_MAKE_PROGRAM".to_string())],
    };
    let basename = make_exe.rsplit('/').next().unwrap_or(&make_exe);
    match eclipse_generator(basename, windows) {
        Ok(generator) => vec![
            Action::Print(format!("CMAKE_DIR {cmake_dir:?}")),
            Action::RunCommand(vec!["cmake".into(), cmake_dir.to_string(),
                                    format!("-G{generator}")]),
            Action::ReadFile(format!("{cmake_dir}/.cproject")),
        ],
        Err(msg) => vec![Action::Print(msg)],
    }
}

/// Plan for `cmake_compiler_defines`: dump predefined macros via
/// `<compiler> -dM -E empty.c > empty.def`.
pub fn compiler_defines_plan(cache_contents: &str, temp_c: &str, temp_def: &str) -> Vec<Action> {
    match cmake_cache_var(cache_contents, "CMAKE_C_COMPILER") {
        None => vec![Action::Print(
            "Couldn't find the compiler, os defines will be omitted...".to_string())],
        Some(compiler) => vec![
            Action::RunCommand(vec![compiler, "-dM".into(), "-E".into(),
                                    temp_c.to_string(), ">".into(), temp_def.to_string()]),
            Action::ReadFile(temp_def.to_string()),
        ],
    }
}

pub fn parse_compiler_defines(def_contents: &str) -> Vec<String> {
    def_contents.lines().map(str::trim).filter(|l| !l.is_empty())
        .map(str::to_string).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn predicates_and_cache() {
        assert!(is_project_file("a/b.cpp") && is_project_file("CMakeLists.txt"));
        assert!(is_c_header("x.hh") && is_py("x.py") && !is_c("x.py"));
        let cache = "// comment\nCMAKE_PROJECT_NAME:STATIC=Blender\nCMAKE_MAKE_PROGRAM:FILEPATH=/usr/bin/ninja\n";
        assert_eq!(project_name_get(cache).as_deref(), Some("Blender"));
        assert_eq!(eclipse_generator("ninja", false), Ok("Eclipse CDT4 - Ninja"));
    }
    #[test] fn cproject() {
        let xml = "<storage moduleId=\"org.eclipse.cdt.core.settings\">\
            <pathentry kind=\"mac\" name=\"PREFIX\" path=\"\" value=\"&quot;/opt&quot;\"/>\
            <pathentry include=\"/usr/include\" kind=\"inc\" path=\"\" system=\"true\"/></storage>";
        let (includes, defines) = parse_cproject(xml);
        assert_eq!(includes, vec!["/usr/include"]);
        assert_eq!(defines, vec![("PREFIX".to_string(), "\"/opt\"".to_string())]);
    }
}
