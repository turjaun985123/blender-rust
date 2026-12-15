//! Rust port of upstream Blender file `source/blender/makesdna/DNA_view3d_enums.h` (DNA type definitions).
//!
//! Field order and types mirror the original so the .blend DNA layout
//! stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
//! for runtime links (never serialized as-is), enums as their underlying
//! integer type plus named constants holding the serialized values.
//! `char` arrays are byte arrays (`[u8; N]`), as in the file format.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_view3d_enums.h";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

/// Build a fixed-size byte array from a string literal (NUL padded),
/// mirroring a C `char name[N] = "..."` initializer.
pub const fn dna_str<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < N { out[i] = bytes[i]; i += 1; }
    out
}

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eV3DOffscreenDrawFlag = i32;
pub const V3D_OFSDRAW_NONE: eV3DOffscreenDrawFlag = ((0)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_SHOW_ANNOTATION: eV3DOffscreenDrawFlag = ((1 << 0)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_OVERRIDE_SCENE_SETTINGS: eV3DOffscreenDrawFlag = ((1 << 1)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_SHOW_GRIDFLOOR: eV3DOffscreenDrawFlag = ((1 << 2)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_SHOW_SELECTION: eV3DOffscreenDrawFlag = ((1 << 3)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_XR_SHOW_CONTROLLERS: eV3DOffscreenDrawFlag = ((1 << 4)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_XR_SHOW_CUSTOM_OVERLAYS: eV3DOffscreenDrawFlag = ((1 << 5)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_SHOW_OBJECT_EXTRAS: eV3DOffscreenDrawFlag = ((1 << 6)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_XR_SHOW_PASSTHROUGH: eV3DOffscreenDrawFlag = ((1 << 7)) as eV3DOffscreenDrawFlag;
pub const V3D_OFSDRAW_NO_WORLD_BACKGROUND_OVERRIDE: eV3DOffscreenDrawFlag = ((1 << 8)) as eV3DOffscreenDrawFlag;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eV3DShadingLightingMode = u8;
pub const V3D_LIGHTING_FLAT: eV3DShadingLightingMode = (0) as eV3DShadingLightingMode;
pub const V3D_LIGHTING_STUDIO: eV3DShadingLightingMode = (1) as eV3DShadingLightingMode;
pub const V3D_LIGHTING_MATCAP: eV3DShadingLightingMode = (2) as eV3DShadingLightingMode;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eV3DShadingColorType = u8;
pub const V3D_SHADING_MATERIAL_COLOR: eV3DShadingColorType = (0) as eV3DShadingColorType;
pub const V3D_SHADING_RANDOM_COLOR: eV3DShadingColorType = (1) as eV3DShadingColorType;
pub const V3D_SHADING_SINGLE_COLOR: eV3DShadingColorType = (2) as eV3DShadingColorType;
pub const V3D_SHADING_TEXTURE_COLOR: eV3DShadingColorType = (3) as eV3DShadingColorType;
pub const V3D_SHADING_OBJECT_COLOR: eV3DShadingColorType = (4) as eV3DShadingColorType;
pub const V3D_SHADING_VERTEX_COLOR: eV3DShadingColorType = (5) as eV3DShadingColorType;

/// Stored as `u8` in DNA; values below are the serialized discriminants.
pub type eV3DShadingBackgroundType = u8;
pub const V3D_SHADING_BACKGROUND_THEME: eV3DShadingBackgroundType = (0) as eV3DShadingBackgroundType;
pub const V3D_SHADING_BACKGROUND_WORLD: eV3DShadingBackgroundType = (1) as eV3DShadingBackgroundType;
pub const V3D_SHADING_BACKGROUND_VIEWPORT: eV3DShadingBackgroundType = (2) as eV3DShadingBackgroundType;


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        assert_eq!(V3D_OFSDRAW_NONE, ((0)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_SHOW_ANNOTATION, ((1 << 0)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_OVERRIDE_SCENE_SETTINGS, ((1 << 1)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_SHOW_GRIDFLOOR, ((1 << 2)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_SHOW_SELECTION, ((1 << 3)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_XR_SHOW_CONTROLLERS, ((1 << 4)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_XR_SHOW_CUSTOM_OVERLAYS, ((1 << 5)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_SHOW_OBJECT_EXTRAS, ((1 << 6)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_XR_SHOW_PASSTHROUGH, ((1 << 7)) as eV3DOffscreenDrawFlag);
        assert_eq!(V3D_OFSDRAW_NO_WORLD_BACKGROUND_OVERRIDE, ((1 << 8)) as eV3DOffscreenDrawFlag);
        let _: eV3DOffscreenDrawFlag = Default::default();
        assert_eq!(V3D_LIGHTING_FLAT, (0) as eV3DShadingLightingMode);
        assert_eq!(V3D_LIGHTING_STUDIO, (1) as eV3DShadingLightingMode);
        assert_eq!(V3D_LIGHTING_MATCAP, (2) as eV3DShadingLightingMode);
        let _: eV3DShadingLightingMode = Default::default();
        assert_eq!(V3D_SHADING_MATERIAL_COLOR, (0) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_RANDOM_COLOR, (1) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_SINGLE_COLOR, (2) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_TEXTURE_COLOR, (3) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_OBJECT_COLOR, (4) as eV3DShadingColorType);
        assert_eq!(V3D_SHADING_VERTEX_COLOR, (5) as eV3DShadingColorType);
        let _: eV3DShadingColorType = Default::default();
        assert_eq!(V3D_SHADING_BACKGROUND_THEME, (0) as eV3DShadingBackgroundType);
        assert_eq!(V3D_SHADING_BACKGROUND_WORLD, (1) as eV3DShadingBackgroundType);
        assert_eq!(V3D_SHADING_BACKGROUND_VIEWPORT, (2) as eV3DShadingBackgroundType);
        let _: eV3DShadingBackgroundType = Default::default();
    }
}
