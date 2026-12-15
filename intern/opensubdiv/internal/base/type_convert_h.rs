//! Rust port of upstream Blender file `intern/opensubdiv/internal/base/type_convert.h` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/base/type_convert.h";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

//! Declarations for C-API <-> OpenSubdiv enum conversion.

/// C-API scheme enum (opensubdiv_capi_type.hh values, in order).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SchemeTypeCapi { Bilinear = 0, Catmark = 1, Loop = 2 }
/// OpenSubdiv Sdc::SchemeType stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SchemeTypeOsd { Bilinear, Catmark, Loop }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum FVarLinearInterpolationCapi {
    None = 0, CornersOnly = 1, CornersPlus1 = 2, CornersPlus2 = 3, Boundaries = 4, All = 5,
}
/// OpenSubdiv Sdc::Options::FVarLinearInterpolation stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FVarLinearInterpolationOsd {
    None, CornersOnly, CornersPlus1, CornersPlus2, Boundaries, All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum VtxBoundaryInterpolationCapi { None = 0, EdgeOnly = 1, EdgeAndCorner = 2 }
/// OpenSubdiv Sdc::Options::VtxBoundaryInterpolation stand-in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VtxBoundaryInterpolationOsd { None, EdgeOnly, EdgeAndCorner }

// Definitions mirror type_convert_cc so this header is usable standalone.
pub fn get_scheme_type_from_capi(t: SchemeTypeCapi) -> SchemeTypeOsd {
    match t {
        SchemeTypeCapi::Bilinear => SchemeTypeOsd::Bilinear,
        SchemeTypeCapi::Catmark => SchemeTypeOsd::Catmark,
        SchemeTypeCapi::Loop => SchemeTypeOsd::Loop,
    }
}
pub fn get_fvar_linear_interpolation_from_capi(
    i: FVarLinearInterpolationCapi) -> FVarLinearInterpolationOsd {
    use FVarLinearInterpolationCapi as C;
    use FVarLinearInterpolationOsd as O;
    match i {
        C::None => O::None, C::CornersOnly => O::CornersOnly,
        C::CornersPlus1 => O::CornersPlus1, C::CornersPlus2 => O::CornersPlus2,
        C::Boundaries => O::Boundaries, C::All => O::All,
    }
}
pub fn get_capi_fvar_linear_interpolation_from_osd(
    i: FVarLinearInterpolationOsd) -> FVarLinearInterpolationCapi {
    use FVarLinearInterpolationCapi as C;
    use FVarLinearInterpolationOsd as O;
    match i {
        O::None => C::None, O::CornersOnly => C::CornersOnly,
        O::CornersPlus1 => C::CornersPlus1, O::CornersPlus2 => C::CornersPlus2,
        O::Boundaries => C::Boundaries, O::All => C::All,
    }
}
pub fn get_vtx_boundary_interpolation_from_capi(
    i: VtxBoundaryInterpolationCapi) -> VtxBoundaryInterpolationOsd {
    match i {
        VtxBoundaryInterpolationCapi::None => VtxBoundaryInterpolationOsd::None,
        VtxBoundaryInterpolationCapi::EdgeOnly => VtxBoundaryInterpolationOsd::EdgeOnly,
        VtxBoundaryInterpolationCapi::EdgeAndCorner =>
            VtxBoundaryInterpolationOsd::EdgeAndCorner,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conversions() {
        assert_eq!(get_scheme_type_from_capi(SchemeTypeCapi::Loop), SchemeTypeOsd::Loop);
        assert_eq!(get_capi_fvar_linear_interpolation_from_osd(
            get_fvar_linear_interpolation_from_capi(
                FVarLinearInterpolationCapi::CornersPlus2)),
            FVarLinearInterpolationCapi::CornersPlus2);
    }
}
