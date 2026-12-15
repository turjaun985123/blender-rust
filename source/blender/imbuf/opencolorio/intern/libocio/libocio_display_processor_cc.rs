//! Rust equivalent of upstream `source/blender/imbuf/opencolorio/intern/libocio/libocio_display_processor.cc` (write-only conversion).
//! Self-contained stand-ins replace Blender/FFmpeg/OpenColorIO/GPU types.
pub const ORIGINAL_PATH: &str = "source/blender/imbuf/opencolorio/intern/libocio/libocio_display_processor.cc";
pub const ORIGINAL_LINES: u32 = 570;
pub const STATUS: &str = "written-partial: OCIO transform graph represented as ordered steps; white-balance matrix supplied by caller";

#[derive(Clone, Debug, PartialEq)]
pub enum TransformStep {
    ColorSpace { src: String, dst: String },
    Matrix([[f64; 4]; 4]),
    Exponent([f64; 4]),
    ExponentWithLinear { gamma: f64, offset: f64, inverse: bool },
    RangeClamp { min: Option<f64>, max: Option<f64> },
    Look { src: String, dst: String, looks: String },
    DisplayView { src: String, display: String, view: String, looks_bypass: bool },
    ScopeSpace { display: String, view: String },
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Gamut { #[default] Unknown, Rec709, P3D65, Rec2020 }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TransferFunction {
    #[default] Unknown, Srgb, ExtendedSrgb, Gamma18, Gamma22, Gamma24, Gamma26, Pq, Hlg }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Platform { Apple, Windows, Other }
/// Extended-sRGB encoding used for the system graphics buffer.
pub fn system_extended_srgb_transfer(platform: Platform, view_is_hdr: bool,
                                     use_hdr_buffer: bool) -> TransferFunction {
    match platform {
        Platform::Apple | Platform::Windows => TransferFunction::Srgb,
        Platform::Other => {
            if use_hdr_buffer && view_is_hdr { TransferFunction::Gamma22 }
            else { TransferFunction::Srgb }
        }
    }
}
pub fn extended_srgb_step(tf: TransferFunction) -> TransformStep {
    if tf == TransferFunction::Srgb {
        TransformStep::ExponentWithLinear { gamma: 2.4, offset: 0.055, inverse: true }
    } else {
        TransformStep::Exponent([2.2, 2.2, 2.2, 1.0])
    }
}
pub const XYZ_TO_REC709: [[f64; 4]; 4] = [
    [3.2409699419045217, -1.5373831775700935, -0.49861076029300355, 0.0],
    [-0.96924363628087973, 1.8759675015077204, 0.041555057407175626, 0.0],
    [0.055630079696993649, -0.20397695888897652, 1.0569715142428788, 0.0],
    [0.0, 0.0, 0.0, 1.0]];
pub const XYZ_TO_P3: [[f64; 4]; 4] = [
    [2.690225911625598, -1.0940019373661367, -0.4250823476747525, 0.0],
    [-0.82008218427349111, 1.7504809082920574, 0.026601954212205722, 0.0],
    [0.03624575465400464, -0.07858083680558868, 0.95874699366098559, 0.0],
    [0.0, 0.0, 0.0, 1.0]];
pub const XYZ_TO_REC2020: [[f64; 4]; 4] = [
    [1.716651187971268, -0.35567078377639244, -0.25336628137365991, 0.0],
    [-0.66668435183248875, 1.6164812366349386, 0.015768545813911128, 0.0],
    [0.01763985744531079, -0.04277061325780853, 0.94210312123547435, 0.0],
    [0.0, 0.0, 0.0, 1.0]];
pub fn xyz_to_gamut(gamut: Gamut) -> Option<[[f64; 4]; 4]> {
    match gamut {
        Gamut::Rec709 => Some(XYZ_TO_REC709),
        Gamut::P3D65 => Some(XYZ_TO_P3),
        Gamut::Rec2020 => Some(XYZ_TO_REC2020),
        Gamut::Unknown => None,
    }
}
pub fn clamp_max(tf: TransferFunction) -> Option<f64> {
    match tf {
        TransferFunction::Srgb | TransferFunction::Gamma18 | TransferFunction::Gamma22
        | TransferFunction::Gamma24 | TransferFunction::Gamma26 => Some(1.0),
        TransferFunction::Pq => Some(100.0),
        TransferFunction::Hlg => Some(10.0),
        TransferFunction::ExtendedSrgb | TransferFunction::Unknown => None,
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DisplayParameters {
    pub from_colorspace: String, pub view: String, pub display: String,
    pub look: String, pub scale: f32, pub exponent: f32,
    pub use_white_balance: bool, pub use_hdr_buffer: bool,
    pub is_image_output: bool, pub use_display_emulation: bool,
    pub use_scope_space: bool, pub inverse: bool,
}
impl DisplayParameters {
    pub fn new(from: &str, display: &str, view: &str) -> Self {
        Self { from_colorspace: from.into(), display: display.into(),
               view: view.into(), scale: 1.0, exponent: 1.0, ..Default::default() } }
}
/// Look + display-view steps. `look_output` is the look result colorspace
/// (None/empty = empty look), `view_is_data` for raw views.
pub fn display_transform_steps(display: &str, view: &str, look: &str,
                               from_colorspace: &str,
                               look_output: Option<&str>, view_is_data: bool)
    -> Vec<TransformStep>
{
    let mut steps = Vec::new();
    let mut from = from_colorspace.to_string();
    let mut use_look = !look.is_empty() && look != "None";
    if use_look {
        match look_output {
            Some(out) if !out.is_empty() => {
                let dst = if view_is_data { from.clone() } else { out.to_string() };
                steps.push(TransformStep::Look {
                    src: from.clone(), dst: dst.clone(), looks: look.into() });
                if !view_is_data { from = dst; }
            }
            _ => use_look = false,
        }
    }
    steps.push(TransformStep::DisplayView {
        src: from, display: display.into(), view: view.into(),
        looks_bypass: use_look });
    steps
}
/// Steps emulating the chosen display on an extended-sRGB buffer.
pub fn display_emulation_steps(gamut: Gamut, tf: TransferFunction,
                               display_colorspace: Option<&str>,
                               display_is_hdr: bool, has_xyz: bool,
                               target: TransferFunction) -> Vec<TransformStep> {
    let mut steps = Vec::new();
    if (tf == target || tf == TransferFunction::ExtendedSrgb) && gamut == Gamut::Rec709 {
        steps.push(TransformStep::RangeClamp {
            min: Some(0.0),
            max: if tf != TransferFunction::ExtendedSrgb { Some(1.0) } else { None } });
        return steps;
    }
    let Some(cs) = display_colorspace else { return steps; };
    if !has_xyz { return steps; }
    if let (Some(matrix), true) = (xyz_to_gamut(gamut), tf != TransferFunction::Unknown) {
        steps.push(TransformStep::ColorSpace {
            src: cs.into(), dst: "lin_cie_xyz_d65".into() });
        steps.push(TransformStep::Matrix(matrix));
        steps.push(TransformStep::RangeClamp { min: Some(0.0), max: clamp_max(tf) });
        if gamut != Gamut::Rec709 {
            steps.push(TransformStep::Matrix(XYZ_TO_REC709));
        }
    } else {
        if tf != TransferFunction::Unknown {
            steps.push(TransformStep::RangeClamp {
                min: Some(0.0),
                max: if tf != TransferFunction::ExtendedSrgb { Some(1.0) } else { None } });
        } else if !display_is_hdr {
            steps.push(TransformStep::RangeClamp { min: Some(0.0), max: Some(1.0) });
        }
        steps.push(TransformStep::ColorSpace {
            src: cs.into(), dst: "lin_cie_xyz_d65".into() });
        steps.push(TransformStep::Matrix(XYZ_TO_REC709));
    }
    steps.push(extended_srgb_step(target));
    steps
}
/// Full display processor step list.
pub fn display_processor_steps(
    params: &DisplayParameters,
    white_balance_matrix: Option<[[f32; 3]; 3]>,
    look_output: Option<&str>, view_is_data: bool,
    emulation: Option<Vec<TransformStep>>,
    hdr_image_adjust: Option<TransformStep>,
    untonemapped_target: TransferFunction,
) -> Vec<TransformStep> {
    let mut steps = Vec::new();
    let mut from = params.from_colorspace.clone();
    if params.scale != 1.0 || params.use_white_balance {
        steps.push(TransformStep::ColorSpace {
            src: from.clone(), dst: "scene_linear".into() });
        from = "scene_linear".into();
        let mut m = [[0.0f64; 4]; 4];
        for i in 0..3 { for j in 0..3 {
            m[i][j] = params.scale as f64
                * white_balance_matrix.map(|w| w[i][j] as f64)
                    .unwrap_or(if i == j { 1.0 } else { 0.0 });
        } }
        m[3][3] = 1.0;
        steps.push(TransformStep::Matrix(m));
    }
    if !params.view.is_empty() {
        steps.extend(display_transform_steps(&params.display, &params.view,
            &params.look, &from, look_output, view_is_data));
        if params.exponent != 1.0 {
            let e = params.exponent as f64;
            steps.push(TransformStep::Exponent([e, e, e, 1.0]));
        }
        if params.is_image_output {
            if let Some(step) = hdr_image_adjust { steps.push(step); }
        }
        if params.use_display_emulation {
            if let Some(extra) = emulation { steps.extend(extra); }
        } else if params.use_scope_space {
            steps.push(TransformStep::ScopeSpace {
                display: params.display.clone(), view: params.view.clone() });
        }
    } else {
        steps.push(TransformStep::ColorSpace {
            src: from, dst: "scene_linear".into() });
        steps.push(TransformStep::Matrix(XYZ_TO_REC709));
        steps.push(extended_srgb_step(untonemapped_target));
    }
    steps
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn look_bypass() {
        let steps = display_transform_steps("sRGB", "AgX", "Punchy",
            "scene_linear", Some("AgX Log"), false);
        assert_eq!(steps.len(), 2);
        match &steps[1] {
            TransformStep::DisplayView { src, looks_bypass, .. } => {
                assert_eq!(src, "AgX Log");
                assert!(*looks_bypass);
            }
            _ => panic!("expected display view"),
        }
        let steps = display_transform_steps("sRGB", "AgX", "None",
            "scene_linear", None, false);
        assert_eq!(steps.len(), 1);
    }
    #[test] fn processor_order() {
        let mut p = DisplayParameters::new("scene_linear", "sRGB", "Standard");
        p.scale = 2.0;
        p.exponent = 0.5;
        let steps = display_processor_steps(&p, None, None, false, None, None,
                                            TransferFunction::Srgb);
        assert!(matches!(steps[0], TransformStep::ColorSpace { .. }));
        assert!(matches!(steps[1], TransformStep::Matrix(_)));
        assert!(matches!(steps[3], TransformStep::Exponent(_)));
    }
    #[test] fn emulation_clamp_only() {
        let steps = display_emulation_steps(Gamut::Rec709, TransferFunction::Srgb,
            Some("sRGB"), false, true, TransferFunction::Srgb);
        assert_eq!(steps.len(), 1);
    }
}
