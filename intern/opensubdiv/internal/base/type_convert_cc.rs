//! Rust port of upstream Blender file `intern/opensubdiv/internal/base/type_convert.cc` (commit 7d892b4e).
//! Bridge logic over local stand-ins; OpenSubdiv/GPU library calls are
//! named omissions where STATUS says so. No upstream code copied.

pub const ORIGINAL_PATH: &str = "intern/opensubdiv/internal/base/type_convert.cc";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written";

//! Enum conversions; unknown values assert upstream and fall back to
//! Catmark / FVAR_LINEAR_NONE / VTX_BOUNDARY_EDGE_ONLY respectively.
//! Raw-integer entry points reproduce that fallback.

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

pub fn get_scheme_type_from_capi(t: SchemeTypeCapi) -> SchemeTypeOsd {
    match t {
        SchemeTypeCapi::Bilinear => SchemeTypeOsd::Bilinear,
        SchemeTypeCapi::Catmark => SchemeTypeOsd::Catmark,
        SchemeTypeCapi::Loop => SchemeTypeOsd::Loop,
    }
}
pub fn get_scheme_type_from_capi_raw(v: i32) -> SchemeTypeOsd {
    match v {
        0 => SchemeTypeOsd::Bilinear,
        2 => SchemeTypeOsd::Loop,
        // 1 and every unknown value (assert + Catmark fallback upstream).
        _ => SchemeTypeOsd::Catmark,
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
pub fn get_fvar_linear_interpolation_from_capi_raw(v: i32) -> FVarLinearInterpolationOsd {
    use FVarLinearInterpolationOsd as O;
    match v {
        1 => O::CornersOnly, 2 => O::CornersPlus1, 3 => O::CornersPlus2,
        4 => O::Boundaries, 5 => O::All,
        _ => O::None, // 0 and unknown (assert + NONE fallback)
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
pub fn get_vtx_boundary_interpolation_from_capi_raw(v: i32) -> VtxBoundaryInterpolationOsd {
    match v {
        0 => VtxBoundaryInterpolationOsd::None,
        2 => VtxBoundaryInterpolationOsd::EdgeAndCorner,
        _ => VtxBoundaryInterpolationOsd::EdgeOnly, // 1 and unknown fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_and_fallbacks() {
        for v in 0..=5 {
            let osd = get_fvar_linear_interpolation_from_capi_raw(v);
            assert_eq!(get_capi_fvar_linear_interpolation_from_osd(osd) as i32, v);
        }
        assert_eq!(get_scheme_type_from_capi_raw(99), SchemeTypeOsd::Catmark);
        assert_eq!(get_fvar_linear_interpolation_from_capi_raw(99),
                   FVarLinearInterpolationOsd::None);
        assert_eq!(get_vtx_boundary_interpolation_from_capi_raw(99),
                   VtxBoundaryInterpolationOsd::EdgeOnly);
    }
}
