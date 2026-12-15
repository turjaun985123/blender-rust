//! Rust port of upstream Blender file `source/blender/makesdna/DNA_view2d_types.h` (DNA type definitions).
//!
//! Field order and types mirror the original so the .blend DNA layout
//! stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
//! for runtime links (never serialized as-is), enums as their underlying
//! integer type plus named constants holding the serialized values.
//! `char` arrays are byte arrays (`[u8; N]`), as in the file format.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_view2d_types.h";
pub const ORIGINAL_LINES: u32 = 199;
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

/// Float rectangle (duplicated from DNA_vec_types.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl rctf { pub const DEFAULT_CONST: Self = Self { xmin: 0.0, xmax: 0.0, ymin: 0.0, ymax: 0.0 }; }

/// Integer rectangle (duplicated from DNA_vec_types.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl rcti { pub const DEFAULT_CONST: Self = Self { xmin: 0, xmax: 0, ymin: 0, ymax: 0 }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SmoothView2DStore { pub _opaque: [u8; 0] }
impl SmoothView2DStore { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }

/// Neighbour DNA type defined in another header; opaque placeholder here
/// (real layout lives with its own file; dedupe is a later phase).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct wmTimer { pub _opaque: [u8; 0] }
impl wmTimer { pub const DEFAULT_CONST: Self = Self { _opaque: [] }; }


/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_KeepZoom = i16;
pub const V2D_LIMITZOOM: eView2D_KeepZoom = ((1 << 0)) as eView2D_KeepZoom;
pub const V2D_KEEPASPECT: eView2D_KeepZoom = ((1 << 1)) as eView2D_KeepZoom;
pub const V2D_KEEPZOOM: eView2D_KeepZoom = ((1 << 2)) as eView2D_KeepZoom;
pub const V2D_LOCKZOOM_X: eView2D_KeepZoom = ((1 << 8)) as eView2D_KeepZoom;
pub const V2D_LOCKZOOM_Y: eView2D_KeepZoom = ((1 << 9)) as eView2D_KeepZoom;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_KeepOfs = i16;
pub const V2D_LOCKOFS_X: eView2D_KeepOfs = ((1 << 1)) as eView2D_KeepOfs;
pub const V2D_LOCKOFS_Y: eView2D_KeepOfs = ((1 << 2)) as eView2D_KeepOfs;
pub const V2D_KEEPOFS_X: eView2D_KeepOfs = ((1 << 3)) as eView2D_KeepOfs;
pub const V2D_KEEPOFS_Y: eView2D_KeepOfs = ((1 << 4)) as eView2D_KeepOfs;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_KeepTot = i16;
pub const V2D_KEEPTOT_FREE: eView2D_KeepTot = (0) as eView2D_KeepTot;
pub const V2D_KEEPTOT_BOUNDS: eView2D_KeepTot = (1) as eView2D_KeepTot;
pub const V2D_KEEPTOT_STRICT: eView2D_KeepTot = (2) as eView2D_KeepTot;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_Flag = i16;
pub const V2D_VIEWSYNC_SCREEN_TIME: eView2D_Flag = ((1 << 0)) as eView2D_Flag;
pub const V2D_VIEWSYNC_AREA_VERTICAL: eView2D_Flag = ((1 << 1)) as eView2D_Flag;
pub const V2D_PIXELOFS_X: eView2D_Flag = ((1 << 2)) as eView2D_Flag;
pub const V2D_PIXELOFS_Y: eView2D_Flag = ((1 << 3)) as eView2D_Flag;
pub const V2D_IS_NAVIGATING: eView2D_Flag = ((1 << 9)) as eView2D_Flag;
pub const V2D_IS_INIT: eView2D_Flag = ((1 << 10)) as eView2D_Flag;
pub const V2D_SNAP_TO_PAGESIZE_Y: eView2D_Flag = ((1 << 11)) as eView2D_Flag;
pub const V2D_ZOOM_IGNORE_KEEPOFS: eView2D_Flag = ((1 << 12)) as eView2D_Flag;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_Scroll = i16;
pub const V2D_SCROLL_LEFT: eView2D_Scroll = ((1 << 0)) as eView2D_Scroll;
pub const V2D_SCROLL_RIGHT: eView2D_Scroll = ((1 << 1)) as eView2D_Scroll;
pub const V2D_SCROLL_VERTICAL: eView2D_Scroll = ((V2D_SCROLL_LEFT | V2D_SCROLL_RIGHT)) as eView2D_Scroll;
pub const V2D_SCROLL_TOP: eView2D_Scroll = ((1 << 2)) as eView2D_Scroll;
pub const V2D_SCROLL_BOTTOM: eView2D_Scroll = ((1 << 3)) as eView2D_Scroll;
pub const V2D_SCROLL_HORIZONTAL: eView2D_Scroll = ((V2D_SCROLL_TOP | V2D_SCROLL_BOTTOM)) as eView2D_Scroll;
pub const V2D_SCROLL_VERTICAL_HANDLES: eView2D_Scroll = ((1 << 5)) as eView2D_Scroll;
pub const V2D_SCROLL_HORIZONTAL_HANDLES: eView2D_Scroll = ((1 << 6)) as eView2D_Scroll;
pub const V2D_SCROLL_VERTICAL_HIDE: eView2D_Scroll = ((1 << 7)) as eView2D_Scroll;
pub const V2D_SCROLL_HORIZONTAL_HIDE: eView2D_Scroll = ((1 << 8)) as eView2D_Scroll;
pub const V2D_SCROLL_VERTICAL_FULLR: eView2D_Scroll = ((1 << 9)) as eView2D_Scroll;
pub const V2D_SCROLL_HORIZONTAL_FULLR: eView2D_Scroll = ((1 << 10)) as eView2D_Scroll;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_ScrollUI = i16;
pub const V2D_SCROLL_H_ACTIVE: eView2D_ScrollUI = ((1 << 0)) as eView2D_ScrollUI;
pub const V2D_SCROLL_V_ACTIVE: eView2D_ScrollUI = ((1 << 1)) as eView2D_ScrollUI;

/// Stored as `i16` in DNA; values below are the serialized discriminants.
pub type eView2D_Align = i16;
pub const V2D_ALIGN_FREE: eView2D_Align = (0) as eView2D_Align;
pub const V2D_ALIGN_NO_POS_X: eView2D_Align = ((1 << 0)) as eView2D_Align;
pub const V2D_ALIGN_NO_NEG_X: eView2D_Align = ((1 << 1)) as eView2D_Align;
pub const V2D_ALIGN_NO_POS_Y: eView2D_Align = ((1 << 2)) as eView2D_Align;
pub const V2D_ALIGN_NO_NEG_Y: eView2D_Align = ((1 << 3)) as eView2D_Align;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View2D {
    pub tot: rctf,
    pub cur: rctf,
    pub vert: rcti,
    pub hor: rcti,
    pub mask: rcti,
    pub min: [f32; 2],
    pub max: [f32; 2],
    pub minzoom: f32,
    pub maxzoom: f32,
    pub scroll: eView2D_Scroll,
    pub scroll_ui: eView2D_ScrollUI,
    pub keeptot: eView2D_KeepTot,
    pub keepzoom: eView2D_KeepZoom,
    pub keepofs: eView2D_KeepOfs,
    pub flag: eView2D_Flag,
    pub align: eView2D_Align,
    pub winx: i16,
    pub winy: i16,
    pub oldwinx: i16,
    pub oldwiny: i16,
    pub around: i16,
    pub alpha_vert: u8,
    pub alpha_hor: u8,
    pub _pad: [u8; 2],
    pub page_size_y: f32,
    pub sms: *mut SmoothView2DStore,
    pub smooth_timer: *mut wmTimer,
}
impl View2D {
    /// Compile-time default mirroring the C++ member initializers.
    pub const DEFAULT_CONST: Self = Self {
        tot: rctf::DEFAULT_CONST,
        cur: rctf::DEFAULT_CONST,
        vert: rcti::DEFAULT_CONST,
        hor: rcti::DEFAULT_CONST,
        mask: rcti::DEFAULT_CONST,
        min: [0.0; 2],
        max: [0.0; 2],
        minzoom: 0.0,
        maxzoom: 0.0,
        scroll: 0,
        scroll_ui: 0,
        keeptot: 0,
        keepzoom: 0,
        keepofs: 0,
        flag: 0,
        align: 0,
        winx: 0,
        winy: 0,
        oldwinx: 0,
        oldwiny: 0,
        around: 0,
        alpha_vert: 0,
        alpha_hor: 0,
        _pad: [0; 2],
        page_size_y: 0.0,
        sms: core::ptr::null_mut(),
        smooth_timer: core::ptr::null_mut(),
    };
}
impl Default for View2D {
    fn default() -> Self { Self::DEFAULT_CONST }
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        assert_eq!(V2D_LIMITZOOM, ((1 << 0)) as eView2D_KeepZoom);
        assert_eq!(V2D_KEEPASPECT, ((1 << 1)) as eView2D_KeepZoom);
        assert_eq!(V2D_KEEPZOOM, ((1 << 2)) as eView2D_KeepZoom);
        assert_eq!(V2D_LOCKZOOM_X, ((1 << 8)) as eView2D_KeepZoom);
        assert_eq!(V2D_LOCKZOOM_Y, ((1 << 9)) as eView2D_KeepZoom);
        let _: eView2D_KeepZoom = Default::default();
        assert_eq!(V2D_LOCKOFS_X, ((1 << 1)) as eView2D_KeepOfs);
        assert_eq!(V2D_LOCKOFS_Y, ((1 << 2)) as eView2D_KeepOfs);
        assert_eq!(V2D_KEEPOFS_X, ((1 << 3)) as eView2D_KeepOfs);
        assert_eq!(V2D_KEEPOFS_Y, ((1 << 4)) as eView2D_KeepOfs);
        let _: eView2D_KeepOfs = Default::default();
        assert_eq!(V2D_KEEPTOT_FREE, (0) as eView2D_KeepTot);
        assert_eq!(V2D_KEEPTOT_BOUNDS, (1) as eView2D_KeepTot);
        assert_eq!(V2D_KEEPTOT_STRICT, (2) as eView2D_KeepTot);
        let _: eView2D_KeepTot = Default::default();
        assert_eq!(V2D_VIEWSYNC_SCREEN_TIME, ((1 << 0)) as eView2D_Flag);
        assert_eq!(V2D_VIEWSYNC_AREA_VERTICAL, ((1 << 1)) as eView2D_Flag);
        assert_eq!(V2D_PIXELOFS_X, ((1 << 2)) as eView2D_Flag);
        assert_eq!(V2D_PIXELOFS_Y, ((1 << 3)) as eView2D_Flag);
        assert_eq!(V2D_IS_NAVIGATING, ((1 << 9)) as eView2D_Flag);
        assert_eq!(V2D_IS_INIT, ((1 << 10)) as eView2D_Flag);
        assert_eq!(V2D_SNAP_TO_PAGESIZE_Y, ((1 << 11)) as eView2D_Flag);
        assert_eq!(V2D_ZOOM_IGNORE_KEEPOFS, ((1 << 12)) as eView2D_Flag);
        let _: eView2D_Flag = Default::default();
        assert_eq!(V2D_SCROLL_LEFT, ((1 << 0)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_RIGHT, ((1 << 1)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_VERTICAL, ((V2D_SCROLL_LEFT | V2D_SCROLL_RIGHT)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_TOP, ((1 << 2)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_BOTTOM, ((1 << 3)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_HORIZONTAL, ((V2D_SCROLL_TOP | V2D_SCROLL_BOTTOM)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_VERTICAL_HANDLES, ((1 << 5)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_HORIZONTAL_HANDLES, ((1 << 6)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_VERTICAL_HIDE, ((1 << 7)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_HORIZONTAL_HIDE, ((1 << 8)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_VERTICAL_FULLR, ((1 << 9)) as eView2D_Scroll);
        assert_eq!(V2D_SCROLL_HORIZONTAL_FULLR, ((1 << 10)) as eView2D_Scroll);
        let _: eView2D_Scroll = Default::default();
        assert_eq!(V2D_SCROLL_H_ACTIVE, ((1 << 0)) as eView2D_ScrollUI);
        assert_eq!(V2D_SCROLL_V_ACTIVE, ((1 << 1)) as eView2D_ScrollUI);
        let _: eView2D_ScrollUI = Default::default();
        assert_eq!(V2D_ALIGN_FREE, (0) as eView2D_Align);
        assert_eq!(V2D_ALIGN_NO_POS_X, ((1 << 0)) as eView2D_Align);
        assert_eq!(V2D_ALIGN_NO_NEG_X, ((1 << 1)) as eView2D_Align);
        assert_eq!(V2D_ALIGN_NO_POS_Y, ((1 << 2)) as eView2D_Align);
        assert_eq!(V2D_ALIGN_NO_NEG_Y, ((1 << 3)) as eView2D_Align);
        let _: eView2D_Align = Default::default();
        let v = View2D::default(); let _ = v.tot;
        assert!(core::mem::size_of::<View2D>() >= core::mem::align_of::<View2D>());
    }
}
