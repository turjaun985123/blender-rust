//! `gpu.capabilities` submodule declaration.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime is a named omission in `STATUS`; no upstream C++ is copied.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_capabilities.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing)";

pub const MODULE_NAME: &str = "gpu.capabilities";
pub const METHODS: &[&str] = &[
    "max_texture_size_get", "max_texture_layers_get", "max_textures_get",
    "max_textures_vert_get", "max_textures_geom_get",
    "max_textures_frag_get", "max_images_get", "max_uniforms_vert_get",
    "max_uniforms_frag_get", "max_batch_indices_get",
    "max_batch_vertices_get", "max_vertex_attribs_get",
    "max_varying_floats_get", "extensions_get",
    "compute_shader_support_get", "shader_image_load_store_support_get",
    "hdr_support_get", "max_work_group_count_get",
    "max_work_group_size_get", "ray_query_support_get",
];
/// `bpygpu_capabilities_init()` creates the submodule.
pub fn init() -> &'static str { MODULE_NAME }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn methods() {
        assert_eq!(METHODS.len(), 20);
        assert_eq!(init(), "gpu.capabilities");
    }
}
