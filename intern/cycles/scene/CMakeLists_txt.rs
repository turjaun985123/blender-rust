//! Rust mirror of upstream `intern/cycles/scene/CMakeLists.txt`.

pub const ORIGINAL_PATH: &str = "intern/cycles/scene/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 125;
pub const STATUS: &str = "written";

pub const INCLUDE_DIRS: &[&str] = &["..", "../../sky/include", "../../mikktspace"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "attribute.cpp", "background.cpp", "bake.cpp", "camera.cpp", "constant_fold.cpp",
    "devicescene.cpp", "film.cpp", "geometry.cpp", "geometry_attributes.cpp",
    "geometry_bvh.cpp", "geometry_mesh.cpp", "hair.cpp", "image.cpp", "image_cache.cpp",
    "image_loader.cpp", "image_oiio.cpp", "image_sky.cpp", "image_vdb.cpp", "integrator.cpp",
    "scene_attributes.cpp", "light.cpp", "light_tree.cpp", "light_tree_debug.cpp", "mesh.cpp",
    "mesh_displace.cpp", "mesh_subdivision.cpp", "procedural.cpp", "pointcloud.cpp",
    "object.cpp", "osl.cpp", "particles.cpp", "pass.cpp", "curves.cpp", "scene.cpp",
    "shader.cpp", "shader.tables", "shader_graph.cpp", "shader_nodes.cpp", "stats.cpp",
    "svm.cpp", "tables.cpp", "tabulated_sobol.cpp", "volume.cpp",
];
pub const HEADERS: &[&str] = &[
    "attribute.h", "bake.h", "background.h", "camera.h", "constant_fold.h", "devicescene.h",
    "film.h", "geometry.h", "hair.h", "image.h", "image_cache.h", "image_loader.h",
    "image_oiio.h", "image_sky.h", "image_vdb.h", "integrator.h", "light.h", "light_tree.h",
    "light_tree_debug.h", "mesh.h", "object.h", "osl.h", "particles.h", "pass.h",
    "procedural.h", "pointcloud.h", "curves.h", "scene.h", "scene_attributes.h", "shader.h",
    "shader_graph.h", "shader_nodes.h", "stats.h", "svm.h", "tables.h", "tabulated_sobol.h",
    "volume.h",
];
pub const PUBLIC_LIBRARIES: &[&str] = &["cycles_bvh", "cycles_device", "cycles_integrator",
    "cycles_subd", "cycles_util"];
pub const PRIVATE_LIBRARIES: &[&str] = &["bf::dependencies::optional::openvdb",
    "bf::dependencies::optional::nanovdb"];
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneBuildOptions { pub standalone_repository: bool, pub with_cycles_osl: bool }
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SceneLibraryPlan {
    pub name: &'static str, pub sources: Vec<&'static str>, pub headers: Vec<&'static str>,
    pub public_libraries: Vec<&'static str>, pub private_libraries: Vec<&'static str>,
}
pub fn scene_library_plan(opts: SceneBuildOptions) -> SceneLibraryPlan {
    let mut private: Vec<&'static str> = PRIVATE_LIBRARIES.to_vec();
    private.push(if opts.standalone_repository { "extern_sky" } else { "bf_intern_sky" });
    if opts.with_cycles_osl { private.push("cycles_kernel_osl"); }
    SceneLibraryPlan { name: "cycles_scene", sources: SOURCES.to_vec(),
        headers: HEADERS.to_vec(), public_libraries: PUBLIC_LIBRARIES.to_vec(),
        private_libraries: private }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn plan() {
        assert_eq!(SOURCES.len(), 43);
        assert_eq!(HEADERS.len(), 37);
        let p = scene_library_plan(SceneBuildOptions { standalone_repository: true, with_cycles_osl: true });
        assert!(p.private_libraries.contains(&"extern_sky"));
        assert!(p.private_libraries.contains(&"cycles_kernel_osl"));
        let p = scene_library_plan(SceneBuildOptions::default());
        assert!(p.private_libraries.contains(&"bf_intern_sky"));
    }
}
