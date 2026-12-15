//! CPack packaging metadata, generators and archive targets.
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/cmake/packaging.cmake";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 155;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: git/date probes, CPack include and archive commands recorded as actions";


/// A recorded build-system action (execution is the caller's job).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    FindPackage { name: &'static str, required: bool },
    Include { path: &'static str },
    SetVariable { name: String, value: String },
    Message { level: &'static str, text: String },
    RunCommand { argv: Vec<String> },
    CreateTarget { name: String, kind: &'static str },
}
/// One function/macro declared by the original file.
#[derive(Clone, Copy, Debug)]
pub struct DeclaredCallable {
    pub kind: &'static str, // "function" or "macro"
    pub name: &'static str,
    pub args: &'static str,
}
pub const CALLABLES: &[DeclaredCallable] = &[
    DeclaredCallable { kind: "function", name: "add_package_archive", args: "packagename extension" },
];
pub const FIND_PACKAGES: &[&str] = &[
    "Git",
];
pub const INCLUDES: &[&str] = &[
    "build_files/cmake/RpmBuild.cmake",
    "CPack",
];
pub const SET_VARIABLES: &[&str] = &[
    "PROJECT_DESCRIPTION",
    "PROJECT_COPYRIGHT",
    "PROJECT_CONTACT",
    "PROJECT_VENDOR",
    "MAJOR_VERSION",
    "MINOR_VERSION",
    "PATCH_VERSION",
    "CPACK_SYSTEM_NAME",
    "CPACK_PACKAGE_DESCRIPTION",
    "CPACK_PACKAGE_VENDOR",
    "CPACK_PACKAGE_CONTACT",
    "CPACK_RESOURCE_FILE_LICENSE",
    "CPACK_PACKAGE_INSTALL_DIRECTORY",
    "CPACK_PACKAGE_VERSION_MAJOR",
    "CPACK_PACKAGE_VERSION_MINOR",
    "CPACK_PACKAGE_VERSION_PATCH",
    "MY_WC_HASH",
    "BUILD_REV",
    "PACKAGE_ARCH",
    "CPACK_PACKAGE_FILE_NAME",
    "CPACK_GENERATOR",
    "CPACK_RPM_PACKAGE_RELEASE",
    "CPACK_SET_DESTDIR",
    "CPACK_PACKAGE_DESCRIPTION_SUMMARY",
    "CPACK_PACKAGE_RELOCATABLE",
    "CPACK_RPM_PACKAGE_LICENSE",
    "CPACK_RPM_PACKAGE_GROUP",
    "CPACK_RPM_USER_BINARY_SPECFILE",
    "CPACK_COMPONENT_LIBRARIES_HIDDEN",
    "CPACK_PACKAGE_INSTALL_REGISTRY_KEY",
    "CPACK_NSIS_MUI_ICON",
    "CPACK_NSIS_COMPRESSOR",
    "CPACK_WIX_PRODUCT_ICON",
    "BLENDER_NAMESPACE_GUID",
    "CPACK_WIX_TEMPLATE",
    "CPACK_WIX_UI_BANNER",
    "CPACK_WIX_UI_DIALOG",
    "CPACK_WIX_EXTRA_SOURCES",
    "CPACK_WIX_UI_REF",
    "CPACK_WIX_LIGHT_EXTRA_FLAGS",
    "CPACK_PACKAGE_EXECUTABLES",
    "CPACK_CREATE_DESKTOP_LINKS",
    "build_archive",
    "package_output",
];

/// Whether the original declares a callable with this name.
pub fn declares(name: &str) -> bool { CALLABLES.iter().any(|c| c.name == name) }
/// Recorded actions for the file's top-level includes and package probes.
pub fn top_level_actions() -> Vec<Action> {
    let mut v: Vec<Action> = INCLUDES.iter().map(|p| Action::Include { path: p }).collect();
    v.extend(FIND_PACKAGES.iter().map(|n| Action::FindPackage { name: n, required: false }));
    v
}

pub const PROJECT_DESCRIPTION: &str =
    "Blender is the free and open source 3D creation suite software.";
pub const PROJECT_CONTACT: &str = "foundation@blender.org";
pub const PROJECT_VENDOR: &str = "Blender Foundation";
pub const BLENDER_NAMESPACE_GUID: &str = "507F933F-5898-404A-9A05-18282FD491A6";
pub fn project_copyright(current_year: u32) -> String {
    format!("Copyright (C) 2001-{} Blender Authors", current_year)
}
/// `PACKAGE_ARCH`: windows64/windows32 under MSVC, else the processor.
pub fn package_arch(msvc: bool, sizeof_void_p: u32, system_processor: &str) -> String {
    if msvc {
        if sizeof_void_p == 8 { "windows64".into() } else { "windows32".into() }
    } else {
        system_processor.into()
    }
}
/// `CPACK_PACKAGE_FILE_NAME`, honouring the override name.
#[allow(clippy::too_many_arguments)]
pub fn package_file_name(override_name: Option<&str>, project_lower: &str,
                         major: u32, minor: u32, patch: u32,
                         date: &str, build_rev: &str, arch: &str) -> String {
    match override_name {
        Some(name) => format!("{}-{}", name, arch),
        None => format!("{}-{}.{}.{}-git{}.{}-{}",
                        project_lower, major, minor, patch, date, build_rev, arch),
    }
}
/// CPack generator chosen per platform (RPM only when rpmbuild exists).
pub fn cpack_generator(system_name: &str, rpmbuild_found: bool) -> Option<&'static str> {
    match system_name {
        "Linux" if rpmbuild_found => Some("RPM"),
        "Darwin" => Some("DragNDrop"),
        _ => None,
    }
}
/// Windows install directory / registry key.
pub fn windows_install_directory(major: u32, minor: u32) -> String {
    format!("Blender Foundation/Blender {}.{}", major, minor)
}
/// Archive target planned by `add_package_archive` + platform dispatch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackageArchive {
    pub package_name: String,
    pub extension: &'static str,
    pub output: String,
    pub command: Vec<String>,
}
pub fn add_package_archive(source_dir: &str, binary_dir: &str,
                           package_name: &str, extension: &'static str) -> PackageArchive {
    PackageArchive {
        package_name: package_name.into(),
        extension,
        output: format!("{}/release/{}.{}", binary_dir, package_name, extension),
        command: vec!["python".into(),
            format!("{}/build_files/package_spec/build_archive.py", source_dir),
            package_name.into(), extension.into(), "bin".into(), "release".into()],
    }
}
/// Platform dispatch at the end of the file: zip on Apple, tar.xz on Unix.
pub fn platform_archive(source_dir: &str, binary_dir: &str, project: &str,
                        version: &str, build_rev: &str, apple: bool, unix: bool,
                        osx_architectures: &str, system_name: &str,
                        system_processor: &str) -> Option<PackageArchive> {
    if apple {
        Some(add_package_archive(source_dir, binary_dir,
            &format!("{}-{}-{}-OSX-{}", project, version, build_rev, osx_architectures),
            "zip"))
    } else if unix {
        Some(add_package_archive(source_dir, binary_dir,
            &format!("{}-{}-{}-{}-{}", project, version, build_rev,
                     system_name.to_lowercase(), system_processor),
            "tar.xz"))
    } else {
        None
    }
}
/// Recorded probes: git short hash (12) and build date.
pub fn probe_actions(source_dir: &str) -> Vec<Action> {
    vec![
        Action::RunCommand { argv: vec!["git".into(), "rev-parse".into(),
            "--short=12".into(), "HEAD".into()] },
        Action::RunCommand { argv: vec!["date".into(), "+%Y%m%d".into()] },
        Action::Include { path: "CPack" },
        Action::SetVariable { name: "CMAKE_SOURCE_DIR".into(), value: source_dir.into() },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for c in CALLABLES { assert!(declares(c.name)); }
        assert_eq!(top_level_actions().len(), INCLUDES.len() + FIND_PACKAGES.len());
    }
}
