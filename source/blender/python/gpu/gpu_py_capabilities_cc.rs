//! `gpu.capabilities` module: limits and feature queries.
//!
//! Python-bridge logic modelled over stand-in records. The CPython C-API
//! runtime and live GPU backend are named omissions in `STATUS`; no
//! upstream C++ is copied. Every getter first requires GPU init.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/gpu_py_capabilities.cc";
pub const ORIGINAL_LINES: u32 = 546;
pub const STATUS: &str = "written-partial: CPython C-API runtime (PyObject/PyTypeObject creation, refcounting, argument parsing); live GPU backend calls (GPU_max_* capability queries, GPU_extensions)";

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

/// Stand-in capability record. The vert/geom/frag texture getters all
/// report the same `GPU_max_textures()` value upstream.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Capabilities {
    pub gpu_is_init: bool,
    pub max_texture_size: i32,
    pub max_texture_layers: i32,
    pub max_textures: i32,
    pub max_images: i32,
    pub max_uniforms_vert: i32,
    pub max_uniforms_frag: i32,
    pub max_batch_indices: i32,
    pub max_batch_vertices: i32,
    pub max_vertex_attribs: i32,
    pub max_varying_floats: i32,
    pub extensions: Vec<String>,
    pub hdr_support: bool,
    pub max_work_group_count: [i32; 3],
    pub max_work_group_size: [i32; 3],
    pub ray_query_support: bool,
}
pub const NOT_INIT_ERROR: &str = "GPU functions for drawing requires the gpu \
    module to be initialized. See gpu.init.";
impl Capabilities {
    fn guard(&self) -> Result<(), &'static str> {
        if self.gpu_is_init { Ok(()) } else { Err(NOT_INIT_ERROR) }
    }
    pub fn max_texture_size_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_texture_size)
    }
    pub fn max_texture_layers_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_texture_layers)
    }
    pub fn max_textures_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_textures)
    }
    pub fn max_textures_vert_get(&self) -> Result<i32, &'static str> {
        self.max_textures_get()
    }
    pub fn max_textures_geom_get(&self) -> Result<i32, &'static str> {
        self.max_textures_get()
    }
    pub fn max_textures_frag_get(&self) -> Result<i32, &'static str> {
        self.max_textures_get()
    }
    pub fn max_images_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_images)
    }
    pub fn max_uniforms_vert_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_uniforms_vert)
    }
    pub fn max_uniforms_frag_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_uniforms_frag)
    }
    pub fn max_batch_indices_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_batch_indices)
    }
    pub fn max_batch_vertices_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_batch_vertices)
    }
    pub fn max_vertex_attribs_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_vertex_attribs)
    }
    pub fn max_varying_floats_get(&self) -> Result<i32, &'static str> {
        self.guard()?; Ok(self.max_varying_floats)
    }
    pub fn extensions_get(&self) -> Result<&[String], &'static str> {
        self.guard()?; Ok(&self.extensions)
    }
    /// Deprecated: always true; `DeprecationWarning` issued once upstream.
    pub fn compute_shader_support_get(&self) -> Result<(bool, &'static str), &'static str> {
        self.guard()?;
        Ok((true, "compute_shader_support_get is deprecated. All platforms \
                   have support for compute shaders."))
    }
    /// Deprecated: always true; `DeprecationWarning` issued once upstream.
    pub fn shader_image_load_store_support_get(&self)
        -> Result<(bool, &'static str), &'static str>
    {
        self.guard()?;
        Ok((true, "shader_image_load_store_support_get is deprecated. All \
                   platforms have support for image load store."))
    }
    pub fn hdr_support_get(&self) -> Result<bool, &'static str> {
        self.guard()?; Ok(self.hdr_support)
    }
    /// `index` is the dimension; upstream passes it through unchecked.
    pub fn max_work_group_count_get(&self, index: i32) -> Result<i32, &'static str> {
        self.guard()?;
        Ok(self.max_work_group_count.get(index as usize).copied().unwrap_or(0))
    }
    pub fn max_work_group_size_get(&self, index: i32) -> Result<i32, &'static str> {
        self.guard()?;
        Ok(self.max_work_group_size.get(index as usize).copied().unwrap_or(0))
    }
    pub fn ray_query_support_get(&self) -> Result<bool, &'static str> {
        self.guard()?; Ok(self.ray_query_support)
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn caps() {
        let mut c = Capabilities { max_textures: 16, ..Default::default() };
        assert!(c.max_textures_get().is_err());
        c.gpu_is_init = true;
        assert_eq!(c.max_textures_vert_get(), Ok(16));
        assert_eq!(c.max_textures_frag_get(), Ok(16));
        assert!(c.compute_shader_support_get().unwrap().0);
        c.max_work_group_count = [8, 4, 2];
        assert_eq!(c.max_work_group_count_get(1), Ok(4));
        assert_eq!(METHODS.len(), 20);
    }
}
