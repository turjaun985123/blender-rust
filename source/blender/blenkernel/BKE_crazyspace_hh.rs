//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_crazyspace.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Crazy-space: mapping between original (edit) coordinates and the
//! deformed coordinates modifiers produce, via per-vertex deformation
//! matrices/quaternions — used so sculpt/edit brushes act in deformed
//! space but write back to the original mesh.
//! Omission: building the deformation from a real modifier stack /
//! depsgraph; matrices are supplied by the caller.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_crazyspace.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 136;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub const IDENTITY3: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];

pub fn mat3_mul_vec(m: Mat3, v: Vec3) -> Vec3 {
    [m[0][0]*v[0]+m[0][1]*v[1]+m[0][2]*v[2],
     m[1][0]*v[0]+m[1][1]*v[1]+m[1][2]*v[2],
     m[2][0]*v[0]+m[2][1]*v[1]+m[2][2]*v[2]]
}
pub fn mat3_transpose(m: Mat3) -> Mat3 {
    [[m[0][0],m[1][0],m[2][0]],[m[0][1],m[1][1],m[2][1]],[m[0][2],m[1][2],m[2][2]]]
}
pub fn mat3_inverse(m: Mat3) -> Option<Mat3> {
    let det = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
            - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
            + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
    if det.abs() < f32::EPSILON { return None; }
    let inv = 1.0 / det;
    Some([
        [(m[1][1]*m[2][2]-m[1][2]*m[2][1])*inv,
         (m[0][2]*m[2][1]-m[0][1]*m[2][2])*inv,
         (m[0][1]*m[1][2]-m[0][2]*m[1][1])*inv],
        [(m[1][2]*m[2][0]-m[1][0]*m[2][2])*inv,
         (m[0][0]*m[2][2]-m[0][2]*m[2][0])*inv,
         (m[0][2]*m[1][0]-m[0][0]*m[1][2])*inv],
        [(m[1][0]*m[2][1]-m[1][1]*m[2][0])*inv,
         (m[0][1]*m[2][0]-m[0][0]*m[2][1])*inv,
         (m[0][0]*m[1][1]-m[0][1]*m[1][0])*inv],
    ])
}
/// Quaternion (w,x,y,z) to rotation matrix.
pub fn quat_to_mat3(q: [f32; 4]) -> Mat3 {
    let [w, x, y, z] = q;
    let n = (w*w + x*x + y*y + z*z).sqrt();
    if n == 0.0 { return IDENTITY3; }
    let (w, x, y, z) = (w/n, x/n, y/n, z/n);
    [[1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w), 2.0*(x*z+y*w)],
     [2.0*(x*y+z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
     [2.0*(x*z-y*w), 2.0*(y*z+x*w), 1.0-2.0*(x*x+y*y)]]
}

/// Per-vertex deformation: original position, deformed position, and the
/// local linear map between them.
#[derive(Clone, Debug, Default)]
pub struct GeometryDeformation {
    pub original: Vec<Vec3>,
    pub deformed: Vec<Vec3>,
    pub deform_matrices: Vec<Mat3>,
}
impl GeometryDeformation {
    pub fn new(original: Vec<Vec3>, deformed: Vec<Vec3>, deform_matrices: Vec<Mat3>) -> Self {
        Self { original, deformed, deform_matrices }
    }
    pub fn identity(positions: Vec<Vec3>) -> Self {
        let n = positions.len();
        Self { deformed: positions.clone(), original: positions,
               deform_matrices: vec![IDENTITY3; n] }
    }
    pub fn len(&self) -> usize { self.original.len() }
    pub fn is_empty(&self) -> bool { self.original.is_empty() }
    /// Build matrices from per-vertex quaternions
    /// (`BKE_crazyspace_set_quats_*`).
    pub fn set_quats(&mut self, quats: &[[f32; 4]]) {
        self.deform_matrices = quats.iter().map(|q| quat_to_mat3(*q)).collect();
    }
    /// Map a displacement made in deformed space back to original space
    /// for vertex `i` (`..._displacement_to_original`).
    pub fn displacement_to_original(&self, i: usize, disp: Vec3) -> Vec3 {
        match self.deform_matrices.get(i).and_then(|m| mat3_inverse(*m)) {
            Some(inv) => mat3_mul_vec(inv, disp),
            None => disp,
        }
    }
    pub fn displacement_to_deformed(&self, i: usize, disp: Vec3) -> Vec3 {
        match self.deform_matrices.get(i) {
            Some(m) => mat3_mul_vec(*m, disp),
            None => disp,
        }
    }
    /// Apply a deformed-space brush displacement to the original mesh:
    /// returns the new original position of vertex `i`.
    pub fn apply_deformed_displacement(&self, i: usize, disp: Vec3) -> Option<Vec3> {
        let orig = *self.original.get(i)?;
        let d = self.displacement_to_original(i, disp);
        Some([orig[0]+d[0], orig[1]+d[1], orig[2]+d[2]])
    }
    /// Transform a direction (normal) into deformed space, renormalized.
    pub fn transform_direction(&self, i: usize, dir: Vec3) -> Vec3 {
        let v = self.displacement_to_deformed(i, dir);
        let l = (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
        if l == 0.0 { dir } else { [v[0]/l, v[1]/l, v[2]/l] }
    }
    pub fn clear(&mut self) {
        self.original.clear(); self.deformed.clear(); self.deform_matrices.clear();
    }
}

/// Mapped edit-vertex positions: original verts pushed through the
/// deformation (`BKE_crazyspace_get_mapped_editverts`).
pub fn mapped_editverts(deform: &GeometryDeformation) -> Vec<Vec3> {
    deform.deformed.clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        // 90-degree rotation about Z as the deformation.
        let rot = [[0.0,-1.0,0.0],[1.0,0.0,0.0],[0.0,0.0,1.0]];
        let d = GeometryDeformation::new(vec![[1.0,0.0,0.0]], vec![[0.0,1.0,0.0]], vec![rot]);
        let back = d.displacement_to_original(0, [0.0, 1.0, 0.0]);
        assert!((back[0]-1.0).abs() < 1e-6 && back[1].abs() < 1e-6);
        let fwd = d.displacement_to_deformed(0, back);
        assert!(fwd[0].abs() < 1e-6 && (fwd[1]-1.0).abs() < 1e-6);
        let mut d2 = GeometryDeformation::identity(vec![[0.0;3]]);
        d2.set_quats(&[[1.0,0.0,0.0,0.0]]);
        assert_eq!(d2.deform_matrices[0], IDENTITY3);
    }
}
