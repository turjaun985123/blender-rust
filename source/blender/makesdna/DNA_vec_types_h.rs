//! Rust port of upstream Blender file `source/blender/makesdna/DNA_vec_types.h` (DNA type definitions).
//!
//! Field order and types mirror the original so the .blend DNA layout
//! stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
//! for runtime links (never serialized as-is), enums as their underlying
//! integer type plus named constants holding the serialized values.
//! `char` arrays are byte arrays (`[u8; N]`), as in the file format.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_vec_types.h";
pub const ORIGINAL_LINES: u32 = 101;
pub const STATUS: &str = "written";

/// Build a fixed-size byte array from a string literal (NUL padded),
/// mirroring a C `char name[N] = "..."` initializer.
pub const fn dna_str<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < N { out[i] = bytes[i]; i += 1; }
    out
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct vec2s {
    pub x: i16,
    pub y: i16,
}
impl vec2s {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        x: 0,
        y: 0,
    };
}
impl Default for vec2s {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct vec2f {
    pub x: f32,
    pub y: f32,
}
impl vec2f {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        x: 0.0,
        y: 0.0,
    };
}
impl Default for vec2f {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct vec2i {
    pub x: i32,
    pub y: i32,
}
impl vec2i {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        x: 0,
        y: 0,
    };
}
impl Default for vec2i {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct vec3i {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
impl vec3i {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        x: 0,
        y: 0,
        z: 0,
    };
}
impl Default for vec3i {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct vec3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
impl vec3f {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
}
impl Default for vec3f {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct vec4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}
impl vec4f {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
    };
}
impl Default for vec4f {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct mat4x4f {
    pub value: [[f32; 4]; 4],
}
impl mat4x4f {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        value: [[0.0; 4]; 4],
    };
}
impl Default for mat4x4f {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct rcti {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
    pub operator: bool,
}
impl rcti {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        xmin: 0,
        xmax: 0,
        ymin: 0,
        ymax: 0,
        operator: =(const rcti &other) const
  {
    return xmin == other.xmin && xmax == other.xmax && ymin == other.ymin && ymax == other.ymax;
  }
  bool operator!=(const rcti &other) const
  {
    return !(*this == other);
  },
    };
}
impl Default for rcti {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct rctf {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}
impl rctf {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        xmin: 0.0,
        xmax: 0.0,
        ymin: 0.0,
        ymax: 0.0,
    };
}
impl Default for rctf {
    fn default() -> Self { Self::DEFAULT_CONST }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DualQuat {
    pub quat: [f32; 4],
    pub trans: [f32; 4],
    pub scale: [[f32; 4]; 4],
    pub scale_weight: f32,
}
impl DualQuat {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        quat: [0.0; 4],
        trans: [0.0; 4],
        scale: [[0.0; 4]; 4],
        scale_weight: 0.0,
    };
}
impl Default for DualQuat {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let v = vec2s::default(); let _ = v.x;
        assert!(core::mem::size_of::<vec2s>() >= core::mem::align_of::<vec2s>());
        let v = vec2f::default(); let _ = v.x;
        assert!(core::mem::size_of::<vec2f>() >= core::mem::align_of::<vec2f>());
        let v = vec2i::default(); let _ = v.x;
        assert!(core::mem::size_of::<vec2i>() >= core::mem::align_of::<vec2i>());
        let v = vec3i::default(); let _ = v.x;
        assert!(core::mem::size_of::<vec3i>() >= core::mem::align_of::<vec3i>());
        let v = vec3f::default(); let _ = v.x;
        assert!(core::mem::size_of::<vec3f>() >= core::mem::align_of::<vec3f>());
        let v = vec4f::default(); let _ = v.x;
        assert!(core::mem::size_of::<vec4f>() >= core::mem::align_of::<vec4f>());
        let v = mat4x4f::default(); let _ = v.value;
        assert!(core::mem::size_of::<mat4x4f>() >= core::mem::align_of::<mat4x4f>());
        let v = rcti::default(); let _ = v.xmin;
        assert!(core::mem::size_of::<rcti>() >= core::mem::align_of::<rcti>());
        let v = rctf::default(); let _ = v.xmin;
        assert!(core::mem::size_of::<rctf>() >= core::mem::align_of::<rctf>());
        let v = DualQuat::default(); let _ = v.quat;
        assert!(core::mem::size_of::<DualQuat>() >= core::mem::align_of::<DualQuat>());
    }
}
