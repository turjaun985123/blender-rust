//! Rust counterpart of upstream `usd_reader_curve.hh`: curve reader
//! declarations over stand-in curve records.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_curve.hh";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written";

use std::collections::HashMap;

/// Curve type values from `DNA_curves_types.h`.
pub const CURVE_TYPE_CATMULL_ROM: i8 = 0;
pub const CURVE_TYPE_POLY: i8 = 1;
pub const CURVE_TYPE_BEZIER: i8 = 2;
pub const CURVE_TYPE_NURBS: i8 = 3;
pub const BEZIER_HANDLE_ALIGN: i8 = 3;
pub const NURBS_KNOT_MODE_NORMAL: i8 = 0;
pub const NURBS_KNOT_MODE_ENDPOINT: i8 = 1;
pub const NURBS_KNOT_MODE_BEZIER: i8 = 2;
pub const NURBS_KNOT_MODE_ENDPOINT_BEZIER: i8 = 3;
pub const NURBS_KNOT_MODE_CUSTOM: i8 = 4;

/// Generic attribute payload on curves geometry.
#[derive(Debug, Clone, PartialEq)]
pub enum CurveAttrValues {
    Floats(Vec<f32>),
    Vec3(Vec<[f32; 3]>),
    Vec4(Vec<[f32; 4]>),
    Ints(Vec<i32>),
    Bools(Vec<bool>),
}

/// Stand-in `CurvesGeometry`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurvesGeometry {
    /// Point offset per curve plus trailing total.
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub curve_types: Vec<i8>,
    pub cyclic: Vec<bool>,
    pub nurbs_order: Vec<i8>,
    pub nurbs_knots_mode: Vec<i8>,
    pub nurbs_weights: Vec<f32>,
    pub custom_knots: Vec<f32>,
    /// Custom-knot offset per curve plus trailing total.
    pub custom_knot_offsets: Vec<i32>,
    pub handle_types_left: Vec<i8>,
    pub handle_types_right: Vec<i8>,
    pub handle_positions_left: Vec<[f32; 3]>,
    pub handle_positions_right: Vec<[f32; 3]>,
    pub radius: Vec<f32>,
    pub attributes: HashMap<String, CurveAttrValues>,
}

impl CurvesGeometry {
    pub fn curves_num(&self) -> usize {
        self.offsets.len().saturating_sub(1)
    }
    pub fn points_num(&self) -> usize {
        self.offsets.last().copied().unwrap_or(0).max(0) as usize
    }
    pub fn is_empty(&self) -> bool {
        self.curves_num() == 0 || self.points_num() == 0
    }
    /// Resize to `points` points in `curves` curves, keeping the offsets
    /// array shape the caller then overwrites.
    pub fn resize(&mut self, points: usize, curves: usize) {
        self.positions = vec![[0.0; 3]; points];
        self.radius = vec![0.0; points];
        self.handle_types_left = vec![0; points];
        self.handle_types_right = vec![0; points];
        self.handle_positions_left = vec![[0.0; 3]; points];
        self.handle_positions_right = vec![[0.0; 3]; points];
        self.nurbs_weights = vec![1.0; points];
        self.curve_types = vec![CURVE_TYPE_POLY; curves];
        self.cyclic = vec![false; curves];
        self.nurbs_order = vec![4; curves];
        self.nurbs_knots_mode = vec![NURBS_KNOT_MODE_NORMAL; curves];
        if self.offsets.len() != curves + 1 {
            self.offsets = vec![0; curves + 1];
        }
    }
}

/// Stand-in primvar on a curves prim.
#[derive(Debug, Clone, PartialEq)]
pub struct CurvePrimvar {
    pub name: String,
    pub type_name: String,
    pub interpolation: String,
    pub values: CurveAttrValues,
    pub might_be_time_varying: bool,
}

/// Common reader state (base class in the header).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurvesReaderBase {
    pub prim_path: String,
    pub name: String,
    pub object_name: Option<String>,
    pub has_cache_modifier: bool,
    pub warnings: Vec<String>,
}

/// Behavior shared by basis-curves and NURBS readers.
pub trait CurvesReader {
    fn base(&self) -> &CurvesReaderBase;
    fn is_animated(&self) -> bool;
    fn read_curve_sample(&mut self, curves: &mut CurvesGeometry, time: f64);
    /// Create the Blender curves object record.
    fn create_object(&mut self) {
        // Implemented per-reader via base mutation in the `_cc` files;
        // the default only records the object name.
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn resize_shapes() {
        let mut geo = CurvesGeometry::default();
        geo.offsets = vec![0, 3, 5];
        geo.resize(5, 2);
        assert_eq!(geo.positions.len(), 5);
        assert_eq!(geo.curve_types.len(), 2);
        assert_eq!(geo.points_num(), 5);
    }
}
