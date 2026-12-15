//! Converter cleanup and settings-to-OpenSubdiv enum translation.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/subdiv_converter.cc";
pub const ORIGINAL_LINES: u32 = 57;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VtxBoundaryInterpolation { None = 0, EdgeOnly = 1, EdgeAndCorner = 2 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FVarLinearInterpolation {
    None = 0, CornersOnly = 1, CornersAndJunctions = 2,
    CornersJunctionsAndConcave = 3, Boundaries = 4, All = 5,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub is_simple: bool,
    pub is_adaptive: bool,
    pub level: i32,
    pub use_creases: bool,
    pub vtx_boundary_interpolation: VtxBoundaryInterpolation,
    pub fvar_linear_interpolation: FVarLinearInterpolation,
}
/// OpenSubdiv C-API values (opensubdiv_capi_type.hh), in declaration order.
pub const OSD_VTX_BOUNDARY_NONE: i32 = 0;
pub const OSD_VTX_BOUNDARY_EDGE_ONLY: i32 = 1;
pub const OSD_VTX_BOUNDARY_EDGE_AND_CORNER: i32 = 2;
pub const OSD_FVAR_LINEAR_INTERPOLATION_NONE: i32 = 0;
pub const OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_ONLY: i32 = 1;
pub const OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_PLUS1: i32 = 2;
pub const OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_PLUS2: i32 = 3;
pub const OSD_FVAR_LINEAR_INTERPOLATION_BOUNDARIES: i32 = 4;
pub const OSD_FVAR_LINEAR_INTERPOLATION_ALL: i32 = 5;
pub const OSD_SCHEME_BILINEAR: i32 = 0;
pub const OSD_SCHEME_CATMARK: i32 = 1;
pub const OSD_SCHEME_LOOP: i32 = 2;

/// Converter with an optional user-data cleanup callback, mirroring the
/// C++ `freeUserData` function pointer.
pub struct OpenSubdivConverter {
    pub free_user_data: Option<Box<dyn FnMut(&mut OpenSubdivConverter)>>,
    pub user_data: Option<Box<dyn std::any::Any>>,
}

impl OpenSubdivConverter {
    pub fn new() -> Self { Self { free_user_data: None, user_data: None } }
}

/// Run the user-data cleanup if one was installed. The converter itself
/// is not freed, matching upstream ownership.
pub fn converter_free(converter: &mut OpenSubdivConverter) {
    if let Some(mut free) = converter.free_user_data.take() {
        free(converter);
    }
    converter.user_data = None;
}

pub fn converter_vtx_boundary_interpolation_from_settings(settings: &Settings) -> i32 {
    match settings.vtx_boundary_interpolation {
        VtxBoundaryInterpolation::None => OSD_VTX_BOUNDARY_NONE,
        VtxBoundaryInterpolation::EdgeOnly => OSD_VTX_BOUNDARY_EDGE_ONLY,
        VtxBoundaryInterpolation::EdgeAndCorner => OSD_VTX_BOUNDARY_EDGE_AND_CORNER,
    }
}

pub fn converter_fvar_linear_from_settings(settings: &Settings) -> i32 {
    match settings.fvar_linear_interpolation {
        FVarLinearInterpolation::None => OSD_FVAR_LINEAR_INTERPOLATION_NONE,
        FVarLinearInterpolation::CornersOnly => OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_ONLY,
        FVarLinearInterpolation::CornersAndJunctions => OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_PLUS1,
        FVarLinearInterpolation::CornersJunctionsAndConcave =>
            OSD_FVAR_LINEAR_INTERPOLATION_CORNERS_PLUS2,
        FVarLinearInterpolation::Boundaries => OSD_FVAR_LINEAR_INTERPOLATION_BOUNDARIES,
        FVarLinearInterpolation::All => OSD_FVAR_LINEAR_INTERPOLATION_ALL,
    }
}

/// Raw-value variants: unknown values fall back like the upstream
/// assert-and-default paths (edge-only / none).
pub fn vtx_boundary_from_raw(value: i32) -> i32 {
    match value { 0 => OSD_VTX_BOUNDARY_NONE, 2 => OSD_VTX_BOUNDARY_EDGE_AND_CORNER,
                  _ => OSD_VTX_BOUNDARY_EDGE_ONLY }
}
pub fn fvar_linear_from_raw(value: i32) -> i32 {
    match value { 1..=5 => value, _ => OSD_FVAR_LINEAR_INTERPOLATION_NONE }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mappings_and_free_callback() {
        let s = Settings { is_simple: true, is_adaptive: false, level: 1, use_creases: false,
            vtx_boundary_interpolation: VtxBoundaryInterpolation::None,
            fvar_linear_interpolation: FVarLinearInterpolation::All };
        assert_eq!(converter_vtx_boundary_interpolation_from_settings(&s), 0);
        assert_eq!(converter_fvar_linear_from_settings(&s), 5);
        assert_eq!(vtx_boundary_from_raw(99), OSD_VTX_BOUNDARY_EDGE_ONLY);
        assert_eq!(fvar_linear_from_raw(99), OSD_FVAR_LINEAR_INTERPOLATION_NONE);
        let mut conv = OpenSubdivConverter::new();
        conv.user_data = Some(Box::new(42i32));
        conv.free_user_data = Some(Box::new(|c: &mut OpenSubdivConverter| { c.user_data = None; }));
        converter_free(&mut conv);
        assert!(conv.user_data.is_none() && conv.free_user_data.is_none());
        converter_free(&mut conv); // second free is a no-op
    }
}
