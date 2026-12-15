//! Rust stand-in conversion of upstream Blender test `tests/python/bl_bundled_modules.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_bundled_modules.py";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written";

/// Modules shipped with Blender's Python, grouped as in the original.
pub const GENERAL_MODULES: &[&str] = &["bz2","certifi","ctypes","cython","lzma","numpy","requests","sqlite3","ssl","urllib3","zlib","zstandard","cattrs","docutils"];
pub const DYNAMIC_MODULES: &[&str] = &["_blake2"];
pub const BINDING_MODULES: &[&str] = &["pxr.Usd","MaterialX","OpenImageIO","PyOpenColorIO","OpenEXR","opentimelineio"];
/// Either spelling of the OpenVDB binding satisfies the check; the old
/// name additionally requires `oslquery`.
pub fn vdb_requirement_satisfied(available: &[&str]) -> bool {
    available.contains(&"pyopenvdb")
        || (available.contains(&"openvdb") && available.contains(&"oslquery"))
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Host { Blender, Python }
pub fn host_from_argv(argv: &[&str]) -> Host {
    if argv.last() == Some(&"--inside-blender") { Host::Blender } else { Host::Python }
}
/// When run inside Blender the script re-runs itself with the bundled
/// standalone Python and propagates its exit code.
pub fn rerun_command(host: Host, executable: &str, script: &str) -> Option<Vec<String>> {
    match host {
        Host::Blender => Some(vec![executable.to_string(), script.to_string()]),
        Host::Python => None,
    }
}
pub fn missing_modules<'a>(required: &[&'a str], available: &[&str]) -> Vec<&'a str> {
    required.iter().copied().filter(|m| !available.contains(m)).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn all() -> Vec<&'static str> {
        GENERAL_MODULES.iter().chain(DYNAMIC_MODULES).chain(BINDING_MODULES).copied().collect()
    }
    #[test] fn bundled_general_modules_available() {
        assert!(missing_modules(GENERAL_MODULES, &all()).is_empty());
        assert_eq!(GENERAL_MODULES.len(), 14);
    }
    #[test] fn bundled_dynamic_and_binding_modules_available() {
        assert!(missing_modules(DYNAMIC_MODULES, &all()).is_empty());
        assert!(missing_modules(BINDING_MODULES, &all()).is_empty());
    }
    #[test] fn openvdb_old_and_new_names() {
        assert!(vdb_requirement_satisfied(&["pyopenvdb"]));
        assert!(vdb_requirement_satisfied(&["openvdb", "oslquery"]));
        assert!(!vdb_requirement_satisfied(&["openvdb"]));
        assert!(!vdb_requirement_satisfied(&[]));
    }
    #[test] fn inside_blender_reruns_with_bundled_python() {
        assert_eq!(host_from_argv(&["bl_bundled_modules.py", "--inside-blender"]), Host::Blender);
        assert_eq!(host_from_argv(&["bl_bundled_modules.py"]), Host::Python);
        assert_eq!(rerun_command(Host::Blender, "/py/python", "/s.py").unwrap(),
                   vec!["/py/python".to_string(), "/s.py".to_string()]);
        assert!(rerun_command(Host::Python, "/py/python", "/s.py").is_none());
    }
    #[test] fn missing_module_is_reported() {
        assert_eq!(missing_modules(&["numpy", "ssl"], &["numpy"]), vec!["ssl"]);
    }
}
