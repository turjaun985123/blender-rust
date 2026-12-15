//! Packages an install tree into a zip or tar.xz release archive.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/package_spec/build_archive.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 87;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: filesystem/archive execution recorded as actions";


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
    DeclaredFunction { name: "main", args: "" },
];
pub const CLASSES: &[&str] = &[

];
pub const CLI_ARGUMENTS: &[&str] = &[

];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

/// Parsed invocation: name extension install_dir output_dir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Args {
    pub package_name: String,
    pub extension: String,
    pub install_dir: String,
    pub output_dir: String,
}
pub fn parse_args(argv: &[String]) -> Result<Args, &'static str> {
    if argv.len() < 4 {
        return Err("Excepted arguments: ./build_archive.py name extension install_dir output_dir");
    }
    Ok(Args { package_name: argv[0].clone(), extension: argv[1].clone(),
              install_dir: argv[2].clone(), output_dir: argv[3].clone() })
}
pub fn package_archive_path(args: &Args) -> String {
    format!("{}/{}.{}", args.output_dir, args.package_name, args.extension)
}
/// Archive command + extra environment for an extension.
pub fn archive_command(args: &Args) -> Result<(Vec<String>, Vec<(String, String)>), String> {
    let archive = package_archive_path(args);
    match args.extension.as_str() {
        "zip" => Ok((vec!["zip".into(), "-9".into(), "-r".into(), archive,
                          args.package_name.clone()], Vec::new())),
        "tar.xz" => Ok((vec!["tar".into(), "-cf".into(), archive,
                             "--owner=0".into(), "--group=0".into(),
                             "--use-compress-program=xz".into(),
                             args.package_name.clone()],
                        vec![("XZ_OPT".into(), "-9".into())])),
        other => Err(format!("Unknown archive extension: {}", other)),
    }
}
/// Files stripped from the copied tree (makes* helpers).
pub fn is_stripped(file_name: &str) -> bool { file_name.starts_with("makes") }
/// Full recorded plan, in original order.
pub fn plan(args: &Args) -> Result<Vec<Action>, String> {
    let (argv, env) = archive_command(args)?;
    Ok(vec![
        Action::RemovePath { path: package_archive_path(args) },
        Action::RemovePath { path: args.package_name.clone() },
        Action::CopyTree { from: args.install_dir.clone(),
                           to: args.package_name.clone() },
        Action::MakeDir { path: args.output_dir.clone() },
        Action::RunCommand { argv, env },
        Action::RemovePath { path: args.package_name.clone() },
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}
