//! Rust port of upstream Blender `source/blender/blenfont/BLF_api.hh`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Public API surface: style/draw/buffer/metrics value types with their
//! upstream defaults, plus the operation trait the internals implement.
//! Loading and style-taking calls are thread-safe upstream; GPU drawing
//! is main-thread only. That contract is documented, not enforced here.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/BLF_api.hh";
pub const ORIGINAL_LINES: u32 = 403;
pub const STATUS: &str = "written-partial: implementations live in blf.cc/blf_font.cc ports; FreeType face handling, GPU batch drawing and SVG icon rasterization are recorded actions there, not executed here";

pub const BLF_DATAFILES_FONTS_DIR: &str = "fonts";
pub const BLF_DEFAULT_PROPORTIONAL_FONT: &str = "Inter.woff2";
pub const BLF_DEFAULT_MONOSPACED_FONT: &str = "DejaVuSansMono.woff2";
pub const BLF_VFONT_METRICS_SCALE_DEFAULT: f32 = 1.0 / 1000.0;
pub const BLF_VFONT_METRICS_EM_RATIO_DEFAULT: f32 = 1.0;
pub const BLF_VFONT_METRICS_ASCEND_RATIO_DEFAULT: f32 = 0.8;

/// FontFlags bits (see BLF_enums port for the flag type).
pub mod font_flags {
    pub const NONE: i32 = 0;
    pub const WORD_WRAP: i32 = 1 << 6;
    pub const MONOCHROME: i32 = 1 << 7;
    pub const HINTING_NONE: i32 = 1 << 8;
    pub const HINTING_SLIGHT: i32 = 1 << 9;
    pub const HINTING_FULL: i32 = 1 << 10;
    pub const BOLD: i32 = 1 << 11;
    pub const ITALIC: i32 = 1 << 12;
    pub const RENDER_SUBPIXELAA: i32 = 1 << 18;
    pub const NO_FALLBACK: i32 = 1 << 19;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rcti { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rcti {
    pub fn width(&self) -> i32 { self.xmax - self.xmin }
    pub fn height(&self) -> i32 { self.ymax - self.ymin }
    pub fn is_empty(&self) -> bool { self.width() <= 0 || self.height() <= 0 }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl Rctf {
    pub fn width(&self) -> f32 { self.xmax - self.xmin }
    pub fn height(&self) -> f32 { self.ymax - self.ymin }
}

/// Everything that affects glyph shapes and text layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlfStyle {
    pub fontid: i32,
    /// Size in pixels, interface scale already applied.
    pub size: f32,
    /// Weight class 100..=900; 0 = font default.
    pub weight: i32,
    pub flags: i32,
    /// Wrap width in pixels with WORD_WRAP; -1 = no limit.
    pub wrap_width: i32,
    /// BlfWrapMode bits.
    pub wrap_mode: i32,
}
impl Default for BlfStyle {
    fn default() -> Self {
        Self { fontid: -1, size: 0.0, weight: 0, flags: font_flags::NONE,
               wrap_width: -1, wrap_mode: 0 }
    }
}
impl BlfStyle {
    pub fn new(fontid: i32, size: f32) -> Self {
        Self { fontid, size, ..Self::default() }
    }
    pub fn word_wrap(&self) -> bool { self.flags & font_flags::WORD_WRAP != 0 }
    /// Effective weight: explicit, else the font's design weight.
    pub fn effective_weight(&self, font_default: i32) -> i32 {
        if self.weight != 0 { self.weight } else { font_default }
    }
}

/// Drawing parameters that do not affect layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlfDrawParams {
    pub position: [f32; 3],
    /// sRGB color, straight alpha.
    pub color: [f32; 4],
    /// FontShadowType discriminant.
    pub shadow: i32,
    pub shadow_offset: [i32; 2],
    pub shadow_color: [f32; 4],
    /// Rotation in radians, GPU drawing only.
    pub angle: f32,
    /// Scale, GPU drawing only.
    pub aspect: [f32; 3],
    /// Skip glyphs not fully inside; GPU drawing only.
    pub clip_rect: Option<Rcti>,
}
impl Default for BlfDrawParams {
    fn default() -> Self {
        Self {
            position: [0.0; 3],
            color: [1.0; 4],
            shadow: 0,
            shadow_offset: [0; 2],
            shadow_color: [0.0, 0.0, 0.0, 1.0],
            angle: 0.0,
            aspect: [1.0; 3],
            clip_rect: None,
        }
    }
}

/// Image buffer to draw into: 4 (RGBA) or 1 (grayscale) channels.
/// Grayscale uses the red channel of the color.
#[derive(Clone, Debug, PartialEq)]
pub struct BlfBuffer {
    /// Scene-linear float pixels, when present.
    pub float_data: Option<Vec<f32>>,
    /// Byte pixels in `colorspace` (sRGB when unset).
    pub byte_data: Option<Vec<u8>>,
    pub size: [i32; 2],
    pub channels: i32,
    /// OCIO color-space name stand-in; None = sRGB.
    pub colorspace: Option<String>,
}
impl Default for BlfBuffer {
    fn default() -> Self {
        Self { float_data: None, byte_data: None, size: [0; 2], channels: 4, colorspace: None }
    }
}
impl BlfBuffer {
    pub fn pixel_count(&self) -> usize {
        (self.size[0].max(0) as usize) * (self.size[1].max(0) as usize)
    }
    pub fn expected_len(&self) -> usize {
        self.pixel_count() * (self.channels.max(0) as usize)
    }
    pub fn is_valid(&self) -> bool {
        (self.channels == 1 || self.channels == 4)
            && self.float_data.as_ref().map_or(true, |d| d.len() >= self.expected_len())
            && self.byte_data.as_ref().map_or(true, |d| d.len() >= self.expected_len())
            && (self.float_data.is_some() || self.byte_data.is_some())
    }
}

/// Dimensions of a font at a size (see `metrics`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlfMetrics {
    /// Baseline to top of typical capitals (positive).
    pub ascender: i32,
    /// Baseline to bottom of `gjpqy` (negative).
    pub descender: i32,
    pub line_height: i32,
    pub max_advance: i32,
    /// Width of a character column for monospaced text.
    pub fixed_width: f32,
    /// Font-file bounds enclosing all glyphs; usually prefer measuring.
    pub bounds: Rctf,
}

/// Result of drawing/evaluating a string.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResultBlf {
    /// Lines drawn when WORD_WRAP is on (wrapped + explicit newlines).
    pub lines: i32,
    /// Cursor x on completion, ignoring character bounding boxes.
    pub width: i32,
}

/// One glyph visit from `info_foreach_glyph` (plus a final terminator
/// visit with byte_len 0 at the end offset).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GlyphInfo {
    pub index: i32,
    pub byte_offset: usize,
    pub byte_len: i32,
    pub advance_x: i32,
}

/// The public operations, as implemented by the blf/blf_font ports.
/// Each load must be matched by an unload; fonts must stay loaded
/// while in use.
pub trait BlfApi {
    fn init(&mut self) -> i32;
    fn exit(&mut self);
    fn cache_clear(&mut self);
    /// Load or re-reference a font file; -1 on failure.
    fn load(&mut self, filepath: &str) -> i32;
    /// Same for in-memory font bytes, identified by the buffer.
    fn load_mem(&mut self, name: &str, mem: &[u8]) -> i32;
    fn is_loaded_id(&self, fontid: i32) -> bool;
    /// Decrement refcount; true when the font actually unloaded.
    fn unload(&mut self, fontid: i32) -> bool;
    fn has_glyph(&self, fontid: i32, unicode: u32) -> bool;
    fn default_weight(&self, fontid: i32) -> i32;
    fn has_variable_weight(&self, fontid: i32) -> bool;
    fn boundbox(&self, style: &BlfStyle, text: &str) -> (Rcti, ResultBlf);
    fn width(&self, style: &BlfStyle, text: &str) -> f32;
    fn height(&self, style: &BlfStyle, text: &str) -> f32;
    fn metrics(&self, style: &BlfStyle) -> BlfMetrics;
    /// Byte offset fitting in `width`, plus the width it occupies.
    fn width_to_strlen(&self, style: &BlfStyle, text: &str, width: f32) -> (usize, f32);
    fn width_to_rstrlen(&self, style: &BlfStyle, text: &str, width: f32) -> (usize, f32);
    /// Split into lines fitting `max_pixel_width`; returns byte ranges.
    fn string_wrap(&self, style: &BlfStyle, text: &str, max_pixel_width: i32,
                   mode: i32) -> Vec<(usize, usize)>;
    fn str_offset_from_cursor_position(&self, style: &BlfStyle, text: &str,
                                       location_x: i32) -> usize;
    fn str_offset_to_cursor(&self, style: &BlfStyle, text: &str,
                            str_offset: usize, cursor_width: i32) -> i32;
}

/// VFont metrics with upstream defaults when a font gives none:
/// (ascend_ratio, em_ratio, scale).
pub fn vfont_metrics_or_default(found: Option<(f32, f32, f32)>) -> (f32, f32, f32) {
    found.unwrap_or((
        BLF_VFONT_METRICS_ASCEND_RATIO_DEFAULT,
        BLF_VFONT_METRICS_EM_RATIO_DEFAULT,
        BLF_VFONT_METRICS_SCALE_DEFAULT,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_match_upstream() {
        let style = BlfStyle::default();
        assert_eq!((style.fontid, style.wrap_width), (-1, -1));
        assert_eq!(style.effective_weight(400), 400);
        let params = BlfDrawParams::default();
        assert_eq!(params.color, [1.0; 4]);
        assert_eq!(params.shadow_color, [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(params.aspect, [1.0; 3]);
        let mut buf = BlfBuffer { size: [2, 3], channels: 4, ..Default::default() };
        assert!(!buf.is_valid());
        buf.byte_data = Some(vec![0; 24]);
        assert!(buf.is_valid());
        assert_eq!(vfont_metrics_or_default(None), (0.8, 1.0, 0.001));
        assert_eq!(Rcti { xmin: 1, xmax: 5, ymin: -2, ymax: 3 }.height(), 5);
    }
}
