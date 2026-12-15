//! Rust port of `intern/cycles/hydra/CMakeLists.txt`: build description
//! for the `cycles_hydra` static library and the `hdCycles` Hydra
//! plugin, including install layout and plugInfo generation inputs.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written-partial: CMake conditionals, USD/Hydra include discovery and plugInfo template substitution modelled as descriptors; source lists, targets and install rules in full";

pub const LIBRARY_NAME: &str = "cycles_hydra";
pub const LIBRARY_KIND: &str = "STATIC";
pub const PLUGIN_NAME: &str = "hdCycles";
pub const PLUGIN_KIND: &str = "SHARED";
pub const PLUGIN_SOURCES: [&str; 2] = ["plugin.h", "plugin.cpp"];

/// Delegate headers, in list order.
pub const HEADERS: [&str; 19] = [
    "camera.h", "config.h", "curves.h", "field.h", "file_reader.h",
    "geometry.h", "instancer.h", "light.h", "material.h", "mesh.h",
    "node_util.h", "output_driver.h", "pointcloud.h", "render_buffer.h",
    "render_delegate.h", "render_pass.h", "session.h", "util.h", "volume.h",
];

/// Delegate sources, in list order.
pub const SOURCES: [&str; 18] = [
    "curves.cpp", "camera.cpp", "field.cpp", "file_reader.cpp",
    "geometry.cpp", "instancer.cpp", "light.cpp", "material.cpp",
    "mesh.cpp", "node_util.cpp", "output_driver.cpp", "pointcloud.cpp",
    "render_buffer.cpp", "render_delegate.cpp", "render_pass.cpp",
    "session.cpp", "util.cpp", "volume.cpp",
];

/// Extra pair added when the USD build ships the GL display driver.
pub const DISPLAY_DRIVER_SOURCE: &str = "display_driver.cpp";
pub const DISPLAY_DRIVER_HEADER: &str = "display_driver.h";
pub const DISPLAY_DRIVER_DEFINE: &str = "WITH_HYDRA_DISPLAY_DRIVER";
pub const DISPLAY_DRIVER_PROBE: &str = "pxr/imaging/hgiGL";

/// Source list for a given USD flavour.
pub fn sources(with_display_driver: bool) -> Vec<&'static str> {
    let mut list: Vec<&'static str> = SOURCES.to_vec();
    if with_display_driver {
        list.push(DISPLAY_DRIVER_SOURCE);
    }
    list
}

pub fn headers(with_display_driver: bool) -> Vec<&'static str> {
    let mut list: Vec<&'static str> = HEADERS.to_vec();
    if with_display_driver {
        list.push(DISPLAY_DRIVER_HEADER);
    }
    list
}

/// Every header has a matching source except config.h (declarations
/// only); check the pairing the build relies on.
pub fn unpaired_headers() -> Vec<&'static str> {
    HEADERS
        .iter()
        .filter(|h| {
            let stem = h.trim_end_matches(".h");
            !SOURCES.iter().any(|s| s.trim_end_matches(".cpp") == stem)
        })
        .copied()
        .collect()
}

/// Install layout: plugin and plugInfo land under the Cycles install
/// tree's hydra folder, or the CMake prefix when standalone.
pub fn install_path(cycles_install_path: Option<&str>, cmake_prefix: &str) -> String {
    match cycles_install_path {
        Some(root) => format!("{}/hydra", root.trim_end_matches('/')),
        None => format!("{}/hydra", cmake_prefix.trim_end_matches('/')),
    }
}

/// plugInfo template substitutions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlugInfoVars {
    pub root: String,
    pub library_path: String,
    pub resource_path: String,
}

pub fn plug_info_vars(shared_suffix: &str, installed: bool, install_dir: &str) -> PlugInfoVars {
    if installed {
        PlugInfoVars {
            root: "..".into(),
            library_path: format!("{}/{}{}", install_dir.trim_end_matches('/'), PLUGIN_NAME, shared_suffix),
            resource_path: "../..".into(),
        }
    } else {
        PlugInfoVars {
            root: "..".into(),
            library_path: format!("../{}{}", PLUGIN_NAME, shared_suffix),
            resource_path: "../..".into(),
        }
    }
}

/// Files installed by delayed_install rules.
pub const INSTALLED_FILES: [&str; 2] = ["plugInfo.json", "hdCycles (plugin library)"];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_lists() {
        assert_eq!(sources(false).len(), 18);
        assert_eq!(sources(true).len(), 19);
        assert_eq!(headers(true).len(), 20);
        assert_eq!(unpaired_headers(), vec!["config.h"]);
    }
    #[test]
    fn install_and_pluginfo() {
        assert_eq!(install_path(Some("/opt/cycles"), "/usr"), "/opt/cycles/hydra");
        assert_eq!(install_path(None, "/usr/local"), "/usr/local/hydra");
        let dev = plug_info_vars(".so", false, "");
        assert_eq!(dev.library_path, "../hdCycles.so");
        let inst = plug_info_vars(".so", true, "/opt/cycles/hydra");
        assert_eq!(inst.library_path, "/opt/cycles/hydra/hdCycles.so");
    }
}
