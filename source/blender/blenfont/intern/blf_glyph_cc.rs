//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_glyph.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Glyph caches per style, fallback-font glyph lookup via OS/2 coverage
//! bits, variation-axis targeting with outline-transform fallbacks,
//! load/render flag selection, gamma, blank/SVG glyphs, sub-pixel
//! variants and glyph draw rectangles. FreeType/GPU calls are recorded
//! actions; cache, lookup and transform math are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_glyph.cc";
pub const ORIGINAL_LINES: u32 = 1613;
pub const STATUS: &str = "written-partial: FT_Load_Glyph/FT_Render_Glyph/FT_Outline_*/FT_Set_Var_Design_Coordinates/GPU texture upload recorded as actions; unicode-block table reduced to representative ranges; SVG icon rasterization injected";

use std::collections::HashMap;

// FontFlags bits.
pub const FLAG_MONOCHROME: i32 = 1 << 7;
pub const FLAG_HINTING_NONE: i32 = 1 << 8;
pub const FLAG_HINTING_SLIGHT: i32 = 1 << 9;
pub const FLAG_HINTING_FULL: i32 = 1 << 10;
pub const FLAG_BOLD: i32 = 1 << 11;
pub const FLAG_ITALIC: i32 = 1 << 12;
pub const FLAG_NO_FALLBACK: i32 = 1 << 19;
// FontPropertyFlagsBLF bits.
pub const PROP_MONOSPACED: i32 = 1 << 0;
pub const PROP_LAST_RESORT: i32 = 1 << 2;

pub fn to_16dot16(val: f64) -> i64 { (val * 65536.0).round() as i64 }
pub fn from_16dot16(val: i64) -> f32 { val as f32 / 65536.0 }

#[derive(Clone, Debug, PartialEq)]
pub enum FtAction {
    EnsureFace { font_id: i32 },
    EnsureSize { font_id: i32, size: f32 },
    GetAdvance { font_id: i32, glyph_index: u32 },
    CharIndex { font_id: i32, charcode: u32 },
    LoadGlyph { font_id: i32, glyph_index: u32, load_flags: i32 },
    RenderGlyph { font_id: i32, render_mode: i32 },
    BitmapConvert { font_id: i32 },
    SetVarDesignCoordinates { font_id: i32, coords_16dot16: Vec<i64> },
    OutlineEmboldenXy { dx: i64, dy: i64 },
    OutlineTranslate { dx: i64, dy: i64 },
    OutlineTransform { matrix_16dot16: [i64; 4] },
    GpuTextureUpload { glyph_offset: i32, dims: [i32; 2] },
    GpuTextureFree,
}

// ---------------------------------------------------------------- cache

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlyphStyle {
    pub size: f32,
    pub weight: i32,
    pub flags: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SizeMetrics {
    pub ascender: i32,   // 26.6
    pub descender: i32,  // 26.6
    pub height: i32,     // 26.6
    pub max_advance: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Glyph {
    pub c: u32,
    pub idx: u32,
    pub box_xmin: i32,
    pub box_xmax: i32,
    pub box_ymin: i32,
    pub box_ymax: i32,
    pub advance_x: i32, // 26.6
    pub subpixel: u8,
    pub combining: bool,
    pub lsb_delta: i32,
    pub rsb_delta: i32,
    pub offset: i32,
    pub bitmap: Option<Vec<u8>>,
    pub dims: [i32; 2],
    pub pitch: i32,
    pub num_channels: i32,
    pub pos: [i32; 2],
}

#[derive(Clone, Debug, Default)]
pub struct GlyphCache {
    pub style: GlyphStyle,
    pub size_metrics: SizeMetrics,
    pub bounds: [f32; 4],
    pub fixed_width: i32,
    pub glyphs: HashMap<(u32, u8), Glyph>,
    pub texture_id: u64,
    pub bitmap_len: i32,
    pub bitmap_len_alloc: i32,
}

impl GlyphCache {
    /// New cache; face metrics injected (None = bad font fallback:
    /// height from size, zero bounds, fixed width = half height).
    pub fn new(
        style: GlyphStyle,
        face: Option<(SizeMetrics, [f32; 4], Option<i32>)>, // metrics, bounds, '0' advance px
    ) -> Self {
        let (size_metrics, bounds, fixed_width) = match face {
            Some((metrics, bounds, zero_advance)) => {
                let fixed = zero_advance.unwrap_or((metrics.height / 2) >> 6);
                (metrics, bounds, fixed)
            }
            None => {
                let metrics = SizeMetrics {
                    height: (style.size * 64.0) as i32,
                    ..SizeMetrics::default()
                };
                let fixed = (metrics.height / 2) >> 6;
                (metrics, [0.0; 4], fixed)
            }
        };
        Self {
            style,
            size_metrics,
            bounds,
            fixed_width: fixed_width.max(1),
            ..Self::default()
        }
    }

    pub fn find_glyph(&self, charcode: u32, subpixel: u8) -> Option<&Glyph> {
        self.glyphs.get(&(charcode, subpixel))
    }

    /// Reserve bitmap storage, growing the allocation geometrically.
    fn reserve_bitmap(&mut self, bytes: i32) -> i32 {
        let offset = self.bitmap_len;
        self.bitmap_len += bytes;
        if self.bitmap_len > self.bitmap_len_alloc {
            self.bitmap_len_alloc = (self.bitmap_len * 2).max(1024);
        }
        offset
    }

    /// Add a rendered glyph; coverage bytes gamma-corrected when
    /// `gamma` is on (upstream BLF_GAMMA_CORRECT_GLYPHS build option).
    pub fn add_glyph(&mut self, mut glyph: Glyph, gamma: bool, actions: &mut Vec<FtAction>) {
        if gamma && glyph.num_channels == 1 {
            if let Some(bitmap) = &mut glyph.bitmap {
                for b in bitmap.iter_mut() {
                    *b = glyph_gamma(*b);
                }
            }
        }
        let bytes = glyph.dims[0].max(0) * glyph.dims[1].max(0) * glyph.num_channels.max(1);
        glyph.offset = self.reserve_bitmap(bytes);
        if bytes > 0 {
            actions.push(FtAction::GpuTextureUpload {
                glyph_offset: glyph.offset,
                dims: glyph.dims,
            });
        }
        self.glyphs.insert((glyph.c, glyph.subpixel), glyph);
    }

    /// Blank glyph (space-like): advance only, no bitmap.
    pub fn add_blank(&mut self, charcode: u32, idx: u32, advance_x: i32, subpixel: u8) {
        self.glyphs.insert((charcode, subpixel), Glyph {
            c: charcode, idx, advance_x, subpixel, ..Glyph::default()
        });
    }

    /// SVG icon glyph from injected rasterization (RGBA or coverage).
    pub fn add_svg(&mut self, icon_id: u32, dims: [i32; 2], bitmap: Vec<u8>,
                   color: bool, actions: &mut Vec<FtAction>) {
        let charcode = 0x10_0000 + icon_id;
        let glyph = Glyph {
            c: charcode,
            dims,
            pitch: dims[0] * if color { 4 } else { 1 },
            num_channels: if color { 4 } else { 1 },
            advance_x: dims[0] * 64,
            bitmap: Some(bitmap),
            ..Glyph::default()
        };
        self.add_glyph(glyph, false, actions);
    }

    pub fn clear(&mut self, actions: &mut Vec<FtAction>) {
        self.glyphs.clear();
        if self.texture_id != 0 {
            actions.push(FtAction::GpuTextureFree);
            self.texture_id = 0;
        }
        self.bitmap_len = 0;
        self.bitmap_len_alloc = 0;
    }
}

/// Per-font cache list with acquire-by-style semantics.
#[derive(Clone, Debug, Default)]
pub struct FontGlyphCaches {
    pub caches: Vec<GlyphCache>,
}
impl FontGlyphCaches {
    pub fn find(&self, style: &GlyphStyle) -> Option<usize> {
        self.caches.iter().position(|gc| &gc.style == style)
    }
    /// Index of the cache for `style`, creating it via `make` if absent.
    pub fn acquire(&mut self, style: GlyphStyle,
                   make: impl FnOnce(GlyphStyle) -> GlyphCache) -> usize {
        if let Some(i) = self.find(&style) {
            return i;
        }
        self.caches.push(make(style));
        self.caches.len() - 1
    }
    pub fn clear(&mut self, actions: &mut Vec<FtAction>) {
        for gc in &mut self.caches {
            gc.clear(actions);
        }
        self.caches.clear();
    }
}

/// Gamma 1.43 coverage correction: (c/256)^(1/1.43)*256, clamped.
pub fn glyph_gamma(c: u8) -> u8 {
    if c == 0 {
        return 0;
    }
    let v = (c as f32 / 256.0).powf(1.0 / 1.43) * 256.0;
    v.min(255.0) as u8
}

// ------------------------------------------------------- coverage/fallback

/// Unicode block -> OS/2 coverage bit (representative ranges).
pub struct UnicodeBlock {
    pub first: u32,
    pub last: u32,
    pub coverage_bit: i32,
}
pub const UNICODE_BLOCKS: &[UnicodeBlock] = &[
    UnicodeBlock { first: 0x0000, last: 0x007F, coverage_bit: 0 },   // Basic Latin
    UnicodeBlock { first: 0x0080, last: 0x00FF, coverage_bit: 1 },   // Latin-1
    UnicodeBlock { first: 0x0100, last: 0x017F, coverage_bit: 2 },   // Latin Ext-A
    UnicodeBlock { first: 0x0370, last: 0x03FF, coverage_bit: 7 },   // Greek
    UnicodeBlock { first: 0x0400, last: 0x04FF, coverage_bit: 9 },   // Cyrillic
    UnicodeBlock { first: 0x0530, last: 0x058F, coverage_bit: 10 },  // Armenian
    UnicodeBlock { first: 0x0590, last: 0x05FF, coverage_bit: 11 },  // Hebrew
    UnicodeBlock { first: 0x0600, last: 0x06FF, coverage_bit: 13 },  // Arabic
    UnicodeBlock { first: 0x0900, last: 0x097F, coverage_bit: 15 },  // Devanagari
    UnicodeBlock { first: 0x0980, last: 0x09FF, coverage_bit: 16 },  // Bengali
    UnicodeBlock { first: 0x0E00, last: 0x0E7F, coverage_bit: 24 },  // Thai
    UnicodeBlock { first: 0x10A0, last: 0x10FF, coverage_bit: 26 },  // Georgian
    UnicodeBlock { first: 0x1100, last: 0x11FF, coverage_bit: 28 },  // Hangul Jamo
    UnicodeBlock { first: 0x1E00, last: 0x1EFF, coverage_bit: 29 },  // Latin Ext Additional
    UnicodeBlock { first: 0x3040, last: 0x309F, coverage_bit: 49 },  // Hiragana
    UnicodeBlock { first: 0x30A0, last: 0x30FF, coverage_bit: 50 },  // Katakana
    UnicodeBlock { first: 0x3100, last: 0x312F, coverage_bit: 51 },  // Bopomofo
    UnicodeBlock { first: 0x4E00, last: 0x9FFF, coverage_bit: 59 },  // CJK
    UnicodeBlock { first: 0xAC00, last: 0xD7AF, coverage_bit: 56 },  // Hangul Syllables
    UnicodeBlock { first: 0xE000, last: 0xF8FF, coverage_bit: 60 },  // Private Use
    UnicodeBlock { first: 0x0F00, last: 0x0FFF, coverage_bit: 70 },  // Tibetan
    UnicodeBlock { first: 0x1000, last: 0x109F, coverage_bit: 74 },  // Myanmar
    UnicodeBlock { first: 0x1200, last: 0x137F, coverage_bit: 75 },  // Ethiopic
    UnicodeBlock { first: 0x2800, last: 0x28FF, coverage_bit: 93 },  // Braille
];

pub fn charcode_to_coverage_bit(charcode: u32) -> i32 {
    UNICODE_BLOCKS
        .iter()
        .find(|b| (b.first..=b.last).contains(&charcode))
        .map_or(-1, |b| b.coverage_bit)
}

pub fn font_has_coverage_bit(unicode_ranges: &[u32; 4], bit: i32) -> bool {
    (0..128).contains(&bit)
        && unicode_ranges[(bit / 32) as usize] & (1u32 << (bit % 32)) != 0
}

/// Font facts fallback lookup needs.
#[derive(Clone, Copy, Debug, Default)]
pub struct FallbackFont {
    pub font_id: i32,
    pub property_flags: i32,
    pub unicode_ranges: [u32; 4],
}

/// Glyph index for charcode, searching the fallback stack when allowed:
/// first coverage-matching fonts (skipping mono fonts for proportional
/// text and last-resort fonts), then the rest. Returns (font_id, index);
/// index 0 = .notdef. `char_index` stands in for the FT charmap lookup.
pub fn glyph_index_from_charcode(
    font: &FallbackFont,
    fallbacks: &[FallbackFont],
    charcode: u32,
    use_fallback: bool,
    char_index: impl Fn(i32, u32) -> u32,
) -> (i32, u32) {
    let index = char_index(font.font_id, charcode);
    if index != 0 || !use_fallback {
        return (font.font_id, index);
    }
    let coverage_bit = charcode_to_coverage_bit(charcode);
    for f in fallbacks {
        if f.font_id == font.font_id
            || (font.property_flags & PROP_MONOSPACED == 0
                && f.property_flags & PROP_MONOSPACED != 0)
            || f.property_flags & PROP_LAST_RESORT != 0
        {
            continue;
        }
        if coverage_bit < 0 || font_has_coverage_bit(&f.unicode_ranges, coverage_bit) {
            let index = char_index(f.font_id, charcode);
            if index != 0 {
                return (f.font_id, index);
            }
        }
    }
    for f in fallbacks {
        if f.font_id == font.font_id {
            continue;
        }
        if coverage_bit >= 0 && !font_has_coverage_bit(&f.unicode_ranges, coverage_bit) {
            let index = char_index(f.font_id, charcode);
            if index != 0 {
                return (f.font_id, index);
            }
        }
    }
    (font.font_id, 0)
}

// ------------------------------------------------------------ load/render

// FT_LOAD_* stand-in bits (values mirror FreeType).
pub const FT_LOAD_NO_SCALE: i32 = 1 << 1;
pub const FT_LOAD_NO_HINTING: i32 = 1 << 2;
pub const FT_LOAD_NO_BITMAP: i32 = 1 << 3;
pub const FT_LOAD_COLOR: i32 = 1 << 20;
pub const FT_LOAD_TARGET_NORMAL: i32 = 0;
pub const FT_LOAD_TARGET_LIGHT: i32 = 1 << 16;
pub const FT_LOAD_TARGET_MONO: i32 = 2 << 16;

pub fn glyph_load_flags(flags: i32, outline_only: bool, has_color: bool) -> i32 {
    let mut load_flags = if outline_only {
        FT_LOAD_NO_SCALE | FT_LOAD_NO_BITMAP
    } else if flags & FLAG_MONOCHROME != 0 {
        FT_LOAD_TARGET_MONO
    } else {
        let mut f = FT_LOAD_NO_BITMAP;
        if flags & FLAG_HINTING_NONE != 0 {
            f |= FT_LOAD_TARGET_NORMAL | FT_LOAD_NO_HINTING;
        } else if flags & FLAG_HINTING_SLIGHT != 0 {
            f |= FT_LOAD_TARGET_LIGHT;
        } else if flags & FLAG_HINTING_FULL != 0 {
            f |= FT_LOAD_TARGET_NORMAL;
        } else {
            f |= FT_LOAD_TARGET_LIGHT; // default auto = slight
        }
        f
    };
    if !outline_only && has_color {
        load_flags |= FT_LOAD_COLOR;
    }
    load_flags
}

pub const FT_RENDER_MODE_NORMAL: i32 = 0;
pub const FT_RENDER_MODE_LIGHT: i32 = 1;
pub const FT_RENDER_MODE_MONO: i32 = 2;

pub fn glyph_render_mode(flags: i32) -> i32 {
    if flags & FLAG_MONOCHROME != 0 {
        FT_RENDER_MODE_MONO
    } else if flags & FLAG_HINTING_SLIGHT != 0 {
        FT_RENDER_MODE_LIGHT
    } else {
        FT_RENDER_MODE_NORMAL
    }
}

// -------------------------------------------------------------- variations

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VarAxis {
    pub tag: u32,
    pub minimum: f32,
    pub def: f32,
    pub maximum: f32,
}

pub fn var_axis_by_tag(axes: &[VarAxis], tag: u32) -> Option<(usize, &VarAxis)> {
    axes.iter().enumerate().find(|(_, a)| a.tag == tag)
}

/// Set one design coordinate toward `target`, clamped to the axis.
/// Returns the value actually achieved (current when no such axis,
/// so the caller applies an outline transform for the remainder).
pub fn set_variation(
    axes: &[VarAxis],
    coords: &mut [f32],
    tag: u32,
    current: f32,
    target: f32,
) -> f32 {
    match var_axis_by_tag(axes, tag) {
        Some((i, axis)) if i < coords.len() => {
            let value = target.clamp(axis.minimum, axis.maximum);
            coords[i] = value;
            value
        }
        _ => current,
    }
}

/// Style targets relative to the settings font.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StyleTargets {
    pub weight: f32,
    pub slant: f32,
    pub width: f32,
    pub spacing: f32,
}

pub fn style_targets(
    style_weight: i32,
    style_flags: i32,
    settings: (f32, f32, f32, f32), // weight, slant, width, spacing
) -> StyleTargets {
    let mut weight = if style_weight != 0 { style_weight as f32 } else { settings.0 };
    if style_flags & FLAG_BOLD != 0 {
        weight = (weight + 300.0).min(900.0);
    }
    let mut slant = settings.1;
    if style_flags & FLAG_ITALIC != 0 {
        slant = (slant + 8.0).min(15.0);
    }
    StyleTargets { weight, slant, width: settings.2, spacing: settings.3 }
}

// ---------------------------------------------------- outline transforms
// Each returns the recorded FT actions plus advance adjustment (26.6),
// mirroring upstream factors. `height_26dot6` = size metrics height.

pub fn transform_weight(delta: f32, height_26dot6: i64, monospaced: bool,
                        linear_advance_nonzero: bool) -> (Vec<FtAction>, i64) {
    let change = (height_26dot6 as f32 * delta * 0.000225) as i64;
    let mut actions = vec![FtAction::OutlineEmboldenXy { dx: change, dy: 0 }];
    let mut advance_delta = 0;
    if monospaced {
        actions.push(FtAction::OutlineTranslate { dx: change / -2, dy: 0 });
    } else if linear_advance_nonzero {
        advance_delta = change / 2;
    }
    (actions, advance_delta)
}

pub fn transform_slant(degrees: f32, height_26dot6: i64) -> Vec<FtAction> {
    let mut actions = vec![FtAction::OutlineTransform {
        matrix_16dot16: [to_16dot16(1.0), to_16dot16(degrees as f64 * 0.0225), 0, to_16dot16(1.0)],
    }];
    if degrees < 0.0 {
        let change = (height_26dot6 as f32 * degrees * -0.01) as i64;
        actions.push(FtAction::OutlineTranslate { dx: change, dy: 0 });
    }
    actions
}

pub fn transform_width(factor: f32, advance_x: i64) -> (Vec<FtAction>, i64) {
    let scale = factor + 1.0;
    (vec![FtAction::OutlineTransform {
        matrix_16dot16: [to_16dot16(scale as f64), 0, 0, to_16dot16(1.0)],
    }], (advance_x as f64 * scale as f64) as i64)
}

pub fn transform_spacing(factor: f32, height_26dot6: i64, advance_x: i64) -> i64 {
    if advance_x > 0 {
        advance_x + (factor * height_26dot6 as f32 / 6.0) as i64
    } else {
        advance_x
    }
}

/// Fit a proportional fallback glyph into a fixed column width.
pub fn transform_monospace(width_px: i32, linear_advance_16dot16: i64)
    -> (Vec<FtAction>, i64)
{
    let current = linear_advance_16dot16;
    let target = (width_px as i64) << 16;
    let mut actions = Vec::new();
    if target < current && current != 0 {
        let embolden = (current - target) >> 13;
        actions.push(FtAction::OutlineEmboldenXy { dx: embolden, dy: 0 });
        let scale = (target - (embolden << 9)) as f64 / current as f64;
        actions.push(FtAction::OutlineTransform {
            matrix_16dot16: [to_16dot16(scale), 0, 0, to_16dot16(1.0)],
        });
    } else if target > current {
        actions.push(FtAction::OutlineTranslate { dx: (target - current) >> 11, dy: 0 });
    }
    (actions, (width_px as i64) << 6)
}

// ------------------------------------------------------------------ ensure

/// Sub-pixel variant key for a pen position: 64ths offset within the
/// pixel, quantized to the variants upstream renders (quarters).
pub fn subpixel_for_pen(pen_x_26dot6: i32) -> u8 {
    ((pen_x_26dot6 & 63) / 16) as u8
}

/// Ensure a glyph in cache, rendering via injected callback on miss.
/// Blank results (no bitmap) are cached as blanks.
pub fn glyph_ensure(
    cache: &mut GlyphCache,
    charcode: u32,
    subpixel: u8,
    actions: &mut Vec<FtAction>,
    render: impl FnOnce(u32, u8, &mut Vec<FtAction>) -> Option<Glyph>,
) -> bool {
    if cache.find_glyph(charcode, subpixel).is_some() {
        return true;
    }
    match render(charcode, subpixel, actions) {
        Some(glyph) => {
            if glyph.bitmap.is_none() {
                cache.add_blank(charcode, glyph.idx, glyph.advance_x, subpixel);
            } else {
                cache.add_glyph(glyph, false, actions);
            }
            true
        }
        None => false,
    }
}

// -------------------------------------------------------------------- draw

/// Glyph rect at pen position: [xmin, xmax, ymin, ymax] (y up).
pub fn glyph_calc_rect(g: &Glyph, x: i32, y: i32) -> [i32; 4] {
    [
        x + g.pos[0],
        x + g.pos[0] + g.dims[0],
        y + g.pos[1] - g.dims[1],
        y + g.pos[1],
    ]
}

/// Shadow rect expanded by blur radius and offset.
pub fn glyph_calc_rect_shadow(g: &Glyph, x: i32, y: i32,
                              shadow_offset: [i32; 2], blur_radius: i32) -> [i32; 4] {
    let r = glyph_calc_rect(g, x + shadow_offset[0], y + shadow_offset[1]);
    [r[0] - blur_radius, r[1] + blur_radius, r[2] - blur_radius, r[3] + blur_radius]
}

/// Whether a rect is fully inside a clip rect (GPU clip test).
pub fn rect_inside(rect: [i32; 4], clip: [i32; 4]) -> bool {
    rect[0] >= clip[0] && rect[1] <= clip[1] && rect[2] >= clip[2] && rect[3] <= clip[3]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_and_gamma() {
        let mut caches = FontGlyphCaches::default();
        let style = GlyphStyle { size: 11.0, weight: 0, flags: 0 };
        let i = caches.acquire(style, |s| GlyphCache::new(s, None));
        assert_eq!(caches.acquire(style, |s| GlyphCache::new(s, None)), i);
        assert_eq!(caches.caches[i].fixed_width, 5); // (11*64/2)>>6
        let mut actions = Vec::new();
        assert!(glyph_ensure(&mut caches.caches[i], 65, 0, &mut actions, |c, sp, _| {
            Some(Glyph { c, subpixel: sp, dims: [2, 2], num_channels: 1,
                         bitmap: Some(vec![0, 128, 255, 64]), advance_x: 7 * 64,
                         ..Glyph::default() })
        }));
        assert!(caches.caches[i].find_glyph(65, 0).is_some());
        assert_eq!(glyph_gamma(0), 0);
        assert!(glyph_gamma(128) > 128 && glyph_gamma(255) <= 255);
    }
    #[test]
    fn fallback_order() {
        let font = FallbackFont { font_id: 0, ..Default::default() };
        let mut hebrew_ranges = [0u32; 4];
        hebrew_ranges[0] = 1 << 11;
        let fallbacks = vec![
            FallbackFont { font_id: 1, property_flags: PROP_MONOSPACED,
                           unicode_ranges: hebrew_ranges },
            FallbackFont { font_id: 2, unicode_ranges: hebrew_ranges, ..Default::default() },
            FallbackFont { font_id: 3, ..Default::default() },
        ];
        // Hebrew char: mono fallback skipped for proportional font.
        let (fid, idx) = glyph_index_from_charcode(
            &font, &fallbacks, 0x05D0, true, |id, _| if id == 0 { 0 } else { 9 });
        assert_eq!((fid, idx), (2, 9));
        let (fid, idx) = glyph_index_from_charcode(
            &font, &fallbacks, 0x05D0, false, |_, _| 0);
        assert_eq!((fid, idx), (0, 0));
        assert_eq!(charcode_to_coverage_bit(0x05D0), 11);
        assert_eq!(charcode_to_coverage_bit(0x10_0000), -1);
    }
    #[test]
    fn flags_variations_transforms() {
        assert_eq!(glyph_load_flags(0, false, false),
                   FT_LOAD_NO_BITMAP | FT_LOAD_TARGET_LIGHT);
        assert_eq!(glyph_load_flags(FLAG_MONOCHROME, false, true),
                   FT_LOAD_TARGET_MONO | FT_LOAD_COLOR);
        assert_eq!(glyph_render_mode(FLAG_HINTING_SLIGHT), FT_RENDER_MODE_LIGHT);
        let axes = vec![VarAxis { tag: 0x7767_6874, minimum: 100.0, def: 400.0, maximum: 900.0 }];
        let mut coords = vec![400.0];
        assert_eq!(set_variation(&axes, &mut coords, 0x7767_6874, 400.0, 1200.0), 900.0);
        assert_eq!(set_variation(&axes, &mut coords, 0x1234, 400.0, 700.0), 400.0);
        let targets = style_targets(0, FLAG_BOLD | FLAG_ITALIC, (700.0, 10.0, 1.0, 1.0));
        assert_eq!((targets.weight, targets.slant), (900.0, 15.0));
        let (_, adv) = transform_monospace(10, 8 << 16);
        assert_eq!(adv, 10 << 6);
        assert_eq!(subpixel_for_pen(64 + 32), 2);
        let g = Glyph { pos: [1, 8], dims: [6, 8], ..Glyph::default() };
        assert_eq!(glyph_calc_rect(&g, 10, 20), [11, 17, 20, 28]);
        assert!(rect_inside([11, 17, 20, 28], [0, 100, 0, 100]));
    }
}
