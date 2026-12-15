//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/OCIO_api.hh` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/OCIO_api.hh";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

/// Umbrella header: the public OCIO wrapper surface, as module names.
pub const API_MODULES: &[&str] = &[
    "colorspace","config","cpu_processor","display","gpu_shader_binder",
    "look","matrix","packed_image","role_names","scope","view",
];
pub fn is_api_module(name: &str) -> bool { API_MODULES.contains(&name) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn modules() { assert_eq!(API_MODULES.len(), 11); assert!(is_api_module("config")); }
}
