//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_curve_legacy_convert.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Conversion from legacy `Curve`/`Nurb` splines to the modern
//! offset-based `CurvesGeometry`, including knot-mode mapping from
//! legacy flags. Self-contained mini-models of both sides.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_curve_legacy_convert.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 37;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vlen(a: Vec3) -> f32 { (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l == 0.0 { a } else { vscale(a, 1.0/l) } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum CurveType { CatmullRom = 0, Poly = 1, Bezier = 2, Nurbs = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum HandleType { Free = 0, Auto = 1, Vector = 2, Align = 3 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum KnotsMode { Normal = 0, Endpoint = 1, Bezier = 2, EndpointBezier = 3, Custom = 4 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i8)]
pub enum NormalMode { ZUp = 0, Minimum = 1, Free = 2 }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LegacySplineType { Poly, Bezier, BSpline, Cardinal, Nurbs }
#[derive(Clone, Debug, PartialEq)]
pub struct LegacySpline {
    pub kind: LegacySplineType,
    pub points: Vec<Vec3>,
    pub handle_left: Vec<Vec3>,
    pub handle_right: Vec<Vec3>,
    pub radius: Vec<f32>,
    pub tilt: Vec<f32>,
    pub weight: Vec<f32>,
    pub cyclic: bool,
    pub resolution: i32,
    pub order_u: i8,
    /// Legacy flag bits: endpoint / bezier knot flags.
    pub flag_u: i16,
    pub material_index: i32,
}
pub mod legacy_flag {
    pub const NURB_ENDPOINT: i16 = 1 << 0;
    pub const NURB_BEZIER: i16 = 1 << 1;
}
pub fn knots_mode_from_legacy(flag: i16) -> KnotsMode {
    match (flag & legacy_flag::NURB_ENDPOINT != 0,
           flag & legacy_flag::NURB_BEZIER != 0) {
        (true, true) => KnotsMode::EndpointBezier,
        (true, false) => KnotsMode::Endpoint,
        (false, true) => KnotsMode::Bezier,
        (false, false) => KnotsMode::Normal,
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConvertedCurves {
    pub offsets: Vec<i32>,
    pub positions: Vec<Vec3>,
    pub handle_left: Vec<Vec3>,
    pub handle_right: Vec<Vec3>,
    pub radius: Vec<f32>,
    pub tilt: Vec<f32>,
    pub weight: Vec<f32>,
    pub curve_types: Vec<CurveType>,
    pub cyclic: Vec<bool>,
    pub resolution: Vec<i32>,
    pub nurbs_order: Vec<i8>,
    pub knots_mode: Vec<KnotsMode>,
    pub material_index: Vec<i32>,
}
pub fn curve_legacy_to_curves(splines: &[LegacySpline]) -> ConvertedCurves {
    let mut out = ConvertedCurves { offsets: vec![0], ..ConvertedCurves::default() };
    for spline in splines {
        let n = spline.points.len();
        out.positions.extend_from_slice(&spline.points);
        let fill = |values: &[f32], default: f32| -> Vec<f32> {
            (0..n).map(|i| values.get(i).copied().unwrap_or(default)).collect()
        };
        out.radius.extend(fill(&spline.radius, 1.0));
        out.tilt.extend(fill(&spline.tilt, 0.0));
        out.weight.extend(fill(&spline.weight, 1.0));
        for i in 0..n {
            out.handle_left.push(spline.handle_left.get(i).copied().unwrap_or(spline.points[i]));
            out.handle_right.push(spline.handle_right.get(i).copied().unwrap_or(spline.points[i]));
        }
        out.offsets.push(out.positions.len() as i32);
        out.curve_types.push(match spline.kind {
            LegacySplineType::Poly => CurveType::Poly,
            LegacySplineType::Bezier => CurveType::Bezier,
            LegacySplineType::Nurbs | LegacySplineType::BSpline => CurveType::Nurbs,
            LegacySplineType::Cardinal => CurveType::CatmullRom,
        });
        out.cyclic.push(spline.cyclic);
        out.resolution.push(spline.resolution.max(1));
        out.nurbs_order.push(spline.order_u.clamp(2, 6));
        out.knots_mode.push(knots_mode_from_legacy(spline.flag_u));
        out.material_index.push(spline.material_index);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn convert() {
        assert_eq!(knots_mode_from_legacy(legacy_flag::NURB_ENDPOINT), KnotsMode::Endpoint);
        assert_eq!(knots_mode_from_legacy(0), KnotsMode::Normal);
        let spline = LegacySpline {
            kind: LegacySplineType::Bezier,
            points: vec![[0.0;3],[1.0,0.0,0.0]],
            handle_left: Vec::new(), handle_right: Vec::new(),
            radius: vec![0.5], tilt: Vec::new(), weight: Vec::new(),
            cyclic: false, resolution: 12, order_u: 4, flag_u: 0, material_index: 2,
        };
        let out = curve_legacy_to_curves(&[spline]);
        assert_eq!(out.offsets, vec![0, 2]);
        assert_eq!(out.radius, vec![0.5, 1.0]);
        assert_eq!(out.curve_types, vec![CurveType::Bezier]);
    }
}
