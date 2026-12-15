//! Rust port of upstream Blender file `source/blender/blenlib/BLI_structure_of_array_conversion.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_structure_of_array_conversion.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 74;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! AoS <-> SoA conversion declarations for 3x4-byte and 4x4-byte element
//! types (float3/int3, float4/...). Optimized kernels live in
//! `intern/structure_of_array_conversion.cc`; typed wrappers here work on
//! slices of `[u32; 3]` / `[u32; 4]` (any 4-byte components, bit-cast).

pub fn aos_to_soa_3x4byte(src: &[[u32; 3]], a: &mut [u32], b: &mut [u32], c: &mut [u32]) {
    assert!(a.len() >= src.len() && b.len() >= src.len() && c.len() >= src.len());
    for (i, e) in src.iter().enumerate() {
        a[i] = e[0];
        b[i] = e[1];
        c[i] = e[2];
    }
}
pub fn soa_to_aos_3x4byte(a: &[u32], b: &[u32], c: &[u32], dst: &mut [[u32; 3]]) {
    assert!(a.len() >= dst.len() && b.len() >= dst.len() && c.len() >= dst.len());
    for i in 0..dst.len() {
        dst[i] = [a[i], b[i], c[i]];
    }
}
pub fn aos_to_soa_4x4byte(
    src: &[[u32; 4]],
    a: &mut [u32],
    b: &mut [u32],
    c: &mut [u32],
    d: &mut [u32],
) {
    assert!(a.len() >= src.len() && b.len() >= src.len() && c.len() >= src.len() && d.len() >= src.len());
    for (i, e) in src.iter().enumerate() {
        a[i] = e[0];
        b[i] = e[1];
        c[i] = e[2];
        d[i] = e[3];
    }
}
pub fn soa_to_aos_4x4byte(a: &[u32], b: &[u32], c: &[u32], d: &[u32], dst: &mut [[u32; 4]]) {
    assert!(a.len() >= dst.len() && b.len() >= dst.len() && c.len() >= dst.len() && d.len() >= dst.len());
    for i in 0..dst.len() {
        dst[i] = [a[i], b[i], c[i], d[i]];
    }
}

/// Marker trait for upstream `Is3x4Bytes` (3 components of 4 bytes, 12 total).
pub trait Is3x4Bytes: Copy {
    fn components(self) -> [u32; 3];
    fn from_components(c: [u32; 3]) -> Self;
}
/// Marker trait for upstream `Is4x4Bytes`.
pub trait Is4x4Bytes: Copy {
    fn components(self) -> [u32; 4];
    fn from_components(c: [u32; 4]) -> Self;
}
impl Is3x4Bytes for [f32; 3] {
    fn components(self) -> [u32; 3] { self.map(f32::to_bits) }
    fn from_components(c: [u32; 3]) -> Self { c.map(f32::from_bits) }
}
impl Is4x4Bytes for [f32; 4] {
    fn components(self) -> [u32; 4] { self.map(f32::to_bits) }
    fn from_components(c: [u32; 4]) -> Self { c.map(f32::from_bits) }
}

pub fn aos_to_soa3<T: Is3x4Bytes>(src: &[T], a: &mut [u32], b: &mut [u32], c: &mut [u32]) {
    for (i, e) in src.iter().enumerate() {
        let v = e.components();
        a[i] = v[0];
        b[i] = v[1];
        c[i] = v[2];
    }
}
pub fn soa_to_aos3<T: Is3x4Bytes>(a: &[u32], b: &[u32], c: &[u32], dst: &mut [T]) {
    for i in 0..dst.len() {
        dst[i] = T::from_components([a[i], b[i], c[i]]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let src = [[1.0f32, 2.0, 3.0], [4.0, 5.0, 6.0]];
        let (mut a, mut b, mut c) = ([0; 2], [0; 2], [0; 2]);
        aos_to_soa3(&src, &mut a, &mut b, &mut c);
        let mut dst = [[0.0f32; 3]; 2];
        soa_to_aos3(&a, &b, &c, &mut dst);
        assert_eq!(dst, src);
    }
}
