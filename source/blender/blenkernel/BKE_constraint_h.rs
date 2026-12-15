//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_constraint.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Object/pose constraints: type registry (`bConstraintTypeInfo`),
//! constraint stack operations, target resolution and influence blending
//! of 4x4 matrices.
//! Omissions: per-type solver bodies (IK, spline-IK, tracking...) and
//! depsgraph evaluation; evaluation here blends a caller-supplied target
//! matrix by influence, which is the common final step.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_constraint.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 398;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Mat4 = [[f32; 4]; 4];
pub const IDENTITY: Mat4 = [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],
                            [0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i16)]
pub enum ConstraintType {
    Null = 0, ChildOf = 1, TrackTo = 2, Kinematic = 3, FollowPath = 4,
    RotLimit = 5, LocLimit = 6, SizeLimit = 7, RotLike = 8, LocLike = 9,
    SizeLike = 10, Action = 12, LockTrack = 13, DistLimit = 14,
    StretchTo = 15, MinMax = 16, ClampTo = 18, Transform = 19,
    Shrinkwrap = 20, DampTrack = 21, SplineIk = 22, TransLike = 23,
    SameVol = 24, Pivot = 25, FollowTrack = 26, CameraSolver = 27,
    ObjectSolver = 28, TransformCache = 29, Armature = 30,
    GeometryAttribute = 31,
}
impl ConstraintType {
    pub fn from_type(value: i16) -> Option<Self> {
        use ConstraintType::*;
        Some(match value {
            0 => Null, 1 => ChildOf, 2 => TrackTo, 3 => Kinematic,
            4 => FollowPath, 5 => RotLimit, 6 => LocLimit, 7 => SizeLimit,
            8 => RotLike, 9 => LocLike, 10 => SizeLike, 12 => Action,
            13 => LockTrack, 14 => DistLimit, 15 => StretchTo, 16 => MinMax,
            18 => ClampTo, 19 => Transform, 20 => Shrinkwrap, 21 => DampTrack,
            22 => SplineIk, 23 => TransLike, 24 => SameVol, 25 => Pivot,
            26 => FollowTrack, 27 => CameraSolver, 28 => ObjectSolver,
            29 => TransformCache, 30 => Armature, 31 => GeometryAttribute,
            _ => return None,
        })
    }
    pub fn needs_target(&self) -> bool {
        !matches!(self, Self::Null | Self::RotLimit | Self::LocLimit
            | Self::SizeLimit | Self::SameVol | Self::TransformCache)
    }
}

pub mod constraint_flags {
    pub const DISABLE: i16 = 1 << 2;
    pub const ACTIVE: i16 = 1 << 4;
    pub const SPACEONCE: i16 = 1 << 6;
    pub const OWNER_LOCAL: i16 = 1 << 7;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConstraintTarget {
    pub target: Option<u64>,
    pub subtarget: String,
    pub matrix: Mat4,
    pub weight: f32,
    pub flag: i32,
}
impl Default for ConstraintTarget {
    fn default() -> Self {
        Self { target: None, subtarget: String::new(), matrix: IDENTITY, weight: 1.0, flag: 0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BConstraint {
    pub name: String,
    pub kind: ConstraintType,
    pub flag: i16,
    pub ownspace: i16,
    pub tarspace: i16,
    pub influence: f32,
    pub targets: Vec<ConstraintTarget>,
    pub panel_expand: bool,
    /// Type-specific payload, kept opaque (DNA struct per type upstream).
    pub data: Vec<u8>,
}
impl BConstraint {
    pub fn new(kind: ConstraintType, name: &str) -> Self {
        Self { name: name.into(), kind, flag: 0, ownspace: 0, tarspace: 0,
               influence: 1.0, targets: Vec::new(), panel_expand: false, data: Vec::new() }
    }
    pub fn is_disabled(&self) -> bool { self.flag & constraint_flags::DISABLE != 0 }
    pub fn has_influence(&self) -> bool { !self.is_disabled() && self.influence > 0.0 }
    pub fn target_uses_bbone(&self) -> bool {
        self.targets.iter().any(|t| !t.subtarget.is_empty())
    }
}

/// Registry entry (`bConstraintTypeInfo`): name + capability callbacks as
/// plain data; solving is dispatched by `kind`.
#[derive(Clone, Copy, Debug)]
pub struct ConstraintTypeInfo {
    pub kind: ConstraintType,
    pub name: &'static str,
    pub struct_name: &'static str,
    pub max_targets: usize,
}
pub fn typeinfo_from_type(kind: ConstraintType) -> ConstraintTypeInfo {
    use ConstraintType::*;
    let (name, struct_name, max_targets) = match kind {
        Null => ("Null", "bNullConstraint", 0),
        ChildOf => ("Child Of", "bChildOfConstraint", 1),
        TrackTo => ("Track To", "bTrackToConstraint", 1),
        Kinematic => ("Inverse Kinematics", "bKinematicConstraint", 1),
        FollowPath => ("Follow Path", "bFollowPathConstraint", 1),
        RotLimit => ("Limit Rotation", "bRotLimitConstraint", 0),
        LocLimit => ("Limit Location", "bLocLimitConstraint", 0),
        SizeLimit => ("Limit Scale", "bSizeLimitConstraint", 0),
        RotLike => ("Copy Rotation", "bRotateLikeConstraint", 1),
        LocLike => ("Copy Location", "bLocateLikeConstraint", 1),
        SizeLike => ("Copy Scale", "bSizeLikeConstraint", 1),
        Action => ("Action", "bActionConstraint", 1),
        LockTrack => ("Locked Track", "bLockTrackConstraint", 1),
        DistLimit => ("Limit Distance", "bDistLimitConstraint", 1),
        StretchTo => ("Stretch To", "bStretchToConstraint", 1),
        MinMax => ("Floor", "bMinMaxConstraint", 1),
        ClampTo => ("Clamp To", "bClampToConstraint", 1),
        Transform => ("Transformation", "bTransformConstraint", 1),
        Shrinkwrap => ("Shrinkwrap", "bShrinkWrapConstraint", 1),
        DampTrack => ("Damped Track", "bDampTrackConstraint", 1),
        SplineIk => ("Spline IK", "bSplineIKConstraint", 1),
        TransLike => ("Copy Transforms", "bTransLikeConstraint", 1),
        SameVol => ("Maintain Volume", "bSameVolumeConstraint", 0),
        Pivot => ("Pivot", "bPivotConstraint", 1),
        FollowTrack => ("Follow Track", "bFollowTrackConstraint", 1),
        CameraSolver => ("Camera Solver", "bCameraSolverConstraint", 0),
        ObjectSolver => ("Object Solver", "bObjectSolverConstraint", 0),
        TransformCache => ("Transform Cache", "bTransformCacheConstraint", 0),
        Armature => ("Armature", "bArmatureConstraint", usize::MAX),
        GeometryAttribute => ("Geometry Attribute", "bGeometryAttributeConstraint", 1),
    };
    ConstraintTypeInfo { kind, name, struct_name, max_targets }
}
pub fn typeinfo_get(con: &BConstraint) -> ConstraintTypeInfo { typeinfo_from_type(con.kind) }

/// Constraint stack on an object or pose channel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConstraintStack { pub constraints: Vec<BConstraint> }
impl ConstraintStack {
    pub fn unique_name(&self, desired: &str) -> String {
        if !self.constraints.iter().any(|c| c.name == desired) { return desired.into(); }
        for i in 1.. { let cand = format!("{desired}.{i:03}");
            if !self.constraints.iter().any(|c| c.name == cand) { return cand; } }
        unreachable!()
    }
    pub fn add(&mut self, kind: ConstraintType) -> &mut BConstraint {
        let name = self.unique_name(typeinfo_from_type(kind).name);
        self.constraints.push(BConstraint::new(kind, &name));
        self.active_set(self.constraints.len() - 1);
        self.constraints.last_mut().unwrap()
    }
    pub fn remove(&mut self, index: usize) -> Option<BConstraint> {
        (index < self.constraints.len()).then(|| self.constraints.remove(index))
    }
    pub fn find_name(&self, name: &str) -> Option<&BConstraint> {
        self.constraints.iter().find(|c| c.name == name)
    }
    pub fn find_from_target(&self, target: u64) -> Option<&BConstraint> {
        self.constraints.iter()
            .find(|c| c.targets.iter().any(|t| t.target == Some(target)))
    }
    pub fn active_get(&self) -> Option<usize> {
        self.constraints.iter().position(|c| c.flag & constraint_flags::ACTIVE != 0)
    }
    pub fn active_set(&mut self, index: usize) {
        for (i, c) in self.constraints.iter_mut().enumerate() {
            if i == index { c.flag |= constraint_flags::ACTIVE; }
            else { c.flag &= !constraint_flags::ACTIVE; }
        }
    }
    pub fn copy(&self) -> Self { self.clone() }
    pub fn free(&mut self) { self.constraints.clear(); }
    /// Visit every referenced target id (`BKE_constraints_id_loop`).
    pub fn id_loop(&self, mut f: impl FnMut(u64)) {
        for c in &self.constraints {
            for t in &c.targets { if let Some(id) = t.target { f(id); } }
        }
    }
    /// Solve: fold each influencing constraint's (first) target matrix
    /// into the owner matrix, weighted by influence.
    pub fn solve(&self, owner: Mat4) -> Mat4 {
        let mut result = owner;
        for con in &self.constraints {
            if !con.has_influence() { continue; }
            if let Some(t) = con.targets.first() {
                result = blend_mat4(result, t.matrix, con.influence.clamp(0.0, 1.0));
            }
        }
        result
    }
}

pub fn blend_mat4(a: Mat4, b: Mat4, t: f32) -> Mat4 {
    let mut out = IDENTITY;
    for i in 0..4 { for j in 0..4 { out[i][j] = a[i][j] + (b[i][j] - a[i][j]) * t; } }
    out
}
pub fn mat4_mul(a: Mat4, b: Mat4) -> Mat4 {
    let mut out = [[0.0; 4]; 4];
    for i in 0..4 { for j in 0..4 {
        out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
    } }
    out
}
/// Convert a matrix between spaces: `to^-1 * mat * from` is the caller's
/// job with inverses; this is the rigid-space sandwich with supplied
/// inverse (`BKE_constraint_mat_convertspace` shape).
pub fn mat_convert_space(mat: Mat4, from_space: Mat4, to_space_inverse: Mat4) -> Mat4 {
    mat4_mul(to_space_inverse, mat4_mul(mat, from_space))
}

/// Limit-location / limit-rotation style clamping used by limit types.
pub fn clamp_vector(v: [f32;3], min: [f32;3], max: [f32;3],
                    use_min: [bool;3], use_max: [bool;3]) -> [f32;3] {
    let mut out = v;
    for i in 0..3 {
        if use_min[i] { out[i] = out[i].max(min[i]); }
        if use_max[i] { out[i] = out[i].min(max[i]); }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stack() {
        let mut s = ConstraintStack::default();
        s.add(ConstraintType::LocLike);
        s.add(ConstraintType::LocLike);
        assert_eq!(s.constraints[1].name, "Copy Location.001");
        assert_eq!(s.active_get(), Some(1));
        s.constraints[0].targets.push(ConstraintTarget {
            target: Some(7), matrix: { let mut m = IDENTITY; m[0][3] = 2.0; m },
            ..ConstraintTarget::default() });
        s.constraints[0].influence = 0.5;
        let solved = s.solve(IDENTITY);
        assert!((solved[0][3] - 1.0).abs() < 1e-6);
        let mut ids = Vec::new();
        s.id_loop(|id| ids.push(id));
        assert_eq!(ids, vec![7]);
        assert_eq!(ConstraintType::from_type(31), Some(ConstraintType::GeometryAttribute));
        assert_eq!(ConstraintType::from_type(11), None);
    }
}
