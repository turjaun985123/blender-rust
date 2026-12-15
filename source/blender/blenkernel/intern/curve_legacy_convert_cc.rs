//! Conversion from legacy curve data (Nurb/BezTriple/BPoint lists)
//! to the modern Curves geometry attribute layout. DNA structs are
//! plain data here; ID allocation and attribute storage are the
//! named omission.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_legacy_convert.cc";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: DNA Curve/Curves ID allocation and attribute storage replaced by plain structs; type/handle/knot-mode mapping and attribute conversion implemented";

pub type Vec3 = [f32; 3];

// Legacy constants (DNA_curve_types values).
pub const CU_POLY: i16 = 0;
pub const CU_BEZIER: i16 = 1;
pub const CU_NURBS: i16 = 4;
pub const CU_NURB_CYCLIC: i16 = 1;
pub const CU_NURB_ENDPOINT: i16 = 2;
pub const CU_NURB_BEZIER: i16 = 4;
pub const CU_NURB_CUSTOM: i16 = 8;
pub const HD_FREE: u8 = 0;
pub const HD_AUTO: u8 = 1;
pub const HD_VECT: u8 = 2;
pub const HD_ALIGN: u8 = 3;
pub const HD_AUTO_ANIM: u8 = 4;
pub const HD_ALIGN_DOUBLESIDE: u8 = 5;
pub const CU_TWIST_Z_UP: i16 = 0;
pub const CU_TWIST_MINIMUM: i16 = 3;
pub const CU_TWIST_TANGENT: i16 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveType { Poly, Bezier, Nurbs }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandleType { Free, Auto, Vector, Align }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalMode { ZUp, MinimumTwist }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KnotsMode { Normal, Endpoint, Bezier, EndpointBezier, Custom }

pub fn curve_type_from_legacy(legacy: i16) -> CurveType {
    match legacy {
        CU_BEZIER => CurveType::Bezier,
        CU_NURBS => CurveType::Nurbs,
        _ => CurveType::Poly,
    }
}

pub fn handle_type_from_legacy(legacy: u8) -> HandleType {
    match legacy {
        HD_FREE => HandleType::Free,
        HD_VECT => HandleType::Vector,
        HD_ALIGN | HD_ALIGN_DOUBLESIDE => HandleType::Align,
        _ => HandleType::Auto, // HD_AUTO and HD_AUTO_ANIM
    }
}

pub fn normal_mode_from_legacy(twist_mode: i16) -> NormalMode {
    match twist_mode {
        CU_TWIST_MINIMUM => NormalMode::MinimumTwist,
        _ => NormalMode::ZUp, // Z-up and tangent both map to Z-up
    }
}

pub fn knots_mode_from_legacy(flag: i16) -> KnotsMode {
    if flag & CU_NURB_CUSTOM != 0 {
        return KnotsMode::Custom;
    }
    match flag & (CU_NURB_ENDPOINT | CU_NURB_BEZIER) {
        CU_NURB_ENDPOINT => KnotsMode::Endpoint,
        CU_NURB_BEZIER => KnotsMode::Bezier,
        x if x == CU_NURB_ENDPOINT | CU_NURB_BEZIER => KnotsMode::EndpointBezier,
        _ => KnotsMode::Normal,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BezTriple {
    pub vec: [Vec3; 3], // left handle, point, right handle
    pub h1: u8,
    pub h2: u8,
    pub radius: f32,
    pub tilt: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BPoint {
    pub vec: [f32; 4], // xyz + weight
    pub radius: f32,
    pub tilt: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Nurb {
    pub curve_type: i16,
    pub flagu: i16,
    pub resolu: i32,
    pub orderu: i16,
    pub bezt: Vec<BezTriple>,
    pub bp: Vec<BPoint>,
    pub knotsu: Vec<f32>,
}

impl Nurb {
    pub fn points_num(&self) -> usize {
        if self.curve_type == CU_BEZIER { self.bezt.len() } else { self.bp.len() }
    }
}

#[derive(Clone, Debug, Default)]
pub struct LegacyCurve {
    pub twist_mode: i16,
    pub materials: Vec<String>,
    pub nurbs: Vec<Nurb>,
}

/// Modern Curves geometry in attribute form.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvesGeometry {
    pub offsets: Vec<usize>,
    pub curve_types: Vec<CurveType>,
    pub cyclic: Vec<bool>,
    pub positions: Vec<Vec3>,
    pub radii: Vec<f32>,
    pub tilts: Vec<f32>,
    pub resolutions: Vec<i32>,
    pub handle_positions_left: Vec<Vec3>,
    pub handle_positions_right: Vec<Vec3>,
    pub handle_types_left: Vec<HandleType>,
    pub handle_types_right: Vec<HandleType>,
    pub nurbs_weights: Vec<f32>,
    pub nurbs_orders: Vec<i8>,
    pub nurbs_knots_modes: Vec<KnotsMode>,
    pub nurbs_custom_knots: Vec<Vec<f32>>,
    pub normal_mode: NormalMode,
    pub materials: Vec<String>,
}

impl Default for NormalMode {
    fn default() -> Self { NormalMode::MinimumTwist }
}

pub fn curve_legacy_to_curves(curve: &LegacyCurve, nurbs_list: &[Nurb])
    -> Option<CurvesGeometry> {
    if nurbs_list.is_empty() {
        return None;
    }
    let total_points: usize = nurbs_list.iter().map(Nurb::points_num).sum();
    let mut geo = CurvesGeometry {
        normal_mode: normal_mode_from_legacy(curve.twist_mode),
        materials: curve.materials.clone(),
        positions: vec![[0.0; 3]; total_points],
        radii: vec![0.0; total_points],
        tilts: vec![0.0; total_points],
        handle_positions_left: vec![[0.0; 3]; total_points],
        handle_positions_right: vec![[0.0; 3]; total_points],
        handle_types_left: vec![HandleType::Auto; total_points],
        handle_types_right: vec![HandleType::Auto; total_points],
        nurbs_weights: vec![1.0; total_points],
        ..Default::default()
    };
    let mut offset = 0usize;
    for src in nurbs_list {
        geo.offsets.push(offset);
        let curve_type = curve_type_from_legacy(src.curve_type);
        geo.curve_types.push(curve_type);
        geo.cyclic.push(src.flagu & CU_NURB_CYCLIC != 0);
        geo.resolutions.push(src.resolu);
        geo.nurbs_orders.push(src.orderu as i8);
        let knots_mode = knots_mode_from_legacy(src.flagu);
        geo.nurbs_knots_modes.push(knots_mode);
        geo.nurbs_custom_knots.push(if knots_mode == KnotsMode::Custom {
            src.knotsu.clone()
        } else {
            Vec::new()
        });

        match curve_type {
            CurveType::Bezier => {
                for (i, point) in src.bezt.iter().enumerate() {
                    let dst = offset + i;
                    geo.positions[dst] = point.vec[1];
                    geo.handle_positions_left[dst] = point.vec[0];
                    geo.handle_types_left[dst] = handle_type_from_legacy(point.h1);
                    geo.handle_positions_right[dst] = point.vec[2];
                    geo.handle_types_right[dst] = handle_type_from_legacy(point.h2);
                    geo.radii[dst] = point.radius;
                    geo.tilts[dst] = point.tilt;
                }
            }
            CurveType::Poly | CurveType::Nurbs => {
                for (i, point) in src.bp.iter().enumerate() {
                    let dst = offset + i;
                    geo.positions[dst] = [point.vec[0], point.vec[1], point.vec[2]];
                    geo.radii[dst] = point.radius;
                    geo.tilts[dst] = point.tilt;
                    if curve_type == CurveType::Nurbs {
                        geo.nurbs_weights[dst] = point.vec[3];
                    }
                }
            }
        }
        offset += src.points_num();
    }
    geo.offsets.push(offset);
    Some(geo)
}

pub fn curve_legacy_to_curves_own(curve: &LegacyCurve) -> Option<CurvesGeometry> {
    curve_legacy_to_curves(curve, &curve.nurbs)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mappings() {
        assert_eq!(curve_type_from_legacy(CU_NURBS), CurveType::Nurbs);
        assert_eq!(handle_type_from_legacy(HD_AUTO_ANIM), HandleType::Auto);
        assert_eq!(handle_type_from_legacy(HD_ALIGN_DOUBLESIDE), HandleType::Align);
        assert_eq!(normal_mode_from_legacy(CU_TWIST_TANGENT), NormalMode::ZUp);
        assert_eq!(normal_mode_from_legacy(CU_TWIST_MINIMUM), NormalMode::MinimumTwist);
        assert_eq!(knots_mode_from_legacy(CU_NURB_ENDPOINT | CU_NURB_BEZIER),
            KnotsMode::EndpointBezier);
        assert_eq!(knots_mode_from_legacy(CU_NURB_CUSTOM | CU_NURB_ENDPOINT),
            KnotsMode::Custom);
        assert_eq!(knots_mode_from_legacy(0), KnotsMode::Normal);
    }
    #[test]
    fn conversion_mixed_curves() {
        let bezier = Nurb {
            curve_type: CU_BEZIER, flagu: CU_NURB_CYCLIC, resolu: 12, orderu: 4,
            bezt: vec![BezTriple {
                vec: [[-1.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
                h1: HD_VECT, h2: HD_ALIGN, radius: 0.5, tilt: 0.25,
            }],
            ..Default::default()
        };
        let nurbs = Nurb {
            curve_type: CU_NURBS, flagu: CU_NURB_ENDPOINT, resolu: 8, orderu: 3,
            bp: vec![BPoint { vec: [1.0, 2.0, 3.0, 0.75], radius: 1.0, tilt: 0.0 }],
            ..Default::default()
        };
        let curve = LegacyCurve {
            twist_mode: CU_TWIST_MINIMUM,
            materials: vec!["Mat".to_owned()],
            nurbs: vec![bezier, nurbs],
        };
        let geo = curve_legacy_to_curves_own(&curve).expect("geometry");
        assert_eq!(geo.offsets, vec![0, 1, 2]);
        assert_eq!(geo.cyclic, vec![true, false]);
        assert_eq!(geo.handle_types_left[0], HandleType::Vector);
        assert_eq!(geo.positions[1], [1.0, 2.0, 3.0]);
        assert_eq!(geo.nurbs_weights[1], 0.75);
        assert_eq!(geo.nurbs_knots_modes[1], KnotsMode::Endpoint);
        assert_eq!(geo.normal_mode, NormalMode::MinimumTwist);
        assert!(curve_legacy_to_curves(&curve, &[]).is_none());
    }
}
