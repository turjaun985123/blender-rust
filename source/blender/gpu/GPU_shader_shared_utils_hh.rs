//! Rust port of upstream Blender file `source/blender/gpu/GPU_shader_shared_utils.hh`.
//! Upstream commit: 7d892b4e. Host-side type aliases and math shims shared with shader code.
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_shader_shared_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 147;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// Upstream this header bridges three compilation modes (C++ host,
// GLSL, and a C++ stub mode for tooling). The Rust mirror provides the
// host types and the math functions shader code expects under their
// C names, so shared logic can be written once.

pub type Bool32 = i32;
pub type Float2 = [f32; 2];
pub type Float3 = [f32; 3];
pub type Float4 = [f32; 4];
pub type Int2 = [i32; 2];
pub type Int3 = [i32; 3];
pub type Int4 = [i32; 4];
pub type Uint2 = [u32; 2];
pub type Uint3 = [u32; 3];
pub type Uint4 = [u32; 4];
/// Packed 3-vectors are plain arrays on the host.
pub type PackedFloat3 = Float3;
pub type PackedInt3 = Int3;
pub type PackedUint3 = Uint3;
pub type Float2x2 = [[f32; 2]; 2];
pub type Float4x2 = [[f32; 2]; 4];
pub type Float2x4 = [[f32; 4]; 2];
pub type Float3x4 = [[f32; 4]; 3];
pub type Float4x4 = [[f32; 4]; 4];

/// Wrapper giving a value a stable host/shader-shared representation;
/// the upstream union trick becomes a plain newtype here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(transparent)]
pub struct UnionT<T> {
    pub data: T,
}
impl<T> UnionT<T> {
    pub fn new(data: T) -> Self { Self { data } }
    pub fn get(&self) -> &T { &self.data }
    pub fn get_mut(&mut self) -> &mut T { &mut self.data }
    pub fn into_inner(self) -> T { self.data }
}
impl<T> std::ops::Deref for UnionT<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.data }
}
impl<T> std::ops::DerefMut for UnionT<T> {
    fn deref_mut(&mut self) -> &mut T { &mut self.data }
}

// C-named float math used by shared shader/host code.
pub fn cosf(x: f32) -> f32 { x.cos() }
pub fn sinf(x: f32) -> f32 { x.sin() }
pub fn tanf(x: f32) -> f32 { x.tan() }
pub fn acosf(x: f32) -> f32 { x.acos() }
pub fn asinf(x: f32) -> f32 { x.asin() }
pub fn atanf(x: f32) -> f32 { x.atan() }
pub fn floorf(x: f32) -> f32 { x.floor() }
pub fn ceilf(x: f32) -> f32 { x.ceil() }
pub fn sqrtf(x: f32) -> f32 { x.sqrt() }
pub fn expf(x: f32) -> f32 { x.exp() }

/// Which compilation mode a shared header is being consumed in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SharedMode {
    #[default]
    Host,
    Shader,
    CppStubs,
}
impl SharedMode {
    /// Static asserts are active only on the host.
    pub fn static_asserts_active(self) -> bool { self == Self::Host }
    /// Enum flag operators exist only on the host.
    pub fn enum_operators_available(self) -> bool { self == Self::Host }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shims() {
        assert!((cosf(0.0) - 1.0).abs() < 1e-6);
        assert_eq!(floorf(1.5), 1.0);
        assert_eq!(ceilf(1.5), 2.0);
        let mut u = UnionT::new([1.0f32, 2.0]);
        u[0] = 3.0;
        assert_eq!(u.into_inner(), [3.0, 2.0]);
        assert!(SharedMode::Host.static_asserts_active());
        assert!(!SharedMode::Shader.static_asserts_active());
    }
}
