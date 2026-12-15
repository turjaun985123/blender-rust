//! Bevel profile construction for legacy curves: extrude/fill
//! quarters, full circle, extrude-only segment and bevel-object
//! profiles. DNA Curve/Object and the evaluated DispList cache are
//! plain structs here; fetching a bevel object's evaluated display
//! list is the named omission.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/curve_bevel.cc";
pub const ORIGINAL_LINES: u32 = 314;
pub const STATUS: &str = "written-partial: DNA Curve/Object and evaluated bevel-object DispList cache replaced by plain profile data; profile geometry implemented";

pub type Vec3 = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FillType { Back, Front, Half, Full }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BevelMode { Round, Profile, Object }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DispType { Poly, Segm }

pub const DL_FRONT_CURVE: u32 = 1;
pub const DL_BACK_CURVE: u32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct DispList {
    pub verts: Vec<Vec3>,
    pub parts: usize,
    pub nr: usize,
    pub disp_type: DispType,
    pub flag: u32,
}

#[derive(Clone, Debug)]
pub struct CurveBevel {
    pub extrude: f32,
    pub bevel_radius: f32,
    pub bevresol: i32,
    pub mode: BevelMode,
    pub fill_front: bool,
    pub fill_back: bool,
    /// Evaluated profile segments (unit space), `bevresol + 1` long.
    pub profile_segments: Vec<[f32; 2]>,
    /// Bevel object: its own extrude/radius, XY scale and evaluated
    /// display lists, when present and a legacy curve.
    pub bevel_object: Option<BevelObject>,
}

#[derive(Clone, Debug)]
pub struct BevelObject {
    pub is_legacy_curve: bool,
    pub extrude: f32,
    pub bevel_radius: f32,
    pub scale: [f32; 2],
    pub disp: Vec<DispList>,
}

impl Default for CurveBevel {
    fn default() -> Self {
        Self {
            extrude: 0.0, bevel_radius: 0.0, bevresol: 0,
            mode: BevelMode::Round, fill_front: false, fill_back: false,
            profile_segments: Vec::new(), bevel_object: None,
        }
    }
}

pub fn fill_type(curve: &CurveBevel) -> FillType {
    match (curve.fill_front, curve.fill_back) {
        (false, false) => FillType::Full,
        (true, true) => FillType::Half,
        (true, false) => FillType::Front,
        (false, true) => FillType::Back,
    }
}

/// Quarter profile points (x = radial, y = along extrude axis).
pub fn bevel_quarter(curve: &CurveBevel) -> Vec<[f32; 2]> {
    let n = (curve.bevresol + 1).max(1) as usize;
    if curve.mode == BevelMode::Round {
        let dangle = std::f32::consts::FRAC_PI_2 / n as f32;
        (0..n).map(|i| {
            let angle = i as f32 * dangle;
            [angle.cos() * curve.bevel_radius, angle.sin() * curve.bevel_radius]
        }).collect()
    } else {
        let mut out = vec![[curve.bevel_radius, 0.0]];
        for i in 1..n {
            let seg = curve.profile_segments.get(i).copied().unwrap_or([0.0, 0.0]);
            out.push([seg[0] * curve.bevel_radius, seg[1] * curve.bevel_radius]);
        }
        out
    }
}

fn make_extrude_and_fill(curve: &CurveBevel, use_extrude: bool, fill: FillType) -> DispList {
    let quarter = bevel_quarter(curve);
    let resol = curve.bevresol.max(0) as usize;
    let mut verts: Vec<Vec3> = Vec::new();
    let (e, r) = (curve.extrude, curve.bevel_radius);

    if matches!(fill, FillType::Back | FillType::Half | FillType::Full) {
        verts.push([0.0, 0.0, -e - r]);
        for i in (0..=resol).rev() {
            verts.push([0.0, quarter[i][0], -quarter[i][1] - e]);
        }
    }
    if use_extrude && matches!(fill, FillType::Front | FillType::Back) {
        verts.push([0.0, r, if fill == FillType::Front { -e } else { e }]);
    }
    if matches!(fill, FillType::Front | FillType::Half | FillType::Full) {
        let start = if !use_extrude && matches!(fill, FillType::Half | FillType::Full) {
            1
        } else { 0 };
        for i in start..=resol {
            verts.push([0.0, quarter[i][0], quarter[i][1] + e]);
        }
        verts.push([0.0, 0.0, e + r]);
    }
    if fill == FillType::Full {
        for i in (1..=resol).rev() {
            verts.push([0.0, -quarter[i][0], quarter[i][1] + e]);
        }
        if use_extrude {
            verts.push([0.0, -r, e]);
        }
        for i in 0..=resol {
            verts.push([0.0, -quarter[i][0], -quarter[i][1] - e]);
        }
    }
    let flag = match fill {
        FillType::Front => DL_FRONT_CURVE,
        FillType::Back => DL_BACK_CURVE,
        _ => DL_FRONT_CURVE | DL_BACK_CURVE,
    };
    DispList {
        nr: verts.len(),
        verts,
        parts: 1,
        disp_type: if fill == FillType::Full { DispType::Poly } else { DispType::Segm },
        flag,
    }
}

fn make_full_circle(curve: &CurveBevel) -> DispList {
    let nr = (4 + 2 * curve.bevresol.max(0)) as usize;
    let dangle = 2.0 * std::f32::consts::PI / nr as f32;
    let mut angle = -((nr - 1) as f32) * dangle;
    let mut verts = Vec::with_capacity(nr);
    for _ in 0..nr {
        verts.push([0.0,
            angle.cos() * curve.bevel_radius,
            angle.sin() * curve.bevel_radius - curve.extrude]);
        angle += dangle;
    }
    DispList { verts, parts: 1, nr, disp_type: DispType::Poly, flag: DL_BACK_CURVE }
}

fn make_only_extrude(curve: &CurveBevel) -> DispList {
    DispList {
        verts: vec![[0.0, 0.0, -curve.extrude], [0.0, 0.0, curve.extrude]],
        parts: 1, nr: 2, disp_type: DispType::Segm,
        flag: DL_FRONT_CURVE | DL_BACK_CURVE,
    }
}

fn make_from_object(curve: &CurveBevel) -> Vec<DispList> {
    let Some(obj) = &curve.bevel_object else { return Vec::new() };
    if !obj.is_legacy_curve || obj.extrude != 0.0 || obj.bevel_radius != 0.0 {
        return Vec::new();
    }
    let [facx, facy] = obj.scale;
    obj.disp.iter()
        .filter(|dl| matches!(dl.disp_type, DispType::Poly | DispType::Segm))
        .map(|dl| {
            let verts = dl.verts.iter()
                .map(|v| [0.0, -v[0] * facx, v[1] * facy])
                .collect();
            let flag = if dl.disp_type == DispType::Segm {
                dl.flag | DL_FRONT_CURVE | DL_BACK_CURVE
            } else { dl.flag };
            DispList { verts, parts: dl.parts, nr: dl.nr, disp_type: dl.disp_type, flag }
        })
        .collect()
}

pub fn curve_bevel_make(curve: &CurveBevel) -> Vec<DispList> {
    if curve.mode == BevelMode::Object {
        return if curve.bevel_object.is_some() {
            make_from_object(curve)
        } else { Vec::new() };
    }
    let use_extrude = curve.extrude != 0.0;
    let use_bevel = curve.bevel_radius != 0.0;
    if use_extrude && !use_bevel {
        vec![make_only_extrude(curve)]
    } else if use_extrude || use_bevel {
        let fill = fill_type(curve);
        if !use_extrude && fill == FillType::Full && curve.mode == BevelMode::Round {
            vec![make_full_circle(curve)]
        } else {
            vec![make_extrude_and_fill(curve, use_extrude, fill)]
        }
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn curve(extrude: f32, radius: f32, resol: i32) -> CurveBevel {
        CurveBevel { extrude, bevel_radius: radius, bevresol: resol, ..Default::default() }
    }
    #[test]
    fn fill_types() {
        let mut c = curve(0.0, 1.0, 2);
        assert_eq!(fill_type(&c), FillType::Full);
        c.fill_front = true;
        assert_eq!(fill_type(&c), FillType::Front);
        c.fill_back = true;
        assert_eq!(fill_type(&c), FillType::Half);
    }
    #[test]
    fn profile_shapes() {
        assert!(curve_bevel_make(&curve(0.0, 0.0, 4)).is_empty());
        let only = curve_bevel_make(&curve(0.5, 0.0, 4));
        assert_eq!(only[0].verts, vec![[0.0, 0.0, -0.5], [0.0, 0.0, 0.5]]);
        // Full round bevel without extrude: closed circle.
        let circle = curve_bevel_make(&curve(0.0, 2.0, 3));
        assert_eq!(circle[0].nr, 10);
        assert_eq!(circle[0].disp_type, DispType::Poly);
        for v in &circle[0].verts {
            assert!((v[1] * v[1] + v[2] * v[2] - 4.0).abs() < 1e-5);
        }
        // Extrude + bevel, full fill: 4*resol + 6 vertices.
        let full = curve_bevel_make(&curve(1.0, 0.5, 4));
        assert_eq!(full[0].nr, 22);
        assert_eq!(full[0].verts.len(), 22);
        // Front-only quarter with extrude: resol + 3.
        let mut front = curve(1.0, 0.5, 4);
        front.fill_front = true;
        let front = curve_bevel_make(&front);
        assert_eq!(front[0].nr, 7);
        assert_eq!(front[0].flag, DL_FRONT_CURVE);
    }
    #[test]
    fn bevel_object_profile() {
        let mut c = curve(0.0, 0.0, 0);
        c.mode = BevelMode::Object;
        c.bevel_object = Some(BevelObject {
            is_legacy_curve: true, extrude: 0.0, bevel_radius: 0.0,
            scale: [2.0, 3.0],
            disp: vec![DispList {
                verts: vec![[1.0, 1.0, 9.0]], parts: 1, nr: 1,
                disp_type: DispType::Segm, flag: 0,
            }],
        });
        let out = curve_bevel_make(&c);
        assert_eq!(out[0].verts, vec![[0.0, -2.0, 3.0]]);
        assert_eq!(out[0].flag, DL_FRONT_CURVE | DL_BACK_CURVE);
    }
}
