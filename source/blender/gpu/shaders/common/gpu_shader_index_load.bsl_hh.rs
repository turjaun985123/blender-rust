//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_index_load.bsl.hh`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_index_load.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 40;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: comment-stripped source embedded with descriptors and CPU mirror; GPU execution and full overload set not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

struct IndexLoad {
  [[storage(GPU_SSBO_INDEX_BUF_SLOT, read), frequency(GEOMETRY)]] const uint (&gpu_index_buf)[];

  [[push_constant]] const bool gpu_index_no_buffer;
  [[push_constant]] const bool gpu_index_16bit;
  [[push_constant]] const int gpu_index_base_index;

  uint load(uint element_index) const
  {
    if (gpu_index_no_buffer) {
      return element_index;
    }

    uint raw_index = gpu_index_buf[gpu_index_16bit ? element_index >> 1u : element_index];

    if (gpu_index_16bit) {
      raw_index = ((element_index & 1u) == 0u) ? (raw_index & 0xFFFFu) : (raw_index >> 16u);
    }

    return raw_index + uint(gpu_index_base_index);
  }
};
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "IndexLoad",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[
    "storage(GPU_SSBO_INDEX_BUF_SLOT, read), frequency(GEOMETRY)",
    "push_constant",
];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[
    "[[storage(GPU_SSBO_INDEX_BUF_SLOT, read), frequency(GEOMETRY)]] const uint (&gpu_index_buf)[];",
    "[[push_constant]] const bool gpu_index_no_buffer;",
    "[[push_constant]] const bool gpu_index_16bit;",
    "[[push_constant]] const int gpu_index_base_index;",
];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "load", return_type: "uint", params: "uint element_index", attributes: "" },
];

/// CPU mirror helpers shared by the shader math in this file.
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn stepf(edge: f32, x: f32) -> f32 { if x < edge { 0.0 } else { 1.0 } }
pub fn smoothstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = length3(a);
    if l == 0.0 { [0.0; 3] } else { [a[0]/l, a[1]/l, a[2]/l] }
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}
pub fn mix4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t), mixf(a[3],b[3],t)]
}
/// Look up a declared function descriptor by name.
pub fn function_named(name: &str) -> Option<&'static FunctionDesc> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
/// Whether the embedded source declares the given stage attribute.
pub fn has_stage(stage: &str) -> bool { STAGES.contains(&stage) }


/// CPU mirror of the index-buffer loader and its push constants.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexLoad {
    pub gpu_index_buf: Vec<u32>,
    pub gpu_index_no_buffer: bool,
    pub gpu_index_16bit: bool,
    pub gpu_index_base_index: i32,
}
impl IndexLoad {
    pub fn load(&self, element_index: u32) -> u32 {
        if self.gpu_index_no_buffer {
            return element_index;
        }
        let slot = if self.gpu_index_16bit { element_index >> 1 } else { element_index };
        let mut raw = self.gpu_index_buf[slot as usize];
        if self.gpu_index_16bit {
            raw = if (element_index & 1) == 0 { raw & 0xFFFF } else { raw >> 16 };
        }
        raw.wrapping_add(self.gpu_index_base_index as u32)
    }
}
/// Free-function form used by the GLSL library variant.
pub fn gpu_index_load(loader: &IndexLoad, element_index: u32) -> u32 {
    loader.load(element_index)
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_source_present() {
        assert!(!SHADER_SOURCE.trim().is_empty());
        assert!(ORIGINAL_LINES > 0);
    }

    #[test]
    fn cpu_helpers_behave() {
        assert_eq!(clampf(2.0, 0.0, 1.0), 1.0);
        assert_eq!(mixf(0.0, 10.0, 0.25), 2.5);
        assert_eq!(stepf(0.5, 0.5), 1.0);
        assert!((smoothstepf(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((length3([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);
        assert_eq!(cross3([1.0,0.0,0.0],[0.0,1.0,0.0]), [0.0,0.0,1.0]);
    }

    #[test]
    fn descriptors_consistent() {
        for f in FUNCTIONS {
            assert!(!f.name.is_empty());
            assert!(function_named(f.name).is_some());
        }
        for s in STAGES {
            assert!(has_stage(s));
        }
    }
}
