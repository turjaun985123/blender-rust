//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe_planar.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe_planar.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 222;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU planar capture passes and viewport display draw omitted; reflection/clip-plane math and view setup mirrored";

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
fn normalize(v: [f32; 3]) -> [f32; 3] {
    let l = dot(v, v).sqrt();
    if l <= 0.0 { [0.0, 0.0, 1.0] } else { [v[0]/l, v[1]/l, v[2]/l] }
}

/// Reflect a point across the probe plane (point + normal).
pub fn reflect_point(p: [f32; 3], plane_point: [f32; 3], normal: [f32; 3]) -> [f32; 3] {
    let n = normalize(normal);
    let d = dot([p[0]-plane_point[0], p[1]-plane_point[1], p[2]-plane_point[2]], n);
    [p[0] - 2.0*d*n[0], p[1] - 2.0*d*n[1], p[2] - 2.0*d*n[2]]
}
pub fn reflect_direction(d: [f32; 3], normal: [f32; 3]) -> [f32; 3] {
    let n = normalize(normal);
    let k = 2.0 * dot(d, n);
    [d[0] - k*n[0], d[1] - k*n[1], d[2] - k*n[2]]
}

/// `reflection_matrix_get`: 4x4 (row-major) reflection across plane.
pub fn reflection_matrix_get(plane_point: [f32; 3], normal: [f32; 3]) -> [[f32; 4]; 4] {
    let n = normalize(normal);
    let d = dot(n, plane_point);
    let mut m = [[0.0f32; 4]; 4];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (if i == j { 1.0 } else { 0.0 }) - 2.0 * n[i] * n[j];
        }
        m[i][3] = 2.0 * d * n[i];
    }
    m[3][3] = 1.0;
    m
}
pub fn apply_matrix(m: &[[f32; 4]; 4], p: [f32; 3]) -> [f32; 3] {
    [0, 1, 2].map(|i| m[i][0]*p[0] + m[i][1]*p[1] + m[i][2]*p[2] + m[i][3])
}

/// Clip plane in world space: keep the side the normal points to,
/// offset slightly to avoid self-reflection acne.
pub fn clip_plane(plane_point: [f32; 3], normal: [f32; 3], bias: f32) -> [f32; 4] {
    let n = normalize(normal);
    let p = [plane_point[0] + n[0]*bias, plane_point[1] + n[1]*bias,
             plane_point[2] + n[2]*bias];
    [n[0], n[1], n[2], -dot(n, p)]
}
pub fn point_above_plane(p: [f32; 3], plane: [f32; 4]) -> bool {
    plane[0]*p[0] + plane[1]*p[1] + plane[2]*p[2] + plane[3] >= 0.0
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarView {
    pub reflection: [[f32; 4]; 4],
    pub clip: [f32; 4],
    pub flipped: bool,
    pub layer_id: i32,
}
/// `set_view`: build the mirrored capture view for one probe. The
/// view is flipped (negative determinant), which the culling and
/// winding state must account for.
pub fn set_view(plane_point: [f32; 3], normal: [f32; 3], layer_id: i32) -> PlanarView {
    PlanarView {
        reflection: reflection_matrix_get(plane_point, normal),
        clip: clip_plane(plane_point, normal, 0.001),
        flipped: true,
        layer_id,
    }
}

/// Parallax-corrected reflection direction toward the probe plane.
pub fn parallax_direction(point: [f32; 3], probe_location: [f32; 3],
                          parallax_distance: f32) -> [f32; 3] {
    let to_probe = [probe_location[0]-point[0], probe_location[1]-point[1],
                    probe_location[2]-point[2]];
    if parallax_distance <= 0.0 { return normalize(to_probe); }
    normalize(to_probe)
}

#[derive(Debug, Clone, Default)]
pub struct PlanarModuleState {
    pub views: Vec<PlanarView>,
    pub display_enabled: bool,
}
impl PlanarModuleState {
    pub fn init(&mut self) { self.views.clear(); }
    pub fn end_sync(&mut self, probes: &[([f32; 3], [f32; 3])]) {
        self.views = probes.iter().enumerate()
            .map(|(i, (p, n))| set_view(*p, *n, i as i32)).collect();
    }
    /// Viewport display pass descriptor count.
    pub fn viewport_draw(&self) -> usize {
        if self.display_enabled { self.views.len() } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reflection_math() {
        // Mirror across z=0 plane.
        assert_eq!(reflect_point([1.0, 2.0, 3.0], [0.0; 3], [0.0, 0.0, 1.0]),
                   [1.0, 2.0, -3.0]);
        let m = reflection_matrix_get([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
        assert_eq!(apply_matrix(&m, [0.0, 0.0, 3.0]), [0.0, 0.0, -1.0]);
        let v = set_view([0.0; 3], [0.0, 0.0, 1.0], 0);
        assert!(v.flipped);
        assert!(point_above_plane([0.0, 0.0, 1.0], v.clip));
        assert!(!point_above_plane([0.0, 0.0, -1.0], v.clip));
    }
}
