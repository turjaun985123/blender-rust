//! Creates the Blender source tarball (+manifest, md5), optionally with libraries/test data.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/utils/make_source_archive.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 318;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git/tar/md5sum execution recorded as actions";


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
    DeclaredFunction { name: "tarball_path", args: "output_dir: Path, version: make_utils.BlenderVersion, cli_args: Any" },
    DeclaredFunction { name: "manifest_path", args: "tarball: Path" },
    DeclaredFunction { name: "packages_path", args: "current_directory: Path, cli_args: Any" },
    DeclaredFunction { name: "create_manifest", args: "version: make_utils.BlenderVersion, outpath: Path, blender_srcdir: Path, packages_dir: Union[Path, None], exclude: List[Path] = []" },
    DeclaredFunction { name: "main_files_to_manifest", args: "blender_srcdir: Path, outfile: TextIO" },
    DeclaredFunction { name: "packages_to_manifest", args: "outfile: TextIO, packages_dir: Path" },
    DeclaredFunction { name: "create_tarball", args: "version: make_utils.BlenderVersion, tarball: Path, manifest: Path, blender_srcdir: Path, packages_dir: Union[Path, None]," },
    DeclaredFunction { name: "create_checksum_file", args: "tarball: Path" },
    DeclaredFunction { name: "cleanup", args: "manifest: Path" },
    DeclaredFunction { name: "git_gather_all_folders_to_package", args: "directory: Path = Path(\".\"" },
    DeclaredFunction { name: "is_path_ignored", args: "file: Path" },
    DeclaredFunction { name: "git_ls_files", args: "directory: Path = Path(\".\"" },
    DeclaredFunction { name: "git_command", args: "cli_args: str, split_char: str = \"\\n\"" },
];
pub const CLASSES: &[&str] = &[

];
pub const CLI_ARGUMENTS: &[&str] = &[
    "-p",
    "-t",
];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

pub const SKIP_NAMES: &[&str] = &[".gitignore", ".gitmodules", ".gitattributes",
    ".git-blame-ignore-revs", ".arcconfig", ".svn"];
pub const SKIP_FOLDERS: &[&str] = &[];
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CliArgs {
    pub include_packages: Option<String>,
    pub package_test_data: bool,
}
pub fn parse_args(argv: &[String]) -> CliArgs {
    let mut args = CliArgs::default();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-p" | "--include-packages" => args.include_packages = it.next().cloned(),
            "-t" | "--package-test-data" => args.package_test_data = true,
            _ => {}
        }
    }
    args
}
pub fn tarball_name(version: &str, args: &CliArgs) -> String {
    let extra = if args.include_packages.is_some() {
        "-with-libraries"
    } else if args.package_test_data {
        "-test-data"
    } else {
        ""
    };
    format!("blender{}-{}.tar.xz", extra, version)
}
/// Manifest path: strip both suffixes, append `-manifest.txt`.
pub fn manifest_path(tarball: &str) -> String {
    let (dir, name) = match tarball.rfind('/') {
        Some(i) => (&tarball[..=i], &tarball[i + 1..]),
        None => ("", tarball),
    };
    let mut stem = name;
    for _ in 0..2 {
        if let Some(i) = stem.rfind('.') { stem = &stem[..i]; }
    }
    format!("{}{}-manifest.txt", dir, stem)
}
pub fn checksum_path(tarball: &str) -> String { format!("{}.md5sum", tarball) }
/// A path is ignored when its name is skipped or it sits under a
/// skipped folder (relative to the repository root).
pub fn is_path_ignored(path: &str, skip_paths: &[String]) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    if SKIP_NAMES.contains(&name) { return true; }
    skip_paths.iter().any(|s| path == s || path.starts_with(&format!("{}/", s)))
}
/// GNU tar command (gtar on macOS) with the rename transform.
pub fn tar_command(sys_platform: &str, tarball: &str, manifest: &str,
                   srcdir_name: &str, version: &str,
                   packages_dir: Option<&str>) -> Vec<String> {
    let mut cmd = vec![if sys_platform == "darwin" { "gtar" } else { "tar" }.into(),
        "--create".into(), "--xz".into(),
        format!("--file={}", tarball),
        format!("--files-from={}", manifest)];
    if let Some(pkg) = packages_dir {
        cmd.push("--transform".into());
        cmd.push(format!("s,^{}/,packages/,g", pkg));
    }
    cmd.push("--transform".into());
    cmd.push(format!("s,^{}/,blender-{}/,g", srcdir_name, version));
    cmd
}
pub fn md5sum_command(tarball_name: &str) -> Vec<String> {
    vec!["md5sum".into(), tarball_name.into()]
}
/// Submodules with `update = none` are excluded from gathering.
pub fn submodule_included(update_setting: Option<&str>) -> bool {
    update_setting != Some("none")
}
/// git ls-files invocation for one repository directory.
pub fn git_ls_files_command(directory: &str) -> String {
    format!("git -C '{}' ls-files -z", directory)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}
