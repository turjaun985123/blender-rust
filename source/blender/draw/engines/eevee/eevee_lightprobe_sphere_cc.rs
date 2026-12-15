//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe_sphere.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe_sphere.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 385;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU cubemap capture, octahedral remap/convolve and SH/sun reduction passes omitted; octahedral mapping math, atlas/update sequencing mirrored on CPU";

fn sign_not_zero(v: f32) -> f32 { if v >= 0.0 { 1.0 } else { -1.0 } }

/// Direction -> octahedral UV in [0,1]^2 (CPU mirror of the remap).
pub fn direction_to_octahedral_uv(dir: [f32; 3]) -> [f32; 2] {
    let l1 = dir[0].abs() + dir[1].abs() + dir[2].abs();
    if l1 <= 0.0 { return [0.5, 0.5]; }
    let mut p = [dir[0] / l1, dir[1] / l1];
    if dir[2] < 0.0 {
        let folded = [(1.0 - p[1].abs()) * sign_not_zero(p[0]),
                      (1.0 - p[0].abs()) * sign_not_zero(p[1])];
        p = folded;
    }
    [p[0] * 0.5 + 0.5, p[1] * 0.5 + 0.5]
}
/// Octahedral UV -> normalized direction (inverse mapping).
pub fn octahedral_uv_to_direction(uv: [f32; 2]) -> [f32; 3] {
    let p = [uv[0] * 2.0 - 1.0, uv[1] * 2.0 - 1.0];
    let z = 1.0 - p[0].abs() - p[1].abs();
    let (x, y) = if z < 0.0 {
        ((1.0 - p[1].abs()) * sign_not_zero(p[0]),
         (1.0 - p[0].abs()) * sign_not_zero(p[1]))
    } else { (p[0], p[1]) };
    let l = (x*x + y*y + z*z).sqrt().max(1e-8);
    [x / l, y / l, z / l]
}

/// Cubemap face + local UV for a direction (capture-side routing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CubeFace { PosX, NegX, PosY, NegY, PosZ, NegZ }
pub fn direction_to_cube_face(dir: [f32; 3]) -> (CubeFace, [f32; 2]) {
    let a = [dir[0].abs(), dir[1].abs(), dir[2].abs()];
    let (face, u, v, ma) = if a[0] >= a[1] && a[0] >= a[2] {
        if dir[0] >= 0.0 { (CubeFace::PosX, -dir[2], -dir[1], a[0]) }
        else { (CubeFace::NegX, dir[2], -dir[1], a[0]) }
    } else if a[1] >= a[2] {
        if dir[1] >= 0.0 { (CubeFace::PosY, dir[0], dir[2], a[1]) }
        else { (CubeFace::NegY, dir[0], -dir[2], a[1]) }
    } else if dir[2] >= 0.0 { (CubeFace::PosZ, dir[0], -dir[1], a[2]) }
    else { (CubeFace::NegZ, -dir[0], -dir[1], a[2]) };
    let inv = if ma > 0.0 { 0.5 / ma } else { 0.0 };
    (face, [u * inv + 0.5, v * inv + 0.5])
}

/// Roughness mip for a probe sample: log2 of extent scaled by
/// roughness, clamped to the available mip chain.
pub fn convolve_mip_level(roughness: f32, extent: u32) -> f32 {
    let max_mip = (32 - extent.max(1).leading_zeros()).saturating_sub(1) as f32;
    (roughness.clamp(0.0, 1.0) * max_mip).min(max_mip)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Harmonic { pub l0: [f32; 3], pub l1: [[f32; 3]; 3] }
/// Accumulate one direction/radiance sample into SH coefficients
/// (CPU mirror of the sum pass, unnormalized).
pub fn harmonic_accumulate(h: &mut Harmonic, dir: [f32; 3], radiance: [f32; 3], weight: f32) {
    for c in 0..3 {
        h.l0[c] += radiance[c] * weight;
        for axis in 0..3 {
            h.l1[axis][c] += radiance[c] * dir[axis] * weight;
        }
    }
}
impl Harmonic {
    pub fn average_direction(&self) -> [f32; 3] {
        let lum = |v: [f32; 3]| v[0] * 0.2126 + v[1] * 0.7152 + v[2] * 0.0722;
        let d = [lum(self.l1[0]), lum(self.l1[1]), lum(self.l1[2])];
        let l = (d[0]*d[0] + d[1]*d[1] + d[2]*d[2]).sqrt();
        if l <= 0.0 { [0.0, 0.0, 1.0] } else { [d[0]/l, d[1]/l, d[2]/l] }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdateItem { pub probe_index: i32, pub extent: i32, pub priority: i32 }
/// Sort pending updates: world first handled separately; probes by
/// descending priority, larger extent first on ties.
pub fn sort_updates(items: &mut [UpdateItem]) {
    items.sort_by(|a, b| b.priority.cmp(&a.priority).then(b.extent.cmp(&a.extent)));
}

pub fn divide_ceil(a: i32, b: i32) -> i32 {
    if b <= 0 { 0 } else { (a + b - 1) / b }
}
/// Workgroup dispatch size for the remap over an extent.
pub fn remap_dispatch(extent: i32, group_size: i32) -> [i32; 2] {
    let n = divide_ceil(extent, group_size);
    [n, n]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn octahedral_roundtrip() {
        for dir in [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0],
                    [0.577, 0.577, 0.577], [-0.267, 0.535, -0.802]] {
            let uv = direction_to_octahedral_uv(dir);
            let back = octahedral_uv_to_direction(uv);
            for i in 0..3 { assert!((back[i] - dir[i]).abs() < 0.01, "{:?} vs {:?}", back, dir); }
        }
    }
    #[test]
    fn cube_face_routing() {
        assert_eq!(direction_to_cube_face([1.0, 0.1, 0.0]).0, CubeFace::PosX);
        assert_eq!(direction_to_cube_face([0.0, 0.0, -1.0]).0, CubeFace::NegZ);
    }
}
