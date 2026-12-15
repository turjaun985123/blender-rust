// Rust port of upstream Blender DNA header `DNA_movieclip_types.h` (makesdna).
//
// DNA structs are the on-disk `.blend` data definitions: field order and the
// explicit `_pad` members are preserved, and `#[repr(C)]` is used so layout
// intent (alignment/padding) matches the C++ definition. C++ pointers become
// `Option<Box<..>>` handles (`None` for null); in a `.blend` file these are
// stored as remapped addresses, not inline data. Enums are transparent
// newtypes over their C++ underlying type so flag combinations and values
// without a named variant stay representable, exactly as in C++.
// #![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_movieclip_types.h";
pub const ORIGINAL_LINES: usize = 197;
pub const STATUS: &str = "written-partial: embedded neighbour struct(s) as zero-size placeholders (layout/size not reproduced): ColorManagedColorspaceSettings, ID, MovieTracking, MovieTrackingMarker";

/// Build a fixed-size DNA char array from a byte string, zero-padded
/// (the C++ `char name[N] = "..."` initializer).
pub const fn dna_char_array<const N: usize>(s: &[u8]) -> [u8; N] {
    let mut out = [0u8; N];
    let mut i = 0;
    while i < s.len() && i < N { out[i] = s[i]; i += 1; }
    out
}

/// DNA intrusive doubly-linked list head (first/last node handles).
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBaseT<T> {
    pub first: Option<Box<T>>,
    pub last: Option<Box<T>>,
}
#[derive(Clone, Debug, Default, PartialEq)]
#[repr(C)]
pub struct ListBase {
    pub first: Option<Box<OpaqueListNode>>,
    pub last: Option<Box<OpaqueListNode>>,
}
/// Placeholder node type for the untyped `ListBase`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct OpaqueListNode { pub _placeholder: [u8; 0] }

// Neighbour types defined in other DNA headers, duplicated here as opaque
// placeholders so this file is self-contained (dedupe is a later phase).
// Pointer fields to them are handles; embedded ones do not reproduce the
// neighbour layout yet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct AnimData { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ColorManagedColorspaceSettings { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ID { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct ImBuf { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct MovieClipCache { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct MovieReader { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct MovieTracking { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct MovieTrackingMarker { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct MovieTrackingTrack { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct Texture { pub _placeholder: [u8; 0] }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(C)]
pub struct bGPdata { pub _placeholder: [u8; 0] }

/// DNA enum `eMovieClipProxy_Size` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMovieClipProxy_Size(pub i16);
impl eMovieClipProxy_Size {
    pub const MCLIP_PROXY_SIZE_25: Self = Self(((1 << 0)) as i16);
    pub const MCLIP_PROXY_SIZE_50: Self = Self(((1 << 1)) as i16);
    pub const MCLIP_PROXY_SIZE_75: Self = Self(((1 << 2)) as i16);
    pub const MCLIP_PROXY_SIZE_100: Self = Self(((1 << 3)) as i16);
    pub const MCLIP_PROXY_UNDISTORTED_SIZE_25: Self = Self(((1 << 4)) as i16);
    pub const MCLIP_PROXY_UNDISTORTED_SIZE_50: Self = Self(((1 << 5)) as i16);
    pub const MCLIP_PROXY_UNDISTORTED_SIZE_75: Self = Self(((1 << 6)) as i16);
    pub const MCLIP_PROXY_UNDISTORTED_SIZE_100: Self = Self(((1 << 7)) as i16);
}
impl core::ops::BitOr for eMovieClipProxy_Size { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMovieClipProxy_Size { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMovieClipProxy_Size { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMovieClipProxy_Size { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMovieClipProxy_Size { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMovieClipProxy_Size { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MovieClipSource` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MovieClipSource(pub i32);
impl MovieClipSource {
    pub const MCLIP_SRC_SEQUENCE: Self = Self((1) as i32);
    pub const MCLIP_SRC_MOVIE: Self = Self((2) as i32);
}
impl core::ops::BitOr for MovieClipSource { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MovieClipSource { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MovieClipSource { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MovieClipSource { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MovieClipSource { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MovieClipSource { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `MovieClipFlag` (C++ underlying type `int`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct MovieClipFlag(pub i32);
impl MovieClipFlag {
    pub const MCLIP_USE_PROXY: Self = Self(((1 << 0)) as i32);
    pub const MCLIP_USE_PROXY_CUSTOM_DIR: Self = Self(((1 << 1)) as i32);
    pub const MCLIP_DATA_EXPAND: Self = Self(((1 << 3)) as i32);
    pub const MCLIP_PROXY_FLAGS: Self = Self(((MovieClipFlag::MCLIP_USE_PROXY.0 | MovieClipFlag::MCLIP_USE_PROXY_CUSTOM_DIR.0)) as i32);
}
impl core::ops::BitOr for MovieClipFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for MovieClipFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for MovieClipFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for MovieClipFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for MovieClipFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for MovieClipFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMovieClipProxy_RenderSize` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMovieClipProxy_RenderSize(pub i16);
impl eMovieClipProxy_RenderSize {
    pub const MCLIP_PROXY_RENDER_SIZE_FULL: Self = Self((0) as i16);
    pub const MCLIP_PROXY_RENDER_SIZE_25: Self = Self((1) as i16);
    pub const MCLIP_PROXY_RENDER_SIZE_50: Self = Self((2) as i16);
    pub const MCLIP_PROXY_RENDER_SIZE_75: Self = Self((3) as i16);
    pub const MCLIP_PROXY_RENDER_SIZE_100: Self = Self((4) as i16);
}
impl core::ops::BitOr for eMovieClipProxy_RenderSize { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMovieClipProxy_RenderSize { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMovieClipProxy_RenderSize { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMovieClipProxy_RenderSize { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMovieClipProxy_RenderSize { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMovieClipProxy_RenderSize { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA enum `eMovieClipProxy_RenderFlag` (C++ underlying type `short`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct eMovieClipProxy_RenderFlag(pub i16);
impl eMovieClipProxy_RenderFlag {
    pub const MCLIP_PROXY_RENDER_UNDISTORT: Self = Self((1) as i16);
    pub const MCLIP_PROXY_RENDER_USE_FALLBACK_RENDER: Self = Self((2) as i16);
}
impl core::ops::BitOr for eMovieClipProxy_RenderFlag { type Output = Self; fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) } }
impl core::ops::BitAnd for eMovieClipProxy_RenderFlag { type Output = Self; fn bitand(self, rhs: Self) -> Self { Self(self.0 & rhs.0) } }
impl core::ops::BitXor for eMovieClipProxy_RenderFlag { type Output = Self; fn bitxor(self, rhs: Self) -> Self { Self(self.0 ^ rhs.0) } }
impl core::ops::Not for eMovieClipProxy_RenderFlag { type Output = Self; fn not(self) -> Self { Self(!self.0) } }
impl core::ops::BitOrAssign for eMovieClipProxy_RenderFlag { fn bitor_assign(&mut self, rhs: Self) { self.0 |= rhs.0; } }
impl core::ops::BitAndAssign for eMovieClipProxy_RenderFlag { fn bitand_assign(&mut self, rhs: Self) { self.0 &= rhs.0; } }

/// DNA struct `MovieClipUser`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MovieClipUser {
    pub framenr: i32,
    pub render_size: eMovieClipProxy_RenderSize,
    pub render_flag: eMovieClipProxy_RenderFlag,
}
impl Default for MovieClipUser {
    fn default() -> Self {
        Self {
            framenr: (1) as i32,
            render_size: eMovieClipProxy_RenderSize((eMovieClipProxy_RenderSize::MCLIP_PROXY_RENDER_SIZE_FULL.0) as i16),
            render_flag: eMovieClipProxy_RenderFlag(0),
        }
    }
}

/// DNA struct `MovieClipProxy`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MovieClipProxy {
    pub dir: [u8; 768],
    pub quality: i16,
    pub build_size_flag: eMovieClipProxy_Size,
}
impl Default for MovieClipProxy {
    fn default() -> Self {
        Self {
            dir: dna_char_array::<768>(b""),
            quality: (50) as i16,
            build_size_flag: eMovieClipProxy_Size((eMovieClipProxy_Size::MCLIP_PROXY_SIZE_25.0) as i16),
        }
    }
}

/// DNA struct `MovieClip_RuntimeGPUTexture`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct MovieClip_RuntimeGPUTexture {
    pub next: Option<Box<core::ffi::c_void>>,
    pub prev: Option<Box<core::ffi::c_void>>,
    pub user: MovieClipUser,
    pub gputexture: Option<Box<Texture>>,
}
impl Default for MovieClip_RuntimeGPUTexture {
    fn default() -> Self {
        Self {
            next: None,
            prev: None,
            user: Default::default(),
            gputexture: None,
        }
    }
}

/// DNA struct `MovieClip_Runtime`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MovieClip_Runtime {
    pub gputextures: ListBaseT<MovieClip_RuntimeGPUTexture>,
    pub last_update: u64,
}
impl Default for MovieClip_Runtime {
    fn default() -> Self {
        Self {
            gputextures: Default::default(),
            last_update: (0) as u64,
        }
    }
}

/// DNA struct `MovieClip`; field order and padding as in the original.
#[derive(Debug)]
#[repr(C)]
pub struct MovieClip {
    pub id: ID,
    pub adt: Option<Box<AnimData>>,
    pub filepath: [u8; 1024],
    pub source: MovieClipSource,
    pub lastsize: [i32; 2],
    pub aspx: f32,
    pub aspy: f32,
    pub _pad: i32,
    pub anim: Option<Box<MovieReader>>,
    pub cache: Option<Box<MovieClipCache>>,
    pub gpd: Option<Box<bGPdata>>,
    pub tracking: MovieTracking,
    pub tracking_context: Option<Box<core::ffi::c_void>>,
    pub proxy: MovieClipProxy,
    pub flag: MovieClipFlag,
    pub len: i32,
    pub start_frame: i32,
    pub frame_offset: i32,
    pub _pad1: i32,
    pub colorspace_settings: ColorManagedColorspaceSettings,
    pub runtime: MovieClip_Runtime,
}
impl MovieClip {
    /// ID type code (ID_MC = MAKE_ID2 in DNA_ID_enums.h).
    pub const ID_TYPE: i32 = 17229;
}
impl Default for MovieClip {
    fn default() -> Self {
        Self {
            id: Default::default(),
            adt: None,
            filepath: dna_char_array::<1024>(b""),
            source: MovieClipSource(0),
            lastsize: [0; 2],
            aspx: 1.0,
            aspy: 1.0,
            _pad: (0) as i32,
            anim: None,
            cache: None,
            gpd: None,
            tracking: Default::default(),
            tracking_context: None,
            proxy: Default::default(),
            flag: MovieClipFlag(0),
            len: (0) as i32,
            start_frame: (1) as i32,
            frame_offset: (0) as i32,
            _pad1: (0) as i32,
            colorspace_settings: Default::default(),
            runtime: Default::default(),
        }
    }
}

/// DNA struct `MovieClipScopes`; field order and padding as in the original.
#[derive(Clone, Debug, PartialEq)]
#[repr(C)]
pub struct MovieClipScopes {
    pub ok: i16,
    pub use_track_mask: i16,
    pub track_preview_height: i32,
    pub frame_width: i32,
    pub frame_height: i32,
    pub undist_marker: MovieTrackingMarker,
    pub track_search: Option<Box<ImBuf>>,
    pub track_preview: Option<Box<ImBuf>>,
    pub track_pos: [f32; 2],
    pub track_disabled: i16,
    pub track_locked: i16,
    pub scene_framenr: i32,
    pub track: Option<Box<MovieTrackingTrack>>,
    pub marker: Option<Box<MovieTrackingMarker>>,
    pub slide_scale: [f32; 2],
}
impl Default for MovieClipScopes {
    fn default() -> Self {
        Self {
            ok: (0) as i16,
            use_track_mask: (0) as i16,
            track_preview_height: (120) as i32,
            frame_width: (0) as i32,
            frame_height: (0) as i32,
            undist_marker: Default::default(),
            track_search: None,
            track_preview: None,
            track_pos: [0.0, 0.0],
            track_disabled: (0) as i16,
            track_locked: (0) as i16,
            scene_framenr: (0) as i32,
            track: None,
            marker: None,
            slide_scale: [0.0, 0.0],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = MovieClipUser::default();
        let _ = MovieClipProxy::default();
        let _ = MovieClip_RuntimeGPUTexture::default();
        let _ = MovieClip_Runtime::default();
        let _ = MovieClip::default();
        let _ = MovieClipScopes::default();
    }
    #[test]
    fn enum_values_match_original() {
        assert_eq!(eMovieClipProxy_Size::MCLIP_PROXY_SIZE_25.0, 1 as i16);
        assert_eq!(eMovieClipProxy_Size::MCLIP_PROXY_SIZE_50.0, 2 as i16);
        assert_eq!(eMovieClipProxy_Size::MCLIP_PROXY_SIZE_75.0, 4 as i16);
        assert_eq!(MovieClipSource::MCLIP_SRC_SEQUENCE.0, 1 as i32);
        assert_eq!(MovieClipSource::MCLIP_SRC_MOVIE.0, 2 as i32);
        assert_eq!(MovieClipFlag::MCLIP_USE_PROXY.0, 1 as i32);
        assert_eq!(MovieClipFlag::MCLIP_USE_PROXY_CUSTOM_DIR.0, 2 as i32);
        assert_eq!(MovieClipFlag::MCLIP_DATA_EXPAND.0, 8 as i32);
        assert_eq!(eMovieClipProxy_RenderSize::MCLIP_PROXY_RENDER_SIZE_FULL.0, 0 as i16);
        assert_eq!(eMovieClipProxy_RenderSize::MCLIP_PROXY_RENDER_SIZE_25.0, 1 as i16);
        assert_eq!(eMovieClipProxy_RenderSize::MCLIP_PROXY_RENDER_SIZE_50.0, 2 as i16);
        assert_eq!(eMovieClipProxy_RenderFlag::MCLIP_PROXY_RENDER_UNDISTORT.0, 1 as i16);
        assert_eq!(eMovieClipProxy_RenderFlag::MCLIP_PROXY_RENDER_USE_FALLBACK_RENDER.0, 2 as i16);
    }
}

// manual Clone/PartialEq (c_void fields): tools/fix_dna_clone_eq.py
impl Clone for MovieClip_RuntimeGPUTexture {
    fn clone(&self) -> Self {
        Self { next: None, prev: None, user: self.user.clone(), gputexture: self.gputexture.clone() }
    }
}
impl PartialEq for MovieClip_RuntimeGPUTexture {
    fn eq(&self, other: &Self) -> bool {
        match (&self.next, &other.next) { (None, None) => true, (Some(a), Some(b)) => (&**a as *const core::ffi::c_void) == (&**b as *const core::ffi::c_void), _ => false } && match (&self.prev, &other.prev) { (None, None) => true, (Some(a), Some(b)) => (&**a as *const core::ffi::c_void) == (&**b as *const core::ffi::c_void), _ => false } && self.user == other.user && self.gputexture == other.gputexture
    }
}
impl Clone for MovieClip {
    fn clone(&self) -> Self {
        Self { id: self.id.clone(), adt: self.adt.clone(), filepath: self.filepath.clone(), source: self.source.clone(), lastsize: self.lastsize.clone(), aspx: self.aspx.clone(), aspy: self.aspy.clone(), _pad: self._pad.clone(), anim: self.anim.clone(), cache: self.cache.clone(), gpd: self.gpd.clone(), tracking: self.tracking.clone(), tracking_context: None, proxy: self.proxy.clone(), flag: self.flag.clone(), len: self.len.clone(), start_frame: self.start_frame.clone(), frame_offset: self.frame_offset.clone(), _pad1: self._pad1.clone(), colorspace_settings: self.colorspace_settings.clone(), runtime: self.runtime.clone() }
    }
}
impl PartialEq for MovieClip {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && self.adt == other.adt && self.filepath == other.filepath && self.source == other.source && self.lastsize == other.lastsize && self.aspx == other.aspx && self.aspy == other.aspy && self._pad == other._pad && self.anim == other.anim && self.cache == other.cache && self.gpd == other.gpd && self.tracking == other.tracking && match (&self.tracking_context, &other.tracking_context) { (None, None) => true, (Some(a), Some(b)) => core::ptr::eq(&**a, &**b), _ => false } && self.proxy == other.proxy && self.flag == other.flag && self.len == other.len && self.start_frame == other.start_frame && self.frame_offset == other.frame_offset && self._pad1 == other._pad1 && self.colorspace_settings == other.colorspace_settings && self.runtime == other.runtime
    }
}
