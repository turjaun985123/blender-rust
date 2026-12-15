//! Rust port of `intern/cycles/doc/license/CMakeLists.txt`: the set of
//! third-party license texts installed alongside Cycles.
pub const ORIGINAL_PATH: &str = "intern/cycles/doc/license/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written";

/// License files installed, in list order.
pub const LICENSES: [&str; 6] = [
    "Apache2-license.txt",
    "BSD-3-Clause-license.txt",
    "MIT-license.txt",
    "readme.txt",
    "SPDX-license-identifiers.txt",
    "Zlib-license.txt",
];

/// Destination relative to the Cycles install root.
pub const INSTALL_SUBDIR: &str = "license";

/// Full install path for one license file under a Cycles install root.
pub fn install_path(cycles_install_root: &str, license: &str) -> Option<String> {
    if LICENSES.contains(&license) {
        Some(format!("{}/{}/{}", cycles_install_root.trim_end_matches('/'), INSTALL_SUBDIR, license))
    } else {
        None
    }
}

pub fn all_install_paths(cycles_install_root: &str) -> Vec<String> {
    LICENSES.iter().filter_map(|l| install_path(cycles_install_root, l)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn paths() {
        assert_eq!(all_install_paths("/opt/cycles").len(), 6);
        assert_eq!(
            install_path("/opt/cycles/", "MIT-license.txt").as_deref(),
            Some("/opt/cycles/license/MIT-license.txt")
        );
        assert!(install_path("/opt/cycles", "GPL.txt").is_none());
    }
}
