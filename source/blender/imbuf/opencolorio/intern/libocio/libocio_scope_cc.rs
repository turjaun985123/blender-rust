//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_scope.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_scope.cc";
pub const ORIGINAL_LINES: u32 = 261;
pub const STATUS: &str = "written-partial: OCIO scope transform graph represented as steps; scope info computed fully";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gamut { #[default] Unknown, Rec709, P3D65, Rec2020 }
pub const SCOPE_SDR_IN_HDR_SCOPE: f32 = 0.75;
pub const SCOPE_HDR_MAX_NITS: f32 = 10000.0;
pub const SCOPE_SDR_WHITE_NITS: f32 = 100.0;
pub const SCOPE_MAX_LINEAR: f32 = SCOPE_HDR_MAX_NITS / SCOPE_SDR_WHITE_NITS;
pub const SCOPE_SRGB_A: f32 = 1.055;
pub const SCOPE_SRGB_B: f32 = 0.055;
pub const SCOPE_SRGB_GAMMA: f32 = 2.4;
pub const SCOPE_HDR_B: f32 = 0.0368291;
pub const SCOPE_HDR_C: f32 = 0.8882908;
pub const SCOPE_HDR_D: f32 = 0.8307242;
pub fn linear_to_srgb(linear: f32) -> f32 {
    if linear <= 0.0031308 { 12.92 * linear }
    else { SCOPE_SRGB_A * linear.powf(1.0 / SCOPE_SRGB_GAMMA) - SCOPE_SRGB_B }
}
pub fn nits_to_scope_value(nits: f32) -> f32 {
    let linear = nits / SCOPE_SDR_WHITE_NITS;
    if linear <= 1.0 {
        SCOPE_SDR_IN_HDR_SCOPE * linear_to_srgb(linear)
    } else {
        SCOPE_HDR_B * (linear - SCOPE_HDR_C).ln() + SCOPE_HDR_D
    }
}
pub type Mat3 = [[f32; 3]; 3];
pub const XYZ_TO_REC709: Mat3 = [
    [3.2409699, -1.5373832, -0.4986108],
    [-0.9692436, 1.8759675, 0.0415551],
    [0.0556301, -0.2039770, 1.0569715]];
pub const XYZ_TO_P3: Mat3 = [
    [2.6902259, -1.0940019, -0.4250823],
    [-0.8200822, 1.7504809, 0.0266020],
    [0.0362458, -0.0785808, 0.9587470]];
pub const XYZ_TO_REC2020: Mat3 = [
    [1.7166512, -0.3556708, -0.2533663],
    [-0.6666844, 1.6164812, 0.0157685],
    [0.0176399, -0.0427706, 0.9421031]];
pub fn invert3(m: &Mat3) -> Option<Mat3> {
    let det = m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
        - m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
        + m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0]);
    if det == 0.0 { return None; }
    let inv = 1.0 / det;
    Some([
        [(m[1][1]*m[2][2]-m[1][2]*m[2][1])*inv,
         (m[0][2]*m[2][1]-m[0][1]*m[2][2])*inv,
         (m[0][1]*m[1][2]-m[0][2]*m[1][1])*inv],
        [(m[1][2]*m[2][0]-m[1][0]*m[2][2])*inv,
         (m[0][0]*m[2][2]-m[0][2]*m[2][0])*inv,
         (m[0][2]*m[1][0]-m[0][0]*m[1][2])*inv],
        [(m[1][0]*m[2][1]-m[1][1]*m[2][0])*inv,
         (m[0][1]*m[2][0]-m[0][0]*m[2][1])*inv,
         (m[0][0]*m[1][1]-m[0][1]*m[1][0])*inv]])
}
pub fn mul3(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut out = [[0.0; 3]; 3];
    for i in 0..3 { for j in 0..3 {
        out[i][j] = a[i][0]*b[0][j] + a[i][1]*b[1][j] + a[i][2]*b[2][j]; } }
    out
}
#[derive(Clone, Debug, PartialEq)]
pub struct ScopeGraticule { pub value: f32, pub label: String }
#[derive(Clone, Debug, PartialEq)]
pub struct ScopeInfo {
    pub graticules: Vec<ScopeGraticule>, pub sdr_white_level: f32,
    pub view_transform_max_nits: i32, pub view_transform_max_nits_value: f32,
    pub is_hdr: bool, pub scope_gamut_to_rec709: Mat3,
    pub luma_coefficients: [f32; 3], pub yuv_matrix: Mat3,
}
pub fn scope_info(gamut: Gamut, is_hdr: bool, is_data: bool, max_nits: i32) -> ScopeInfo {
    let identity: Mat3 = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
    let gamut_matrix = match gamut {
        Gamut::Rec709 | Gamut::Unknown => identity,
        Gamut::P3D65 => invert3(&XYZ_TO_P3)
            .map(|inv| mul3(&XYZ_TO_REC709, &inv)).unwrap_or(identity),
        Gamut::Rec2020 => invert3(&XYZ_TO_REC2020)
            .map(|inv| mul3(&XYZ_TO_REC709, &inv)).unwrap_or(identity),
    };
    // luma coefficients transformed by the gamut matrix (row vector).
    let base = [0.2126f32, 0.7152, 0.0722];
    let mut luma = [0.0f32; 3];
    for j in 0..3 {
        luma[j] = base[0] * gamut_matrix[0][j]
            + base[1] * gamut_matrix[1][j] + base[2] * gamut_matrix[2][j];
    }
    let (kr, kb) = if gamut == Gamut::Rec2020 {
        (0.2627f32, 0.0593f32) } else { (0.2126, 0.0722) };
    let kg = 1.0 - kr - kb;
    // Stored row-major; upstream columns are the R/G/B coefficient triples.
    let yuv_matrix: Mat3 = [
        [kr, kg, kb],
        [-kr / (2.0 * (1.0 - kb)), -kg / (2.0 * (1.0 - kb)), 0.5],
        [0.5, -kg / (2.0 * (1.0 - kr)), -kb / (2.0 * (1.0 - kr))],
    ];
    let hdr = is_hdr || is_data;
    let mut info = ScopeInfo {
        graticules: Vec::new(), sdr_white_level: 1.0,
        view_transform_max_nits: 0, view_transform_max_nits_value: 1.0,
        is_hdr: hdr, scope_gamut_to_rec709: gamut_matrix,
        luma_coefficients: luma, yuv_matrix,
    };
    if hdr {
        info.view_transform_max_nits = max_nits;
        if max_nits > 0 {
            info.view_transform_max_nits_value = nits_to_scope_value(max_nits as f32);
        }
        info.sdr_white_level = SCOPE_SDR_IN_HDR_SCOPE;
        let mut nit_values = vec![0, 18, 100];
        let effective_max = if max_nits != 0 { max_nits } else { 1000 };
        if !nit_values.contains(&effective_max) { nit_values.push(effective_max); }
        if !nit_values.contains(&10000) { nit_values.push(10000); }
        for nits in nit_values {
            let label = if is_data {
                format!("{:.2}", nits as f32 / 100.0)
            } else {
                format!("{nits} nits")
            };
            info.graticules.push(ScopeGraticule {
                value: nits_to_scope_value(nits as f32), label });
        }
    } else {
        for val in [0.0f32, 0.25, 0.50, 0.75, 1.0] {
            info.graticules.push(ScopeGraticule {
                value: val, label: format!("{val:.2}") });
        }
    }
    info
}
#[derive(Clone, Debug, PartialEq)]
pub enum ScopeStep {
    ToXyz { src: String, dst: String },
    Matrix(Mat3),
    RangeClamp { max_in: f64, max_out: f64 },
    Exponent(f64),
    Lut1d(Vec<f32>),
    ExponentWithLinearInverse { gamma: f64, offset: f64 },
}
/// Scope-space transform steps for a view.
pub fn scope_space_steps(gamut: Gamut, is_hdr: bool, is_data: bool,
                         display_colorspace: &str, lin_xyz_name: &str)
    -> Vec<ScopeStep>
{
    let xyz_to_gamut = match gamut {
        Gamut::Rec709 | Gamut::Unknown => XYZ_TO_REC709,
        Gamut::P3D65 => XYZ_TO_P3,
        Gamut::Rec2020 => XYZ_TO_REC2020,
    };
    let mut steps = vec![
        ScopeStep::ToXyz { src: display_colorspace.into(), dst: lin_xyz_name.into() },
        ScopeStep::Matrix(xyz_to_gamut),
    ];
    if is_hdr || is_data {
        steps.push(ScopeStep::RangeClamp {
            max_in: SCOPE_MAX_LINEAR as f64, max_out: 1.0 });
        steps.push(ScopeStep::Exponent(1.0 / SCOPE_SRGB_GAMMA as f64));
        let max_gamma_encoded =
            (SCOPE_MAX_LINEAR as f64).powf(1.0 / SCOPE_SRGB_GAMMA as f64);
        let lut: Vec<f32> = (0..1024).map(|i| {
            let t = i as f64 / 1023.0;
            let g = t * max_gamma_encoded;
            let nits = g.powf(SCOPE_SRGB_GAMMA as f64) * SCOPE_SDR_WHITE_NITS as f64;
            nits_to_scope_value(nits as f32)
        }).collect();
        steps.push(ScopeStep::Lut1d(lut));
    } else {
        steps.push(ScopeStep::RangeClamp { max_in: f64::INFINITY, max_out: 1.0 });
        steps.push(ScopeStep::ExponentWithLinearInverse {
            gamma: SCOPE_SRGB_GAMMA as f64, offset: SCOPE_SRGB_B as f64 });
    }
    steps
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn scope_values() {
        assert!((nits_to_scope_value(100.0) - 0.75).abs() < 1e-5);
        assert!(nits_to_scope_value(10000.0) > 0.99);
        assert_eq!(nits_to_scope_value(0.0), 0.0);
    }
    #[test] fn hdr_graticules() {
        let info = scope_info(Gamut::Rec2020, true, false, 1000);
        assert!(info.is_hdr);
        assert_eq!(info.sdr_white_level, 0.75);
        let labels: Vec<&str> = info.graticules.iter()
            .map(|g| g.label.as_str()).collect();
        assert_eq!(labels, ["0 nits", "18 nits", "100 nits", "1000 nits", "10000 nits"]);
        let sdr = scope_info(Gamut::Rec709, false, false, 0);
        assert_eq!(sdr.graticules.len(), 5);
    }
    #[test] fn steps_lut() {
        let steps = scope_space_steps(Gamut::Rec709, true, false, "sRGB", "XYZ");
        match &steps[4] {
            ScopeStep::Lut1d(lut) => assert_eq!(lut.len(), 1024),
            _ => panic!("expected lut"),
        }
    }
}
