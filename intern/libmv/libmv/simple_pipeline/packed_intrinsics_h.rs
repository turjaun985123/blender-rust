//! Rust port of upstream Blender file `intern/libmv/libmv/simple_pipeline/packed_intrinsics.h`.
//! Upstream commit: 7d892b4e. Written, unverified (write-only program).
//! MIT-licensed libmv (Copyright (c) libmv authors); no upstream code copied.
//! PackedIntrinsics declaration; the trivial accessors are given bodies
//! here (upstream defines the K/P accessors inline in the header via a
//! macro; the rest is in packed_intrinsics_cc.rs).

pub const ORIGINAL_PATH: &str = "intern/libmv/libmv/simple_pipeline/packed_intrinsics.h";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written";

/// Offsets of parameters in the packed block (upstream enum order).
pub mod offset {
    pub const FOCAL_LENGTH: usize = 0;
    pub const PRINCIPAL_POINT_X: usize = 1;
    pub const PRINCIPAL_POINT_Y: usize = 2;
    pub const K1: usize = 3;
    pub const K2: usize = 4;
    pub const K3: usize = 5;
    pub const K4: usize = 6;
    pub const P1: usize = 7;
    pub const P2: usize = 8;
    pub const NUM_PARAMETERS: usize = 9;
}
/// Intrinsics packed into one continuous block for minimization, tracking
/// which parameters were explicitly specified (unused distortion
/// coefficients can then be held constant).
#[derive(Clone, Debug)]
pub struct PackedIntrinsics {
    parameters: [f64; offset::NUM_PARAMETERS],
    known_parameters: [bool; offset::NUM_PARAMETERS],
}
impl Default for PackedIntrinsics { fn default() -> Self { Self::new() } }
impl PackedIntrinsics {
    pub fn new() -> Self {
        Self { parameters: [0.0; offset::NUM_PARAMETERS],
               known_parameters: [false; offset::NUM_PARAMETERS] }
    }
    fn set_parameter(&mut self, index: usize, value: f64) {
        self.parameters[index] = value;
        self.known_parameters[index] = true;
    }
    fn get_parameter(&self, index: usize) -> f64 { self.parameters[index] }
    pub fn set_focal_length(&mut self, v: f64) { self.set_parameter(offset::FOCAL_LENGTH, v); }
    pub fn get_focal_length(&self) -> f64 { self.get_parameter(offset::FOCAL_LENGTH) }
    pub fn set_principal_point(&mut self, x: f64, y: f64) {
        self.set_parameter(offset::PRINCIPAL_POINT_X, x);
        self.set_parameter(offset::PRINCIPAL_POINT_Y, y);
    }
    pub fn get_principal_point_x(&self) -> f64 { self.get_parameter(offset::PRINCIPAL_POINT_X) }
    pub fn get_principal_point_y(&self) -> f64 { self.get_parameter(offset::PRINCIPAL_POINT_Y) }
    pub fn set_k1(&mut self, v: f64) { self.set_parameter(offset::K1, v); }
    pub fn get_k1(&self) -> f64 { self.get_parameter(offset::K1) }
    pub fn set_k2(&mut self, v: f64) { self.set_parameter(offset::K2, v); }
    pub fn get_k2(&self) -> f64 { self.get_parameter(offset::K2) }
    pub fn set_k3(&mut self, v: f64) { self.set_parameter(offset::K3, v); }
    pub fn get_k3(&self) -> f64 { self.get_parameter(offset::K3) }
    pub fn set_k4(&mut self, v: f64) { self.set_parameter(offset::K4, v); }
    pub fn get_k4(&self) -> f64 { self.get_parameter(offset::K4) }
    pub fn set_p1(&mut self, v: f64) { self.set_parameter(offset::P1, v); }
    pub fn get_p1(&self) -> f64 { self.get_parameter(offset::P1) }
    pub fn set_p2(&mut self, v: f64) { self.set_parameter(offset::P2, v); }
    pub fn get_p2(&self) -> f64 { self.get_parameter(offset::P2) }
    pub fn parameters_block(&self) -> &[f64; offset::NUM_PARAMETERS] { &self.parameters }
    pub fn parameters_block_mut(&mut self) -> &mut [f64; offset::NUM_PARAMETERS] { &mut self.parameters }
    pub fn is_parameter_defined(&self, offset: usize) -> bool { self.known_parameters[offset] }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defined_flags_track_setters() {
        let mut p = PackedIntrinsics::new();
        assert!(!p.is_parameter_defined(offset::K1));
        p.set_focal_length(1300.0); p.set_principal_point(640.0, 540.0); p.set_k1(-0.2);
        assert!(p.is_parameter_defined(offset::FOCAL_LENGTH));
        assert!(p.is_parameter_defined(offset::PRINCIPAL_POINT_Y));
        assert!(!p.is_parameter_defined(offset::P2));
        assert_eq!(p.parameters_block()[offset::K1], -0.2);
        assert_eq!(p.get_principal_point_x(), 640.0);
    }
}
