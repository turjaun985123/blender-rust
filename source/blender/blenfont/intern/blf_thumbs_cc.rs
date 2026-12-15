//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_thumbs.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Font thumbnail previews: pick sample glyphs matching the font's
//! script coverage (OS/2 unicode ranges), size them to fill the
//! thumbnail, and composite coverage into the alpha channel.
//! FreeType face/render calls are recorded actions; sample selection,
//! sizing and compositing are real.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_thumbs.cc";
pub const ORIGINAL_LINES: u32 = 418;
pub const STATUS: &str = "written-partial: FT_Init_FreeType/FT_New_Face/FT_Select_Charmap/FT_Set_Char_Size/FT_Get_Advance/FT_Load_Glyph/FT_Render_Glyph recorded as actions; full ~140-entry sample table reduced to representative script entries";

pub const BLF_SAMPLE_LEN: usize = 5;
pub const DEFAULT_SAMPLE: &[u32] = &[b'A' as u32, b'a' as u32, b'b' as u32, b'g' as u32];

/// One sample: codepoints, OS/2 ulUnicodeRange field (1-4, 0 = none),
/// coverage mask within that field. Order matters: most-likely intent
/// first, Latin/Greek/Coptic last (many feature fonts include them).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnicodeSample {
    pub sample: &'static [u32],
    pub field: i32,
    pub mask: u64,
}

// OS/2 coverage bits (TT_UCR_* values, field-relative).
mod ucr {
    pub const BASIC_LATIN: u64 = 1 << 0;
    pub const GREEK: u64 = 1 << 7;
    pub const CYRILLIC: u64 = 1 << 9;
    pub const ARMENIAN: u64 = 1 << 10;
    pub const HEBREW: u64 = 1 << 11;
    pub const ARABIC: u64 = 1 << 13;
    pub const DEVANAGARI: u64 = 1 << 15;
    pub const BENGALI: u64 = 1 << 16;
    pub const THAI: u64 = 1 << 24;
    pub const GEORGIAN: u64 = 1 << 26;
    // Field 2.
    pub const HANGUL: u64 = 1 << (56 - 32);
    pub const HIRAGANA: u64 = 1 << (49 - 32);
    pub const KATAKANA: u64 = 1 << (50 - 32);
    pub const BOPOMOFO: u64 = 1 << (51 - 32);
    pub const CJK: u64 = 1 << (59 - 32);
    pub const PRIVATE_USE: u64 = 1 << (60 - 32);
    // Field 3.
    pub const TIBETAN: u64 = 1 << (70 - 64);
    pub const MYANMAR: u64 = 1 << (74 - 64);
    pub const ETHIOPIC: u64 = 1 << (75 - 64);
    pub const BRAILLE: u64 = 1 << (93 - 64);
}

pub const UNICODE_SAMPLES: &[UnicodeSample] = &[
    UnicodeSample { sample: &[0xD55C, 0xAD6D, 0xC5B4], field: 2, mask: ucr::HANGUL },
    UnicodeSample { sample: &[0x3042, 0x30A2, 0x4E9C], field: 2, mask: ucr::HIRAGANA },
    UnicodeSample { sample: &[0x30A2, 0x30A4, 0x4E9C], field: 2, mask: ucr::KATAKANA },
    UnicodeSample { sample: &[0x3105, 0x3106, 0x3107], field: 2, mask: ucr::BOPOMOFO },
    UnicodeSample { sample: &[0x5E03, 0x4E01, 0x4F53], field: 2, mask: ucr::CJK },
    UnicodeSample { sample: &[0x05D0, 0x05DA, 0x05E4], field: 1, mask: ucr::HEBREW },
    UnicodeSample { sample: &[0xFEE6, 0xFEF4, 0xFEB3], field: 1, mask: ucr::ARABIC },
    UnicodeSample { sample: &[0x0905, 0x093F, 0x092A], field: 1, mask: ucr::DEVANAGARI },
    UnicodeSample { sample: &[0x0986, 0x0987, 0x098C], field: 1, mask: ucr::BENGALI },
    UnicodeSample { sample: &[0x0E05, 0x0E06, 0x0E07], field: 1, mask: ucr::THAI },
    UnicodeSample { sample: &[0x10A0, 0x10A1, 0x10A2], field: 1, mask: ucr::GEORGIAN },
    UnicodeSample { sample: &[0x0F00, 0x0F04, 0x0F08], field: 3, mask: ucr::TIBETAN },
    UnicodeSample { sample: &[0x1000, 0x1001, 0x1014], field: 3, mask: ucr::MYANMAR },
    UnicodeSample { sample: &[0x1202, 0x1207, 0x1250], field: 3, mask: ucr::ETHIOPIC },
    UnicodeSample { sample: &[0x1F600, 0x1F638], field: 0, mask: 0 },
    UnicodeSample { sample: &[0x280F, 0x2815, 0x283F], field: 3, mask: ucr::BRAILLE },
    UnicodeSample { sample: &[0xE000, 0xE001, 0xE002], field: 2, mask: ucr::PRIVATE_USE },
    // Near the end: many fonts contain these.
    UnicodeSample { sample: &[0x1F08, 0x03A6, 0x03A8], field: 1, mask: ucr::GREEK },
    UnicodeSample { sample: &[0x0518, 0x0409, 0x040F], field: 1, mask: ucr::CYRILLIC },
    UnicodeSample { sample: &[0x0533, 0x0537, 0x0539], field: 1, mask: ucr::ARMENIAN },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CharmapEncoding {
    Unicode,
    MsSymbol,
    AppleRoman,
    Other,
}

/// Face facts sample selection needs (from FT_Face + OS/2 table).
#[derive(Clone, Copy, Debug, Default)]
pub struct FaceInfo {
    pub encoding: Option<CharmapEncoding>,
    pub unicode_ranges: Option<[u32; 4]>,
    pub codepage_range1: u32,
    pub num_glyphs: i32,
    pub scalable: bool,
}

/// Choose sample codepoints. `has_glyph` stands in for FT_Get_Char_Index.
pub fn sample_text(face: &FaceInfo, has_glyph: impl Fn(u32) -> bool) -> Vec<u32> {
    if face.encoding == Some(CharmapEncoding::MsSymbol) {
        if has_glyph(0xF041) {
            return vec![0xF041, 0xF044, 0xF048];
        }
        if has_glyph(0xF030) {
            return vec![0xF030, 0xF031, 0xF032];
        }
        return vec![b'A' as u32, b'D' as u32, b'H' as u32];
    }
    if face.encoding != Some(CharmapEncoding::Unicode) {
        return DEFAULT_SAMPLE.to_vec();
    }
    let Some(ranges) = face.unicode_ranges else {
        return DEFAULT_SAMPLE.to_vec();
    };
    // "Last resort" fonts claim nearly everything.
    if ranges[0] == 0xFFFF_FFFF && ranges[1] == 0xFFFF_FFFF
        && ranges[2] == 0xFFFF_FFFF && ranges[3] >= 0x07FF_FFFF
    {
        return vec![0xE000, 0xFFFF];
    }
    let language_count: u32 = ranges.iter().map(|r| r.count_ones()).sum();
    // Code-page bits differentiate combined CJK fonts.
    let cp = face.codepage_range1;
    if cp & (1 << 19) != 0 || cp & (1 << 21) != 0 {
        return vec![0xD55C, 0xAD6D, 0xC5B4]; // Korean
    }
    if cp & (1 << 20) != 0 {
        return vec![0x7E41, 0x9AD4, 0x5B57]; // Traditional Chinese
    }
    if cp & (1 << 17) != 0 && cp & (1 << 18) == 0 {
        return vec![0x65E5, 0x672C, 0x8A9E]; // Japanese
    }
    if cp & (1 << 18) != 0 && cp & (1 << 17) == 0 {
        return vec![0x7B80, 0x4F53, 0x5B57]; // Simplified Chinese
    }
    let mut sample: Vec<u32> = DEFAULT_SAMPLE.to_vec();
    for s in UNICODE_SAMPLES {
        if s.field != 0 && s.mask != 0 {
            let idx = (s.field - 1) as usize;
            if idx >= 4 || (ranges[idx] as u64 & s.mask) == 0 {
                continue;
            }
        }
        if has_glyph(s.sample[0]) {
            sample = s.sample.to_vec();
            break;
        }
    }
    let has_latin = ranges[0] as u64 & ucr::BASIC_LATIN != 0 && has_glyph(b'A' as u32);
    let has_cjk = ranges[1] as u64 & ucr::CJK != 0;
    if has_latin && ((has_cjk && language_count > 40) || (!has_cjk && language_count > 5)) {
        return DEFAULT_SAMPLE.to_vec();
    }
    sample
}

/// Glyph ids for the sample; missing glyphs fall back to evenly
/// spaced ids across the font, as upstream.
pub fn sample_glyph_ids(
    codepoints: &[u32],
    num_glyphs: i32,
    char_index: impl Fn(u32) -> u32,
) -> Vec<u32> {
    let mut ids = Vec::new();
    for (i, &cp) in codepoints.iter().take(BLF_SAMPLE_LEN).enumerate() {
        if cp == 0 {
            break;
        }
        let mut id = char_index(cp);
        if id == 0 {
            id = ((num_glyphs / (BLF_SAMPLE_LEN as i32 + 1)) * (i as i32 + 1)).max(0) as u32;
        }
        ids.push(id);
    }
    ids
}

/// Font size filling up to 96% of the thumbnail in both dimensions.
/// `width`/`height` are sample extents measured at size `w`.
pub fn preview_font_size(w: i32, h: i32, width: i32, height: i32) -> f32 {
    let (w, h) = (w as f32, h as f32);
    let width = width.max(height) as f32;
    let height = height as f32;
    if width <= 0.0 || height <= 0.0 {
        return 0.0;
    }
    w.min(w * 0.96 / width * w).min(h * 0.96 / height * h)
}

/// One rendered glyph bitmap to composite.
#[derive(Clone, Debug, Default)]
pub struct GlyphBitmap {
    pub width: i32,
    pub rows: i32,
    pub left: i32,
    pub top: i32,
    pub advance_x_26dot6: i64,
    pub buffer: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FtAction {
    InitFreeType,
    NewFace { filepath: String },
    SelectCharmap { encoding: CharmapEncoding },
    SetCharSize { size_26dot6: i32 },
    GetAdvance { glyph_id: u32 },
    LoadGlyph { glyph_id: u32 },
    RenderGlyph { glyph_id: u32 },
    DoneFace,
    DoneFreeType,
}

/// Composite glyphs into an RGBA buffer's alpha channel, centered
/// horizontally with baselines at 70% height, saturating addition.
/// Returns glyphs successfully placed.
pub fn composite_preview(
    buf: &mut [u8],
    w: i32,
    h: i32,
    sample_width_at_w: i32,
    font_size: f32,
    glyphs: &[GlyphBitmap],
) -> usize {
    if w <= 0 || h <= 0 || buf.len() < (w * h * 4) as usize {
        return 0;
    }
    let left = ((w as f32 - sample_width_at_w as f32 * (font_size / w as f32)) / 2.0) as i32;
    let top = (h as f32 * 0.7) as i32;
    let mut advance_x: i64 = 0;
    let mut placed = 0;
    for glyph in glyphs.iter().take(BLF_SAMPLE_LEN) {
        placed += 1;
        for y in 0..glyph.rows {
            let dest_row = h - y - 1 + glyph.top - top;
            if dest_row < 0 || dest_row >= h {
                continue;
            }
            for x in 0..glyph.width {
                let dest_col = x + (advance_x >> 6) as i32 + glyph.left + left;
                if dest_col < 0 || dest_col >= w {
                    continue;
                }
                let src = (y * glyph.width + x) as usize;
                if src >= glyph.buffer.len() {
                    continue;
                }
                let dest = (dest_row * w * 4 + dest_col * 4 + 3) as usize;
                buf[dest] = (buf[dest] as u32 + glyph.buffer[src] as u32).min(255) as u8;
            }
        }
        advance_x += glyph.advance_x_26dot6;
    }
    placed
}

/// Full preview flow with injected face data. Charmap selection tries
/// Unicode, MS Symbol, Apple Roman, then the first available.
pub fn thumb_preview(
    filepath: &str,
    buf: &mut [u8],
    w: i32,
    h: i32,
    face: &FaceInfo,
    available_charmaps: &[CharmapEncoding],
    has_glyph: impl Fn(u32) -> bool,
    advances_px: &[i32],
    ascender_descender_px: i32,
    glyphs: &[GlyphBitmap],
    actions: &mut Vec<FtAction>,
) -> bool {
    actions.push(FtAction::InitFreeType);
    actions.push(FtAction::NewFace { filepath: filepath.to_string() });
    let finish = |actions: &mut Vec<FtAction>, ok: bool| {
        actions.push(FtAction::DoneFace);
        actions.push(FtAction::DoneFreeType);
        ok
    };
    if !face.scalable {
        return finish(actions, false);
    }
    let chosen = [CharmapEncoding::Unicode, CharmapEncoding::MsSymbol,
                  CharmapEncoding::AppleRoman]
        .into_iter()
        .find(|e| available_charmaps.contains(e))
        .or_else(|| available_charmaps.first().copied());
    let Some(encoding) = chosen else {
        return finish(actions, false);
    };
    actions.push(FtAction::SelectCharmap { encoding });
    let mut face = *face;
    face.encoding = Some(encoding);
    let codepoints = sample_text(&face, &has_glyph);
    let ids = sample_glyph_ids(&codepoints, face.num_glyphs, |cp| {
        if has_glyph(cp) { cp } else { 0 }
    });
    actions.push(FtAction::SetCharSize { size_26dot6: w * 64 });
    let mut width: i32 = 0;
    for (i, &id) in ids.iter().enumerate() {
        actions.push(FtAction::GetAdvance { glyph_id: id });
        width += advances_px.get(i).copied().unwrap_or(0);
    }
    let height = ascender_descender_px;
    let font_size = preview_font_size(w, h, width, height);
    if font_size < 1.0 {
        return finish(actions, false);
    }
    actions.push(FtAction::SetCharSize { size_26dot6: (font_size * 64.0) as i32 });
    for &id in &ids {
        actions.push(FtAction::LoadGlyph { glyph_id: id });
        actions.push(FtAction::RenderGlyph { glyph_id: id });
    }
    let placed = composite_preview(buf, w, h, width.max(height), font_size, glyphs);
    finish(actions, placed > 0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sample_selection() {
        let latin = FaceInfo {
            encoding: Some(CharmapEncoding::Unicode),
            unicode_ranges: Some([1, 0, 0, 0]),
            scalable: true,
            ..Default::default()
        };
        assert_eq!(sample_text(&latin, |cp| cp < 128), DEFAULT_SAMPLE.to_vec());
        let mut hebrew = latin;
        hebrew.unicode_ranges = Some([(1 << 11) | 1, 0, 0, 0]);
        assert_eq!(sample_text(&hebrew, |_| true), vec![0x05D0, 0x05DA, 0x05E4]);
        let symbol = FaceInfo { encoding: Some(CharmapEncoding::MsSymbol), ..latin };
        assert_eq!(sample_text(&symbol, |cp| cp == 0xF041),
                   vec![0xF041, 0xF044, 0xF048]);
        let mut last_resort = latin;
        last_resort.unicode_ranges = Some([u32::MAX, u32::MAX, u32::MAX, 0x7FFF_FFFF]);
        assert_eq!(sample_text(&last_resort, |_| true), vec![0xE000, 0xFFFF]);
        let mut korean_cp = latin;
        korean_cp.codepage_range1 = 1 << 19;
        assert_eq!(sample_text(&korean_cp, |_| true), vec![0xD55C, 0xAD6D, 0xC5B4]);
    }
    #[test]
    fn sizing_and_composite() {
        assert!(preview_font_size(100, 50, 100, 100) <= 48.0);
        assert_eq!(preview_font_size(100, 50, 0, 0), 0.0);
        let mut buf = vec![0u8; 10 * 10 * 4];
        let glyph = GlyphBitmap {
            width: 2, rows: 2, left: 0, top: 2,
            advance_x_26dot6: 3 * 64, buffer: vec![200, 100, 100, 200],
        };
        let placed = composite_preview(&mut buf, 10, 10, 4, 10.0, &[glyph.clone(), glyph]);
        assert_eq!(placed, 2);
        assert!(buf.iter().any(|&b| b == 200));
        assert_eq!(sample_glyph_ids(&[65, 66], 600, |cp| if cp == 65 { 1 } else { 0 }),
                   vec![1, 200]);
    }
}
