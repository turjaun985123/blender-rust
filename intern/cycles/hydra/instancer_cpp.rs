//! Rust port of `intern/cycles/hydra/instancer.cpp`: reading instance
//! TRS primvars and composing per-instance transforms, recursing into a
//! parent instancer when nested.
pub const ORIGINAL_PATH: &str = "intern/cycles/hydra/instancer.cpp";
pub const ORIGINAL_LINES: u32 = 172;
pub const STATUS: &str = "written-partial: HdSceneDelegate/schema reads and GfMatrix4d are stand-ins";

pub type Mat4 = [[f64; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                            [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn mat_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 {
        out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
    } }
    out
}
/// Row-vector convention like GfMatrix4d: translation in the last row.
pub fn translate_mat(t: [f32; 3]) -> Mat4 {
    let mut m = IDENTITY;
    m[3] = [t[0] as f64, t[1] as f64, t[2] as f64, 1.0];
    m
}
pub fn scale_mat(s: [f32; 3]) -> Mat4 {
    [[s[0] as f64,0.0,0.0,0.0],[0.0,s[1] as f64,0.0,0.0],
     [0.0,0.0,s[2] as f64,0.0],[0.0,0.0,0.0,1.0]]
}
/// Rotation matrix from a (w, x, y, z) quaternion, row-vector layout.
pub fn rotate_mat(q: [f32; 4]) -> Mat4 {
    let (w, x, y, z) = (q[0] as f64, q[1] as f64, q[2] as f64, q[3] as f64);
    let n = (w*w + x*x + y*y + z*z).sqrt();
    if n == 0.0 { return IDENTITY; }
    let (w, x, y, z) = (w/n, x/n, y/n, z/n);
    // Column-vector rotation, transposed for row-vector use.
    let r = [
        [1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w),     2.0*(x*z+y*w)],
        [2.0*(x*y+z*w),     1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
        [2.0*(x*z-y*w),     2.0*(y*z+x*w),     1.0-2.0*(x*x+y*y)],
    ];
    let mut m = IDENTITY;
    for i in 0..3 { for j in 0..3 { m[i][j] = r[j][i]; } }
    m
}

/// Rotation primvar as authored: vec4, float quat or half quat arrays all
/// normalise to (w, x, y, z) vec4s.
#[derive(Clone, Debug, PartialEq)]
pub enum Rotations {
    Vec4(Vec<[f32; 4]>),
    Quat { real: Vec<f32>, imaginary: Vec<[f32; 3]> },
    HalfQuat { real: Vec<f32>, imaginary: Vec<[f32; 3]> },
}
impl Rotations {
    pub fn into_vec4(self) -> Vec<[f32; 4]> {
        match self {
            Rotations::Vec4(v) => v,
            Rotations::Quat { real, imaginary } | Rotations::HalfQuat { real, imaginary } =>
                real.iter().zip(&imaginary)
                    .map(|(&w, im)| [w, im[0], im[1], im[2]]).collect(),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct PrimvarInput {
    pub translations: Option<Vec<[f32; 3]>>,
    pub scales: Option<Vec<[f32; 3]>>,
    pub transforms: Option<Vec<Mat4>>,
    pub rotations: Option<Rotations>,
}

#[derive(Clone, Debug, Default)]
pub struct HdCyclesInstancer {
    pub id: String,
    pub parent_id: String,
    pub translate: Vec<[f32; 3]>,
    pub rotate: Vec<[f32; 4]>,
    pub scale: Vec<[f32; 3]>,
    pub instance_transform: Vec<Mat4>,
    pub marked_clean: bool,
}
impl HdCyclesInstancer {
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into(), ..Default::default() }
    }
    /// Sync only re-reads primvars when a primvar dirty bit is present.
    pub fn sync(&mut self, any_primvar_dirty: bool, input: PrimvarInput) {
        if any_primvar_dirty { self.sync_primvars(input); }
    }
    pub fn sync_primvars(&mut self, input: PrimvarInput) {
        // Wrongly-typed/missing primvars leave the previous arrays untouched;
        // the Option models "present and correctly typed".
        if let Some(v) = input.translations { self.translate = v; }
        if let Some(v) = input.scales { self.scale = v; }
        if let Some(v) = input.transforms { self.instance_transform = v; }
        if let Some(r) = input.rotations { self.rotate = r.into_vec4(); }
        self.marked_clean = true;
    }

    /// Compose transforms for the given prototype instance indices:
    /// instancer xform, then translate, rotate, scale, authored matrix.
    pub fn compute_instance_transforms(&self, indices: &[i32],
                                       instancer_xform: Mat4) -> Vec<Mat4> {
        indices.iter().map(|&index| {
            let i = index.max(0) as usize;
            let mut t = instancer_xform;
            if let Some(v) = self.translate.get(i) { t = mat_mul(&t, &translate_mat(*v)); }
            if let Some(q) = self.rotate.get(i) { t = mat_mul(&t, &rotate_mat(*q)); }
            if let Some(s) = self.scale.get(i) { t = mat_mul(&t, &scale_mat(*s)); }
            if let Some(m) = self.instance_transform.get(i) { t = mat_mul(&t, m); }
            t
        }).collect()
    }

    /// Nested instancing: every parent transform multiplies every local one
    /// (parent-major order), matching the recursive original.
    pub fn compute_with_parent(&self, indices: &[i32], instancer_xform: Mat4,
                               parent: Option<(&HdCyclesInstancer, &[i32], Mat4)>) -> Vec<Mat4> {
        let local = self.compute_instance_transforms(indices, instancer_xform);
        match parent {
            None => local,
            Some((p, p_indices, p_xform)) => {
                let parents = p.compute_instance_transforms(p_indices, p_xform);
                let mut out = Vec::with_capacity(parents.len() * local.len());
                for pt in &parents {
                    for lt in &local { out.push(mat_mul(pt, lt)); }
                }
                out
            }
        }
    }
    /// Parent lookup order: instanced-by paths first, then the prim parent.
    pub fn resolve_parent_id(instanced_by: &[String], parent_id: &str) -> String {
        instanced_by.first().cloned().unwrap_or_else(|| parent_id.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trs_composition_and_parent_product() {
        let mut inst = HdCyclesInstancer::new("/inst");
        inst.sync(true, PrimvarInput {
            translations: Some(vec![[1.0, 0.0, 0.0], [0.0, 2.0, 0.0]]),
            scales: Some(vec![[2.0, 2.0, 2.0]]),
            rotations: Some(Rotations::Quat { real: vec![1.0], imaginary: vec![[0.0; 3]] }),
            transforms: None,
        });
        assert!(inst.marked_clean);
        let local = inst.compute_instance_transforms(&[0, 1], IDENTITY);
        assert_eq!(local[0][3][0], 1.0);
        assert_eq!(local[0][0][0], 2.0);
        assert_eq!(local[1][3][1], 2.0);
        let mut parent = HdCyclesInstancer::new("/parent");
        parent.translate = vec![[10.0, 0.0, 0.0]];
        let all = inst.compute_with_parent(&[0, 1], IDENTITY, Some((&parent, &[0], IDENTITY)));
        assert_eq!(all.len(), 2);
        assert_eq!(all[0][3][0], 12.0); // parent translate after local scale
    }
    #[test]
    fn sync_without_dirty_keeps_arrays() {
        let mut inst = HdCyclesInstancer::new("/inst");
        inst.translate = vec![[1.0; 3]];
        inst.sync(false, PrimvarInput::default());
        assert_eq!(inst.translate.len(), 1);
        assert!(!inst.marked_clean);
    }
}
