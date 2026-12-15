//! Rust port of `extern/bullet2/src/BulletDynamics/ConstraintSolver/btPoint2PointConstraint.h` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Original C/C++ is not
//! copied verbatim; independent safe-Rust reimplementation (see STATUS).
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletDynamics/ConstraintSolver/btPoint2PointConstraint.h";
pub const ORIGINAL_LINES: u32 = 173;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3(pub [f32; 3]);
impl Vec3 {
    pub const ZERO: Self = Self([0.0; 3]);
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self([x, y, z]) }
    pub fn dot(self, o: Self) -> f32 { self.0[0]*o.0[0]+self.0[1]*o.0[1]+self.0[2]*o.0[2] }
    pub fn scale(self, s: f32) -> Self { Self([self.0[0]*s, self.0[1]*s, self.0[2]*s]) }
}
impl std::ops::Add for Vec3 { type Output = Self;
    fn add(self, o: Self) -> Self { Self([self.0[0]+o.0[0],self.0[1]+o.0[1],self.0[2]+o.0[2]]) } }
impl std::ops::Sub for Vec3 { type Output = Self;
    fn sub(self, o: Self) -> Self { Self([self.0[0]-o.0[0],self.0[1]-o.0[1],self.0[2]-o.0[2]]) } }

/// btConstraintSetting (used by the obsolete solver path).
#[derive(Clone, Copy, Debug)]
pub struct BtConstraintSetting {
    pub tau: f32,
    pub damping: f32,
    pub impulse_clamp: f32,
}
impl Default for BtConstraintSetting {
    fn default() -> Self { Self { tau: 0.3, damping: 1.0, impulse_clamp: 0.0 } } }

/// btPoint2PointFlags.
pub mod flags {
    pub const BT_P2P_FLAGS_ERP: i32 = 1;
    pub const BT_P2P_FLAGS_CFM: i32 = 2;
}

/// btConstraintParams values relevant to setParam/getParam.
pub mod params {
    pub const BT_CONSTRAINT_ERP: i32 = 1;
    pub const BT_CONSTRAINT_STOP_ERP: i32 = 2;
    pub const BT_CONSTRAINT_CFM: i32 = 3;
    pub const BT_CONSTRAINT_STOP_CFM: i32 = 4;
}

/// Ball-socket constraint between two bodies (btPoint2PointConstraint).
/// Body references are ids.
#[derive(Clone, Copy, Debug)]
pub struct BtPoint2PointConstraint {
    pub body_a: i32,
    pub body_b: i32,
    pub pivot_in_a: Vec3,
    pub pivot_in_b: Vec3,
    pub setting: BtConstraintSetting,
    pub flags: i32,
    pub erp: f32,
    pub cfm: f32,
    pub use_solve_constraint_obsolete: bool,
    pub is_enabled: bool,
    pub applied_impulse: f32,
    pub breaking_impulse_threshold: f32,
}
impl BtPoint2PointConstraint {
    pub fn new(body_a: i32, body_b: i32, pivot_in_a: Vec3, pivot_in_b: Vec3) -> Self {
        Self { body_a, body_b, pivot_in_a, pivot_in_b,
            setting: BtConstraintSetting::default(),
            flags: 0, erp: 0.2, cfm: 0.0,
            use_solve_constraint_obsolete: false,
            is_enabled: true, applied_impulse: 0.0,
            breaking_impulse_threshold: f32::MAX }
    }
    pub fn set_pivot_a(&mut self, pivot: Vec3) { self.pivot_in_a = pivot; }
    pub fn set_pivot_b(&mut self, pivot: Vec3) { self.pivot_in_b = pivot; }
    pub fn pivot_a(&self) -> Vec3 { self.pivot_in_a }
    pub fn pivot_b(&self) -> Vec3 { self.pivot_in_b }
    pub fn flags(&self) -> i32 { self.flags }

    pub fn set_param(&mut self, num: i32, value: f32, _axis: i32) {
        match num {
            params::BT_CONSTRAINT_ERP => {
                self.erp = value; self.flags |= flags::BT_P2P_FLAGS_ERP; }
            params::BT_CONSTRAINT_CFM => {
                self.cfm = value; self.flags |= flags::BT_P2P_FLAGS_CFM; }
            _ => {}
        }
    }
    pub fn get_param(&self, num: i32, _axis: i32) -> f32 {
        match num {
            params::BT_CONSTRAINT_ERP => self.erp,
            params::BT_CONSTRAINT_CFM => self.cfm,
            _ => 0.0,
        }
    }
    /// getInfo1: always 3 rows, none unbounded.
    pub fn info1(&self) -> (i32, i32) { (3, 0) }
    pub fn calculate_serialize_buffer_size(&self) -> usize {
        std::mem::size_of::<BtPoint2PointConstraintFloatData>() }
    pub fn serialize(&self) -> BtPoint2PointConstraintFloatData {
        BtPoint2PointConstraintFloatData {
            constraint_type: 3, // POINT2POINT_CONSTRAINT_TYPE
            pivot_in_a: self.pivot_in_a.0, pivot_in_b: self.pivot_in_b.0 }
    }
    pub fn serialize_double(&self) -> BtPoint2PointConstraintDoubleData {
        BtPoint2PointConstraintDoubleData {
            constraint_type: 3,
            pivot_in_a: self.pivot_in_a.0.map(|v| v as f64),
            pivot_in_b: self.pivot_in_b.0.map(|v| v as f64) }
    }
}

/// btPoint2PointConstraintFloatData (typed-constraint header flattened).
#[derive(Clone, Copy, Debug, Default)]
pub struct BtPoint2PointConstraintFloatData {
    pub constraint_type: i32,
    pub pivot_in_a: [f32;3],
    pub pivot_in_b: [f32;3],
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BtPoint2PointConstraintDoubleData {
    pub constraint_type: i32,
    pub pivot_in_a: [f64;3],
    pub pivot_in_b: [f64;3],
}
/// DoubleData2 differs only in the typed-constraint header being double;
/// pivots identical to DoubleData.
pub type BtPoint2PointConstraintDoubleData2 = BtPoint2PointConstraintDoubleData;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn param_flags_track_overrides() {
        let mut c = BtPoint2PointConstraint::new(0, 1, Vec3::ZERO, Vec3::ZERO);
        assert_eq!(c.flags(), 0);
        c.set_param(params::BT_CONSTRAINT_ERP, 0.5, -1);
        c.set_param(params::BT_CONSTRAINT_CFM, 0.01, -1);
        assert_eq!(c.flags(), flags::BT_P2P_FLAGS_ERP | flags::BT_P2P_FLAGS_CFM);
        assert_eq!(c.get_param(params::BT_CONSTRAINT_ERP, -1), 0.5);
        assert_eq!(c.info1(), (3, 0));
    }
    #[test]
    fn serialize_pivots() {
        let c = BtPoint2PointConstraint::new(0, 1,
            Vec3::new(1.0,2.0,3.0), Vec3::new(-1.0,0.0,0.5));
        let d = c.serialize();
        assert_eq!(d.pivot_in_a, [1.0,2.0,3.0]);
        assert_eq!(c.serialize_double().pivot_in_b, [-1.0,0.0,0.5]);
    }
}
