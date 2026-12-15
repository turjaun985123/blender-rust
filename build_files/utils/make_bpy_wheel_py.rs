//! Builds the bpy Python wheel from a WITH_PYTHON_MODULE install tree.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/utils/make_bpy_wheel.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 310;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: setuptools/wheel build and file moves recorded as actions";


/// A recorded side effect (execution is the caller's job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    RunCommand { argv: Vec<String>, env: Vec<(String, String)> },
    ReadFile { path: String },
    WriteFile { path: String },
    RemovePath { path: String },
    CopyTree { from: String, to: String },
    MakeDir { path: String },
    Print { text: String },
    PrintError { text: String },
}
/// One function declared by the original script.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredFunction { pub name: &'static str, pub args: &'static str }
pub const FUNCTIONS: &[DeclaredFunction] = &[
    DeclaredFunction { name: "find_dominating_file", args: "path: str, search: Sequence[str]," },
    DeclaredFunction { name: "cmake_cache_var_iter", args: "filepath_cmake_cache: str" },
    DeclaredFunction { name: "cmake_cache_var", args: "filepath_cmake_cache: str, var: str" },
    DeclaredFunction { name: "cmake_cache_var_or_exit", args: "filepath_cmake_cache: str, var: str" },
    DeclaredFunction { name: "argparse_create", args: "" },
    DeclaredFunction { name: "main", args: "" },
    DeclaredFunction { name: "package_files", args: "root_dir: str" },
    DeclaredFunction { name: "has_ext_modules", args: "self" },
    DeclaredFunction { name: "get_tag", args: "self" },
];
pub const CLASSES: &[&str] = &[

];
pub const CLI_ARGUMENTS: &[&str] = &[
    "install_dir",
    "--build-dir",
    "--output-dir",
];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub install_dir: String,
    pub build_dir: Option<String>,
    pub output_dir: Option<String>,
}
pub fn parse_args(argv: &[String]) -> Args {
    let mut args = Args::default();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--build-dir" => args.build_dir = it.next().cloned(),
            "--output-dir" => args.output_dir = it.next().cloned(),
            other if !other.starts_with('-') => args.install_dir = other.into(),
            _ => {}
        }
    }
    args
}
/// Walk up from `path` looking for any of `search` (dominating file).
pub fn find_dominating_file(path: &str, search: &[&str],
                            exists: &dyn Fn(&str) -> bool) -> Option<String> {
    let mut dir = path.trim_end_matches('/').to_string();
    loop {
        for name in search {
            let candidate = format!("{}/{}", dir, name);
            if exists(&candidate) { return Some(candidate); }
        }
        match dir.rfind('/') {
            Some(0) | None => return None,
            Some(i) => dir.truncate(i),
        }
    }
}
/// Iterate `NAME:TYPE=value` entries of a CMakeCache.txt body.
pub fn cmake_cache_vars(body: &str) -> Vec<(String, String)> {
    body.lines()
        .filter(|l| !l.starts_with("//") && !l.starts_with('#'))
        .filter_map(|l| {
            let (name_type, value) = l.split_once('=')?;
            let name = name_type.split(':').next()?;
            Some((name.to_string(), value.to_string()))
        })
        .collect()
}
pub fn cmake_cache_var(body: &str, var: &str) -> Option<String> {
    cmake_cache_vars(body).into_iter().find(|(n, _)| n == var).map(|(_, v)| v)
}
/// Python version digits from PYTHON_VERSION ("3.11" -> (3, 11);
/// a bare "3" gains a zero minor).
pub fn python_version_number(version: &str) -> (u32, u32) {
    let mut parts = version.split('.').map(|digit| {
        digit.chars().filter(|c| c.is_ascii_digit()).collect::<String>()
            .parse::<u32>().unwrap_or(0)
    });
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0))
}
pub fn python_tag(v: (u32, u32)) -> String { format!("py{}{}", v.0, v.1) }
pub fn cpython_tag(v: (u32, u32)) -> String { format!("cp{}{}", v.0, v.1) }
pub fn python_requires(v: (u32, u32)) -> String { format!("=={}.{}.*", v.0, v.1) }
/// Wheel platform tag per host platform.
pub fn platform_tag(sys_platform: &str, machine: &str,
                    osx_target_major: u32, glibc: &str) -> String {
    match sys_platform {
        "darwin" => format!("macosx_{}_0_{}", osx_target_major, machine),
        "win32" => {
            if machine.eq_ignore_ascii_case("arm64") {
                "win_arm64".into()
            } else {
                format!("win_{}", machine.to_lowercase())
            }
        }
        _ => format!("manylinux_{}_{}", glibc, machine.to_lowercase()),
    }
}
/// setuptools >= 70.1 bundles bdist_wheel; older needs the wheel package.
pub fn bdist_wheel_source(setuptools_version: &str) -> &'static str {
    let mut it = setuptools_version.split('.')
        .map(|p| p.parse::<u32>().unwrap_or(0));
    let major = it.next().unwrap_or(0);
    let minor = it.next().unwrap_or(0);
    if (major, minor) >= (70, 1) { "setuptools.command.bdist_wheel" }
    else { "wheel.bdist_wheel" }
}
/// Wheel filename: bpy-<version>-<cp>-<cp>-<platform>.whl
pub fn wheel_filename(blender_version: &str, v: (u32, u32), plat: &str) -> String {
    format!("bpy-{}-{}-{}-{}.whl", blender_version,
            cpython_tag(v), cpython_tag(v), plat)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}
