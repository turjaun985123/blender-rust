//! Rust conversion of `source/blender/editors/object/object_data_transform.cc`
//! (upstream commit 7d892b4e).
//!
//! Small API to store & apply transformations to object data: original
//! coordinates are snapshotted once, then a matrix can be applied on top
//! repeatedly without accumulating precision loss. Used to transform
//! object origins only. Snapshot/apply logic is implemented over stand-in
//! element arrays for each supported data type.

pub const ORIGINAL_PATH: &str = "source/blender/editors/object/object_data_transform.cc";
pub const ORIGINAL_LINES: u32 = 845;
pub const STATUS: &str =
    "written-partial: DNA/BMesh/edit-mode data access and depsgraph tagging omitted; snapshot/apply math over stand-ins";

pub type Vec3 = [f32; 3];
/// Column-major 4x4, matching Blender's `float mat[4][4]` layout.
pub type Mat4 = [[f32; 4]; 4];

pub fn mat4_identity() -> Mat4 {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
pub fn mat4_translation(t: Vec3) -> Mat4 {
    let mut m = mat4_identity();
    m[3] = [t[0], t[1], t[2], 1.0];
    m
}
pub fn mat4_scale(s: Vec3) -> Mat4 {
    [[s[0], 0.0, 0.0, 0.0], [0.0, s[1], 0.0, 0.0], [0.0, 0.0, s[2], 0.0], [0.0, 0.0, 0.0, 1.0]]
}
/// Transform a point (with translation).
pub fn mul_mat4_v3(m: &Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2],
    ]
}
/// Transform a direction/radius vector (no translation).
pub fn mul_mat4_v3_direction(m: &Mat4, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
pub fn len_v3(v: Vec3) -> f32 { (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt() }
/// Per-axis scale factors of a matrix (column lengths), as upstream uses
/// for radii: `copy_transformed_radii` scales by the axis lengths.
pub fn mat4_axis_scales(m: &Mat4) -> Vec3 {
    [len_v3([m[0][0], m[0][1], m[0][2]]),
     len_v3([m[1][0], m[1][1], m[1][2]]),
     len_v3([m[2][0], m[2][1], m[2][2]])]
}
/// copy_transformed_radii: radii are scaled per axis, sign preserved via
/// absolute scale (negative scale flips geometry, not radius magnitude).
pub fn copy_transformed_radii(dst: &mut [Vec3], src: &[Vec3], transform: &Mat4) {
    let s = mat4_axis_scales(transform);
    for (d, r) in dst.iter_mut().zip(src.iter()) {
        *d = [r[0] * s[0], r[1] * s[1], r[2] * s[2]];
    }
}

/// Object data kinds with an XFormObjectData snapshot upstream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XFormDataKind { Mesh, Lattice, Curve, Armature, MetaBall, GreasePencil, Curves, PointCloud }
impl XFormDataKind {
    pub fn type_name(self) -> &'static str {
        match self {
            Self::Mesh => "XFormObjectData_Mesh", Self::Lattice => "XFormObjectData_Lattice",
            Self::Curve => "XFormObjectData_Curve", Self::Armature => "XFormObjectData_Armature",
            Self::MetaBall => "XFormObjectData_MetaBall",
            Self::GreasePencil => "XFormObjectData_GreasePencil",
            Self::Curves => "XFormObjectData_Curves", Self::PointCloud => "XFormObjectData_PointCloud",
        }
    }
    /// Whether elements carry radii that must be rescaled (curve/metaball).
    pub fn has_radii(self) -> bool { matches!(self, Self::Curve | Self::MetaBall | Self::Curves) }
}

/// ElemData_Armature: per-bone snapshot (edit-bone and armature-space).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ElemDataArmature {
    pub tail: Vec3,
    pub head: Vec3,
    pub roll: f32,
    pub arm_tail: Vec3,
    pub arm_head: Vec3,
    pub arm_roll: f32,
    pub rad_tail: f32,
    pub rad_head: f32,
    pub dist: f32,
    pub xwidth: f32,
    pub zwidth: f32,
}
impl ElemDataArmature {
    /// armature_coords_and_quats_apply_with_mat4 for one bone: positions go
    /// through the full matrix, scalar widths/radii by mean axis scale.
    pub fn transformed(&self, m: &Mat4) -> Self {
        let s = mat4_axis_scales(m);
        let mean = (s[0] + s[1] + s[2]) / 3.0;
        Self {
            head: mul_mat4_v3(m, self.head),
            tail: mul_mat4_v3(m, self.tail),
            arm_head: mul_mat4_v3(m, self.arm_head),
            arm_tail: mul_mat4_v3(m, self.arm_tail),
            roll: self.roll, arm_roll: self.arm_roll,
            rad_head: self.rad_head * mean, rad_tail: self.rad_tail * mean,
            dist: self.dist * mean, xwidth: self.xwidth * s[0], zwidth: self.zwidth * s[2],
        }
    }
}

/// ElemData_MetaBall: per-element center + radii snapshot.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ElemDataMetaBall {
    pub co: Vec3,
    pub quat: [f32; 4],
    pub rad: f32,
    pub s: Vec3,
}
impl ElemDataMetaBall {
    pub fn transformed(&self, m: &Mat4) -> Self {
        let scales = mat4_axis_scales(m);
        Self {
            co: mul_mat4_v3(m, self.co),
            quat: self.quat,
            rad: self.rad * scales[0],
            s: [self.s[0] * scales[0], self.s[1] * scales[1], self.s[2] * scales[2]],
        }
    }
}

/// Generic point-cloud-like snapshot shared by mesh/lattice/curve/etc.:
/// original coordinates (+ optional radii) captured at create time.
#[derive(Debug, Clone, PartialEq)]
pub struct XFormObjectData {
    pub kind: XFormDataKind,
    pub orig_coords: Vec<Vec3>,
    pub orig_radii: Vec<Vec3>,
    pub armature_elems: Vec<ElemDataArmature>,
    pub metaball_elems: Vec<ElemDataMetaBall>,
    /// Set when applied data differs from the snapshot (tag update needed).
    pub dirty: bool,
}

impl XFormObjectData {
    /// data_xform_create_ex for point-based data.
    pub fn create(kind: XFormDataKind, coords: &[Vec3], radii: &[Vec3]) -> Self {
        Self {
            kind, orig_coords: coords.to_vec(),
            orig_radii: if kind.has_radii() { radii.to_vec() } else { Vec::new() },
            armature_elems: Vec::new(), metaball_elems: Vec::new(), dirty: false,
        }
    }
    pub fn create_armature(elems: &[ElemDataArmature]) -> Self {
        Self { kind: XFormDataKind::Armature, orig_coords: Vec::new(), orig_radii: Vec::new(),
               armature_elems: elems.to_vec(), metaball_elems: Vec::new(), dirty: false }
    }
    pub fn create_metaball(elems: &[ElemDataMetaBall]) -> Self {
        Self { kind: XFormDataKind::MetaBall, orig_coords: Vec::new(), orig_radii: Vec::new(),
               armature_elems: Vec::new(), metaball_elems: elems.to_vec(), dirty: false }
    }
    pub fn element_count(&self) -> usize {
        match self.kind {
            XFormDataKind::Armature => self.armature_elems.len(),
            XFormDataKind::MetaBall => self.metaball_elems.len(),
            _ => self.orig_coords.len(),
        }
    }

    /// data_xform_by_mat4: write transformed snapshot into `coords`/`radii`.
    /// Always computed from the originals, so repeated calls don't drift.
    pub fn data_xform_by_mat4(&mut self, transform: &Mat4, coords: &mut [Vec3], radii: &mut [Vec3]) {
        for (dst, src) in coords.iter_mut().zip(self.orig_coords.iter()) {
            *dst = mul_mat4_v3(transform, *src);
        }
        if !self.orig_radii.is_empty() {
            copy_transformed_radii(radii, &self.orig_radii, transform);
        }
        self.dirty = true;
    }
    pub fn armature_apply_with_mat4(&mut self, transform: &Mat4, out: &mut [ElemDataArmature]) {
        for (dst, src) in out.iter_mut().zip(self.armature_elems.iter()) {
            *dst = src.transformed(transform);
        }
        self.dirty = true;
    }
    pub fn metaball_apply_with_mat4(&mut self, transform: &Mat4, out: &mut [ElemDataMetaBall]) {
        for (dst, src) in out.iter_mut().zip(self.metaball_elems.iter()) {
            *dst = src.transformed(transform);
        }
        self.dirty = true;
    }

    /// data_xform_restore: write the untouched snapshot back.
    pub fn data_xform_restore(&mut self, coords: &mut [Vec3], radii: &mut [Vec3]) {
        coords.iter_mut().zip(self.orig_coords.iter()).for_each(|(d, s)| *d = *s);
        radii.iter_mut().zip(self.orig_radii.iter()).for_each(|(d, s)| *d = *s);
        self.dirty = false;
    }
    /// data_xform_tag_update: reports (and clears) the pending-update flag.
    pub fn data_xform_tag_update(&mut self) -> bool {
        let was = self.dirty;
        self.dirty = false;
        was
    }
}

/// data_xform_create: only some object types support origin transforms.
pub fn data_xform_create_supported(kind: XFormDataKind) -> bool {
    // All eight snapshot kinds upstream; empties/cameras/lights have none.
    let _ = kind;
    true
}
/// data_xform_create_from_edit_mode uses edit-data coords when available;
/// falls back to object-data coords otherwise.
pub fn data_xform_create_from_edit_mode(
    kind: XFormDataKind, edit_coords: Option<&[Vec3]>, object_coords: &[Vec3], radii: &[Vec3],
) -> XFormObjectData {
    XFormObjectData::create(kind, edit_coords.unwrap_or(object_coords), radii)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn apply_is_from_snapshot_not_cumulative() {
        let coords = vec![[1.0, 0.0, 0.0]];
        let mut x = XFormObjectData::create(XFormDataKind::Mesh, &coords, &[]);
        let mut out = coords.clone();
        let m = mat4_translation([10.0, 0.0, 0.0]);
        x.data_xform_by_mat4(&m, &mut out, &mut []);
        x.data_xform_by_mat4(&m, &mut out, &mut []);
        assert_eq!(out[0], [11.0, 0.0, 0.0]); // not 21
        x.data_xform_restore(&mut out, &mut []);
        assert_eq!(out[0], [1.0, 0.0, 0.0]);
    }
    #[test]
    fn radii_scale_per_axis() {
        let mut dst = vec![[0.0; 3]];
        copy_transformed_radii(&mut dst, &[[1.0, 2.0, 3.0]], &mat4_scale([2.0, 1.0, 0.5]));
        assert_eq!(dst[0], [2.0, 2.0, 1.5]);
    }
    #[test]
    fn armature_bone_transform() {
        let bone = ElemDataArmature { head: [0.0; 3], tail: [0.0, 1.0, 0.0], rad_head: 0.1, ..Default::default() };
        let mut x = XFormObjectData::create_armature(&[bone]);
        let mut out = vec![ElemDataArmature::default()];
        x.armature_apply_with_mat4(&mat4_scale([2.0, 2.0, 2.0]), &mut out);
        assert_eq!(out[0].tail, [0.0, 2.0, 0.0]);
        assert!((out[0].rad_head - 0.2).abs() < 1e-6);
        assert!(x.data_xform_tag_update());
    }
}
