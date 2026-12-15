// Rust counterpart of upstream `usd_reader_nurbs.cc`: NURBS curves
// import, including cyclic de-duplication and knot-mode classification.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_nurbs.cc";
pub const ORIGINAL_LINES: u32 = 476;
pub const STATUS: &str = "written";

use std::collections::HashMap;

pub const CURVE_TYPE_NURBS: i8 = 3;
pub const NURBS_KNOT_MODE_NORMAL: i8 = 0;
pub const NURBS_KNOT_MODE_ENDPOINT: i8 = 1;
pub const NURBS_KNOT_MODE_BEZIER: i8 = 2;
pub const NURBS_KNOT_MODE_ENDPOINT_BEZIER: i8 = 3;
pub const NURBS_KNOT_MODE_CUSTOM: i8 = 4;

#[derive(Debug, Clone, PartialEq)]
pub enum CurveAttrValues {
    Vec3(Vec<[f32; 3]>),
    Floats(Vec<f32>),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<i32>,
    pub positions: Vec<[f32; 3]>,
    pub curve_types: Vec<i8>,
    pub cyclic: Vec<bool>,
    pub nurbs_order: Vec<i8>,
    pub nurbs_knots_mode: Vec<i8>,
    pub nurbs_weights: Vec<f32>,
    pub custom_knots: Vec<f32>,
    pub custom_knot_offsets: Vec<i32>,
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
    pub fn resize(&mut self, points: usize, curves: usize) {
        self.positions = vec![[0.0; 3]; points];
        self.radius = vec![0.0; points];
        self.nurbs_weights = vec![1.0; points];
        self.curve_types = vec![CURVE_TYPE_NURBS; curves];
        self.cyclic = vec![false; curves];
        self.nurbs_order = vec![4; curves];
        self.nurbs_knots_mode = vec![NURBS_KNOT_MODE_NORMAL; curves];
        if self.offsets.len() != curves + 1 {
            self.offsets = vec![0; curves + 1];
        }
    }
    /// Size the custom-knot storage: points + order knots per curve.
    pub fn nurbs_custom_knots_update_size(&mut self) {
        self.custom_knot_offsets = vec![0; self.curves_num() + 1];
        for i in 0..self.curves_num() {
            let points = (self.offsets[i + 1] - self.offsets[i]).max(0);
            let knots = points + self.nurbs_order[i] as i32;
            self.custom_knot_offsets[i + 1] = self.custom_knot_offsets[i] + knots;
        }
        let total = *self.custom_knot_offsets.last().unwrap_or(&0) as usize;
        self.custom_knots = vec![0.0; total];
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct NurbsPrimData {
    pub points: Vec<[f32; 3]>,
    pub counts: Vec<i32>,
    pub orders: Vec<i32>,
    pub knots: Vec<f64>,
    pub point_weights: Vec<f64>,
    pub widths: Vec<f32>,
    pub widths_interpolation: String,
    pub velocities: Vec<[f32; 3]>,
}

/// Validated USD curve data (load step of the upstream reader).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UsdCurveData {
    pub data: NurbsPrimData,
}

impl UsdCurveData {
    /// Validate counts/orders/weights/velocities. Returns false (with a
    /// warning) on fatal mismatch; bad weights/velocities are dropped.
    pub fn load(
        mut data: NurbsPrimData,
        prim_path: &str,
        warnings: &mut Vec<String>,
    ) -> Option<Self> {
        if data.counts.len() != data.orders.len() {
            warnings.push(format!(
                "Curve vertex and order size mismatch for NURBS prim {prim_path}"
            ));
            return None;
        }
        if data.counts.iter().any(|v| *v < 0) || data.orders.iter().any(|v| *v < 0) {
            warnings.push(format!(
                "Invalid curve vertex count or order value detected for NURBS prim {prim_path}"
            ));
            return None;
        }
        if !data.point_weights.is_empty() && data.points.len() != data.point_weights.len() {
            warnings.push(format!("Invalid curve weights count for NURBS prim {prim_path}"));
            data.point_weights.clear();
        }
        if !data.velocities.is_empty() && data.points.len() != data.velocities.len() {
            warnings.push(format!("Invalid curve velocity count for NURBS prim {prim_path}"));
            data.velocities.clear();
        }
        Some(Self { data })
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CurveData {
    pub blender_offsets: Vec<i32>,
    pub usd_offsets: Vec<i32>,
    pub usd_knot_offsets: Vec<i32>,
    pub is_cyclic: Vec<bool>,
}

/// Multiplicity of each distinct knot value, in order.
pub fn calculate_multiplicity_sequence(knots: &[f32]) -> Vec<i32> {
    let mut result: Vec<i32> = Vec::new();
    let mut previous: Option<f32> = None;
    for knot in knots {
        if previous == Some(*knot) {
            *result.last_mut().unwrap() += 1;
        } else {
            result.push(1);
            previous = Some(*knot);
        }
    }
    result
}

/// Classify a USD knot vector into a Blender knot mode.
pub fn determine_knots_mode(usd_knots: &[f64], order: i32, is_cyclic: bool) -> i8 {
    let knots: Vec<f32> = usd_knots.iter().map(|k| *k as f32).collect();
    let multiplicity = calculate_multiplicity_sequence(&knots);
    if multiplicity.len() < 2 {
        return NURBS_KNOT_MODE_NORMAL;
    }
    let head = multiplicity[0];
    let tail = *multiplicity.last().unwrap();
    let inner = &multiplicity[1..multiplicity.len() - 1];
    let degree = order - 1;
    let is_endpoint = if is_cyclic { tail >= degree } else { head == order && tail >= order };

    if degree > 1 && inner.iter().all(|v| *v == degree) {
        return if is_endpoint {
            NURBS_KNOT_MODE_ENDPOINT_BEZIER
        } else {
            NURBS_KNOT_MODE_BEZIER
        };
    }
    if is_endpoint {
        return NURBS_KNOT_MODE_ENDPOINT;
    }
    // Equally spaced inner knots match the normal (uniform) mode.
    let inner_values = &knots[head as usize..knots.len() - tail as usize];
    if inner_values.len() > 2 {
        let delta = inner_values[1] - inner_values[0];
        if delta < 0.0 {
            return NURBS_KNOT_MODE_NORMAL;
        }
        for i in 2..inner.len() {
            if inner_values[i] - inner_values[i - 1] != delta {
                return NURBS_KNOT_MODE_CUSTOM;
            }
        }
    }
    NURBS_KNOT_MODE_NORMAL
}

pub fn calc_curve_offsets(
    points: &[[f32; 3]],
    counts: &[i32],
    orders: &[i32],
    knots: &[f64],
) -> CurveData {
    let mut data = CurveData {
        blender_offsets: vec![0; counts.len() + 1],
        usd_offsets: vec![0; counts.len() + 1],
        usd_knot_offsets: vec![0; counts.len() + 1],
        is_cyclic: vec![false; counts.len()],
    };
    let mut point_start = 0usize;
    let mut knot_start = 0usize;
    for i in 0..counts.len() {
        let points_num = counts[i].max(0) as usize;
        let knots_num = (counts[i] + orders[i]).max(0) as usize;
        let degree = (orders[i] - 1).max(0) as usize;
        let current_points =
            &points[point_start.min(points.len())..(point_start + points_num).min(points.len())];
        let available_knots = knots.len().saturating_sub(knot_start);
        data.is_cyclic[i] = if knots_num < 4 || knots_num > available_knots {
            false
        } else {
            degree > 0
                && current_points.len() >= degree * 2
                && current_points[..degree] == current_points[current_points.len() - degree..]
        };
        let mut blender_count = counts[i];
        if data.is_cyclic[i] {
            blender_count -= degree as i32;
        }
        data.blender_offsets[i + 1] = data.blender_offsets[i] + blender_count;
        data.usd_offsets[i + 1] = data.usd_offsets[i] + counts[i];
        data.usd_knot_offsets[i + 1] =
            data.usd_knot_offsets[i] + counts[i] + orders[i];
        point_start += points_num;
        knot_start += knots_num;
    }
    data
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NurbsAnimatedFlags {
    pub points: bool,
    pub widths: bool,
    pub point_weights: bool,
    pub any_primvar: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UsdNurbsReader {
    pub prim_path: String,
    pub name: String,
    pub prim_valid: bool,
    pub data: NurbsPrimData,
    pub animated: NurbsAnimatedFlags,
    pub warnings: Vec<String>,
    /// Custom primvars, read only when no curve is cyclic.
    pub custom_primvars: Vec<(String, CurveAttrValues)>,
}

impl UsdNurbsReader {
    pub fn new(prim_path: &str, name: &str) -> Self {
        Self {
            prim_path: prim_path.into(),
            name: name.into(),
            prim_valid: true,
            data: NurbsPrimData::default(),
            animated: NurbsAnimatedFlags::default(),
            warnings: Vec::new(),
            custom_primvars: Vec::new(),
        }
    }

    pub fn valid(&self) -> bool {
        self.prim_valid
    }

    pub fn is_animated(&self) -> bool {
        self.animated.points
            || self.animated.widths
            || self.animated.point_weights
            || self.animated.any_primvar
    }

    pub fn read_curve_sample(&mut self, curves: &mut CurvesGeometry, _time: f64) {
        let Some(usd) =
            UsdCurveData::load(self.data.clone(), &self.prim_path, &mut self.warnings)
        else {
            return;
        };
        let data = &usd.data;
        let offsets = calc_curve_offsets(&data.points, &data.counts, &data.orders, &data.knots);

        let all_valid = data.counts.iter().all(|c| *c >= 2);
        if all_valid && curves.offsets != offsets.blender_offsets {
            curves.resize(
                *offsets.blender_offsets.last().unwrap_or(&0) as usize,
                data.counts.len(),
            );
        }
        // Assign offsets before the emptiness check: resize() zero-fills
        // offsets, so checking first would always bail on fresh geometry.
        curves.offsets = offsets.blender_offsets.clone();
        if curves.is_empty() {
            return;
        }
        curves.curve_types = vec![CURVE_TYPE_NURBS; data.counts.len()];

        if data.points.is_empty() {
            for position in curves.positions.iter_mut() {
                *position = [0.0; 3];
            }
            return;
        }

        // Positions, dropping duplicated cyclic tail points.
        for i in 0..data.counts.len() {
            let blender_range =
                offsets.blender_offsets[i] as usize..offsets.blender_offsets[i + 1] as usize;
            let usd_start = offsets.usd_offsets[i] as usize;
            let copy = blender_range
                .len()
                .min(data.points.len().saturating_sub(usd_start));
            curves.positions[blender_range.start..blender_range.start + copy]
                .copy_from_slice(&data.points[usd_start..usd_start + copy]);
            for slot in curves.positions[blender_range.start + copy..blender_range.end].iter_mut()
            {
                *slot = [0.0; 3];
            }
        }

        curves.cyclic = offsets.is_cyclic.clone();
        for i in 0..data.counts.len() {
            curves.nurbs_order[i] = if data.orders[i] >= 2 { data.orders[i] as i8 } else { 2 };
            let knot_range =
                offsets.usd_knot_offsets[i] as usize..offsets.usd_knot_offsets[i + 1] as usize;
            let knot_slice = if knot_range.end <= data.knots.len() {
                &data.knots[knot_range]
            } else {
                &[]
            };
            curves.nurbs_knots_mode[i] =
                determine_knots_mode(knot_slice, data.orders[i], offsets.is_cyclic[i]);
        }

        if !data.point_weights.is_empty() {
            for i in 0..data.counts.len() {
                let blender_range =
                    offsets.blender_offsets[i] as usize..offsets.blender_offsets[i + 1] as usize;
                let usd_start = offsets.usd_offsets[i] as usize;
                for (j, point) in blender_range.enumerate() {
                    if usd_start + j < data.point_weights.len() {
                        curves.nurbs_weights[point] = data.point_weights[usd_start + j] as f32;
                    }
                }
            }
        }

        if !data.velocities.is_empty() {
            let mut velocity = vec![[0.0f32; 3]; curves.positions.len()];
            for i in 0..data.counts.len() {
                let blender_range =
                    offsets.blender_offsets[i] as usize..offsets.blender_offsets[i + 1] as usize;
                let usd_start = offsets.usd_offsets[i] as usize;
                let copy = blender_range
                    .len()
                    .min(data.velocities.len().saturating_sub(usd_start));
                velocity[blender_range.start..blender_range.start + copy]
                    .copy_from_slice(&data.velocities[usd_start..usd_start + copy]);
            }
            curves.attributes.insert("velocity".into(), CurveAttrValues::Vec3(velocity));
        }

        // Custom knots, sized on first use.
        let mut custom_sized = false;
        for i in 0..data.counts.len() {
            if curves.nurbs_knots_mode[i] != NURBS_KNOT_MODE_CUSTOM {
                continue;
            }
            if !custom_sized {
                curves.nurbs_custom_knots_update_size();
                custom_sized = true;
            }
            let blender_range = curves.custom_knot_offsets[i] as usize
                ..curves.custom_knot_offsets[i + 1] as usize;
            let usd_start = offsets.usd_knot_offsets[i] as usize;
            for (j, slot) in blender_range.enumerate() {
                if usd_start + j < data.knots.len() {
                    let value = data.knots[usd_start + j];
                    curves.custom_knots[slot] = if value > 0.0 { value as f32 } else { 0.0 };
                }
            }
        }

        self.read_widths(curves, data, &offsets);

        // Custom primvars cannot be read for cyclic curves upstream.
        if offsets.is_cyclic.iter().all(|c| !*c) {
            for (name, values) in self.custom_primvars.clone() {
                curves.attributes.insert(name, values);
            }
        }
    }

    fn read_widths(&self, curves: &mut CurvesGeometry, data: &NurbsPrimData, offsets: &CurveData) {
        let widths = &data.widths;
        if widths.is_empty() {
            return;
        }
        if data.widths_interpolation == "constant" || widths.len() == 1 {
            for radius in curves.radius.iter_mut() {
                *radius = widths[0] / 2.0;
            }
        } else if data.widths_interpolation == "varying" {
            // One width per curve.
            let mut point_offset = 0usize;
            for i in 0..data.counts.len() {
                if i >= widths.len() {
                    break;
                }
                let mut count = data.counts[i].max(0) as usize;
                if curves.cyclic[i] {
                    count -= (data.orders[i] - 1).max(0) as usize;
                }
                for point in 0..count {
                    if point_offset + point < curves.radius.len() {
                        curves.radius[point_offset + point] = widths[i] / 2.0;
                    }
                }
                point_offset += count;
            }
        } else if data.widths_interpolation == "vertex" {
            for i in 0..data.counts.len() {
                let blender_range =
                    offsets.blender_offsets[i] as usize..offsets.blender_offsets[i + 1] as usize;
                let usd_start = offsets.usd_offsets[i] as usize;
                for (j, point) in blender_range.enumerate() {
                    if usd_start + j < widths.len() {
                        curves.radius[point] = widths[usd_start + j] / 2.0;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reader() -> UsdNurbsReader {
        UsdNurbsReader::new("/Curves", "Curves")
    }

    #[test]
    fn knot_mode_classification() {
        // Endpoint: full multiplicity at both ends, single inner knots.
        assert_eq!(
            determine_knots_mode(&[0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0], 4, false),
            NURBS_KNOT_MODE_ENDPOINT
        );
        // Endpoint Bezier: inner multiplicity == degree.
        assert_eq!(
            determine_knots_mode(
                &[0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0],
                4,
                false
            ),
            NURBS_KNOT_MODE_ENDPOINT_BEZIER
        );
        // Uniform.
        assert_eq!(
            determine_knots_mode(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0], 4, false),
            NURBS_KNOT_MODE_NORMAL
        );
        // Degenerate.
        assert_eq!(determine_knots_mode(&[1.0, 1.0], 4, false), NURBS_KNOT_MODE_NORMAL);
    }

    #[test]
    fn cyclic_curve_dedupes_tail() {
        let mut reader = reader();
        // Cubic, 7 USD points with first 3 repeated at the end.
        reader.data = NurbsPrimData {
            points: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [2.0, 0.0, 0.0],
                [3.0, 0.0, 0.0],
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [2.0, 0.0, 0.0],
            ],
            counts: vec![7],
            orders: vec![4],
            knots: (0..11).map(|i| i as f64).collect(),
            widths: vec![2.0],
            widths_interpolation: "varying".into(),
            ..Default::default()
        };
        let mut curves = CurvesGeometry::default();
        reader.read_curve_sample(&mut curves, 0.0);
        assert_eq!(curves.cyclic, vec![true]);
        assert_eq!(curves.offsets, vec![0, 4]);
        assert_eq!(curves.positions.len(), 4);
        assert_eq!(curves.radius, vec![1.0, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn invalid_counts_rejected() {
        let mut reader = reader();
        reader.data = NurbsPrimData { counts: vec![4], orders: vec![], ..Default::default() };
        let mut curves = CurvesGeometry::default();
        reader.read_curve_sample(&mut curves, 0.0);
        assert!(curves.is_empty());
        assert_eq!(reader.warnings.len(), 1);
    }
}
