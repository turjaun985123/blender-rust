// Rust counterpart of upstream `usd_reader_curve.cc`: basis-curves
// import (poly, Bezier, B-spline, Catmull-Rom) into curves geometry.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_curve.cc";
pub const ORIGINAL_LINES: u32 = 413;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub const CURVE_TYPE_CATMULL_ROM: i8 = 0;
pub const CURVE_TYPE_POLY: i8 = 1;
pub const CURVE_TYPE_BEZIER: i8 = 2;
pub const CURVE_TYPE_NURBS: i8 = 3;
pub const BEZIER_HANDLE_ALIGN: i8 = 3;
pub const OB_CURVES: i32 = 27;

#[derive(Debug, Clone, PartialEq)]
pub enum CurveAttrValues {
    Floats(Vec<f32>),
    Vec3(Vec<[f32; 3]>),
    Vec4(Vec<[f32; 4]>),
    Ints(Vec<i32>),
    Bools(Vec<bool>),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub curve_types: Vec<i8>,
    pub cyclic: Vec<bool>,
    pub nurbs_order: Vec<i8>,
    pub handle_types_left: Vec<i8>,
    pub handle_types_right: Vec<i8>,
    pub handle_positions_left: Vec<[f32; 3]>,
    pub handle_positions_right: Vec<[f32; 3]>,
    pub radius: Vec<f32>,
    /// Single radius value when widths are constant.
    pub radius_single: Option<f32>,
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
    pub fn resize(&mut self, points: usize, curves: usize) {
        self.positions = vec![[0.0; 3]; points];
        self.radius = vec![0.0; points];
        self.radius_single = None;
        self.handle_types_left = vec![0; points];
        self.handle_types_right = vec![0; points];
        self.handle_positions_left = vec![[0.0; 3]; points];
        self.handle_positions_right = vec![[0.0; 3]; points];
        self.curve_types = vec![CURVE_TYPE_POLY; curves];
        self.cyclic = vec![false; curves];
        self.nurbs_order = vec![4; curves];
        if self.offsets.len() != curves + 1 {
            self.offsets = vec![0; curves + 1];
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct CurvePrimvar {
    pub name: String,
    pub type_name: String,
    pub interpolation: String,
    pub values: CurveAttrValues,
    pub might_be_time_varying: bool,
}

/// Stand-in `UsdGeomBasisCurves` prim.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BasisCurvesPrim {
    pub path: String,
    pub name: String,
    pub valid: bool,
    pub counts: Vec<i32>,
    pub points: Vec<[f32; 3]>,
    pub widths: Vec<f32>,
    pub widths_interpolation: String,
    pub basis: String,
    pub curve_type: String,
    pub wrap: String,
    pub velocities: Vec<[f32; 3]>,
    pub primvars: Vec<CurvePrimvar>,
    pub points_time_varying: bool,
    pub widths_time_varying: bool,
    pub velocities_time_varying: bool,
}

fn bezier_point_count(usd_count: i32, is_cyclic: bool) -> i32 {
    if is_cyclic { usd_count / 3 } else { usd_count / 3 + 1 }
}

fn point_count(usd_count: i32, curve_type: i8, is_cyclic: bool) -> i32 {
    if curve_type == CURVE_TYPE_BEZIER {
        bezier_point_count(usd_count, is_cyclic)
    } else {
        usd_count
    }
}

pub fn calc_curve_offsets(counts: &[i32], curve_type: i8, is_cyclic: bool) -> Vec<i32> {
    let mut offsets = vec![0i32; counts.len() + 1];
    for (i, count) in counts.iter().enumerate() {
        offsets[i + 1] = offsets[i] + point_count(*count, curve_type, is_cyclic);
    }
    offsets
}

fn add_bezier_control_point(
    cp: usize,
    offset: usize,
    positions: &mut [[f32; 3]],
    handles_left: &mut [[f32; 3]],
    handles_right: &mut [[f32; 3]],
    usd_points: &[[f32; 3]],
) {
    if usd_points.is_empty() {
        return;
    }
    let sub = |a: [f32; 3], b: [f32; 3]| [2.0 * a[0] - b[0], 2.0 * a[1] - b[1], 2.0 * a[2] - b[2]];
    if offset == 0 {
        positions[cp] = usd_points[0];
        handles_right[cp] = usd_points.get(1).copied().unwrap_or(usd_points[0]);
        handles_left[cp] = sub(positions[cp], handles_right[cp]);
    } else if offset >= usd_points.len() - 1 {
        positions[cp] = *usd_points.last().unwrap();
        handles_left[cp] = usd_points[usd_points.len() - 2];
        handles_right[cp] = sub(positions[cp], handles_left[cp]);
    } else {
        positions[cp] = usd_points[offset];
        handles_left[cp] = usd_points[offset - 1];
        handles_right[cp] = usd_points[offset + 1];
    }
}

pub fn get_curve_type(type_token: &str, basis: &str) -> i8 {
    if type_token == "cubic" {
        match basis {
            "bezier" => return CURVE_TYPE_BEZIER,
            "bspline" => return CURVE_TYPE_NURBS,
            "catmullRom" => return CURVE_TYPE_CATMULL_ROM,
            _ => {}
        }
    }
    CURVE_TYPE_POLY
}

/// USD interpolation -> curves domain name (`Point` or `Curve`).
pub fn convert_usd_interp_to_blender(interp: &str) -> Option<&'static str> {
    match interp {
        "vertex" | "varying" => Some("Point"),
        "constant" | "uniform" => Some("Curve"),
        _ => None,
    }
}

fn type_is_supported(type_name: &str) -> bool {
    matches!(
        type_name,
        "float[]" | "double[]" | "half[]" | "float2[]" | "float3[]" | "float4[]"
            | "color3f[]" | "color4f[]" | "int[]" | "bool[]"
    )
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdBasisCurvesReader {
    pub prim: BasisCurvesPrim,
    pub object_type: Option<i32>,
    pub has_cache_modifier: bool,
    pub warnings: Vec<String>,
}

impl UsdBasisCurvesReader {
    pub fn new(prim: BasisCurvesPrim) -> Self {
        Self { prim, object_type: None, has_cache_modifier: false, warnings: Vec::new() }
    }

    pub fn valid(&self) -> bool {
        self.prim.valid
    }

    pub fn create_object(&mut self) {
        self.object_type = Some(OB_CURVES);
    }

    pub fn is_animated(&self) -> bool {
        self.prim.points_time_varying
            || self.prim.widths_time_varying
            || self.prim.velocities_time_varying
            || self.prim.primvars.iter().any(|pv| pv.might_be_time_varying)
    }

    fn read_velocities(&self, curves: &mut CurvesGeometry) {
        if !self.prim.velocities.is_empty() {
            curves.attributes.insert(
                "velocity".into(),
                CurveAttrValues::Vec3(self.prim.velocities.clone()),
            );
        }
    }

    fn read_custom_data(&mut self, curves: &mut CurvesGeometry) {
        for pv in self.prim.primvars.clone() {
            if convert_usd_interp_to_blender(&pv.interpolation).is_none()
                || !type_is_supported(&pv.type_name)
            {
                self.warnings.push(format!(
                    "Primvar '{}' (interpolation {}, type {}) cannot be converted to Blender",
                    pv.name, pv.interpolation, pv.type_name
                ));
                continue;
            }
            curves.attributes.insert(pv.name.clone(), pv.values.clone());
        }
    }

    pub fn read_curve_sample(&mut self, curves: &mut CurvesGeometry, _time: f64) {
        let prim = self.prim.clone();
        let curve_type = get_curve_type(&prim.curve_type, &prim.basis);
        let is_cyclic = prim.wrap == "periodic";
        let curves_num = prim.counts.len();
        let new_offsets = calc_curve_offsets(&prim.counts, curve_type, is_cyclic);

        let min_points = if curve_type == CURVE_TYPE_BEZIER { 3 } else { 1 };
        let all_valid = prim.counts.iter().all(|c| *c >= min_points);
        if all_valid && curves.offsets != new_offsets {
            curves.resize(*new_offsets.last().unwrap_or(&0) as usize, curves_num);
        }
        // Assign offsets before the emptiness check: resize() zero-fills
        // offsets, so checking first would always bail on fresh geometry.
        curves.offsets = new_offsets;
        if curves.is_empty() {
            return;
        }
        curves.curve_types = vec![curve_type; curves_num];
        if is_cyclic {
            curves.cyclic = vec![true; curves_num];
        }
        if curve_type == CURVE_TYPE_NURBS {
            let order: i8 = if prim.curve_type == "cubic" { 4 } else { 2 };
            curves.nurbs_order = vec![order; curves_num];
        }

        if prim.points.is_empty() {
            for position in curves.positions.iter_mut() {
                *position = [0.0; 3];
            }
            return;
        }

        let is_bezier = prim.curve_type == "cubic" && prim.basis == "bezier";
        if is_bezier {
            curves.handle_types_left = vec![BEZIER_HANDLE_ALIGN; curves.positions.len()];
            curves.handle_types_right = vec![BEZIER_HANDLE_ALIGN; curves.positions.len()];
            let mut usd_offset = 0usize;
            let mut point_offset = 0usize;
            for i in 0..curves_num {
                let usd_count = prim.counts[i].max(0) as usize;
                let count = bezier_point_count(prim.counts[i], is_cyclic).max(0) as usize;
                let usd_slice =
                    &prim.points[usd_offset.min(prim.points.len())..(usd_offset + usd_count).min(prim.points.len())];
                for cp in 0..count {
                    // Split borrows per-curve.
                    let (positions, rest) = curves.positions.split_at_mut(point_offset + count);
                    let (left, _) = curves.handle_positions_left.split_at_mut(point_offset + count);
                    let (right, _) =
                        curves.handle_positions_right.split_at_mut(point_offset + count);
                    let _ = rest;
                    add_bezier_control_point(
                        point_offset + cp,
                        cp * 3,
                        positions,
                        left,
                        right,
                        usd_slice,
                    );
                }
                point_offset += count;
                usd_offset += usd_count;
            }
        } else {
            if curves.positions.len() != prim.points.len() {
                for position in curves.positions.iter_mut() {
                    *position = [0.0; 3];
                }
            }
            let copy = curves.positions.len().min(prim.points.len());
            curves.positions[..copy].copy_from_slice(&prim.points[..copy]);
        }

        self.read_widths(curves, &prim, is_cyclic, is_bezier);
        self.read_velocities(curves);
        self.read_custom_data(curves);
    }

    fn read_widths(
        &self,
        curves: &mut CurvesGeometry,
        prim: &BasisCurvesPrim,
        is_cyclic: bool,
        is_bezier: bool,
    ) {
        let widths = &prim.widths;
        if widths.is_empty() {
            return;
        }
        if prim.widths_interpolation == "constant" || widths.len() == 1 {
            curves.radius_single = Some(widths[0] / 2.0);
            return;
        }
        let is_bspline_varying =
            prim.curve_type == "cubic" && prim.basis == "bspline" && prim.widths_interpolation == "varying";
        let is_catmull_varying = prim.curve_type == "cubic"
            && prim.basis == "catmullRom"
            && prim.widths_interpolation == "varying";

        if is_bezier && prim.widths_interpolation == "vertex" {
            // Assign as if varying: one width per control point.
            let mut usd_offset = 0usize;
            let mut point_offset = 0usize;
            for i in 0..prim.counts.len() {
                let usd_count = prim.counts[i].max(0) as usize;
                let count = bezier_point_count(prim.counts[i], is_cyclic).max(0) as usize;
                for cp in 0..count {
                    let index = (usd_offset + cp * 3).min(widths.len() - 1);
                    if point_offset + cp < curves.radius.len() {
                        curves.radius[point_offset + cp] = widths[index] / 2.0;
                    }
                }
                point_offset += count;
                usd_offset += usd_count;
            }
        } else if !is_cyclic && (is_bspline_varying || is_catmull_varying) {
            // Duplicate first/last radius: varying widths omit endpoints.
            let mut radii_offset = 0usize;
            let mut width_offset = 0usize;
            for count in &prim.counts {
                let radii_count = (*count).max(0) as usize;
                let width_count = (count - 2).max(2) as usize;
                if width_offset + width_count > widths.len()
                    || radii_offset + radii_count > curves.radius.len()
                {
                    break;
                }
                let usd_widths = &widths[width_offset..width_offset + width_count];
                curves.radius[radii_offset] = usd_widths[0] / 2.0;
                curves.radius[radii_offset + radii_count - 1] =
                    usd_widths[width_count - 1] / 2.0;
                for (i, width) in usd_widths.iter().enumerate() {
                    curves.radius[radii_offset + i + 1] = width / 2.0;
                }
                radii_offset += radii_count;
                width_offset += width_count;
            }
        } else {
            for i in 0..curves.radius.len().min(widths.len()) {
                curves.radius[i] = widths[i] / 2.0;
            }
        }
    }

    /// Cache-modifier entry: re-read the sample into existing geometry.
    pub fn read_geometry(&mut self, curves: Option<&mut CurvesGeometry>, time: f64) {
        if let Some(curves) = curves {
            self.read_curve_sample(curves, time);
        }
    }

    pub fn read_object_data(&mut self, curves: &mut CurvesGeometry, time: f64) {
        self.read_curve_sample(curves, time);
        if self.is_animated() {
            self.has_cache_modifier = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prim() -> BasisCurvesPrim {
        BasisCurvesPrim { name: "Curves".into(), valid: true, ..Default::default() }
    }

    #[test]
    fn curve_type_mapping() {
        assert_eq!(get_curve_type("cubic", "bezier"), CURVE_TYPE_BEZIER);
        assert_eq!(get_curve_type("cubic", "bspline"), CURVE_TYPE_NURBS);
        assert_eq!(get_curve_type("cubic", "catmullRom"), CURVE_TYPE_CATMULL_ROM);
        assert_eq!(get_curve_type("linear", "bezier"), CURVE_TYPE_POLY);
    }

    #[test]
    fn bezier_handles_and_offsets() {
        let mut p = prim();
        p.curve_type = "cubic".into();
        p.basis = "bezier".into();
        p.wrap = "nonperiodic".into();
        p.counts = vec![7];
        p.points = (0..7).map(|i| [i as f32, 0.0, 0.0]).collect();
        let mut reader = UsdBasisCurvesReader::new(p);
        let mut curves = CurvesGeometry::default();
        reader.read_curve_sample(&mut curves, 0.0);
        assert_eq!(curves.offsets, vec![0, 3]);
        assert_eq!(curves.positions[0], [0.0, 0.0, 0.0]);
        assert_eq!(curves.positions[1], [3.0, 0.0, 0.0]);
        assert_eq!(curves.positions[2], [6.0, 0.0, 0.0]);
        // End handles are mirrored.
        assert_eq!(curves.handle_positions_left[0], [-1.0, 0.0, 0.0]);
        assert_eq!(curves.handle_positions_right[2], [7.0, 0.0, 0.0]);
        assert_eq!(curves.handle_types_left[1], BEZIER_HANDLE_ALIGN);
    }

    #[test]
    fn bspline_varying_widths_duplicate_ends() {
        let mut p = prim();
        p.curve_type = "cubic".into();
        p.basis = "bspline".into();
        p.wrap = "nonperiodic".into();
        p.counts = vec![5];
        p.points = vec![[0.0; 3]; 5];
        p.widths = vec![2.0, 4.0, 6.0];
        p.widths_interpolation = "varying".into();
        let mut reader = UsdBasisCurvesReader::new(p);
        let mut curves = CurvesGeometry::default();
        reader.read_curve_sample(&mut curves, 0.0);
        assert_eq!(curves.curve_types, vec![CURVE_TYPE_NURBS]);
        assert_eq!(curves.nurbs_order, vec![4]);
        assert_eq!(curves.radius, vec![1.0, 1.0, 2.0, 3.0, 3.0]);
    }

    #[test]
    fn constant_width_and_cyclic() {
        let mut p = prim();
        p.curve_type = "linear".into();
        p.wrap = "periodic".into();
        p.counts = vec![4];
        p.points = vec![[0.0; 3]; 4];
        p.widths = vec![0.4];
        p.widths_interpolation = "constant".into();
        let mut reader = UsdBasisCurvesReader::new(p);
        let mut curves = CurvesGeometry::default();
        reader.read_object_data(&mut curves, 0.0);
        assert_eq!(curves.cyclic, vec![true]);
        assert_eq!(curves.radius_single, Some(0.2));
    }
}
