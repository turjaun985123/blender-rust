//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_object.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Object API: transforms, parenting, modifiers presence, evaluation
//! flags, bounds/dimensions, protected channels.
//! Omissions: depsgraph evaluation, modifier stack execution, mesh/
//! curve conversion, particle/softbody payloads — represented as
//! state on an object record; transform math is implemented.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_object.hh";
pub const ORIGINAL_LINES: u32 = 770;
pub const STATUS: &str = "written-partial";


pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4]; // w, x, y, z
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const OB_VISIBLE_SELF: i32 = 1;
pub const OB_VISIBLE_PARTICLES: i32 = 2;
pub const OB_VISIBLE_INSTANCES: i32 = 4;
pub const OB_VISIBLE_ALL: i32 = OB_VISIBLE_SELF | OB_VISIBLE_PARTICLES | OB_VISIBLE_INSTANCES;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EObjectVisibilityResult { Visible, Hidden }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum EObRelationTypes {
    None = 0, Parent = 1, ParentRecursive = 2, Children = 4,
    ChildrenRecursive = 8, ModArmature = 16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EObjectSet { Selected, Visible, All }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ObjectType {
    Empty, Mesh, Curve, Surf, Font, Meta, Light, Camera, Speaker,
    Lattice, Armature, GreasePencil, Volume, LightProbe, PointCloud, Curves,
}
impl ObjectType {
    pub fn supports_modifiers(&self) -> bool {
        matches!(self, Self::Mesh | Self::Curve | Self::Surf | Self::Font
            | Self::Meta | Self::Lattice | Self::Volume | Self::PointCloud | Self::Curves)
    }
    pub fn supports_material_slots(&self) -> bool {
        matches!(self, Self::Mesh | Self::Curve | Self::Surf | Self::Font | Self::Meta | Self::GreasePencil)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectTfmProtectedChannels {
    pub loc: Vec3, pub dloc: Vec3, pub scale: Vec3, pub dscale: Vec3,
    pub rot: Vec3, pub drot: Vec3, pub quat: Quat, pub dquat: Quat,
    pub rot_axis: Vec3, pub drot_axis: Vec3, pub rot_angle: f32, pub drot_angle: f32,
}

#[derive(Clone, Debug)]
pub struct ObjectRecord {
    pub name: String,
    pub ob_type: ObjectType,
    pub loc: Vec3, pub dloc: Vec3,
    pub scale: Vec3, pub dscale: Vec3,
    pub rot: Vec3, pub drot: Vec3,
    pub quat: Quat, pub dquat: Quat,
    pub rot_axis: Vec3, pub rot_angle: f32,
    pub parent: Option<usize>,
    pub parent_inverse: Mat4,
    pub object_to_world: Mat4,
    pub dimensions: Vec3,
    pub bound_box_min: Vec3, pub bound_box_max: Vec3,
    pub selected: bool, pub visible: bool, pub hide_render: bool,
    pub mode: u32,
    pub modifier_names: Vec<String>,
    pub active_modifier: i32,
    pub has_softbody: bool, pub particle_system_count: usize,
    pub has_curve_cache: bool, pub is_libdata: bool,
    pub data_is_libdata: bool, pub has_sculpt_session: bool,
    pub empty_draw_type: i32, pub empty_draw_size: f32,
    pub protect_flag: i32,
    pub groups: Vec<String>,
    pub mirror_axes: u8,
    pub moves_in_time: bool,
}
impl Default for ObjectRecord {
    fn default() -> Self {
        Self { name: "Object".into(), ob_type: ObjectType::Empty,
            loc: [0.0; 3], dloc: [0.0; 3], scale: [1.0; 3], dscale: [0.0; 3],
            rot: [0.0; 3], drot: [0.0; 3], quat: [1.0, 0.0, 0.0, 0.0],
            dquat: [1.0, 0.0, 0.0, 0.0], rot_axis: [0.0, 0.0, 1.0], rot_angle: 0.0,
            parent: None, parent_inverse: mat4_identity(), object_to_world: mat4_identity(),
            dimensions: [0.0; 3], bound_box_min: [0.0; 3], bound_box_max: [0.0; 3],
            selected: false, visible: true, hide_render: false, mode: 0,
            modifier_names: Vec::new(), active_modifier: -1,
            has_softbody: false, particle_system_count: 0, has_curve_cache: false,
            is_libdata: false, data_is_libdata: false, has_sculpt_session: false,
            empty_draw_type: 0, empty_draw_size: 1.0, protect_flag: 0,
            groups: Vec::new(), mirror_axes: 0, moves_in_time: false }
    }
}
pub fn mat4_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 { for j in 0..4 { for k in 0..4 { out[i][j] += a[i][k] * b[k][j]; } } }
    out
}
pub fn mat3_from_scale(scale: Vec3) -> Mat3 {
    [[scale[0],0.0,0.0],[0.0,scale[1],0.0],[0.0,0.0,scale[2]]]
}
/// Euler XYZ to rotation matrix.
pub fn mat3_from_rot(rot: Vec3) -> Mat3 {
    let (cx, sx) = (rot[0].cos(), rot[0].sin());
    let (cy, sy) = (rot[1].cos(), rot[1].sin());
    let (cz, sz) = (rot[2].cos(), rot[2].sin());
    // R = Rz * Ry * Rx applied as row-major matrix.
    [[cy*cz, cz*sx*sy - cx*sz, cx*cz*sy + sx*sz],
     [cy*sz, cx*cz + sx*sy*sz, cx*sy*sz - cz*sx],
     [-sy,   cy*sx,            cx*cy]]
}
pub fn quat_from_rot(rot: Vec3) -> Quat {
    let (cx, sx) = ((rot[0]/2.0).cos(), (rot[0]/2.0).sin());
    let (cy, sy) = ((rot[1]/2.0).cos(), (rot[1]/2.0).sin());
    let (cz, sz) = ((rot[2]/2.0).cos(), (rot[2]/2.0).sin());
    [cx*cy*cz + sx*sy*sz, sx*cy*cz - cx*sy*sz,
     cx*sy*cz + sx*cy*sz, cx*cy*sz - sx*sy*cz]
}
pub fn rot_from_quat(q: Quat) -> Vec3 {
    let [w, x, y, z] = q;
    let sinr = 2.0 * (w * x + y * z); let cosr = 1.0 - 2.0 * (x * x + y * y);
    let sinp = (2.0 * (w * y - z * x)).clamp(-1.0, 1.0);
    let siny = 2.0 * (w * z + x * y); let cosy = 1.0 - 2.0 * (y * y + z * z);
    [sinr.atan2(cosr), sinp.asin(), siny.atan2(cosy)]
}
pub fn mat3_from_quat(q: Quat) -> Mat3 {
    let [w, x, y, z] = q;
    [[1.0-2.0*(y*y+z*z), 2.0*(x*y-z*w), 2.0*(x*z+y*w)],
     [2.0*(x*y+z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z-x*w)],
     [2.0*(x*z-y*w), 2.0*(y*z+x*w), 1.0-2.0*(x*x+y*y)]]
}
impl ObjectRecord {
    pub fn to_mat3(&self) -> Mat3 {
        let r = mat3_from_rot(self.rot);
        let mut out = [[0.0f32; 3]; 3];
        for i in 0..3 { for j in 0..3 { out[i][j] = r[i][j] * self.scale[j]; } }
        out
    }
    pub fn to_mat4(&self) -> Mat4 {
        let m3 = self.to_mat3();
        let mut m = mat4_identity();
        for i in 0..3 { for j in 0..3 { m[i][j] = m3[i][j]; } m[i][3] = self.loc[i] + self.dloc[i]; }
        m
    }
    pub fn matrix_local_get(&self) -> Mat4 { self.to_mat4() }
    pub fn delta_matrix_get(&self) -> Mat4 {
        let mut m = mat4_identity();
        for i in 0..3 { m[i][3] = self.dloc[i]; }
        m
    }
    pub fn apply_mat4(&mut self, mat: &Mat4) {
        self.loc = [mat[0][3], mat[1][3], mat[2][3]];
        for j in 0..3 {
            self.scale[j] = (mat[0][j].powi(2) + mat[1][j].powi(2) + mat[2][j].powi(2)).sqrt();
        }
        self.object_to_world = *mat;
    }
    pub fn where_is_calc(&mut self, parent_world: Option<&Mat4>) {
        let local = mat4_mul(&self.parent_inverse, &self.to_mat4());
        self.object_to_world = match parent_world {
            Some(p) => mat4_mul(p, &local), None => local,
        };
    }
    pub fn visibility(&self) -> EObjectVisibilityResult {
        if self.visible { EObjectVisibilityResult::Visible } else { EObjectVisibilityResult::Hidden }
    }
    pub fn is_in_editmode(&self) -> bool { self.mode & 1 != 0 }
    pub fn supports_modifiers(&self) -> bool { self.ob_type.supports_modifiers() }
    pub fn active_modifier_name(&self) -> Option<&str> {
        self.modifier_names.get(self.active_modifier.max(0) as usize).map(|s| s.as_str())
    }
    pub fn modifier_set_active(&mut self, index: i32) {
        if index >= 0 && (index as usize) < self.modifier_names.len() { self.active_modifier = index; }
    }
    pub fn free_modifiers(&mut self) { self.modifier_names.clear(); self.active_modifier = -1; }
    pub fn free_particlesystems(&mut self) { self.particle_system_count = 0; }
    pub fn free_softbody(&mut self) { self.has_softbody = false; }
    pub fn free_curve_cache(&mut self) { self.has_curve_cache = false; }
    pub fn free_derived_caches(&mut self) { self.has_curve_cache = false; }
    pub fn dimensions_get(&self) -> Vec3 {
        let mut d = [0.0f32; 3];
        for i in 0..3 { d[i] = (self.bound_box_max[i] - self.bound_box_min[i]) * self.scale[i].abs(); }
        d
    }
    pub fn dimensions_set(&mut self, dims: Vec3) {
        for i in 0..3 {
            let extent = self.bound_box_max[i] - self.bound_box_min[i];
            if extent.abs() > 1e-9 { self.scale[i] = dims[i] / extent; }
        }
        self.dimensions = dims;
    }
    pub fn empty_draw_type_set(&mut self, draw_type: i32) { self.empty_draw_type = draw_type; }
    pub fn minmax(&self) -> (Vec3, Vec3) { (self.bound_box_min, self.bound_box_max) }
    pub fn tfm_backup(&self) -> ObjectTfmProtectedChannels {
        ObjectTfmProtectedChannels { loc: self.loc, dloc: self.dloc, scale: self.scale,
            dscale: self.dscale, rot: self.rot, drot: self.drot, quat: self.quat,
            dquat: self.dquat, rot_axis: self.rot_axis, drot_axis: [0.0; 3],
            rot_angle: self.rot_angle, drot_angle: 0.0 }
    }
    pub fn tfm_restore(&mut self, backup: &ObjectTfmProtectedChannels) {
        self.loc = backup.loc; self.dloc = backup.dloc; self.scale = backup.scale;
        self.dscale = backup.dscale; self.rot = backup.rot; self.drot = backup.drot;
        self.quat = backup.quat; self.dquat = backup.dquat;
        self.rot_axis = backup.rot_axis; self.rot_angle = backup.rot_angle;
    }
    /// Restore only channels whose protect bit is set (loc/scale/rot groups).
    pub fn tfm_protected_restore(&mut self, backup: &ObjectTfmProtectedChannels, protect_flag: i32) {
        if protect_flag & 0x7 != 0 { self.loc = backup.loc; self.dloc = backup.dloc; }
        if protect_flag & 0x38 != 0 { self.scale = backup.scale; self.dscale = backup.dscale; }
        if protect_flag & 0x1c0 != 0 {
            self.rot = backup.rot; self.drot = backup.drot;
            self.quat = backup.quat; self.dquat = backup.dquat;
        }
    }
    pub fn tfm_copy(&mut self, src: &ObjectRecord) { self.tfm_restore(&src.tfm_backup()); }
    pub fn protected_location_set(&mut self, loc: Vec3) {
        for i in 0..3 { if self.protect_flag & (1 << i) == 0 { self.loc[i] = loc[i]; } }
    }
    pub fn protected_scale_set(&mut self, scale: Vec3) {
        for i in 0..3 { if self.protect_flag & (1 << (3 + i)) == 0 { self.scale[i] = scale[i]; } }
    }
    pub fn protected_rotation_euler_set(&mut self, rot: Vec3) {
        for i in 0..3 { if self.protect_flag & (1 << (6 + i)) == 0 { self.rot[i] = rot[i]; } }
    }
    pub fn protected_rotation_quaternion_set(&mut self, quat: Quat) {
        if self.protect_flag & 0x1c0 == 0 { self.quat = quat; }
    }
    pub fn get_mirror_axes(&self) -> u8 { self.mirror_axes }
    pub fn is_child_recursive(&self, objects: &[ObjectRecord], ancestor: usize) -> bool {
        let mut cur = self.parent;
        while let Some(p) = cur {
            if p == ancestor { return true; }
            cur = objects.get(p).and_then(|o| o.parent);
        }
        false
    }
    pub fn parent_loop_check(&self, objects: &[ObjectRecord], self_index: usize) -> bool {
        self.is_child_recursive(objects, self_index)
    }
    pub fn groups_clear(&mut self) { self.groups.clear(); }
    pub fn runtime_reset(&mut self) { self.object_to_world = mat4_identity(); }
    pub fn use_sculptsession(&self) -> bool { self.has_sculpt_session }
}
/// Objects in `set` from a scene list (upstream set iterators).
pub fn objects_in_set<'a>(objects: &'a [ObjectRecord], set: EObjectSet) -> Vec<&'a ObjectRecord> {
    objects.iter().filter(|o| match set {
        EObjectSet::Selected => o.selected,
        EObjectSet::Visible => o.visible,
        EObjectSet::All => true,
    }).collect()
}
#[cfg(test)]
mod tests { use super::*; #[test] fn transform_math() {
    let mut ob = ObjectRecord::default();
    ob.loc = [1.0, 2.0, 3.0]; ob.scale = [2.0, 2.0, 2.0];
    ob.bound_box_max = [1.0, 1.0, 1.0];
    assert_eq!(ob.dimensions_get(), [2.0, 2.0, 2.0]);
    ob.dimensions_set([4.0, 4.0, 4.0]);
    assert_eq!(ob.scale, [4.0, 4.0, 4.0]);
    let q = quat_from_rot([0.0, 0.0, std::f32::consts::FRAC_PI_2]);
    assert!((rot_from_quat(q)[2] - std::f32::consts::FRAC_PI_2).abs() < 1e-5);
    let backup = ob.tfm_backup(); ob.loc = [9.0; 3]; ob.tfm_restore(&backup);
    assert_eq!(ob.loc, [1.0, 2.0, 3.0]);
} }
