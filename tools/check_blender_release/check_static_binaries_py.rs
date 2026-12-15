//! Release check: shipped binaries must only link allowed system libraries (self-contained/static packaging).
//!
//! Converted from upstream Blender `tools/check_blender_release/check_static_binaries.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_blender_release/check_static_binaries.py";
pub const ORIGINAL_LINES: u32 = 227;
pub const STATUS: &str = "written";

/// System libraries a release binary may link dynamically.
pub const ALLOWED_LIBS: &[&str] = &[
    "ld-linux.so",
    "ld-linux-x86-64.so",
    "ld-linux-aarch64.so",
    "libc.so",
    "libm.so",
    "libstdc++.so",
    "libdl.so",
    "libpthread.so",
    "libgcc_s.so",
    "librt.so",
    "libutil.so",
    "libcrypt.so",
    "libuuid.so",
    "libpanelw.so",
    "libncursesw.so",
    "libtinfo.so",
    "libdrm.so",
    "libX11.so",
    "libXext.so",
    "libXrender.so",
    "libXxf86vm.so",
    "libXi.so",
    "libXfixes.so",
    "libxkbcommon.so",
    "libICE.so",
    "libSM.so",
    "libXt.so",
    "libOpenGL.so",
    "libGLX.so",
    "libze_loader.so",
    "libGL.so",
    "libGLU.so",
    "libglapi.so",
    "libxcb.so",
];

pub const IGNORE_FILES: &[&str] = &["blender-launcher"];
pub const IGNORE_EXTENSION: &[&str] = &[".sh", ".py"];
/// Extra libraries allowed for sanitizer (ASAN/UBSAN) builds.
pub const SANITIZER_LIBS: &[&str] = &["libasan.so", "libubsan.so"];

/// Parse `ldd` output into library file names. Indirect dependencies
/// are included and `not found` entries surface as their name, which is
/// why upstream prefers objdump; kept for parity.
pub fn parse_ldd_output(output: &str) -> Vec<String> {
    let mut libraries = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let name = line.split("=>").next().unwrap_or("");
        let name = name.split(" (").next().unwrap_or("").trim();
        let base = name.rsplit('/').next().unwrap_or(name);
        libraries.push(base.to_string());
    }
    libraries
}

/// Parse `objdump -p` output: the direct `NEEDED` dependencies only.
pub fn parse_objdump_output(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .filter_map(|l| l.strip_prefix("NEEDED"))
        .map(|rest| rest.trim().to_string())
        .collect()
}

/// Which external tool collects dependencies (upstream: objdump, the
/// safe option that never executes the binary).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NeededLibrariesTool {
    Ldd,
    Objdump,
}

pub const NEEDED_LIBRARIES_TOOL: NeededLibrariesTool = NeededLibrariesTool::Objdump;

pub fn needed_libraries_command(tool: NeededLibrariesTool, binary: &str) -> Vec<String> {
    match tool {
        NeededLibrariesTool::Ldd => vec!["ldd".into(), binary.into()],
        NeededLibrariesTool::Objdump => vec!["objdump".into(), "-p".into(), binary.into()],
    }
}

/// Strip the ABI suffix: `libexample.so.1.0` becomes `libexample.so`.
pub fn strip_library_abi(lib_name: &str) -> String {
    let mut name = lib_name.to_string();
    loop {
        let stripped = match name.rfind('.') {
            Some(i) if i + 1 < name.len() && name[i + 1..].chars().all(|c| c.is_ascii_digit()) => {
                name[..i].to_string()
            }
            _ => name.clone(),
        };
        if stripped == name {
            return name;
        }
        name = stripped;
    }
}

/// The full allow-list for a release directory: base list, sanitizer
/// extras when applicable, bundled `lib/*.so`, OIDN libraries without a
/// `.so` symlink (ABI-stripped) and bundled Python extension modules.
/// The caller supplies the three glob results.
pub fn allowed_libs(
    is_sanitizer_build: bool,
    bundled_lib_so: &[String],
    oidn_libs: &[String],
    python_libs: &[String],
) -> Vec<String> {
    let mut allowed: Vec<String> = ALLOWED_LIBS.iter().map(|s| s.to_string()).collect();
    if is_sanitizer_build {
        allowed.extend(SANITIZER_LIBS.iter().map(|s| s.to_string()));
    }
    allowed.extend(bundled_lib_so.iter().cloned());
    allowed.extend(oidn_libs.iter().map(|l| strip_library_abi(l)));
    allowed.extend(python_libs.iter().map(|p| {
        p.rsplit('/').next().unwrap_or(p).to_string()
    }));
    allowed
}

/// Check one binary's needed libraries against the allow-list;
/// returns one error string per disallowed library.
pub fn check_binary(binary: &str, libraries: &[String], allowed: &[String]) -> Vec<String> {
    libraries
        .iter()
        .filter(|lib| !allowed.iter().any(|a| a == &strip_library_abi(lib)))
        .map(|lib| format!("Error detected in {binary}: library used {lib}"))
        .collect()
}

/// Whether a directory entry gets checked: not a directory, not an
/// ignored file/script, and either executable or a shared library.
pub fn should_check(name: &str, is_dir: bool, mode: u32) -> bool {
    if is_dir || IGNORE_FILES.contains(&name) {
        return false;
    }
    if IGNORE_EXTENSION.iter().any(|ext| name.ends_with(ext)) {
        return false;
    }
    mode & 0o111 != 0 || name.ends_with(".so")
}

/// Sanity checks before walking the release directory.
pub fn directory_errors(directory: &str, exists: bool, is_dir: bool) -> Vec<String> {
    let mut errors = Vec::new();
    if !exists {
        errors.push(format!("Given directory does not exist: {directory}"));
    }
    if !is_dir {
        errors.push(format!("Given path is not a directory: {directory}"));
    }
    errors
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parsing_and_abi() {
        let ldd = "\tlinux-vdso.so.1 (0x00007ffd)\n\tlibc.so.6 => /lib/libc.so.6 (0x00007f)\n";
        assert_eq!(parse_ldd_output(ldd), vec!["linux-vdso.so.1", "libc.so.6"]);
        let obj = "Dynamic Section:\n  NEEDED               libc.so.6\n  NEEDED               libm.so.6\n";
        assert_eq!(parse_objdump_output(obj), vec!["libc.so.6", "libm.so.6"]);
        assert_eq!(strip_library_abi("libexample.so.1.0"), "libexample.so");
        assert_eq!(strip_library_abi("libc.so"), "libc.so");
    }
    #[test]
    fn checking() {
        let allowed = allowed_libs(false, &[], &["libOpenImageDenoise_core.so.2".into()], &[]);
        assert!(check_binary("blender", &["libc.so.6".into()], &allowed).is_empty());
        assert_eq!(check_binary("blender", &["libevil.so.1".into()], &allowed).len(), 1);
        assert!(should_check("blender", false, 0o755));
        assert!(should_check("libx.so", false, 0o644));
        assert!(!should_check("run.sh", false, 0o755));
        assert!(!should_check("blender-launcher", false, 0o755));
    }
}
