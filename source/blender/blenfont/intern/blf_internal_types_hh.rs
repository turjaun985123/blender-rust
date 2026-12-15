//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_internal_types.hh`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Internal types: fixed-point pixel math, glyph/cache/font records,
//! batch state, kerning cache, font metrics. FreeType/GPU/OCIO handles
//! are stand-in ids; operations on them are recorded actions elsewhere.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_internal_types.hh";
pub const ORIGINAL_LINES: u32 = 462;
pub const STATUS: &str = "written-partial: FT_Face/FT_MM_Var/gpu::Texture/Batch/StorageBuf and OCIO ColorSpace are opaque stand-in ids, not live handles";

use std::collections::HashMap;
use std::sync::atomic::AtomicU32;

pub const BLF_VARIATIONS_MAX: usize = 16;
pub const BLF_BATCH_DRAW_LEN_MAX: usize = 128;
pub const KERNING_CACHE_TABLE_SIZE: usize = 128;
pub const KERNING_ENTRY_UNSET: i32 = i32::MAX;

pub const fn make_dvar_tag(a: u8, b: u8, c: u8, d: u8) -> u32 {
    ((a as u32) << 24) | ((b as u32) << 16) | ((c as u32) << 8) | (d as u32)
}
pub const BLF_VARIATION_AXIS_WEIGHT: u32 = make_dvar_tag(b'w', b'g', b'h', b't');
pub const BLF_VARIATION_AXIS_SLANT: u32 = make_dvar_tag(b's', b'l', b'n', b't');
pub const BLF_VARIATION_AXIS_WIDTH: u32 = make_dvar_tag(b'w', b'd', b't', b'h');
pub const BLF_VARIATION_AXIS_SPACING: u32 = make_dvar_tag(b's', b'p', b'a', b'c');
pub const BLF_VARIATION_AXIS_OPTSIZE: u32 = make_dvar_tag(b'o', b'p', b's', b'z');

/// FreeType 26.6 fixed-point pixels (64ths). Use the ft_pix_* helpers.
pub type FtPix = i32;
pub fn ft_pix_floor(x: FtPix) -> FtPix { x & !63 }
pub fn ft_pix_round(x: FtPix) -> FtPix { ft_pix_floor(x + 32) }
pub fn ft_pix_ceil(x: FtPix) -> FtPix { x + 63 }
pub fn ft_pix_to_int(v: FtPix) -> i32 { v >> 6 }
pub fn ft_pix_to_int_floor(v: FtPix) -> i32 { v >> 6 }
pub fn ft_pix_to_int_ceil(v: FtPix) -> i32 { ft_pix_ceil(v) >> 6 }
pub fn ft_pix_from_int(v: i32) -> FtPix { v * 64 }
pub fn ft_pix_from_float(v: f32) -> FtPix { (v * 64.0).round() as FtPix }

/// One glyph quad in a GPU batch (stand-in for the shader-shared type).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlyphQuad {
    pub pos: [f32; 2],
    pub size: [f32; 2],
    pub uv: [f32; 2],
    pub color: [u8; 4],
}

/// Batched GPU draw state; only glyphs of one font batch together.
#[derive(Clone, Debug)]
pub struct BatchBlf {
    pub font_id: i32,
    pub batch_id: u64,
    pub glyph_buf_id: u64,
    pub glyph_len: i32,
    pub ofs: [i32; 2],
    pub mat: [[f32; 4]; 4],
    pub enabled: bool,
    pub active: bool,
    pub simple_shader: bool,
    pub glyph_cache_id: u64,
    pub glyph_data: Vec<GlyphQuad>,
}
impl Default for BatchBlf {
    fn default() -> Self {
        Self {
            font_id: -1, batch_id: 0, glyph_buf_id: 0, glyph_len: 0,
            ofs: [0; 2],
            mat: [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
                  [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]],
            enabled: false, active: false, simple_shader: false,
            glyph_cache_id: 0, glyph_data: Vec::new(),
        }
    }
}
impl BatchBlf {
    /// Append a quad; false when the batch is full and must flush first.
    pub fn push(&mut self, quad: GlyphQuad) -> bool {
        if self.glyph_data.len() >= BLF_BATCH_DRAW_LEN_MAX {
            return false;
        }
        self.glyph_data.push(quad);
        self.glyph_len = self.glyph_data.len() as i32;
        true
    }
    pub fn clear(&mut self) {
        self.glyph_data.clear();
        self.glyph_len = 0;
    }
}

/// ASCII kerning x-offsets, unscaled; `KERNING_ENTRY_UNSET` = unknown.
#[derive(Clone, Debug)]
pub struct KerningCacheBlf {
    pub ascii_table: Box<[[i32; KERNING_CACHE_TABLE_SIZE]; KERNING_CACHE_TABLE_SIZE]>,
}
impl Default for KerningCacheBlf {
    fn default() -> Self {
        Self { ascii_table: Box::new([[KERNING_ENTRY_UNSET; KERNING_CACHE_TABLE_SIZE];
                                       KERNING_CACHE_TABLE_SIZE]) }
    }
}
impl KerningCacheBlf {
    pub fn get(&self, left: u32, right: u32) -> Option<i32> {
        if left >= 128 || right >= 128 {
            return None;
        }
        let v = self.ascii_table[left as usize][right as usize];
        if v == KERNING_ENTRY_UNSET { None } else { Some(v) }
    }
    pub fn set(&mut self, left: u32, right: u32, value: i32) {
        if left < 128 && right < 128 {
            self.ascii_table[left as usize][right as usize] = value;
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlyphCacheKey {
    pub charcode: u32,
    pub subpixel: u8,
}

/// FontFlags subset that affects glyph rendering (cache identity).
pub const BLF_GLYPH_STYLE_FLAGS: i32 = (1 << 11) | (1 << 12) | (1 << 7)
    | (1 << 8) | (1 << 9) | (1 << 10) | (1 << 18) | (1 << 19);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct FontPropertyFlagsBlf(pub i32);
impl FontPropertyFlagsBlf {
    pub const NONE: Self = Self(0);
    pub const MONOSPACED: Self = Self(1 << 0);
    pub const DEFAULT: Self = Self(1 << 1);
    pub const LAST_RESORT: Self = Self(1 << 2);
    pub fn contains(self, o: Self) -> bool { (self.0 & o.0) == o.0 }
}
impl std::ops::BitOr for FontPropertyFlagsBlf {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DrawFlagsBlf(pub i32);
impl DrawFlagsBlf {
    pub const NONE: Self = Self(0);
    pub const ROTATION: Self = Self(1 << 0);
    pub const CLIPPING: Self = Self(1 << 1);
    pub const SHADOW: Self = Self(1 << 2);
    pub const ASPECT: Self = Self(1 << 3);
    pub fn contains(self, o: Self) -> bool { (self.0 & o.0) == o.0 }
}
impl std::ops::BitOr for DrawFlagsBlf {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self { Self(self.0 | rhs.0) }
}

/// Style properties identifying a glyph cache.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlyphStyleBlf {
    /// Size in pixels, rounded to 64ths.
    pub size: f32,
    pub weight: i32,
    /// Only BLF_GLYPH_STYLE_FLAGS bits.
    pub flags: i32,
}
impl GlyphStyleBlf {
    pub fn masked(size: f32, weight: i32, flags: i32) -> Self {
        Self { size, weight, flags: flags & BLF_GLYPH_STYLE_FLAGS }
    }
}

/// Resolved draw parameters (from BlfDrawParams).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawBlf {
    pub flags: DrawFlagsBlf,
    pub pos: [i32; 3],
    pub aspect: [f32; 3],
    pub angle: f32,
    /// Bright yellow default so an unset color is obvious.
    pub color: [u8; 4],
    pub shadow: i32,
    pub shadow_x: i32,
    pub shadow_y: i32,
    pub shadow_color: [u8; 4],
    pub clip_rec: [i32; 4],
}
impl Default for DrawBlf {
    fn default() -> Self {
        Self {
            flags: DrawFlagsBlf::NONE, pos: [0; 3], aspect: [1.0; 3],
            angle: 0.0, color: [255, 255, 0, 255], shadow: 0,
            shadow_x: 0, shadow_y: 0, shadow_color: [0; 4], clip_rec: [0; 4],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FtSizeMetrics {
    pub x_ppem: u16,
    pub y_ppem: u16,
    pub x_scale: i64,
    pub y_scale: i64,
    pub ascender: FtPix,
    pub descender: FtPix,
    pub height: FtPix,
    pub max_advance: FtPix,
}

#[derive(Clone, Debug, Default)]
pub struct GlyphCacheBlf {
    pub style: GlyphStyleBlf,
    pub size_metrics: FtSizeMetrics,
    /// Bounds enclosing all glyphs, from the font file: [xmin,xmax,ymin,ymax].
    pub bounds: [f32; 4],
    pub fixed_width: i32,
    pub glyphs: HashMap<GlyphCacheKey, GlyphBlf>,
    pub texture_id: u64,
    pub bitmap_result: Vec<u8>,
    pub bitmap_len: i32,
    pub bitmap_len_landed: i32,
    pub bitmap_len_alloc: i32,
}
impl GlyphCacheBlf {
    pub fn new(style: GlyphStyleBlf) -> Self {
        Self { style, ..Self::default() }
    }
    /// Bytes of bitmap storage still free before reallocating.
    pub fn bitmap_free(&self) -> i32 {
        (self.bitmap_len_alloc - self.bitmap_len).max(0)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlyphFlagBlf(pub u8);
impl GlyphFlagBlf {
    pub const NONE: Self = Self(0);
    /// Drawn over the previous base glyph (combining mark).
    pub const COMBINING: Self = Self(1 << 0);
    pub fn contains(self, o: Self) -> bool { (self.0 & o.0) == o.0 }
}

#[derive(Clone, Debug, Default)]
pub struct GlyphBlf {
    /// Character as UTF-32.
    pub c: u32,
    /// FreeType glyph index.
    pub idx: u32,
    pub box_xmin: FtPix,
    pub box_xmax: FtPix,
    pub box_ymin: FtPix,
    pub box_ymax: FtPix,
    pub advance_x: FtPix,
    pub subpixel: u8,
    pub flags: GlyphFlagBlf,
    /// Bearing differences from hinting, zero otherwise.
    pub lsb_delta: FtPix,
    pub rsb_delta: FtPix,
    /// Offset inside the glyph texture.
    pub offset: i32,
    pub bitmap: Option<Vec<u8>>,
    pub dims: [i32; 2],
    pub pitch: i32,
    pub num_channels: i32,
    /// Bearing: x from origin to left edge, y baseline to top.
    pub pos: [i32; 2],
    pub glyph_cache_id: u64,
}
impl GlyphBlf {
    pub fn is_blank(&self) -> bool {
        self.dims[0] <= 0 || self.dims[1] <= 0 || self.bitmap.is_none()
    }
    pub fn advance_px(&self) -> i32 { ft_pix_to_int(self.advance_x) }
}

/// Buffer draw target + cached color conversions.
#[derive(Clone, Debug, Default)]
pub struct FontBufInfoBlf {
    pub has_float_buf: bool,
    pub has_byte_buf: bool,
    pub dims: [i32; 2],
    pub channel_count: i32,
    pub colorspace: Option<String>,
    /// sRGB input color; alpha comes from the glyph.
    pub col_init: [f32; 4],
    pub col_char: [u8; 4],
    pub col_float: [f32; 4],
}

/// Design metrics in unscaled font units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FontMetrics {
    pub valid: bool,
    pub weight: i16,
    pub width: f32,
    pub slant: f32,
    pub spacing: f32,
    pub units_per_em: i16,
    pub family_class: i16,
    pub selection_flags: i16,
    pub num_glyphs: i32,
    pub first_charindex: i16,
    pub last_charindex: i16,
    pub ascender: i16,
    pub descender: i16,
    pub line_height: i16,
    pub x_height: i16,
    pub cap_height: i16,
    pub o_proportion: f32,
    pub max_advance_width: i16,
    pub max_advance_height: i16,
    pub underline_position: i16,
    pub underline_thickness: i16,
    pub strikeout_position: i16,
    pub strikeout_thickness: i16,
    pub subscript_size: i16,
    pub subscript_xoffset: i16,
    pub subscript_yoffset: i16,
    pub superscript_size: i16,
    pub superscript_xoffset: i16,
    pub superscript_yoffset: i16,
}
impl FontMetrics {
    /// Scale factor font-units -> pixels at `size` (EM = size px).
    pub fn unit_scale(&self, size: f32) -> f32 {
        if self.units_per_em > 0 { size / self.units_per_em as f32 } else { 0.0 }
    }
}

#[derive(Debug, Default)]
pub struct FontBlf {
    pub filepath: Option<String>,
    /// In-memory font identity/size (bytes owned by caller upstream).
    pub mem_id: u64,
    pub mem_size: usize,
    pub mem_name: Option<String>,
    /// OS/2 unicode-range coverage bits.
    pub unicode_ranges: [u32; 4],
    pub reference_count: AtomicU32,
    /// FT_MM_Var stand-in id; 0 = no variation axes.
    pub variations_id: u64,
    pub tex_size_max: i32,
    pub flags: FontPropertyFlagsBlf,
    /// Face failed to load; do not retry. Requires the FT lock upstream.
    pub bad_font: bool,
    pub cache: Vec<GlyphCacheBlf>,
    pub kerning_cache: Option<KerningCacheBlf>,
    pub ft_lib_id: u64,
    /// FT_Face stand-in id; may be evicted by the FT cache upstream.
    pub face_id: u64,
    pub face_flags: i64,
    pub metrics: FontMetrics,
    pub default_weight: i32,
}
impl FontBlf {
    pub fn add_reference(&self) -> u32 {
        self.reference_count.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1
    }
    /// Returns the count after decrementing.
    pub fn release_reference(&self) -> u32 {
        self.reference_count.fetch_sub(1, std::sync::atomic::Ordering::SeqCst) - 1
    }
    pub fn has_coverage_bit(&self, bit: i32) -> bool {
        if !(0..128).contains(&bit) {
            return false;
        }
        self.unicode_ranges[(bit / 32) as usize] & (1u32 << (bit % 32)) != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ft_pix_math() {
        assert_eq!(ft_pix_from_int(3), 192);
        assert_eq!(ft_pix_to_int(200), 3);
        assert_eq!(ft_pix_to_int_ceil(193), 4);
        assert_eq!(ft_pix_round(200), 192);
        assert_eq!(ft_pix_from_float(1.5), 96);
        assert_eq!(BLF_VARIATION_AXIS_WEIGHT, 0x7767_6874);
    }
    #[test]
    fn caches_and_refcount() {
        let mut kern = KerningCacheBlf::default();
        assert_eq!(kern.get(b'A' as u32, b'V' as u32), None);
        kern.set(b'A' as u32, b'V' as u32, -80);
        assert_eq!(kern.get(b'A' as u32, b'V' as u32), Some(-80));
        assert_eq!(kern.get(200, 65), None);
        let font = FontBlf::default();
        assert_eq!(font.add_reference(), 1);
        assert_eq!(font.release_reference(), 0);
        let mut batch = BatchBlf::default();
        assert!(batch.push(GlyphQuad::default()));
        batch.clear();
        assert_eq!(batch.glyph_len, 0);
        assert_eq!(GlyphStyleBlf::masked(11.0, 0, i32::MAX).flags, BLF_GLYPH_STYLE_FLAGS);
    }
}
