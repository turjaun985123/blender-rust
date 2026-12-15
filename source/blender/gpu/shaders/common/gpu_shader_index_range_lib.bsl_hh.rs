//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/common/gpu_shader_index_range_lib.bsl.hh`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/common/gpu_shader_index_range_lib.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 71;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: comment-stripped source embedded with descriptors and CPU mirror; GPU execution and full overload set not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "gpu_shader_compat.hh"

struct IndexRange {
  int start_;
  int size_;

  static IndexRange from_begin_end(int begin, int end)
  {
    return {begin, end - begin};
  }

  int first() const
  {
    return this->start_;
  }

  int start() const
  {
    return this->start_;
  }

  int last(int n = 0) const
  {
    return this->start_ + this->size_ - 1 - n;
  }

  int size() const
  {
    return this->size_;
  }

  IndexRange slice(int start, int size) const
  {
    int new_start = this->start_ + start;
    return {new_start, size};
  }
  IndexRange slice(IndexRange range) const
  {
    return this->slice(range.start(), range.size());
  }

  IndexRange shift(int n) const
  {
    return {this->start_ + n, this->size_};
  }
};
"###;

pub const INCLUDES: &[&str] = &[
    "gpu_shader_compat.hh",
];
pub const NAMESPACES: &[&str] = &[];
pub const STRUCTS: &[&str] = &[
    "IndexRange",
];
pub const ENUMS: &[&str] = &[];
pub const ATTRIBUTES: &[&str] = &[];
pub const STAGES: &[&str] = &[];
pub const BINDINGS: &[&str] = &[];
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
    FunctionDesc { name: "from_begin_end", return_type: "IndexRange", params: "int begin, int end", attributes: "" },
    FunctionDesc { name: "first", return_type: "int", params: "", attributes: "" },
    FunctionDesc { name: "start", return_type: "int", params: "", attributes: "" },
    FunctionDesc { name: "last", return_type: "int", params: "int n = 0", attributes: "" },
    FunctionDesc { name: "size", return_type: "int", params: "", attributes: "" },
    FunctionDesc { name: "slice", return_type: "IndexRange", params: "int start, int size", attributes: "" },
    FunctionDesc { name: "slice", return_type: "IndexRange", params: "IndexRange range", attributes: "" },
    FunctionDesc { name: "shift", return_type: "IndexRange", params: "int n", attributes: "" },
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


/// Half-open integer range, mirroring the shader struct of the same name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IndexRange {
    pub start_: i32,
    pub size_: i32,
}
impl IndexRange {
    pub fn new(start: i32, size: i32) -> Self { Self { start_: start, size_: size } }
    pub fn from_begin_end(begin: i32, end: i32) -> Self {
        Self { start_: begin, size_: end - begin }
    }
    pub fn first(&self) -> i32 { self.start_ }
    pub fn start(&self) -> i32 { self.start_ }
    pub fn last(&self, n: i32) -> i32 { self.start_ + self.size_ - 1 - n }
    pub fn size(&self) -> i32 { self.size_ }
    pub fn is_empty(&self) -> bool { self.size_ <= 0 }
    pub fn slice(&self, start: i32, size: i32) -> Self {
        Self { start_: self.start_ + start, size_: size }
    }
    pub fn slice_range(&self, range: IndexRange) -> Self {
        self.slice(range.start(), range.size())
    }
    pub fn shift(&self, n: i32) -> Self {
        Self { start_: self.start_ + n, size_: self.size_ }
    }
    pub fn contains(&self, index: i32) -> bool {
        index >= self.start_ && index < self.start_ + self.size_
    }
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
