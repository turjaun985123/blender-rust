//! Test shader `gpu_texture_atomic_test.glsl`: embedded source, create-info names, bindings, CPU mirror.
//!
//! Self-contained Rust equivalent: driver/GPU objects are stand-ins and
//! driver work is recorded as named calls. No upstream comments are copied.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/shaders/gpu_texture_atomic_test.glsl";
pub const ORIGINAL_LINES: u32 = 25;
pub const STATUS: &str = "written-partial: create-info declarations live in infos/gpu_shader_test_infos.hh (not in this file); CPU mirror covers the shader body only";

/// Shader source with comments removed; preprocessor and code preserved.
pub const SHADER_SOURCE: &str = r#"#include "infos/gpu_shader_test_infos.hh"

COMPUTE_SHADER_CREATE_INFO(gpu_texture_atomic_test)

void main()
{
  if (write_phase) {
    imageAtomicXor(img_atomic_2D, int2(0), uint(1u << gl_LocalInvocationIndex));
    imageAtomicXor(img_atomic_2D_array, int3(0, 0, 0), uint(1u << gl_LocalInvocationIndex));
    imageAtomicXor(img_atomic_2D_array, int3(0, 0, 1), uint(1u << gl_LocalInvocationIndex));
    imageAtomicXor(img_atomic_3D, int3(0, 0, 0), uint(1u << gl_LocalInvocationIndex));
    imageAtomicXor(img_atomic_3D, int3(0, 0, 1), uint(1u << gl_LocalInvocationIndex));
  }
  else {
    data_out[0] = int(imageLoad(img_atomic_2D, int2(0)).x);
    data_out[1] = int(imageLoad(img_atomic_2D_array, int3(0, 0, 0)).x);
    data_out[2] = int(imageLoad(img_atomic_2D_array, int3(0, 0, 1)).x);
    data_out[3] = int(imageLoad(img_atomic_3D, int3(0, 0, 0)).x);
    data_out[4] = int(imageLoad(img_atomic_3D, int3(0, 0, 1)).x);
  }
}
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreateInfo { pub stage: &'static str, pub name: &'static str }
pub const CREATE_INFOS: &[CreateInfo] = &[
    CreateInfo { stage: "compute", name: "gpu_texture_atomic_test" }
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding { pub name: &'static str }
/// Resource/uniform names referenced by the body; their declarations come
/// from the included create-info header.
pub const BINDINGS: &[Binding] = &[
    Binding { name: "data_out" },
    Binding { name: "write_phase" },
    Binding { name: "img_atomic_2D" },
    Binding { name: "img_atomic_2D_array" },
    Binding { name: "img_atomic_3D" }
];

/// CPU mirror: imageAtomicXor of 1<<local index at origin of 2D/2D-array/3D, else load.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AtomicImages { pub img_atomic_2d: u32, pub img_atomic_2d_array: [u32; 2], pub img_atomic_3d: [u32; 2] }
pub fn cpu_main(images: &mut AtomicImages, write_phase: bool, local_invocation_index: u32, data_out: &mut [i32; 5]) {
    if write_phase {
        let bit = 1u32 << local_invocation_index;
        images.img_atomic_2d ^= bit;
        images.img_atomic_2d_array[0] ^= bit;
        images.img_atomic_2d_array[1] ^= bit;
        images.img_atomic_3d[0] ^= bit;
        images.img_atomic_3d[1] ^= bit;
    } else {
        data_out[0] = images.img_atomic_2d as i32;
        data_out[1] = images.img_atomic_2d_array[0] as i32;
        data_out[2] = images.img_atomic_2d_array[1] as i32;
        data_out[3] = images.img_atomic_3d[0] as i32;
        data_out[4] = images.img_atomic_3d[1] as i32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_and_create_infos_present() {
        assert!(SHADER_SOURCE.contains("void main"));
        assert!(!CREATE_INFOS.is_empty());
        for info in CREATE_INFOS {
            assert!(SHADER_SOURCE.contains(info.name));
        }
    }
}
