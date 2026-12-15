//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_font.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! The text layout engine: glyph stepping with kerning and combining
//! marks, word wrap (minimal/path/typographical/hard-limit), boundbox,
//! width fitting, cursor/selection geometry, mono columns, buffer
//! compositing, metrics, batch state and face-detail extraction.
//! Glyphs come from an injected provider; FreeType/GPU are actions.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_font.cc";
pub const ORIGINAL_LINES: u32 = 2277;
pub const STATUS: &str = "written-partial: FT_Init_FreeType/FTC_Manager/FTC_CMapCache/FT_New_Face/FT_Get_Kerning/FT_Set_Char_Size and GPU batch/texture/shader calls recorded as actions; full UAX #14 break tables reduced to representative classes; SVG icon rasterization injected";

use std::collections::HashMap;

pub type FtPix = i32;
pub fn ft_pix_to_int(v: FtPix) -> i32 { v >> 6 }
pub fn ft_pix_from_int(v: i32) -> FtPix { v * 64 }
pub fn ft_pix_round(v: FtPix) -> FtPix { (v + 32) & !63 }
pub fn blf_size_round(size: f32) -> f32 { (size * 64.0).round() / 64.0 }

pub const FLAG_WORD_WRAP: i32 = 1 << 6;
pub const FLAG_RENDER_SUBPIXELAA: i32 = 1 << 18;
pub const WRAP_TYPOGRAPHICAL: i32 = 1 << 0;
pub const WRAP_PATH: i32 = 1 << 1;
pub const WRAP_HARD_LIMIT: i32 = 1 << 2;
pub const BLF_DPI: u32 = 72;
pub const BLF_CACHE_MAX_FACES: u32 = 8;
pub const BLF_CACHE_MAX_SIZES: u32 = 16;
pub const BLF_CACHE_BYTES: u32 = 0x10_0000;
pub const KERNING_ENTRY_UNSET: i32 = i32::MAX;

#[derive(Clone, Debug, PartialEq)]
pub enum FtAction {
    InitFreeType,
    DoneFreeType,
    CacheManagerNew { max_faces: u32, max_sizes: u32, max_bytes: u32 },
    CacheManagerDone,
    CMapCacheNew,
    NewFace { font_id: i32 },
    NewMemoryFace { font_id: i32 },
    AttachMetricsFile { path: String },
    LookupFace { font_id: i32 },
    SetCharSize { font_id: i32, size_26dot6: i32, dpi: u32 },
    CharIndex { font_id: i32, charcode: u32 },
    GetKerning { font_id: i32, left_idx: u32, right_idx: u32 },
    GetAdvance { font_id: i32, glyph_index: u32 },
    DoneFace { font_id: i32 },
    GpuBatchBegin { font_id: i32 },
    GpuBatchDraw { glyph_count: usize },
    GpuBatchDiscard,
    CacheFlushCallback,
}

/// Glyph facts the layout engine needs (from the glyph cache).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GlyphInfo {
    pub c: u32,
    pub idx: u32,
    pub advance_x: FtPix,
    pub box_xmin: FtPix,
    pub box_xmax: FtPix,
    pub box_ymin: FtPix,
    pub box_ymax: FtPix,
    pub pos: [i32; 2],
    pub dims: [i32; 2],
    pub combining: bool,
    pub lsb_delta: FtPix,
    pub rsb_delta: FtPix,
}

/// Provider = glyph cache + kerning source for one font/style.
pub trait GlyphProvider {
    fn glyph(&mut self, charcode: u32) -> Option<GlyphInfo>;
    /// Unscaled kerning in design units (FT_Get_Kerning stand-in).
    fn kerning_unscaled(&mut self, prev: &GlyphInfo, cur: &GlyphInfo) -> i32;
    fn monospaced(&self) -> bool { false }
    fn subpixel_aa(&self) -> bool { false }
    fn size(&self) -> f32;
    /// Design units per EM, for kerning scale conversion.
    fn units_per_em(&self) -> i32 { 1000 }
}

/// Unscaled design units -> 26.6 pixels at the cache size.
pub fn unscaled_to_pixels(value: i32, size: f32, units_per_em: i32) -> FtPix {
    if units_per_em <= 0 {
        return 0;
    }
    ((value as f64 * size as f64 * 64.0) / units_per_em as f64).round() as FtPix
}

/// Kerning adjustment: hinting bearing deltas + cached FT kerning.
/// ASCII pairs cached in `table[right][left]` as upstream indexes it.
pub fn kerning<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    prev: Option<&GlyphInfo>,
    cur: &GlyphInfo,
) -> FtPix {
    let mut adjustment = cur.lsb_delta - prev.map_or(0, |p| p.rsb_delta);
    if let (Some(table), Some(prev)) = (table.as_mut(), prev) {
        let ascii = prev.c < 128 && cur.c < 128;
        let mut delta = if ascii {
            table[cur.c as usize][prev.c as usize]
        } else {
            KERNING_ENTRY_UNSET
        };
        if delta == KERNING_ENTRY_UNSET {
            delta = provider.kerning_unscaled(prev, cur);
            if ascii {
                table[cur.c as usize][prev.c as usize] = delta;
            }
        }
        if delta != 0 {
            adjustment += unscaled_to_pixels(delta, provider.size(), provider.units_per_em());
        }
    }
    adjustment
}

/// Decode UTF-8 stepping like upstream: invalid bytes yield their byte
/// value (latin1 paths still display), advancing one byte.
pub fn utf8_step(bytes: &[u8], i: &mut usize) -> u32 {
    if *i >= bytes.len() {
        return 0;
    }
    let start = *i;
    let b0 = bytes[start];
    if b0 < 0x80 {
        *i += 1;
        return b0 as u32;
    }
    let (len, mut cp) = if b0 >= 0xF0 {
        (4, (b0 & 0x07) as u32)
    } else if b0 >= 0xE0 {
        (3, (b0 & 0x0F) as u32)
    } else if b0 >= 0xC0 {
        (2, (b0 & 0x1F) as u32)
    } else {
        *i += 1;
        return b0 as u32;
    };
    if start + len > bytes.len() {
        *i += 1;
        return b0 as u32;
    }
    for k in 1..len {
        let b = bytes[start + k];
        if b & 0xC0 != 0x80 {
            *i += 1;
            return b0 as u32;
        }
        cp = (cp << 6) | (b & 0x3F) as u32;
    }
    *i += len;
    cp
}

pub fn utf8_len(cp: u32) -> usize {
    if cp < 0x80 { 1 } else if cp < 0x800 { 2 } else if cp < 0x10000 { 3 } else { 4 }
}

/// Combining-mark detection by range (representative; upstream flags
/// glyphs at cache time from the same class of ranges).
pub fn is_combining_charcode(cp: u32) -> bool {
    matches!(cp,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x0610..=0x061A
        | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC | 0x0E31 | 0x0E34..=0x0E3A
        | 0x0E47..=0x0E4E | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF
        | 0xFE20..=0xFE2F)
}

/// Glyph stepping state (combining marks centered/stacked on base).
#[derive(Clone, Debug, Default)]
pub struct GlyphStep {
    pub g: Option<GlyphInfo>,
    pub g_kerning: Option<GlyphInfo>,
    pub i: usize,
    pub pen_x: FtPix,
    pub pen_x_right: FtPix,
    pub pen_x_base: FtPix,
    pub offset_y: FtPix,
    pub base_ymax_accum: FtPix,
    pub base_ymin_accum: FtPix,
}

impl GlyphStep {
    pub fn reset_for_newline(&mut self) {
        let i = self.i;
        *self = GlyphStep::default();
        self.i = i;
    }

    /// Step to next glyph; false when no glyph (e.g. control char).
    pub fn step<P: GlyphProvider>(
        &mut self,
        provider: &mut P,
        table: &mut Option<Box<[[i32; 128]; 128]>>,
        bytes: &[u8],
    ) -> bool {
        let pen_x_prev = self.pen_x_right;
        let charcode = utf8_step(bytes, &mut self.i);
        let glyph = provider.glyph(charcode);
        self.g = glyph;
        let Some(g) = glyph else { return false };
        if !provider.monospaced() {
            self.pen_x_right += kerning(provider, table, self.g_kerning.as_ref(), &g);
            if !provider.subpixel_aa() {
                self.pen_x_right = ft_pix_round(self.pen_x_right);
            }
        }
        if !g.combining {
            self.pen_x_base = self.pen_x_right;
            self.pen_x = self.pen_x_right;
            self.pen_x_right += g.advance_x;
            self.g_kerning = Some(g);
            self.offset_y = 0;
            self.base_ymax_accum = g.box_ymax;
            self.base_ymin_accum = g.box_ymin;
        } else {
            self.pen_x_right = pen_x_prev;
            let base_center =
                (ft_pix_to_int(self.pen_x_base) + ft_pix_to_int(pen_x_prev)) / 2;
            let mark_center_offset = g.pos[0] + g.dims[0] / 2;
            self.pen_x = ft_pix_from_int(base_center - mark_center_offset);
            self.offset_y = 0;
            if let Some(base) = self.g_kerning {
                let mark_height = g.box_ymax - g.box_ymin;
                let base_mid = (base.box_ymin + base.box_ymax) / 2;
                let mark_mid = (g.box_ymin + g.box_ymax) / 2;
                let y_gap = ft_pix_from_int(provider.size() as i32) / 16;
                if mark_mid > base_mid {
                    self.base_ymax_accum += y_gap;
                    self.offset_y = self.base_ymax_accum - g.box_ymin;
                    if (y_gap > 0) != (self.offset_y > 0) {
                        let correction = -self.offset_y / 2;
                        self.base_ymax_accum += correction;
                        self.offset_y += correction;
                    }
                    self.base_ymax_accum += mark_height;
                } else {
                    self.base_ymin_accum -= y_gap;
                    self.offset_y = self.base_ymin_accum - g.box_ymax;
                    if (y_gap > 0) == (self.offset_y > 0) {
                        self.base_ymin_accum -= self.offset_y;
                        self.offset_y = 0;
                    }
                    self.base_ymin_accum -= mark_height;
                }
            }
        }
        true
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResultBlf {
    pub lines: i32,
    pub width: i32,
}

/// Placed glyph from a layout pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedGlyph {
    pub glyph: GlyphInfo,
    pub byte_offset: usize,
    pub pen_x: FtPix,
    pub pen_y: FtPix,
}

/// Single-line layout (no wrap): placed glyphs + result.
pub fn layout_line<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
) -> (Vec<PlacedGlyph>, ResultBlf) {
    let bytes = text.as_bytes();
    let mut step = GlyphStep::default();
    let mut placed = Vec::new();
    while step.i < bytes.len() && bytes[step.i] != 0 {
        let offset = step.i;
        if step.step(provider, table, bytes) {
            placed.push(PlacedGlyph {
                glyph: step.g.unwrap(),
                byte_offset: offset,
                pen_x: step.pen_x,
                pen_y: step.offset_y,
            });
        }
    }
    let result = if text.is_empty() {
        ResultBlf { lines: 0, width: 0 }
    } else {
        ResultBlf { lines: 1, width: ft_pix_to_int(step.pen_x_right) }
    };
    (placed, result)
}

// ------------------------------------------------------------------- wrap

pub fn is_breaking_space(cp: u32) -> bool {
    matches!(cp, 0x20 | 0x09 | 0x0A | 0x0B | 0x0C | 0x0D | 0x00A0 | 0x1680
        | 0x2000..=0x200A | 0x202F | 0x205F | 0x3000)
}

/// Optional break after `cp` (typographical, representative classes:
/// hyphens/slashes/punctuation, CJK ideographs/kana/hangul).
pub fn optional_break_after(cp: u32, _prev: u32) -> bool {
    matches!(cp, b'-' as u32 | b'/' as u32 | b'\\' as u32 | 0x2010 | 0x2013 | 0x2014)
        || (0x2E80..=0x9FFF).contains(&cp)
        || (0xAC00..=0xD7AF).contains(&cp)
        || (0xF900..=0xFAFF).contains(&cp)
}

/// Optional break before `cp` (opening punctuation stays with next,
/// so break before path separators/underscores in typographical too).
pub fn optional_break_before(cp: u32, prev: u32) -> bool {
    prev != 0 && matches!(cp, b'_' as u32) && !is_breaking_space(prev)
}

/// Wrap text into lines: byte ranges (start, len) + result. Faithful
/// to upstream: overflow when pen reaches width with a break candidate
/// recorded; trailing space clipped; newline ends line; hard-limit
/// breaks mid-word; at least one character per line.
pub fn wrap_apply<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    max_pixel_width: i32,
    mode: i32,
    line_height: FtPix,
) -> (Vec<(usize, usize, FtPix)>, ResultBlf) {
    let bytes = text.as_bytes();
    let wrap_width: FtPix = if max_pixel_width != -1 {
        ft_pix_from_int(max_pixel_width)
    } else {
        i32::MAX
    };
    let line_height = line_height.max(ft_pix_from_int(1));
    let mut lines_out: Vec<(usize, usize, FtPix)> = Vec::new();
    let mut step = GlyphStep::default();
    let mut g_prev: Option<GlyphInfo> = None;
    let mut pen_y: FtPix = 0;
    let mut line_width: FtPix = 0;
    let mut lines = 0i32;
    let mut clip_bytes = 0usize;
    let mut start = 0usize;
    let mut last = [0usize; 2];

    while step.i < bytes.len() && bytes[step.i] != 0 {
        let i_curr = step.i;
        let mut do_draw = false;
        let had_glyph = step.step(provider, table, bytes);
        let mut probe = i_curr;
        let codepoint = utf8_step(bytes, &mut probe);
        let codepoint_prev = g_prev.map_or(0, |g| g.c);

        let overflows = had_glyph && step.pen_x_right >= wrap_width && step.pen_x != 0;
        if overflows && start != last[0] {
            do_draw = true;
        } else if mode & WRAP_HARD_LIMIT != 0 && overflows
            && !step.g.map_or(false, |g| g.combining)
        {
            last = [i_curr, i_curr];
            do_draw = true;
            clip_bytes = 0;
        } else if step.i >= bytes.len() || bytes[step.i] == 0 {
            last[0] = step.i + if codepoint != b'\n' as u32 { 1 } else { 0 };
            last[1] = step.i;
            do_draw = true;
            clip_bytes = 0;
        } else if codepoint == b'\n' as u32 {
            last = [i_curr + 1, step.i];
            do_draw = true;
            clip_bytes = 1;
        } else if codepoint != b' ' as u32 && codepoint_prev == b' ' as u32 {
            last = [i_curr, i_curr];
            clip_bytes = 1;
        } else if mode & WRAP_PATH != 0 {
            if matches!(codepoint, b'/' as u32 | b'\\' as u32 | b' ' as u32
                        | b'?' as u32 | b'&' as u32 | b'=' as u32) {
                last = [step.i, step.i];
                clip_bytes = 0;
            } else if matches!(codepoint, b'-' as u32 | b'_' as u32
                               | b'.' as u32 | b'%' as u32) {
                last = [i_curr, i_curr];
                clip_bytes = 0;
            }
        } else if mode & WRAP_TYPOGRAPHICAL != 0
            && !is_breaking_space(codepoint)
            && is_breaking_space(codepoint_prev)
        {
            last = [i_curr, i_curr];
            clip_bytes = utf8_len(codepoint_prev);
        } else if mode & WRAP_TYPOGRAPHICAL != 0
            && optional_break_after(codepoint, codepoint_prev)
        {
            last = [step.i, step.i];
            clip_bytes = 0;
        } else if mode & WRAP_TYPOGRAPHICAL != 0
            && optional_break_before(codepoint, codepoint_prev)
        {
            last = [i_curr, i_curr];
            clip_bytes = 0;
        }

        if do_draw {
            let len = (last[0].saturating_sub(start + clip_bytes))
                .min(bytes.len().saturating_sub(start));
            lines_out.push((start, len, pen_y));
            line_width = step.pen_x_right;
            start = last[0];
            step.reset_for_newline();
            step.i = last[1];
            pen_y -= line_height;
            g_prev = None;
            lines += 1;
            if start > bytes.len() {
                break;
            }
            continue;
        }
        g_prev = step.g;
    }
    (lines_out, ResultBlf { lines, width: ft_pix_to_int(line_width) })
}

pub fn string_wrap<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    max_pixel_width: i32,
    mode: i32,
    line_height: FtPix,
) -> Vec<(usize, usize)> {
    wrap_apply(provider, table, text, max_pixel_width, mode, line_height)
        .0.into_iter().map(|(s, l, _)| (s, l)).collect()
}

// -------------------------------------------------------------- measuring

/// Bounding box [xmin, xmax, ymin, ymax] of placed glyphs at pen_y.
pub fn boundbox_placed(placed: &[PlacedGlyph], pen_y: FtPix) -> [i32; 4] {
    let mut box_ = [32000, -32000, 32000, -32000];
    for p in placed {
        let xmin = ft_pix_to_int(p.pen_x + p.glyph.box_xmin);
        let xmax = ft_pix_to_int(p.pen_x + p.glyph.box_xmax);
        let ymin = ft_pix_to_int(pen_y + p.pen_y + p.glyph.box_ymin);
        let ymax = ft_pix_to_int(pen_y + p.pen_y + p.glyph.box_ymax);
        box_[0] = box_[0].min(xmin);
        box_[1] = box_[1].max(xmax);
        box_[2] = box_[2].min(ymin);
        box_[3] = box_[3].max(ymax);
    }
    if box_[0] > box_[1] {
        [0, 0, 0, 0]
    } else {
        box_
    }
}

pub fn boundbox<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    wrap: Option<(i32, i32, FtPix)>, // width, mode, line height
) -> ([i32; 4], ResultBlf) {
    match wrap {
        None => {
            let (placed, result) = layout_line(provider, table, text);
            (boundbox_placed(&placed, 0), result)
        }
        Some((width, mode, line_height)) => {
            let (lines, result) = wrap_apply(provider, table, text, width, mode, line_height);
            let mut union = [32000, -32000, 32000, -32000];
            for (start, len, pen_y) in lines {
                let slice = &text[start..(start + len).min(text.len())];
                let (placed, _) = layout_line(provider, table, slice);
                let b = boundbox_placed(&placed, pen_y);
                if b != [0, 0, 0, 0] {
                    union[0] = union[0].min(b[0]);
                    union[1] = union[1].max(b[1]);
                    union[2] = union[2].min(b[2]);
                    union[3] = union[3].max(b[3]);
                }
            }
            if union[0] > union[1] {
                union = [0, 0, 0, 0];
            }
            (union, result)
        }
    }
}

/// Byte length fitting in `width` px, and width occupied.
pub fn width_to_strlen<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    width: i32,
) -> (usize, i32) {
    let bytes = text.as_bytes();
    let mut step = GlyphStep::default();
    let limit = ft_pix_from_int(width);
    let mut fit_len = 0usize;
    let mut fit_width = 0;
    while step.i < bytes.len() && bytes[step.i] != 0 {
        let offset = step.i;
        if !step.step(provider, table, bytes) {
            continue;
        }
        if step.pen_x_right > limit && !step.g.map_or(false, |g| g.combining) {
            break;
        }
        fit_len = step.i;
        fit_width = ft_pix_to_int(step.pen_x_right);
        let _ = offset;
    }
    (fit_len, fit_width)
}

/// Same from the string end: bytes to skip from the start.
pub fn width_to_rstrlen<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    width: i32,
) -> (usize, i32) {
    // Measure each suffix start; pick the earliest fitting.
    let mut offsets: Vec<usize> = text.char_indices().map(|(i, _)| i).collect();
    offsets.push(text.len());
    for &start in &offsets {
        let (len, w) = width_to_strlen(provider, table, &text[start..], width);
        if start + len >= text.len() {
            return (start, w);
        }
    }
    (text.len(), 0)
}

/// Per-glyph info visits plus final terminator visit.
pub fn info_foreach_glyph<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
) -> Vec<(i32, usize, i32, i32)> {
    let bytes = text.as_bytes();
    let mut step = GlyphStep::default();
    let mut out = Vec::new();
    let mut index = 0i32;
    while step.i < bytes.len() && bytes[step.i] != 0 {
        let offset = step.i;
        let prev_right = step.pen_x_right;
        if step.step(provider, table, bytes) {
            out.push((index, offset, (step.i - offset) as i32,
                      ft_pix_to_int(step.pen_x_right - prev_right)));
        } else {
            out.push((index, offset, (step.i - offset) as i32, 0));
        }
        index += 1;
    }
    out.push((index, text.len(), 0, 0));
    out
}

/// Byte offset selected by mouse x: nearest glyph boundary.
pub fn str_offset_from_cursor_position<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    location_x: i32,
) -> usize {
    let (placed, result) = layout_line(provider, table, text);
    if location_x <= 0 {
        return 0;
    }
    if location_x >= result.width {
        return text.len();
    }
    for p in &placed {
        let left = ft_pix_to_int(p.pen_x);
        let right = left + ft_pix_to_int(p.glyph.advance_x);
        if location_x < (left + right) / 2 {
            return p.byte_offset;
        }
        if location_x < right {
            return p.byte_offset + utf8_len(p.glyph.c);
        }
    }
    text.len()
}

/// Glyph bounds at byte offset, or None past the end.
pub fn str_offset_to_glyph_bounds<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    str_offset: usize,
) -> Option<[i32; 4]> {
    let (placed, _) = layout_line(provider, table, text);
    placed.iter().find(|p| p.byte_offset == str_offset).map(|p| {
        [
            ft_pix_to_int(p.pen_x + p.glyph.box_xmin),
            ft_pix_to_int(p.pen_x + p.glyph.box_xmax),
            ft_pix_to_int(p.pen_y + p.glyph.box_ymin),
            ft_pix_to_int(p.pen_y + p.glyph.box_ymax),
        ]
    })
}

/// Left edge of caret at byte offset (centered on boundary).
pub fn str_offset_to_cursor<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    str_offset: usize,
    cursor_width: i32,
) -> i32 {
    let (placed, result) = layout_line(provider, table, text);
    let x = if str_offset >= text.len() {
        result.width
    } else {
        placed.iter()
            .find(|p| p.byte_offset >= str_offset)
            .map_or(result.width, |p| ft_pix_to_int(p.pen_x))
    };
    x - cursor_width / 2
}

/// Selection boxes [xmin, xmax, ymin, ymax], one per line segment.
pub fn str_selection_boxes<P: GlyphProvider>(
    provider: &mut P,
    table: &mut Option<Box<[[i32; 128]; 128]>>,
    text: &str,
    sel_start: usize,
    sel_length: usize,
    line_height: i32,
    ascender: i32,
    descender: i32,
) -> Vec<[i32; 4]> {
    let sel_end = sel_start + sel_length;
    let mut boxes = Vec::new();
    let mut line_start = 0usize;
    let mut line_index = 0i32;
    for line in text.split('\n') {
        let line_end = line_start + line.len();
        if sel_end > line_start && sel_start <= line_end {
            let from = sel_start.max(line_start) - line_start;
            let to = sel_end.min(line_end) - line_start;
            let x0 = str_offset_to_cursor(provider, table, line, from, 0);
            let x1 = str_offset_to_cursor(provider, table, line, to, 0);
            let top = ascender - line_index * line_height;
            boxes.push([x0, x1.max(x0), descender - line_index * line_height, top]);
        }
        line_start = line_end + 1;
        line_index += 1;
    }
    boxes
}

// ------------------------------------------------------------------- mono

/// Column width of a codepoint (wcwidth stand-in, representative).
pub fn wcwidth(cp: u32) -> i32 {
    if cp == 0 {
        return 0;
    }
    if cp < 32 || (0x7F..0xA0).contains(&cp) || is_combining_charcode(cp) {
        return 0;
    }
    if (0x1100..=0x115F).contains(&cp)
        || (0x2E80..=0x9FFF).contains(&cp)
        || (0xAC00..=0xD7AF).contains(&cp)
        || (0xF900..=0xFAFF).contains(&cp)
        || (0xFE30..=0xFE6F).contains(&cp)
        || (0xFF00..=0xFF60).contains(&cp)
        || (0x1F300..=0x1F9FF).contains(&cp)
        || (0x20000..=0x3FFFD).contains(&cp)
    {
        return 2;
    }
    1
}

/// Mono layout: fixed column width, tab stops, wide chars 2 columns.
/// Returns (placed pen positions, total columns).
pub fn layout_mono<P: GlyphProvider>(
    provider: &mut P,
    text: &str,
    char_width: i32,
    tab_columns: i32,
) -> (Vec<(GlyphInfo, i32)>, i32) {
    let bytes = text.as_bytes();
    let mut i = 0usize;
    let mut columns = 0i32;
    let mut pen_x = 0i32;
    let mut placed = Vec::new();
    while i < bytes.len() && bytes[i] != 0 {
        let cp = utf8_step(bytes, &mut i);
        let Some(g) = provider.glyph(cp) else { continue };
        placed.push((g, pen_x));
        let col = if cp == b'\t' as u32 {
            if tab_columns > 0 { tab_columns - (columns % tab_columns) } else { 1 }
        } else {
            wcwidth(cp)
        };
        columns += col;
        pen_x += char_width * col;
    }
    (placed, columns)
}

// ----------------------------------------------------------------- buffer

/// Composite coverage bitmaps into byte (RGBA/gray) or float buffers.
/// Color already converted by caller (see blf.cc buffer color init).
pub struct BufferTarget<'a> {
    pub byte_data: Option<&'a mut [u8]>,
    pub float_data: Option<&'a mut [f32]>,
    pub dims: [i32; 2],
    pub channels: i32,
    pub col_char: [u8; 4],
    pub col_float: [f32; 4],
}

/// Blend one glyph bitmap at pen position (y-up; buffer rows top-down
/// from baseline offset `origin_y`).
pub fn glyph_draw_buffer(
    target: &mut BufferTarget,
    bitmap: &[u8],
    glyph_dims: [i32; 2],
    glyph_pos: [i32; 2],
    pen: [i32; 2],
    origin_y: i32,
) {
    let (w, h) = (target.dims[0], target.dims[1]);
    for gy in 0..glyph_dims[1] {
        let row = origin_y - (pen[1] + glyph_pos[1]) + gy;
        if row < 0 || row >= h {
            continue;
        }
        for gx in 0..glyph_dims[0] {
            let col = pen[0] + glyph_pos[0] + gx;
            if col < 0 || col >= w {
                continue;
            }
            let src = (gy * glyph_dims[0] + gx) as usize;
            if src >= bitmap.len() {
                continue;
            }
            let coverage = bitmap[src] as f32 / 255.0;
            if coverage <= 0.0 {
                continue;
            }
            let pixel = (row * w + col) as usize;
            if let Some(data) = target.byte_data.as_deref_mut() {
                let base = pixel * target.channels as usize;
                if target.channels == 1 {
                    if base < data.len() {
                        let c = target.col_char[0] as f32;
                        data[base] = (data[base] as f32 * (1.0 - coverage)
                            + c * coverage) as u8;
                    }
                } else {
                    for ch in 0..4 {
                        if base + ch < data.len() {
                            let c = target.col_char[ch] as f32;
                            let a = if ch == 3 { coverage } else { coverage };
                            data[base + ch] = (data[base + ch] as f32 * (1.0 - a)
                                + c * a) as u8;
                        }
                    }
                }
            }
            if let Some(data) = target.float_data.as_deref_mut() {
                let base = pixel * target.channels as usize;
                let channels = target.channels.max(1) as usize;
                for ch in 0..channels.min(4) {
                    if base + ch < data.len() {
                        data[base + ch] = data[base + ch] * (1.0 - coverage)
                            + target.col_float[ch] * coverage;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- metrics

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlfMetrics {
    pub ascender: i32,
    pub descender: i32,
    pub line_height: i32,
    pub max_advance: i32,
    pub fixed_width: f32,
    pub bounds: [f32; 4],
}

pub fn font_metrics(size_metrics: (FtPix, FtPix, FtPix, FtPix),
                    fixed_width: i32, bounds: [f32; 4]) -> BlfMetrics {
    BlfMetrics {
        ascender: ft_pix_to_int(size_metrics.0),
        descender: ft_pix_to_int(size_metrics.1),
        line_height: ft_pix_to_int(size_metrics.2.max(ft_pix_from_int(1))),
        max_advance: ft_pix_to_int(size_metrics.3.max(ft_pix_from_int(1))),
        fixed_width: fixed_width as f32,
        bounds,
    }
}

pub fn display_name(family: Option<&str>, style: Option<&str>) -> Option<String> {
    family.map(|f| format!("{} {}", f, style.unwrap_or("")))
}

// ------------------------------------------------------------------ batch

#[derive(Clone, Debug, Default)]
pub struct BatchState {
    pub font_id: i32,
    pub ofs: [i32; 2],
    pub mat: [[f32; 4]; 4],
    pub enabled: bool,
    pub active: bool,
    pub simple_shader: bool,
    pub glyph_count: usize,
    pub cache_flush: Option<fn()>,
}

impl BatchState {
    pub fn begin(&mut self, font_id: i32, ofs: [i32; 2], mat: [[f32; 4]; 4],
                 simple_shader: bool, actions: &mut Vec<FtAction>) {
        if self.active && (self.font_id != font_id || self.mat != mat) {
            self.flush(actions);
        }
        if !self.active {
            if let Some(flush) = self.cache_flush {
                flush();
                actions.push(FtAction::CacheFlushCallback);
            }
            actions.push(FtAction::GpuBatchBegin { font_id });
            self.active = true;
            self.enabled = true;
            self.glyph_count = 0;
        }
        self.font_id = font_id;
        self.ofs = ofs;
        self.mat = mat;
        self.simple_shader = simple_shader;
    }
    pub fn add_glyphs(&mut self, count: usize, actions: &mut Vec<FtAction>) {
        self.glyph_count += count;
        if self.glyph_count >= 128 {
            self.flush(actions);
        }
    }
    pub fn flush(&mut self, actions: &mut Vec<FtAction>) {
        if self.active && self.glyph_count > 0 {
            actions.push(FtAction::GpuBatchDraw { glyph_count: self.glyph_count });
        }
        self.glyph_count = 0;
    }
    pub fn end(&mut self, actions: &mut Vec<FtAction>) {
        self.flush(actions);
        self.active = false;
        self.enabled = false;
    }
    /// Discard in-progress batch (driver-sync workaround).
    pub fn discard(&mut self, actions: &mut Vec<FtAction>) {
        self.glyph_count = 0;
        self.active = false;
        actions.push(FtAction::GpuBatchDiscard);
    }
}

// ------------------------------------------------------------- face details

/// Face facts for metrics extraction (FT_Face + OS/2 + post tables).
#[derive(Clone, Debug, Default)]
pub struct FaceDetails {
    pub units_per_em: i32,
    pub ascender: i32,
    pub descender: i32,
    pub height: i32,
    pub max_advance_width: i32,
    pub max_advance_height: i32,
    pub num_glyphs: i32,
    pub family_name: Option<String>,
    pub style_name: Option<String>,
    pub italic_angle_degrees: f32,
    pub underline_position: i32,
    pub underline_thickness: i32,
    pub os2_weight_class: Option<i32>,
    pub os2_width_class: Option<i32>,
    pub os2_family_class: i32,
    pub os2_selection_flags: i32,
    pub os2_cap_height: Option<i32>,
    pub os2_x_height: Option<i32>,
    pub os2_strikeout_position: Option<i32>,
    pub os2_strikeout_thickness: Option<i32>,
    pub os2_subscript: Option<(i32, i32, i32)>,   // size, xoff, yoff
    pub os2_superscript: Option<(i32, i32, i32)>,
    pub unicode_ranges: [u32; 4],
    pub face_flags: i64,
    pub has_kerning: bool,
    pub has_color: bool,
    pub scalable: bool,
    pub fixed_sizes_only: bool,
}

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
    pub ascender: i16,
    pub descender: i16,
    pub line_height: i16,
    pub x_height: i16,
    pub cap_height: i16,
    pub max_advance_width: i16,
    pub max_advance_height: i16,
    pub underline_position: i16,
    pub underline_thickness: i16,
    pub strikeout_position: i16,
    pub strikeout_thickness: i16,
}

/// Extract design metrics with upstream-style fallbacks when OS/2
/// fields are absent (weight 400/700 by bold flag, cap/x height as
/// fractions of ascender, width from OS/2 width class table).
pub fn extract_font_metrics(face: &FaceDetails) -> FontMetrics {
    const WIDTH_CLASS_FACTORS: [f32; 10] =
        [1.0, 0.5, 0.625, 0.75, 0.875, 1.0, 1.125, 1.25, 1.5, 2.0];
    let bold = face.os2_selection_flags & (1 << 5) != 0;
    let weight = face.os2_weight_class.unwrap_or(if bold { 700 } else { 400 });
    let width = face.os2_width_class
        .and_then(|c| WIDTH_CLASS_FACTORS.get(c as usize).copied())
        .unwrap_or(1.0);
    let ascender = face.ascender;
    FontMetrics {
        valid: face.units_per_em > 0,
        weight: weight.clamp(100, 900) as i16,
        width,
        slant: -face.italic_angle_degrees,
        spacing: 1.0,
        units_per_em: face.units_per_em as i16,
        family_class: face.os2_family_class as i16,
        selection_flags: face.os2_selection_flags as i16,
        num_glyphs: face.num_glyphs,
        ascender: ascender as i16,
        descender: face.descender as i16,
        line_height: face.height as i16,
        x_height: face.os2_x_height.unwrap_or(ascender / 2) as i16,
        cap_height: face.os2_cap_height.unwrap_or(ascender * 7 / 10) as i16,
        max_advance_width: face.max_advance_width as i16,
        max_advance_height: if face.max_advance_height != 0 {
            face.max_advance_height as i16
        } else {
            face.height as i16
        },
        underline_position: face.underline_position as i16,
        underline_thickness: face.underline_thickness as i16,
        strikeout_position: face.os2_strikeout_position
            .unwrap_or(ascender / 3) as i16,
        strikeout_thickness: face.os2_strikeout_thickness
            .unwrap_or(face.underline_thickness) as i16,
    }
}

/// Font subsystem init/exit action sequences.
pub fn font_init_actions() -> Vec<FtAction> {
    vec![
        FtAction::InitFreeType,
        FtAction::CacheManagerNew {
            max_faces: BLF_CACHE_MAX_FACES,
            max_sizes: BLF_CACHE_MAX_SIZES,
            max_bytes: BLF_CACHE_BYTES,
        },
        FtAction::CMapCacheNew,
    ]
}
pub fn font_exit_actions() -> Vec<FtAction> {
    vec![FtAction::CacheManagerDone, FtAction::DoneFreeType]
}

/// Ensure-size action: char size in 26.6 at fixed 72 DPI.
pub fn ensure_size_action(font_id: i32, size: f32) -> FtAction {
    FtAction::SetCharSize {
        font_id,
        size_26dot6: (blf_size_round(size) * 64.0) as i32,
        dpi: BLF_DPI,
    }
}

/// SVG icon draw setup: outline shadow from outline_alpha.
pub fn svg_icon_shadow(outline_alpha: f32) -> Option<[u8; 4]> {
    if outline_alpha > 0.0 {
        Some([0, 0, 0, (outline_alpha * 255.0) as u8])
    } else {
        None
    }
}

/// Expand 1-channel icon bitmap to RGBA (gray = alpha), or copy RGBA.
pub fn svg_icon_bitmap_rgba(bitmap: &[u8], dims: [i32; 2], channels: i32) -> Vec<u8> {
    let pixels = (dims[0].max(0) * dims[1].max(0)) as usize;
    if channels == 4 {
        return bitmap.iter().take(pixels * 4).copied().collect();
    }
    let mut out = vec![0u8; pixels * 4];
    if channels == 1 {
        for i in 0..pixels.min(bitmap.len()) {
            out[i * 4] = bitmap[i];
            out[i * 4 + 1] = bitmap[i];
            out[i * 4 + 2] = bitmap[i];
            out[i * 4 + 3] = bitmap[i];
        }
    }
    out
}

/// Simple provider for tests/callers: fixed advance per codepoint.
#[derive(Clone, Debug)]
pub struct FixedProvider {
    pub advance_px: i32,
    pub size_px: f32,
    pub advances: HashMap<u32, i32>,
}
impl GlyphProvider for FixedProvider {
    fn glyph(&mut self, charcode: u32) -> Option<GlyphInfo> {
        if charcode < 32 && charcode != b'\t' as u32 {
            return None;
        }
        let advance = self.advances.get(&charcode).copied().unwrap_or(self.advance_px);
        Some(GlyphInfo {
            c: charcode,
            idx: charcode,
            advance_x: ft_pix_from_int(advance),
            box_xmax: ft_pix_from_int(advance),
            box_ymax: ft_pix_from_int(self.size_px as i32),
            combining: is_combining_charcode(charcode),
            ..GlyphInfo::default()
        })
    }
    fn kerning_unscaled(&mut self, _prev: &GlyphInfo, _cur: &GlyphInfo) -> i32 { 0 }
    fn size(&self) -> f32 { self.size_px }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn provider() -> FixedProvider {
        FixedProvider { advance_px: 10, size_px: 20.0, advances: HashMap::new() }
    }
    #[test]
    fn layout_and_measure() {
        let mut p = provider();
        let mut table = None;
        let (placed, result) = layout_line(&mut p, &mut table, "abc");
        assert_eq!(placed.len(), 3);
        assert_eq!(result, ResultBlf { lines: 1, width: 30 });
        let (box_, _) = boundbox(&mut p, &mut table, "abc", None);
        assert_eq!(box_, [0, 30, 0, 20]);
        assert_eq!(width_to_strlen(&mut p, &mut table, "abcdef", 25), (2, 20));
        assert_eq!(str_offset_from_cursor_position(&mut p, &mut table, "abc", 14), 1);
        assert_eq!(str_offset_to_cursor(&mut p, &mut table, "abc", 2, 2), 19);
        let info = info_foreach_glyph(&mut p, &mut table, "ab");
        assert_eq!(info.len(), 3);
        assert_eq!(info[2], (2, 2, 0, 0));
    }
    #[test]
    fn wrapping_modes() {
        let mut p = provider();
        let mut table = None;
        // 10px per char, width 35: "aa bb cc" wraps after spaces.
        let lines = string_wrap(&mut p, &mut table, "aa bb cc", 35, 0, ft_pix_from_int(20));
        let texts: Vec<&str> = lines.iter()
            .map(|(s, l)| &"aa bb cc"[*s..*s + *l]).collect();
        assert_eq!(texts, vec!["aa", "bb", "cc"]);
        // Overflow word stays whole in minimal mode.
        let lines = string_wrap(&mut p, &mut table, "aaaaaa", 35, 0, ft_pix_from_int(20));
        assert_eq!(lines.len(), 1);
        // Hard limit breaks it.
        let lines = string_wrap(&mut p, &mut table, "aaaaaa", 35,
                                WRAP_HARD_LIMIT, ft_pix_from_int(20));
        assert!(lines.len() >= 2);
        // Explicit newline + empty line.
        let lines = string_wrap(&mut p, &mut table, "a\n\nb", 1000, 0, ft_pix_from_int(20));
        assert_eq!(lines.len(), 3);
        // Path mode breaks after slash.
        let lines = string_wrap(&mut p, &mut table, "aaa/bbb", 45,
                                WRAP_PATH, ft_pix_from_int(20));
        assert_eq!(lines.len(), 2);
    }
    #[test]
    fn mono_buffer_batch_metrics() {
        let mut p = provider();
        let (_, cols) = layout_mono(&mut p, "a\tb", 10, 4);
        assert_eq!(cols, 5); // a, tab to col 4, b
        assert_eq!(wcwidth(0x4E2D), 2);
        let mut data = vec![0u8; 4 * 4 * 4];
        let mut target = BufferTarget {
            byte_data: Some(&mut data), float_data: None, dims: [4, 4],
            channels: 4, col_char: [255, 0, 0, 255], col_float: [1.0, 0.0, 0.0, 1.0],
        };
        glyph_draw_buffer(&mut target, &[255], [1, 1], [0, 1], [0, 0], 4);
        drop(target);
        assert!(data.iter().any(|&b| b == 255));
        let mut batch = BatchState::default();
        let mut actions = Vec::new();
        batch.begin(1, [0, 0], [[0.0; 4]; 4], true, &mut actions);
        batch.add_glyphs(200, &mut actions);
        batch.end(&mut actions);
        assert!(actions.iter().any(|a| matches!(a, FtAction::GpuBatchDraw { .. })));
        let face = FaceDetails {
            units_per_em: 1000, ascender: 800, descender: -200, height: 1000,
            os2_weight_class: Some(700), ..Default::default()
        };
        let m = extract_font_metrics(&face);
        assert_eq!((m.weight, m.cap_height), (700, 560));
        assert_eq!(utf8_len(0x20AC), 3);
        let mut i = 0;
        assert_eq!(utf8_step(&[0xE9, b'a'], &mut i), 0xE9); // latin1 fallback
        assert_eq!(i, 1);
    }
}
