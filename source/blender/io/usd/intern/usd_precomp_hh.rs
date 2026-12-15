//! Rust counterpart of upstream `usd_precomp.hh`: the precompiled-header
//! include list. Rust has no PCH, so the list is kept as inspectable data.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_precomp.hh";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderCategory {
    UsdCore,
    UsdGeom,
    UsdShade,
    Hydra,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PrecompiledHeader {
    pub include_path: &'static str,
    pub category: HeaderCategory,
}

/// The upstream include list, in order.
pub const PRECOMPILED_HEADERS: &[PrecompiledHeader] = &[
    PrecompiledHeader { include_path: "pxr/pxr.h", category: HeaderCategory::UsdCore },
    PrecompiledHeader { include_path: "pxr/usd/usd/object.h", category: HeaderCategory::UsdCore },
    PrecompiledHeader { include_path: "pxr/usd/usd/prim.h", category: HeaderCategory::UsdCore },
    PrecompiledHeader { include_path: "pxr/usd/usd/primData.h", category: HeaderCategory::UsdCore },
    PrecompiledHeader { include_path: "pxr/usd/usdGeom/xformable.h", category: HeaderCategory::UsdGeom },
    PrecompiledHeader { include_path: "pxr/usd/usdShade/material.h", category: HeaderCategory::UsdShade },
    PrecompiledHeader { include_path: "pxr/imaging/hd/sceneDelegate.h", category: HeaderCategory::Hydra },
    PrecompiledHeader { include_path: "pxr/imaging/hd/tokens.h", category: HeaderCategory::Hydra },
];

pub fn headers_in_category(category: HeaderCategory) -> Vec<&'static str> {
    PRECOMPILED_HEADERS.iter().filter(|h| h.category == category).map(|h| h.include_path).collect()
}

pub fn is_precompiled(include_path: &str) -> bool {
    PRECOMPILED_HEADERS.iter().any(|h| h.include_path == include_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn header_list() {
        assert_eq!(PRECOMPILED_HEADERS.len(), 8);
        assert!(is_precompiled("pxr/usd/usd/prim.h"));
        assert!(!is_precompiled("pxr/usd/usdGeom/mesh.h"));
        assert_eq!(headers_in_category(HeaderCategory::Hydra).len(), 2);
    }
}
