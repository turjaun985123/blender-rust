//! Build description for the `bf_python_gpu` library, as data.
//!
//! No upstream CMake is copied; the source, include and library lists
//! are reproduced as verified constants.

pub const ORIGINAL_PATH: &str = "source/blender/python/gpu/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 76;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME: &str = "bf_python_gpu";
pub const INCLUDE_DIRS: &[&str] = &[".", "../../editors/include", "../../makesrna"];
pub const SYSTEM_INCLUDE_DIRS: &[&str] = &[];
pub const SOURCES: &[&str] = &[
    "gpu_py.cc", "gpu_py_api.cc", "gpu_py_batch.cc", "gpu_py_buffer.cc",
    "gpu_py_capabilities.cc", "gpu_py_compute.cc", "gpu_py_element.cc",
    "gpu_py_framebuffer.cc", "gpu_py_matrix.cc", "gpu_py_offscreen.cc",
    "gpu_py_platform.cc", "gpu_py_select.cc", "gpu_py_shader.cc",
    "gpu_py_shader_create_info.cc", "gpu_py_state.cc",
    "gpu_py_storagebuffer.cc", "gpu_py_texture.cc", "gpu_py_types.cc",
    "gpu_py_uniformbuffer.cc", "gpu_py_vertex_buffer.cc",
    "gpu_py_vertex_format.cc",
];
pub const HEADERS: &[&str] = &[
    "gpu_py.hh", "gpu_py_api.hh", "gpu_py_batch.hh", "gpu_py_buffer.hh",
    "gpu_py_capabilities.hh", "gpu_py_compute.hh", "gpu_py_element.hh",
    "gpu_py_framebuffer.hh", "gpu_py_matrix.hh", "gpu_py_offscreen.hh",
    "gpu_py_platform.hh", "gpu_py_select.hh", "gpu_py_shader.hh",
    "gpu_py_state.hh", "gpu_py_storagebuffer.hh", "gpu_py_texture.hh",
    "gpu_py_types.hh", "gpu_py_uniformbuffer.hh", "gpu_py_vertex_buffer.hh",
    "gpu_py_vertex_format.hh",
];
/// All linked privately.
pub const LIBRARIES: &[&str] = &[
    "bf::blenkernel", "bf::blenlib", "bf::dna", "bf::gpu", "bf::imbuf",
    "bf::intern::guardedalloc", "bf::windowmanager",
    "bf::dependencies::optional::python",
];
/// Appended only with the OpenGL backend.
pub const OPENGL_EXTRA_LIBRARIES: &[&str] = &["bf::dependencies::epoxy"];
pub fn libraries(with_opengl_backend: bool) -> Vec<&'static str> {
    let mut libs = LIBRARIES.to_vec();
    if with_opengl_backend { libs.extend_from_slice(OPENGL_EXTRA_LIBRARIES); }
    libs
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn lists() {
        assert_eq!(SOURCES.len(), 21);
        assert_eq!(HEADERS.len(), 20);
        // Every header except gpu_py.hh pairs with a source of same stem;
        // gpu_py_shader_create_info.cc has no header.
        assert!(SOURCES.contains(&"gpu_py_shader_create_info.cc"));
        assert_eq!(libraries(false).len(), 8);
        assert_eq!(libraries(true).len(), 9);
    }
}
