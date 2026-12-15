//! Segment type declarations (mirror of `intern/IK_QSegment.h`).
//!
//! A segment's local transform is
//! `translate(start) * rest_basis * basis(q) * translate(0, length, 0)`
//! (segments point along +Y). The C++ class hierarchy becomes a `kind`
//! enum plus kind-specific state in one struct; tree links are arena
//! indices (`parent`/`children`/`composite`) instead of raw pointers.
//! Method bodies live in the IK_QSegment.cpp mirror.
//! Upstream commit 7d892b4e.
pub const ORIGINAL_PATH: &str = "intern/iksolver/intern/IK_QSegment.h";
pub const ORIGINAL_LINES: u32 = 354;
pub const STATUS: &str = "written";

pub type Vec3 = [f64; 3];
pub type Mat3 = [[f64; 3]; 3];
pub const IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine3 {
    pub linear: Mat3,
    pub translation: Vec3,
}
impl Affine3 {
    pub const IDENTITY: Self = Self { linear: IDENTITY, translation: [0.0; 3] };
}

/// Joint parameterization kinds (one per upstream subclass).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    /// 3 rotational DoF, swing+twist limits.
    Spherical,
    /// 0 DoF placeholder.
    Null,
    /// 1 rotational DoF about `axis` (0..2).
    Revolute { axis: usize },
    /// 2 DoF: X/Z swing, no twist.
    Swing,
    /// 2 DoF: swing about `axis` (0 or 2) then Y twist.
    Elbow { axis: usize },
    /// 1-3 translational DoF along enabled axes.
    Translate,
}

impl SegmentKind {
    pub fn num_dof(self, translate_axes: [bool; 3]) -> usize {
        match self {
            Self::Spherical => 3,
            Self::Null => 0,
            Self::Revolute { .. } => 1,
            Self::Swing | Self::Elbow { .. } => 2,
            Self::Translate => translate_axes.iter().filter(|a| **a).count(),
        }
    }
    pub fn translational(self) -> bool { matches!(self, Self::Translate) }
}

/// One IK segment: common transform/tree state plus per-kind fields
/// (unused fields stay at defaults for other kinds).
#[derive(Clone, Debug)]
pub struct IkQSegment {
    pub kind: SegmentKind,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    /// Partner segment when rotation+translation present as one joint.
    pub composite: Option<usize>,

    pub start: Vec3,
    pub rest_basis: Mat3,
    pub basis: Mat3,
    pub translation: Vec3,
    pub orig_basis: Mat3,
    pub orig_translation: Vec3,
    pub max_extension: f64,
    pub global_start: Vec3,
    pub global_transform: Affine3,

    pub num_dof: usize,
    pub dof_id: usize,
    pub locked: [bool; 3],
    pub weight: [f64; 3],

    // Spherical / swing state.
    pub new_basis: Mat3,
    pub limit_x: bool,
    pub limit_y: bool,
    pub limit_z: bool,
    /// Swing ellipse limits: [x, z] half-angle-sine bounds.
    pub min: [f64; 2],
    pub max: [f64; 2],
    pub min_y: f64,
    pub max_y: f64,
    pub max_x: f64,
    pub max_z: f64,
    pub offset_x: f64,
    pub offset_z: f64,
    pub locked_ax: f64,
    pub locked_ay: f64,
    pub locked_az: f64,

    // Revolute / elbow state.
    pub angle: f64,
    pub new_angle: f64,
    pub limit: bool,
    pub limit_min: f64,
    pub limit_max: f64,
    pub twist: f64,
    pub new_twist: f64,
    pub cos_twist: f64,
    pub sin_twist: f64,
    pub limit_twist: bool,
    pub min_twist: f64,
    pub max_twist: f64,

    // Translate state.
    pub axis: [usize; 3],
    pub axis_enabled: [bool; 3],
    pub trans_limit: [bool; 3],
    pub new_translation: Vec3,
    pub trans_min: [f64; 3],
    pub trans_max: [f64; 3],
}

impl IkQSegment {
    pub fn new(kind: SegmentKind) -> Self {
        let axis_enabled = [false; 3];
        Self {
            kind,
            parent: None,
            children: Vec::new(),
            composite: None,
            start: [0.0; 3],
            rest_basis: IDENTITY,
            basis: IDENTITY,
            translation: [0.0; 3],
            orig_basis: IDENTITY,
            orig_translation: [0.0; 3],
            max_extension: 0.0,
            global_start: [0.0; 3],
            global_transform: Affine3::IDENTITY,
            num_dof: kind.num_dof(axis_enabled),
            dof_id: 0,
            locked: [false; 3],
            weight: [1.0; 3],
            new_basis: IDENTITY,
            limit_x: false, limit_y: false, limit_z: false,
            min: [0.0; 2], max: [0.0; 2],
            min_y: 0.0, max_y: 0.0, max_x: 0.0, max_z: 0.0,
            offset_x: 0.0, offset_z: 0.0,
            locked_ax: 0.0, locked_ay: 0.0, locked_az: 0.0,
            angle: 0.0, new_angle: 0.0,
            limit: false, limit_min: 0.0, limit_max: 0.0,
            twist: 0.0, new_twist: 0.0, cos_twist: 1.0, sin_twist: 0.0,
            limit_twist: false, min_twist: 0.0, max_twist: 0.0,
            axis: [0, 1, 2],
            axis_enabled,
            trans_limit: [false; 3],
            new_translation: [0.0; 3],
            trans_min: [0.0; 3],
            trans_max: [0.0; 3],
        }
    }
    pub fn spherical() -> Self { Self::new(SegmentKind::Spherical) }
    pub fn null() -> Self { Self::new(SegmentKind::Null) }
    pub fn revolute(axis: usize) -> Self { Self::new(SegmentKind::Revolute { axis }) }
    pub fn swing() -> Self { Self::new(SegmentKind::Swing) }
    pub fn elbow(axis: usize) -> Self { Self::new(SegmentKind::Elbow { axis }) }
    /// Translate segment over the given axes (1..3 of them, in order).
    pub fn translate(axes: &[usize]) -> Self {
        let mut seg = Self::new(SegmentKind::Translate);
        for (i, &a) in axes.iter().enumerate().take(3) {
            seg.axis[i] = a;
            seg.axis_enabled[a] = true;
        }
        seg.num_dof = axes.len().min(3);
        seg
    }

    pub fn number_of_dof(&self) -> usize { self.num_dof }
    pub fn dof_id(&self) -> usize { self.dof_id }
    pub fn max_extension(&self) -> f64 { self.max_extension }
    pub fn global_start(&self) -> Vec3 { self.global_start }
    pub fn global_end(&self) -> Vec3 { self.global_transform.translation }
    pub fn global_transform(&self) -> &Affine3 { &self.global_transform }
    pub fn translational(&self) -> bool { self.kind.translational() }
    pub fn locked(&self, dof: usize) -> bool { self.locked[dof] }
    pub fn unlock(&mut self) { self.locked = [false; 3]; }
    pub fn weight(&self, dof: usize) -> f64 { self.weight[dof] }
    pub fn scale_weight(&mut self, dof: usize, scale: f64) { self.weight[dof] *= scale; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructors() {
        assert_eq!(IkQSegment::spherical().number_of_dof(), 3);
        assert_eq!(IkQSegment::null().number_of_dof(), 0);
        assert_eq!(IkQSegment::revolute(2).number_of_dof(), 1);
        assert_eq!(IkQSegment::swing().number_of_dof(), 2);
        assert_eq!(IkQSegment::elbow(0).number_of_dof(), 2);
        let t = IkQSegment::translate(&[0, 2]);
        assert_eq!(t.number_of_dof(), 2);
        assert!(t.translational());
        assert_eq!(t.axis_enabled, [true, false, true]);
    }
}
