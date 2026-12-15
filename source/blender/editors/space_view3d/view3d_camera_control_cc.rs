//! Rust equivalent of view camera control: acquiring a control lets
//! navigation edit region offset/quaternion (distance forced to zero so
//! the offset is the viewpoint) while the camera object, its root
//! parent, protect-locks, ortho-camera workaround and restore-on-cancel
//! are handled here. Depsgraph tagging and autokey insertion are
//! reported as effects for the caller instead of performed directly.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_view3d/view3d_camera_control.cc";
pub const ORIGINAL_LINES: u32 = 356;
pub const STATUS: &str =
    "written-partial: depsgraph evaluation/tagging and autokey keyframe insertion returned as effects, not executed";

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4]; // w, x, y, z
pub type Mat4 = [[f32; 4]; 4]; // column-major columns, Blender layout

pub const RV3D_ORTHO: i8 = 0;
pub const RV3D_PERSP: i8 = 1;
pub const RV3D_CAMOB: i8 = 2;
pub const CAM_PERSP: i32 = 0;
pub const CAM_ORTHO: i32 = 1;
/// Object transform flag: adjust root parent for view lock.
pub const OB_TRANSFORM_ADJUST_ROOT_PARENT_FOR_VIEW_LOCK: i32 = 1 << 0;

pub fn mat4_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0f32; 4]; 4];
    for c in 0..4 { for row in 0..4 {
        r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
    } }
    r
}

pub fn mat4_invert(m: &Mat4) -> Option<Mat4> {
    // General 4x4 inverse via adjugate on row-major view.
    let a = |r: usize, c: usize| m[c][r];
    let det3 = |x: [[f32;3];3]| x[0][0]*(x[1][1]*x[2][2]-x[1][2]*x[2][1])
        - x[0][1]*(x[1][0]*x[2][2]-x[1][2]*x[2][0])
        + x[0][2]*(x[1][0]*x[2][1]-x[1][1]*x[2][0]);
    let mut cof = [[0.0f32;4];4];
    for r in 0..4 { for c in 0..4 {
        let mut sub = [[0.0f32;3];3]; let (mut sr, mut sc) = (0, 0);
        for i in 0..4 { if i == r { continue; } sc = 0;
            for j in 0..4 { if j == c { continue; }
                sub[sr][sc] = a(i, j); sc += 1; } sr += 1; }
        cof[r][c] = if (r + c) % 2 == 0 { det3(sub) } else { -det3(sub) };
    } }
    let det: f32 = (0..4).map(|c| a(0, c) * cof[0][c]).sum();
    if det.abs() < 1e-12 { return None; }
    let mut inv = [[0.0f32;4];4];
    for r in 0..4 { for c in 0..4 { inv[c][r] = cof[c][r] / det; } }
    Some(inv)
}

pub fn quat_to_mat3(q: Quat) -> [[f32;3];3] {
    let [w,x,y,z] = q;
    [[1.0-2.0*(y*y+z*z), 2.0*(x*y+z*w), 2.0*(x*z-y*w)],
     [2.0*(x*y-z*w), 1.0-2.0*(x*x+z*z), 2.0*(y*z+x*w)],
     [2.0*(x*z+y*w), 2.0*(y*z-x*w), 1.0-2.0*(x*x+y*y)]]
}

/// View matrix from offset/quaternion/distance/roll, matching the role
/// of `ED_view3d_to_m4`: eye at `-ofs` pushed back along view Z by dist.
pub fn view3d_to_m4(ofs: Vec3, quat: Quat, dist: f32, camroll: f32) -> Mat4 {
    let rot = quat_to_mat3(quat);
    let (s, c) = camroll.sin_cos();
    let mut m = mat4_identity();
    for col in 0..3 {
        // Apply roll about local Z to the first two columns.
        let (a, b) = (rot[0][col], rot[1][col]);
        m[col] = [c*a - s*b, s*a + c*b, rot[2][col], 0.0];
    }
    let back = [rot[0][2], rot[1][2], rot[2][2]];
    m[3] = [-ofs[0] + back[0]*dist, -ofs[1] + back[1]*dist,
            -ofs[2] + back[2]*dist, 1.0];
    m
}

/// Inverse of [`view3d_to_m4`] for the zero-distance case used while
/// controlling (roll folded into the quaternion by the caller).
pub fn view3d_from_m4(m: &Mat4) -> (Vec3, Quat, f32) {
    let ofs = [-m[3][0], -m[3][1], -m[3][2]];
    // Rotation columns (normalized) to quaternion, standard branch method.
    let col = |c: usize| { let v = [m[c][0], m[c][1], m[c][2]];
        let l = (v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt().max(1e-12);
        [v[0]/l, v[1]/l, v[2]/l] };
    let (x, y, z) = (col(0), col(1), col(2));
    let trace = x[0] + y[1] + z[2];
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [s/4.0, (y[2]-z[1])/s, (z[0]-x[2])/s, (x[1]-y[0])/s]
    } else if x[0] > y[1] && x[0] > z[2] {
        let s = (1.0 + x[0] - y[1] - z[2]).sqrt() * 2.0;
        [(y[2]-z[1])/s, s/4.0, (x[1]+y[0])/s, (x[2]+z[0])/s]
    } else if y[1] > z[2] {
        let s = (1.0 + y[1] - x[0] - z[2]).sqrt() * 2.0;
        [(z[0]-x[2])/s, (x[1]+y[0])/s, s/4.0, (y[2]+z[1])/s]
    } else {
        let s = (1.0 + z[2] - x[0] - y[1]).sqrt() * 2.0;
        [(x[1]-y[0])/s, (x[2]+z[0])/s, (y[2]+z[1])/s, s/4.0]
    };
    (ofs, q, 0.0)
}

#[derive(Clone, Debug)]
pub struct ObjectStandin {
    pub id: u64,
    pub parent: Option<u64>,
    pub transflag: i32,
    pub protectflag: i32,
    pub loc: Vec3,
    pub scale: Vec3,
    pub object_to_world: Mat4,
    pub camera_type: Option<i32>,
}

#[derive(Clone, Copy, Debug)]
pub struct RegionView3d {
    pub ofs: Vec3,
    pub viewquat: Quat,
    pub dist: f32,
    pub camroll: f32,
    pub persp: i8,
    pub is_persp: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Effect {
    TagTransform(u64),
    Autokey { id: u64, rotate: bool, translate: bool },
    RestoreTransform(u64),
}

#[derive(Clone, Debug)]
pub struct View3dCameraControl {
    pub camera_id: Option<u64>,
    pub root_parent: Option<u64>,
    pub use_parent_root: bool,
    pub view_mat_prev: Mat4,
    pub dist_backup: f32,
    pub ofs_backup: Vec3,
    pub rot_backup: Quat,
    pub persp_backup: i8,
    pub is_ortho_cam: bool,
    pub backed_up_object: Option<u64>,
}

impl View3dCameraControl {
    pub fn controlled_object(&self) -> Option<u64> {
        self.root_parent.or(self.camera_id)
    }
    /// Object being flown, only while actually in camera view.
    pub fn object_get(&self, rv3d: &RegionView3d) -> Option<u64> {
        if rv3d.persp == RV3D_CAMOB { self.controlled_object() } else { None }
    }
}

/// Set view distance, shifting offset so the viewpoint does not jump:
/// eye stays fixed, offset moves along view direction by the delta.
pub fn distance_set(rv3d: &mut RegionView3d, dist: f32) {
    let rot = quat_to_mat3(rv3d.viewquat);
    let delta = rv3d.dist - dist;
    for i in 0..3 { rv3d.ofs[i] -= rot[i][2] * delta; }
    rv3d.dist = dist;
}

/// Acquire control. `objects` resolves parents/camera; camera world
/// location comes from its matrix. Mutates `rv3d` (and an ortho
/// camera's type, temporarily) exactly as upstream does.
pub fn acquire(objects: &mut [ObjectStandin], camera_id: Option<u64>,
               rv3d: &mut RegionView3d) -> View3dCameraControl {
    let cam_idx = camera_id.and_then(|id| objects.iter().position(|o| o.id == id));
    let use_parent_root = cam_idx.map_or(false, |i|
        objects[i].transflag & OB_TRANSFORM_ADJUST_ROOT_PARENT_FOR_VIEW_LOCK != 0);
    let mut ctrl = View3dCameraControl {
        camera_id, root_parent: None, use_parent_root,
        view_mat_prev: mat4_identity(),
        dist_backup: rv3d.dist, ofs_backup: rv3d.ofs,
        rot_backup: rv3d.viewquat, persp_backup: rv3d.persp,
        is_ortho_cam: false, backed_up_object: None,
    };
    if rv3d.persp == RV3D_CAMOB && !rv3d.is_persp {
        if let Some(i) = cam_idx {
            objects[i].camera_type = Some(CAM_PERSP);
            ctrl.is_ortho_cam = true;
        }
    }
    if rv3d.persp == RV3D_CAMOB {
        if use_parent_root {
            if let Some(i) = cam_idx {
                let mut cur = objects[i].parent;
                let mut root = None;
                while let Some(pid) = cur {
                    root = Some(pid);
                    cur = objects.iter().find(|o| o.id == pid).and_then(|o| o.parent);
                }
                ctrl.root_parent = root;
            }
        }
        ctrl.backed_up_object = ctrl.controlled_object();
        if let Some(i) = cam_idx {
            let loc = [objects[i].object_to_world[3][0],
                       objects[i].object_to_world[3][1],
                       objects[i].object_to_world[3][2]];
            rv3d.ofs = [-loc[0], -loc[1], -loc[2]];
        }
        rv3d.dist = 0.0;
    } else {
        if rv3d.persp == RV3D_ORTHO { rv3d.persp = RV3D_PERSP; }
        ctrl.rot_backup = rv3d.viewquat;
        ctrl.ofs_backup = rv3d.ofs;
        distance_set(rv3d, 0.0);
    }
    ctrl.view_mat_prev = view3d_to_m4(rv3d.ofs, rv3d.viewquat, rv3d.dist, rv3d.camroll);
    ctrl
}

/// Apply a matrix to an object honoring protect locks on location
/// channels; if locking changed the result, fold the difference back
/// into the view so view and object stay in sync. Returns view_changed.
pub fn object_apply_mat4_with_protect(
    ob: &mut ObjectStandin, obmat: &Mat4, rv3d: &mut RegionView3d,
    view_mat: &Mat4) -> bool
{
    let protected_loc = ob.loc;
    let use_protect = ob.protectflag != 0;
    ob.object_to_world = *obmat;
    ob.loc = [obmat[3][0], obmat[3][1], obmat[3][2]];
    if !use_protect { return false; }
    // Bits 0..2 lock location X/Y/Z in this stand-in.
    let mut locked = ob.loc;
    for i in 0..3 {
        if ob.protectflag & (1 << i) != 0 { locked[i] = protected_loc[i]; }
    }
    if locked == ob.loc { return false; }
    let mut protect_mat = *obmat;
    protect_mat[3][0] = locked[0]; protect_mat[3][1] = locked[1];
    protect_mat[3][2] = locked[2];
    ob.loc = locked;
    ob.object_to_world = protect_mat;
    if let Some(inv) = mat4_invert(obmat) {
        let diff = mat4_mul(&protect_mat, &inv);
        let view_protect = mat4_mul(&diff, view_mat);
        let (ofs, quat, dist) = view3d_from_m4(&view_protect);
        rv3d.ofs = ofs; rv3d.viewquat = quat; rv3d.dist = dist;
    }
    true
}

/// Push current view into camera/root-parent; returns tagging/autokey
/// effects. Camera scale is preserved across the matrix application.
pub fn update(ctrl: &mut View3dCameraControl, objects: &mut [ObjectStandin],
              rv3d: &mut RegionView3d, use_autokey: bool,
              do_rotate: bool, do_translate: bool) -> Vec<Effect> {
    let mut effects = Vec::new();
    let mut view_mat = view3d_to_m4(rv3d.ofs, rv3d.viewquat, rv3d.dist, rv3d.camroll);
    let key_id;
    if let Some(root) = ctrl.root_parent {
        if let (Some(inv_prev), Some(ri)) =
            (mat4_invert(&ctrl.view_mat_prev),
             objects.iter().position(|o| o.id == root)) {
            let diff = mat4_mul(&view_mat, &inv_prev);
            let parent_mat = mat4_mul(&diff, &objects[ri].object_to_world);
            if object_apply_mat4_with_protect(&mut objects[ri], &parent_mat, rv3d, &view_mat) {
                view_mat = view3d_to_m4(rv3d.ofs, rv3d.viewquat, rv3d.dist, rv3d.camroll);
            }
        }
        // Tag every ancestor of the camera.
        let mut cur = ctrl.camera_id
            .and_then(|id| objects.iter().find(|o| o.id == id))
            .and_then(|o| o.parent);
        while let Some(pid) = cur {
            effects.push(Effect::TagTransform(pid));
            cur = objects.iter().find(|o| o.id == pid).and_then(|o| o.parent);
        }
        ctrl.view_mat_prev = view_mat;
        key_id = root;
    } else {
        let Some(cam) = ctrl.camera_id else { return effects };
        let Some(ci) = objects.iter().position(|o| o.id == cam) else { return effects };
        let scale_back = objects[ci].scale;
        let mut scale_mat = mat4_identity();
        for i in 0..3 { scale_mat[i][i] = scale_back[i]; }
        view_mat = mat4_mul(&view_mat, &scale_mat);
        object_apply_mat4_with_protect(&mut objects[ci], &view_mat, rv3d, &view_mat);
        effects.push(Effect::TagTransform(cam));
        objects[ci].scale = scale_back;
        key_id = cam;
    }
    if use_autokey {
        effects.push(Effect::Autokey { id: key_id, rotate: do_rotate,
                                       translate: do_translate });
    }
    effects
}

/// Release control, optionally restoring the pre-flight view/camera.
pub fn release(ctrl: &View3dCameraControl, objects: &mut [ObjectStandin],
               rv3d: &mut RegionView3d, restore: bool) -> Vec<Effect> {
    let mut effects = Vec::new();
    if restore {
        if ctrl.persp_backup == RV3D_CAMOB {
            if let Some(id) = ctrl.controlled_object() {
                effects.push(Effect::RestoreTransform(id));
                effects.push(Effect::TagTransform(id));
            }
        } else {
            rv3d.viewquat = ctrl.rot_backup;
            rv3d.persp = ctrl.persp_backup;
        }
        rv3d.ofs = ctrl.ofs_backup;
        rv3d.dist = ctrl.dist_backup;
    } else if ctrl.persp_backup == RV3D_CAMOB {
        if let Some(id) = ctrl.controlled_object() {
            effects.push(Effect::TagTransform(id));
        }
        rv3d.ofs = ctrl.ofs_backup;
        rv3d.dist = ctrl.dist_backup;
    } else {
        distance_set(rv3d, ctrl.dist_backup);
    }
    if ctrl.is_ortho_cam {
        if let Some(cam) = ctrl.camera_id {
            if let Some(o) = objects.iter_mut().find(|o| o.id == cam) {
                o.camera_type = Some(CAM_ORTHO);
            }
        }
    }
    effects
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rv3d(persp: i8) -> RegionView3d {
        RegionView3d { ofs: [0.0;3], viewquat: [1.0,0.0,0.0,0.0],
                       dist: 10.0, camroll: 0.0, persp, is_persp: persp != RV3D_ORTHO }
    }
    fn cam() -> ObjectStandin {
        let mut m = mat4_identity(); m[3] = [1.0, 2.0, 3.0, 1.0];
        ObjectStandin { id: 1, parent: None, transflag: 0, protectflag: 0,
            loc: [1.0,2.0,3.0], scale: [1.0;3], object_to_world: m,
            camera_type: Some(CAM_PERSP) }
    }
    #[test]
    fn acquire_non_camera_zeroes_dist_keeps_eye() {
        let mut objs = vec![cam()];
        let mut r = rv3d(RV3D_ORTHO);
        let ctrl = acquire(&mut objs, Some(1), &mut r);
        assert_eq!(r.persp, RV3D_PERSP);
        assert_eq!(r.dist, 0.0);
        assert_eq!(ctrl.dist_backup, 10.0);
        let fx = release(&ctrl, &mut objs, &mut r, true);
        assert!(fx.is_empty());
        assert_eq!(r.persp, RV3D_ORTHO);
        assert_eq!(r.dist, 10.0);
    }
    #[test]
    fn acquire_camera_uses_camera_location() {
        let mut objs = vec![cam()];
        let mut r = rv3d(RV3D_CAMOB);
        let ctrl = acquire(&mut objs, Some(1), &mut r);
        assert_eq!(r.ofs, [-1.0, -2.0, -3.0]);
        assert_eq!(ctrl.object_get(&r), Some(1));
        r.ofs = [-5.0, -2.0, -3.0];
        let fx = update(&mut { ctrl.clone() }, &mut objs, &mut r, true, true, true);
        assert!(fx.contains(&Effect::TagTransform(1)));
        assert!(fx.iter().any(|e| matches!(e, Effect::Autokey { id: 1, .. })));
        assert_eq!(objs[0].loc[0], 5.0);
    }
    #[test]
    fn ortho_camera_temporarily_persp() {
        let mut objs = vec![cam()];
        objs[0].camera_type = Some(CAM_ORTHO);
        let mut r = rv3d(RV3D_CAMOB); r.is_persp = false;
        let ctrl = acquire(&mut objs, Some(1), &mut r);
        assert!(ctrl.is_ortho_cam);
        assert_eq!(objs[0].camera_type, Some(CAM_PERSP));
        release(&ctrl, &mut objs, &mut r, false);
        assert_eq!(objs[0].camera_type, Some(CAM_ORTHO));
    }
    #[test]
    fn mat4_roundtrip() {
        let m = view3d_to_m4([-1.0,-2.0,-3.0], [1.0,0.0,0.0,0.0], 0.0, 0.0);
        let (ofs, q, d) = view3d_from_m4(&m);
        assert_eq!(ofs, [-1.0,-2.0,-3.0]);
        assert!((q[0]-1.0).abs() < 1e-6 && d == 0.0);
        let inv = mat4_invert(&m).unwrap();
        let prod = mat4_mul(&m, &inv);
        assert!((prod[0][0]-1.0).abs() < 1e-5 && (prod[3][3]-1.0).abs() < 1e-5);
    }
}
