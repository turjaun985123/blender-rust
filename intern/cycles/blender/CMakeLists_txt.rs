//! Blender-integration library (`bf_intern_cycles`) build rules as data.

pub const ORIGINAL_PATH: &str = "intern/cycles/blender/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 113;
pub const STATUS: &str = "written-partial: CMake execution is modelled as data, not run";

pub const LIBRARY_NAME: &str = "bf_intern_cycles";
pub const INCLUDE_DIRS: &[&str] = &[
    "..", "../../../source/blender/makesrna",
    "${CMAKE_BINARY_DIR}/source/blender/makesrna", // RNA_prototypes.hh
];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "camera.cpp", "device.cpp", "display_driver.cpp", "image.cpp",
    "implicit_sharing.cpp", "geometry.cpp", "light.cpp", "light_linking.cpp",
    "mesh.cpp", "object.cpp", "object_cull.cpp", "output_driver.cpp",
    "particles.cpp", "pointcloud.cpp", "curves.cpp", "logging.cpp",
    "python.cpp", "session.cpp", "shader.cpp", "sync.cpp",
    "texture_cache.cpp", "viewport.cpp", "volume.cpp",
    "attribute_convert.h", "CCL_api.h", "device.h", "display_driver.h",
    "id_map.h", "image.h", "light_linking.h", "object_cull.h",
    "output_driver.h", "sync.h", "session.h", "util.h", "viewport.h",
];
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::depsgraph", "bf::blenlib", "bf::dna",
    "bf::imbuf", "bf::geometry", "bf::gpu", "bf::intern::guardedalloc",
    "bf::intern::clog", "bf::nodes", "bf::nodes::shader", "bf::render",
    "cycles_bvh", "cycles_device", "cycles_graph", "cycles_kernel",
    "cycles_scene", "cycles_session", "cycles_subd", "cycles_util",
    "bf::dependencies::epoxy", "bf::dependencies::optional::python",
    "bf::dependencies::optional::openimagedenoise",
    "bf::dependencies::optional::openvdb", "bf::dependencies::optional::osl",
];
pub const ADDON_FILES: &[&str] = &[
    "addon/__init__.py", "addon/camera.py", "addon/engine.py",
    "addon/maketx.py", "addon/operators.py", "addon/osl.py",
    "addon/presets.py", "addon/properties.py", "addon/ui.py",
    "addon/version_update.py",
];
pub const DEPENDENCIES: &[&str] = &["bf_rna"];

#[derive(Clone, Copy, Debug, Default)]
pub struct BlenderBuildInputs {
    pub device_hip: bool,
    pub device_metal: bool,
    pub mod_fluid: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlenderBuild {
    pub definitions: Vec<&'static str>,
    pub addon_install_destination: String,
}

pub fn configure(input: &BlenderBuildInputs, cycles_install_path: &str) -> BlenderBuild {
    let mut definitions = Vec::new();
    if input.device_hip { definitions.push("WITH_HIP"); }
    if input.device_metal { definitions.push("WITH_METAL"); }
    if input.mod_fluid { definitions.push("WITH_FLUID"); }
    BlenderBuild { definitions,
        addon_install_destination: cycles_install_path.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_and_definitions() {
        assert_eq!(SOURCES.len(), 36);
        assert_eq!(ADDON_FILES.len(), 10);
        let build = configure(&BlenderBuildInputs {
            device_metal: true, mod_fluid: true, ..Default::default() },
            "scripts/addons_core/cycles");
        assert_eq!(build.definitions, vec!["WITH_METAL", "WITH_FLUID"]);
    }
}
