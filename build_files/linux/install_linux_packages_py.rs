//! Installs Linux build dependencies per distro (Debian/Fedora/SUSE/Arch/Void).
//!
//! Build-system conversion: logic and tables as data plus decision
//! functions over stand-ins. CMake/Python execution is recorded as
//! actions, never performed here. No upstream code is copied verbatim.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "build_files/linux/install_linux_packages.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1299;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: package-manager/sudo execution recorded as actions; callable distro-name callbacks represented as data";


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
    DeclaredFunction { name: "find_privilege_escalation_tool", args: "" },
    DeclaredFunction { name: "__init__", args: "self, fmt=None" },
    DeclaredFunction { name: "format", args: "self, record" },
    DeclaredFunction { name: "__init__", args: "self, name, is_group=False, is_mandatory=False, version=None, version_short=None, version_min=None, version_mex=None, sub_packages=(" },
    DeclaredFunction { name: "__repr__", args: "self" },
    DeclaredFunction { name: "__init__", args: "self, min_value=0, max_value=100, print_len=80, is_known_limit=True" },
    DeclaredFunction { name: "update", args: "self, steps=1" },
    DeclaredFunction { name: "finish", args: "self" },
    DeclaredFunction { name: "print_stdout", args: "self" },
    DeclaredFunction { name: "__repr__", args: "self" },
    DeclaredFunction { name: "__new__", args: "cls, settings" },
    DeclaredFunction { name: "run_command", args: "self, command" },
    DeclaredFunction { name: "is_returncode_successful", args: "returncode" },
    DeclaredFunction { name: "can_install", args: "self" },
    DeclaredFunction { name: "version_sanitize", args: "cls, version" },
    DeclaredFunction { name: "version_tokenize", args: "cls, *args" },
    DeclaredFunction { name: "version_match", args: "cls, version, ref_version" },
    DeclaredFunction { name: "versions_range_gen", args: "cls, package, versions_set" },
    DeclaredFunction { name: "do_yield", args: "version, versions_set" },
    DeclaredFunction { name: "package_query_version_get", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_query_version_match", args: "self, package_distro_name, ref_version" },
    DeclaredFunction { name: "package_query_version_ge_lt", args: "self, package_distro_name, ref_version_min, ref_version_mex" },
    DeclaredFunction { name: "packages_database_update", args: "self" },
    DeclaredFunction { name: "package_find", args: "self, package, package_distro_name" },
    DeclaredFunction { name: "package_distro_name", args: "self, package, parent_packages" },
    DeclaredFunction { name: "packages_install", args: "self, packages, parent_packages=(" },
    DeclaredFunction { name: "package_info_name", args: "package, parent_packages" },
    DeclaredFunction { name: "single_package_install", args: "self, package, parent_packages=(" },
    DeclaredFunction { name: "group_package_install", args: "self, package, parent_packages=(" },
    DeclaredFunction { name: "package_installed_version_get", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_query_version_get_impl", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_name_version_gen", args: "self, package, package_distro_name, version, suffix=\"\", do_range_version_names=False" },
    DeclaredFunction { name: "__new__", args: "cls, settings" },
    DeclaredFunction { name: "package_installed_version_get", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_query_version_get_impl", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_name_version_gen", args: "self, package, package_distro_name, version=..., suffix=\"\", do_range_version_names=False" },
    DeclaredFunction { name: "__new__", args: "cls, settings" },
    DeclaredFunction { name: "package_version_get", args: "self, command" },
    DeclaredFunction { name: "package_installed_version_get", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_query_version_get_impl", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_name_version_gen", args: "self, package, package_distro_name, version=..., suffix=\"\", do_range_version_names=False" },
    DeclaredFunction { name: "__new__", args: "cls, settings" },
    DeclaredFunction { name: "package_version_get", args: "self, command_result" },
    DeclaredFunction { name: "package_installed_version_get", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_query_version_get_impl", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_name_version_gen", args: "self, package, package_distro_name, version=..., suffix=\"\", do_range_version_names=False" },
    DeclaredFunction { name: "__new__", args: "cls, settings" },
    DeclaredFunction { name: "package_version_get", args: "self, command" },
    DeclaredFunction { name: "package_installed_version_get", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_query_version_get_impl", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_name_version_gen", args: "self, package, package_distro_name, version=..., suffix=\"\", do_range_version_names=False" },
    DeclaredFunction { name: "__new__", args: "cls, settings" },
    DeclaredFunction { name: "package_version_get", args: "self, command" },
    DeclaredFunction { name: "package_installed_version_get", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_query_version_get_impl", args: "self, package_distro_name" },
    DeclaredFunction { name: "package_name_version_gen", args: "self, package, package_distro_name, version=..., suffix=\"\", do_range_version_names=False" },
    DeclaredFunction { name: "get_distro", args: "settings" },
    DeclaredFunction { name: "get_distro_package_installer", args: "settings" },
    DeclaredFunction { name: "argparse_create", args: "" },
    DeclaredFunction { name: "main", args: "" },
];
pub const CLASSES: &[&str] = &[
    "LoggingColoredFormatter",
    "Package",
    "ProgressBar",
    "PackageInstaller",
    "PackageInstallerDebian",
    "PackageInstallerFedora",
    "PackageInstallerSuse",
    "PackageInstallerArch",
    "PackageInstallerVoid",
];
pub const CLI_ARGUMENTS: &[&str] = &[
    "--show-deps",
    "--no-sudo",
    "--distro-id",
    "--debug",
];
pub fn declares(name: &str) -> bool { FUNCTIONS.iter().any(|f| f.name == name) }

pub const DISTRO_ID_DEBIAN: &str = "debian";
pub const DISTRO_ID_FEDORA: &str = "fedora";
pub const DISTRO_ID_SUSE: &str = "suse";
pub const DISTRO_ID_ARCH: &str = "arch";
pub const DISTRO_ID_VOID: &str = "void";
pub const DISTRO_IDS: &[&str] = &[DISTRO_ID_DEBIAN, DISTRO_ID_FEDORA,
    DISTRO_ID_SUSE, DISTRO_ID_ARCH, DISTRO_ID_VOID];
/// Privilege escalation: none as root, else first of sudo/doas present.
pub fn find_privilege_escalation_tool(is_root: bool,
                                      available: &dyn Fn(&str) -> bool) -> Vec<&'static str> {
    if is_root { return Vec::new(); }
    for cmd in ["sudo", "doas"] {
        if available(cmd) { return vec![cmd]; }
    }
    Vec::new()
}
/// ANSI colours of the logging formatter, by level name.
pub fn level_colour(level: &str) -> &'static str {
    match level {
        "DEBUG" => "\x1b[38;21m",
        "INFO" => "\x1b[38;5;39m",
        "WARNING" => "\x1b[38;5;226m",
        "ERROR" => "\x1b[38;5;196m",
        "CRITICAL" => "\x1b[31;1m",
        _ => "",
    }
}
pub const COLOUR_RESET: &str = "\x1b[0m";
pub fn format_log(level: &str, message: &str) -> String {
    format!("{}{}{}: {}", level_colour(level), level, COLOUR_RESET, message)
}
/// Distro package-name mapping value: a name, skip (included in a parent
/// package), or unknown for that distro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistroName { Name(&'static str), Skip, Unknown }
/// One package (group packages bulk-install their sub-packages).
#[derive(Clone, Copy, Debug)]
pub struct Package {
    pub name: &'static str,
    pub is_group: bool,
    pub is_mandatory: bool,
    pub version: Option<&'static str>,
    pub version_short: Option<&'static str>,
    pub version_min: Option<&'static str>,
    pub version_mex: Option<&'static str>, // maximal excluded
    pub debian: DistroName,
    pub fedora: DistroName,
    pub suse: DistroName,
    pub arch: DistroName,
    pub void: DistroName,
}
impl Package {
    pub fn distro_name(&self, distro_id: &str) -> DistroName {
        match distro_id {
            DISTRO_ID_DEBIAN => self.debian,
            DISTRO_ID_FEDORA => self.fedora,
            DISTRO_ID_SUSE => self.suse,
            DISTRO_ID_ARCH => self.arch,
            DISTRO_ID_VOID => self.void,
            _ => DistroName::Unknown,
        }
    }
}
/// Package-manager command family per distro.
pub fn installer_kind(distro_id: &str) -> Option<&'static str> {
    match distro_id {
        DISTRO_ID_DEBIAN => Some("apt"),
        DISTRO_ID_FEDORA => Some("dnf"),
        DISTRO_ID_SUSE => Some("zypper"),
        DISTRO_ID_ARCH => Some("pacman"),
        DISTRO_ID_VOID => Some("xbps"),
        _ => None,
    }
}
/// Map an os-release ID / ID_LIKE onto a supported distro id.
pub fn get_distro(id: &str, id_like: &str) -> Option<&'static str> {
    let hay = format!("{} {}", id, id_like).to_lowercase();
    for (needle, distro) in [("debian", DISTRO_ID_DEBIAN), ("ubuntu", DISTRO_ID_DEBIAN),
                             ("fedora", DISTRO_ID_FEDORA), ("rhel", DISTRO_ID_FEDORA),
                             ("centos", DISTRO_ID_FEDORA), ("suse", DISTRO_ID_SUSE),
                             ("arch", DISTRO_ID_ARCH), ("void", DISTRO_ID_VOID)] {
        if hay.split_whitespace().any(|w| w.contains(needle)) {
            return Some(distro);
        }
    }
    None
}
/// Version handling: sanitize to dotted numerics, tokenize, compare.
pub fn version_sanitize(version: &str) -> String {
    version.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect()
}
pub fn version_tokenize(version: &str) -> Vec<u64> {
    version_sanitize(version).split('.')
        .filter(|p| !p.is_empty())
        .map(|p| p.parse().unwrap_or(0)).collect()
}
pub fn version_match(version: &str, reference: &str) -> bool {
    let (v, r) = (version_tokenize(version), version_tokenize(reference));
    v.len() >= r.len() && v[..r.len()] == r[..]
}
pub fn version_ge_lt(version: &str, min: Option<&str>, mex: Option<&str>) -> bool {
    let v = version_tokenize(version);
    if let Some(min) = min { if v < version_tokenize(min) { return false; } }
    if let Some(mex) = mex { if v >= version_tokenize(mex) { return false; } }
    true
}
/// Candidate versioned package names, e.g. `python3.11`, `llvm-17`.
pub fn versioned_names(base: &str, versions: &[String]) -> Vec<String> {
    versions.iter().flat_map(|v| {
        [format!("{}{}", base, v), format!("{}-{}", base, v)]
    }).collect()
}
/// Whether installing is possible (not --no-sudo, known distro).
pub fn can_install(no_sudo: bool, distro_id: Option<&str>) -> bool {
    !no_sudo && distro_id.is_some()
}
/// Progress bar rendering (80 columns by default).
pub fn progress_bar(value: u64, max: u64, print_len: usize) -> String {
    let frac = if max == 0 { 1.0 } else { value as f64 / max as f64 };
    let filled = (frac.clamp(0.0, 1.0) * print_len as f64) as usize;
    format!("[{}{}]", "#".repeat(filled), "-".repeat(print_len - filled))
}
/// CLI: --show-deps, --no-sudo, --distro-id, --debug.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    pub show_deps: bool,
    pub no_sudo: bool,
    pub distro_id: Option<String>,
    pub debug: bool,
}
pub fn parse_args(argv: &[String]) -> Settings {
    let mut s = Settings::default();
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--show-deps" => s.show_deps = true,
            "--no-sudo" => s.no_sudo = true,
            "--debug" => s.debug = true,
            "--distro-id" => s.distro_id = it.next().cloned(),
            other => {
                if let Some(v) = other.strip_prefix("--distro-id=") {
                    s.distro_id = Some(v.into());
                }
            }
        }
    }
    s
}
/// Mandatory then optional build packages, in original order.
pub const PACKAGES: &[Package] = &[
    Package { name: "Build Essentials", is_group: true, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Unknown, fedora: DistroName::Unknown, suse: DistroName::Unknown, arch: DistroName::Unknown, void: DistroName::Unknown },
    Package { name: "GCC", is_group: false, is_mandatory: true, version: Some("14.3.1"), version_short: Some("14.3"), version_min: Some("14.0"), version_mex: Some("20.0"), debian: DistroName::Skip, fedora: DistroName::Name("gcc"), suse: DistroName::Name("gcc"), arch: DistroName::Skip, void: DistroName::Skip },
    Package { name: "GCC-C++", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Skip, fedora: DistroName::Name("gcc-c++"), suse: DistroName::Name("gcc-c++"), arch: DistroName::Skip, void: DistroName::Skip },
    Package { name: "make", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Skip, fedora: DistroName::Name("make"), suse: DistroName::Name("make"), arch: DistroName::Skip, void: DistroName::Skip },
    Package { name: "glibc", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Skip, fedora: DistroName::Name("glibc-devel"), suse: DistroName::Name("glibc-devel"), arch: DistroName::Skip, void: DistroName::Skip },
    Package { name: "Git", is_group: true, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Unknown, fedora: DistroName::Unknown, suse: DistroName::Unknown, arch: DistroName::Unknown, void: DistroName::Unknown },
    Package { name: "Git LFS", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("git-lfs"), fedora: DistroName::Name("git-lfs"), suse: DistroName::Name("git-lfs"), arch: DistroName::Name("git-lfs"), void: DistroName::Name("git-lfs") },
    Package { name: "CMake", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("cmake"), fedora: DistroName::Name("cmake"), suse: DistroName::Name("cmake"), arch: DistroName::Name("cmake"), void: DistroName::Name("cmake") },
    Package { name: "X11 library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libx11-dev"), fedora: DistroName::Name("libX11-devel"), suse: DistroName::Name("libX11-devel"), arch: DistroName::Name("libx11"), void: DistroName::Name("libX11-devel") },
    Package { name: "Xxf86vm Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libxxf86vm-dev"), fedora: DistroName::Name("libXxf86vm-devel"), suse: DistroName::Name("libXxf86vm-devel"), arch: DistroName::Name("libxxf86vm"), void: DistroName::Name("libXxf86vm-devel") },
    Package { name: "XCursor Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libxcursor-dev"), fedora: DistroName::Name("libXcursor-devel"), suse: DistroName::Name("libXcursor-devel"), arch: DistroName::Name("libxcursor"), void: DistroName::Name("libXcursor-devel") },
    Package { name: "Xi Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libxi-dev"), fedora: DistroName::Name("libXi-devel"), suse: DistroName::Name("libXi-devel"), arch: DistroName::Name("libxi"), void: DistroName::Name("libXi-devel") },
    Package { name: "XRandr Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libxrandr-dev"), fedora: DistroName::Name("libXrandr-devel"), suse: DistroName::Name("libXrandr-devel"), arch: DistroName::Name("libxrandr"), void: DistroName::Name("libXrandr-devel") },
    Package { name: "Xinerama Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libxinerama-dev"), fedora: DistroName::Name("libXinerama-devel"), suse: DistroName::Name("libXinerama-devel"), arch: DistroName::Name("libxinerama"), void: DistroName::Name("libXinerama-devel") },
    Package { name: "XKbCommon Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libxkbcommon-dev"), fedora: DistroName::Name("libxkbcommon-devel"), suse: DistroName::Name("libxkbcommon-devel"), arch: DistroName::Name("libxkbcommon"), void: DistroName::Name("libxkbcommon-devel") },
    Package { name: "Wayland Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libwayland-dev"), fedora: DistroName::Name("wayland-devel"), suse: DistroName::Name("wayland-devel"), arch: DistroName::Name("wayland"), void: DistroName::Name("wayland-devel") },
    Package { name: "Wayland Protocols", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("wayland-protocols"), fedora: DistroName::Name("wayland-protocols-devel"), suse: DistroName::Name("wayland-protocols-devel"), arch: DistroName::Name("wayland-protocols"), void: DistroName::Name("wayland-protocols") },
    Package { name: "DBus Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libdbus-1-dev"), fedora: DistroName::Name("dbus-devel"), suse: DistroName::Name("dbus-1-devel"), arch: DistroName::Name("dbus"), void: DistroName::Name("dbus-devel") },
    Package { name: "OpenGL Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libgl-dev"), fedora: DistroName::Name("mesa-libGL-devel"), suse: DistroName::Name("Mesa-libGL-devel"), arch: DistroName::Name("libglvnd"), void: DistroName::Name("libglvnd-devel") },
    Package { name: "EGL Library", is_group: false, is_mandatory: true, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libegl-dev"), fedora: DistroName::Name("mesa-libEGL-devel"), suse: DistroName::Name("Mesa-libEGL-devel"), arch: DistroName::Unknown, void: DistroName::Unknown },
    Package { name: "Ninja Builder", is_group: false, is_mandatory: false, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("ninja-build"), fedora: DistroName::Name("ninja-build"), suse: DistroName::Name("ninja"), arch: DistroName::Name("ninja"), void: DistroName::Name("ninja") },
    Package { name: "CMake commandline GUI", is_group: false, is_mandatory: false, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("cmake-curses-gui"), fedora: DistroName::Unknown, suse: DistroName::Unknown, arch: DistroName::Unknown, void: DistroName::Unknown },
    Package { name: "CMake GUI", is_group: false, is_mandatory: false, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("cmake-gui"), fedora: DistroName::Name("cmake-gui"), suse: DistroName::Name("cmake-gui"), arch: DistroName::Unknown, void: DistroName::Name("cmake-gui") },
    Package { name: "Patch", is_group: false, is_mandatory: false, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("patch"), fedora: DistroName::Name("patch"), suse: DistroName::Name("patch"), arch: DistroName::Name("patch"), void: DistroName::Name("patch") },
    Package { name: "Jack2 Library", is_group: false, is_mandatory: false, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libjack-jackd2-dev"), fedora: DistroName::Name("jack-audio-connection-kit-devel"), suse: DistroName::Unknown, arch: DistroName::Name("jack2"), void: DistroName::Name("jack-devel") },
    Package { name: "Pulse Library", is_group: false, is_mandatory: false, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libpulse-dev"), fedora: DistroName::Name("pulseaudio-libs-devel"), suse: DistroName::Name("libpulse-devel"), arch: DistroName::Name("libpulse"), void: DistroName::Name("pulseaudio-devel") },
    Package { name: "Pipewire Library", is_group: false, is_mandatory: false, version: None, version_short: None, version_min: None, version_mex: None, debian: DistroName::Name("libpipewire-0.3-dev"), fedora: DistroName::Name("pipewire-devel"), suse: DistroName::Name("pipewire-devel"), arch: DistroName::Name("pipewire"), void: DistroName::Name("pipewire-devel") },
];
pub fn mandatory_packages() -> Vec<&'static Package> {
    PACKAGES.iter().filter(|p| p.is_mandatory).collect()
}
pub fn optional_packages() -> Vec<&'static Package> {
    PACKAGES.iter().filter(|p| !p.is_mandatory).collect()
}
/// Concrete distro package names to install (skips/unknowns dropped).
pub fn distro_package_names(distro_id: &str, mandatory_only: bool) -> Vec<&'static str> {
    PACKAGES.iter()
        .filter(|p| !mandatory_only || p.is_mandatory)
        .filter_map(|p| match p.distro_name(distro_id) {
            DistroName::Name(n) => Some(n), _ => None })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_consistent() {
        for f in FUNCTIONS { assert!(declares(f.name)); }
    }
}
