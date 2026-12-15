// Rust port of upstream `source/blender/blenkernel/intern/vfont_curve.cc`.
// Converting text to curve geometry: glyph cache lookup with placeholder
// fallback, character building (shear/rotation/smallcaps/offset), underline
// shapes, and the text layout engine (word wrap, alignment, text boxes,
// scale-to-fit bisection, cursor and selection boxes).
//
// Self-contained kernel: glyph outlines come from an injected cache
// (FreeType in production). Named omissions: text-on-curve deformation,
// exact upstream line-breaking minutiae (simplified wrap with the same
// inputs/outputs), depsgraph/Object plumbing.

use std::collections::HashMap;
use std::sync::RwLock;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/vfont_curve.cc";
pub const ORIGINAL_LINES: u32 = 2120;
pub const STATUS: &str = "written-partial: glyph outlines injected via cache (no FreeType); text-on-curve deformation omitted; wrap/alignment simplified but real";

/// Character style flags (`eCharInfoFlag` in DNA_curve_enums.h).
pub const CU_CHINFO_BOLD: u8 = 1 << 0;
pub const CU_CHINFO_ITALIC: u8 = 1 << 1;
pub const CU_CHINFO_UNDERLINE: u8 = 1 << 2;
pub const CU_CHINFO_SMALLCAPS: u8 = 1 << 4;

/// Horizontal alignment (`eCurveSpaceMode`).
pub const CU_ALIGN_X_LEFT: i32 = 0;
pub const CU_ALIGN_X_MIDDLE: i32 = 1;
pub const CU_ALIGN_X_RIGHT: i32 = 2;
pub const CU_ALIGN_X_JUSTIFY: i32 = 3;
pub const CU_ALIGN_X_FLUSH: i32 = 4;
/// Vertical alignment (`eCurveAlignY`).
pub const CU_ALIGN_Y_TOP_BASELINE: i32 = 0;
pub const CU_ALIGN_Y_TOP: i32 = 1;
pub const CU_ALIGN_Y_CENTER: i32 = 2;
pub const CU_ALIGN_Y_BOTTOM_BASELINE: i32 = 3;
pub const CU_ALIGN_Y_BOTTOM: i32 = 4;

/// Edit-font modes (`eEditFontMode` in BKE_vfont.hh).
pub const FO_EDIT: i32 = 0;
pub const FO_CURS: i32 = 1;
pub const FO_CURSUP: i32 = 2;
pub const FO_CURSDOWN: i32 = 3;
pub const FO_DUPLI: i32 = 4;
pub const FO_PAGEUP: i32 = 8;
pub const FO_PAGEDOWN: i32 = 9;
pub const FO_LINE_BEGIN: i32 = 10;
pub const FO_LINE_END: i32 = 11;
pub const FO_SELCHANGE: i32 = 12;

pub fn fo_curs_is_motion(mode: i32) -> bool {
    matches!(
        mode,
        FO_CURSUP | FO_CURSDOWN | FO_PAGEUP | FO_PAGEDOWN | FO_LINE_BEGIN | FO_LINE_END
    )
}

pub const FONT_TO_CURVE_SCALE_ITERATIONS: usize = 20;
pub const FONT_TO_CURVE_SCALE_THRESHOLD: f32 = 0.0001;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CharInfo {
    pub kern: f32,
    pub mat_nr: i16,
    pub flag: u8,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TextBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub fn textbox_scale(tb: &TextBox, scale: f32) -> TextBox {
    TextBox {
        x: tb.x * scale,
        y: tb.y * scale,
        w: tb.w * scale,
        h: tb.h * scale,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BezTriple {
    pub vec: [[f32; 2]; 3],
    pub radius: f32,
    pub h1: u8,
    pub h2: u8,
}

impl Default for BezTriple {
    fn default() -> Self {
        BezTriple {
            vec: [[0.0; 2]; 3],
            radius: 1.0,
            h1: 0,
            h2: 0,
        }
    }
}

pub const HD_VECT: u8 = 1;
pub const CU_BEZIER: i32 = 1;
pub const CU_NURB_CYCLIC: i32 = 1;

#[derive(Debug, Clone, PartialEq)]
pub struct Nurb {
    pub bezt: Vec<BezTriple>,
    /// Poly points (underline shapes); empty for bezier glyphs.
    pub bp: Vec<[f32; 4]>,
    pub resolu: i16,
    pub cyclic: bool,
    pub mat_nr: i16,
    pub charidx: i32,
    pub orderu: i16,
}

impl Default for Nurb {
    fn default() -> Self {
        Nurb {
            bezt: Vec::new(),
            bp: Vec::new(),
            resolu: 8,
            cyclic: false,
            mat_nr: 0,
            charidx: 0,
            orderu: 4,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VChar {
    pub nurbsbase: Vec<Nurb>,
    pub width: f32,
    pub bounds: RectF,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VFontDataMetrics {
    pub scale: f32,
    pub em_ratio: f32,
    pub ascend_ratio: f32,
}

impl Default for VFontDataMetrics {
    fn default() -> Self {
        VFontDataMetrics {
            scale: 1.0 / 1000.0,
            em_ratio: 1.0,
            ascend_ratio: 0.8,
        }
    }
}

pub fn vfont_metrics_ascent(metrics: &VFontDataMetrics) -> f32 {
    metrics.ascend_ratio * metrics.em_ratio
}
pub fn vfont_metrics_descent(metrics: &VFontDataMetrics) -> f32 {
    metrics.em_ratio - vfont_metrics_ascent(metrics)
}

/// Font data with a glyph cache; `None` values are known-missing glyphs.
/// The RwLock mirrors upstream's shared-VFont locking.
pub struct VFontData {
    pub name: String,
    pub metrics: VFontDataMetrics,
    pub characters: RwLock<HashMap<u32, Option<VChar>>>,
}

impl VFontData {
    pub fn new(name: impl Into<String>) -> Self {
        VFontData {
            name: name.into(),
            metrics: VFontDataMetrics::default(),
            characters: RwLock::new(HashMap::new()),
        }
    }
    pub fn with_glyph(mut self, code: u32, che: VChar) -> Self {
        self.characters.get_mut().unwrap().insert(code, Some(che));
        self
    }
}

/// Which of the four style fonts a character uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontSlot {
    Regular,
    Bold,
    Italic,
    BoldItalic,
}

pub fn vfont_from_charinfo(info: &CharInfo) -> FontSlot {
    match info.flag & (CU_CHINFO_BOLD | CU_CHINFO_ITALIC) {
        CU_CHINFO_BOLD => FontSlot::Bold,
        CU_CHINFO_ITALIC => FontSlot::Italic,
        x if x == CU_CHINFO_BOLD | CU_CHINFO_ITALIC => FontSlot::BoldItalic,
        _ => FontSlot::Regular,
    }
}

/// The four fonts of a text object; missing style fonts fall back to
/// regular, as upstream.
#[derive(Default)]
pub struct FontSet {
    pub regular: Option<VFontData>,
    pub bold: Option<VFontData>,
    pub italic: Option<VFontData>,
    pub bold_italic: Option<VFontData>,
}

impl FontSet {
    pub fn font_for(&self, info: &CharInfo) -> Option<&VFontData> {
        let chosen = match vfont_from_charinfo(info) {
            FontSlot::Regular => &self.regular,
            FontSlot::Bold => &self.bold,
            FontSlot::Italic => &self.italic,
            FontSlot::BoldItalic => &self.bold_italic,
        };
        chosen.as_ref().or(self.regular.as_ref())
    }
    fn metrics(&self) -> VFontDataMetrics {
        self.regular
            .as_ref()
            .map(|f| f.metrics)
            .unwrap_or_default()
    }
}

/// Find a cached glyph. Outer `None` = not loaded yet; inner `None` =
/// known missing.
pub fn vfont_char_find(vfd: &VFontData, charcode: u32) -> Option<Option<VChar>> {
    vfd.characters.read().unwrap().get(&charcode).cloned()
}

/// Find or lazily load a glyph through `loader` (FreeType upstream).
pub fn vfont_char_ensure(
    vfd: &VFontData,
    charcode: u32,
    loader: &dyn Fn(u32) -> Option<VChar>,
) -> Option<VChar> {
    if let Some(cached) = vfont_char_find(vfd, charcode) {
        return cached;
    }
    let mut characters = vfd.characters.write().unwrap();
    if let Some(cached) = characters.get(&charcode) {
        return cached.clone();
    }
    let che = loader(charcode);
    characters.insert(charcode, che.clone());
    che
}

/// Placeholder glyphs: blank for space, hollow rectangle otherwise.
pub struct VCharPlaceHolder {
    pub metrics: VFontDataMetrics,
    initialized: bool,
    che: [VChar; 2],
}

impl VCharPlaceHolder {
    pub fn new(metrics: VFontDataMetrics) -> Self {
        let blank = VChar {
            nurbsbase: Vec::new(),
            width: 0.0,
            bounds: RectF::default(),
        };
        VCharPlaceHolder {
            metrics,
            initialized: false,
            che: [blank.clone(), blank],
        }
    }

    pub fn ensure(&mut self, charcode: u32) -> VChar {
        let index = if charcode == ' ' as u32 { 0 } else { 1 };
        if !self.initialized {
            let metrics = self.metrics;
            let ascent = vfont_metrics_ascent(&metrics);
            let line_width = 0.05 * metrics.em_ratio;
            let width = 0.5 * metrics.em_ratio;
            self.che[0].width = width;
            self.che[1].width = width;

            // Hollow rectangle: outer contour plus reversed inner contour.
            let size_factor = [0.9f32, 0.9 - line_width * 2.0];
            let margin_y = (1.0 - size_factor[0]) / 2.0;
            for nu_index in 0..2 {
                let mut bounds = RectF {
                    xmin: width * margin_y,
                    xmax: width - margin_y,
                    ymin: 0.0,
                    ymax: ascent * size_factor[1],
                };
                if nu_index == 1 {
                    bounds.xmin += line_width;
                    bounds.xmax -= line_width;
                    bounds.ymin += line_width;
                    bounds.ymax -= line_width;
                }
                let corners = [
                    [bounds.xmin, bounds.ymin],
                    [bounds.xmin, bounds.ymax],
                    [bounds.xmax, bounds.ymax],
                    [bounds.xmax, bounds.ymin],
                ];
                let order: [usize; 4] = if nu_index == 0 {
                    [0, 1, 2, 3]
                } else {
                    [3, 2, 1, 0]
                };
                let bezt = order
                    .iter()
                    .map(|&i| BezTriple {
                        vec: [corners[i], corners[i], corners[i]],
                        radius: 1.0,
                        h1: HD_VECT,
                        h2: HD_VECT,
                    })
                    .collect();
                self.che[1].nurbsbase.push(Nurb {
                    bezt,
                    resolu: 8,
                    cyclic: true,
                    ..Nurb::default()
                });
            }
            self.initialized = true;
        }
        self.che[index].clone()
    }
}

pub fn vfont_char_find_or_placeholder(
    vfd: Option<&VFontData>,
    charcode: u32,
    placeholder: &mut VCharPlaceHolder,
) -> VChar {
    if let Some(vfd) = vfd {
        if let Some(Some(che)) = vfont_char_find(vfd, charcode) {
            return che;
        }
    }
    placeholder.ensure(charcode)
}

fn mid_v2v2(a: &mut [f32; 2], b: &mut [f32; 2]) {
    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
    *a = mid;
    *b = mid;
}

/// Text object settings layout reads (DNA `Curve` text fields).
#[derive(Debug, Clone)]
pub struct TextSettings {
    pub fsize: f32,
    pub spacing: f32,
    pub wordspace: f32,
    pub linedist: f32,
    pub shear: f32,
    pub smallcaps_scale: f32,
    pub ulpos: f32,
    pub ulheight: f32,
    pub xof: f32,
    pub yof: f32,
    pub spacemode: i32,
    pub align_y: i32,
    pub resolu: i16,
    pub textboxes: Vec<TextBox>,
    /// Scale text to fit the text box (overflow scaling).
    pub scale_to_fit: bool,
}

impl Default for TextSettings {
    fn default() -> Self {
        TextSettings {
            fsize: 1.0,
            spacing: 1.0,
            wordspace: 1.0,
            linedist: 1.0,
            shear: 0.0,
            smallcaps_scale: 0.75,
            ulpos: 0.0,
            ulheight: 0.05,
            xof: 0.0,
            yof: 0.0,
            spacemode: CU_ALIGN_X_LEFT,
            align_y: CU_ALIGN_Y_TOP_BASELINE,
            resolu: 12,
            textboxes: Vec::new(),
            scale_to_fit: false,
        }
    }
}

/// Build an underline rectangle, welding its left edge to the previous
/// underline's right edge when adjacent.
pub fn build_underline(
    settings: &TextSettings,
    rect: RectF,
    yofs: f32,
    rotate: f32,
    charidx: i32,
    mat_nr: i16,
    font_size: f32,
    prev: Option<&mut Nurb>,
) -> Nurb {
    let mut bp: Vec<[f32; 4]> = vec![
        [rect.xmin, rect.ymax + yofs, 0.0, 1.0],
        [rect.xmax, rect.ymax + yofs, 0.0, 1.0],
        [rect.xmax, rect.ymin + yofs, 0.0, 1.0],
        [rect.xmin, rect.ymin + yofs, 0.0, 1.0],
    ];
    if rotate != 0.0 {
        let (si, co) = (rotate.sin(), rotate.cos());
        for point in bp.iter_mut() {
            let x = point[0] - rect.xmin;
            let y = point[1] - rect.ymin;
            point[0] = co * x + si * y + rect.xmin;
            point[1] = -si * x + co * y + rect.ymin;
        }
    }
    for point in bp.iter_mut() {
        point[0] *= font_size;
        point[1] *= font_size;
    }
    if let Some(prev) = prev {
        if prev.bp.len() >= 4 {
            let (mut a, mut b) = (
                [prev.bp[1][0], prev.bp[1][1]],
                [bp[0][0], bp[0][1]],
            );
            mid_v2v2(&mut a, &mut b);
            prev.bp[1][0] = a[0];
            prev.bp[1][1] = a[1];
            bp[0][0] = b[0];
            bp[0][1] = b[1];
            let (mut a, mut b) = (
                [prev.bp[2][0], prev.bp[2][1]],
                [bp[3][0], bp[3][1]],
            );
            mid_v2v2(&mut a, &mut b);
            prev.bp[2][0] = a[0];
            prev.bp[2][1] = a[1];
            bp[3][0] = b[0];
            bp[3][1] = b[1];
        }
    }
    Nurb {
        bezt: Vec::new(),
        bp,
        resolu: settings.resolu,
        cyclic: true,
        mat_nr: if mat_nr >= 0 { mat_nr } else { 0 },
        charidx: charidx + 1000,
        orderu: 4,
    }
}

/// Copy a glyph's splines applying shear, rotation, smallcaps scale, then
/// offset and font size.
pub fn vfont_char_build_impl(
    settings: &TextSettings,
    che: Option<&VChar>,
    info: &CharInfo,
    is_smallcaps: bool,
    offset: [f32; 2],
    rotate: f32,
    charidx: i32,
    fsize: f32,
    nubase: &mut Vec<Nurb>,
) {
    let che = match che {
        Some(che) => che,
        None => return,
    };
    let shear = settings.shear;
    let (si, co) = (rotate.sin(), rotate.cos());
    for src in &che.nurbsbase {
        if src.bezt.is_empty() {
            continue;
        }
        let mut nu = src.clone();
        nu.resolu = settings.resolu;
        nu.charidx = charidx;
        nu.mat_nr = if info.mat_nr > 0 { info.mat_nr } else { 0 };
        for bezt in nu.bezt.iter_mut() {
            for point in bezt.vec.iter_mut() {
                if shear != 0.0 {
                    point[0] += shear * point[1];
                }
                if rotate != 0.0 {
                    let x = point[0];
                    point[0] = co * x + si * point[1];
                    point[1] = -si * x + co * point[1];
                }
                if is_smallcaps {
                    point[0] *= settings.smallcaps_scale;
                    point[1] *= settings.smallcaps_scale;
                }
                point[0] = (point[0] + offset[0]) * fsize;
                point[1] = (point[1] + offset[1]) * fsize;
            }
        }
        nubase.push(nu);
    }
}

/// Build one character by code point; C0 controls produce no geometry.
pub fn bke_vfont_char_build(
    settings: &TextSettings,
    fonts: &FontSet,
    charcode: u32,
    info: &CharInfo,
    is_smallcaps: bool,
    offset: [f32; 2],
    rotate: f32,
    charidx: i32,
    fsize: f32,
    nubase: &mut Vec<Nurb>,
) {
    let vfd = fonts.font_for(info);
    if vfd.is_none() {
        return;
    }
    let che = if charcode >= 32 {
        let mut placeholder = VCharPlaceHolder::new(vfd.unwrap().metrics);
        Some(vfont_char_find_or_placeholder(vfd, charcode, &mut placeholder))
    } else {
        None
    };
    vfont_char_build_impl(
        settings,
        che.as_ref(),
        info,
        is_smallcaps,
        offset,
        rotate,
        charidx,
        fsize,
        nubase,
    );
}

pub fn vfont_char_width(settings: &TextSettings, che: Option<&VChar>, is_smallcaps: bool) -> f32 {
    match che {
        None => 0.0,
        Some(che) => {
            if is_smallcaps {
                che.width * settings.smallcaps_scale
            } else {
                che.width
            }
        }
    }
}

/// Combining marks: zero advance and zero wcwidth. The range check is a
/// compact approximation of the Unicode combining blocks.
pub fn vfont_char_is_combining(charcode: u32, char_width: f32) -> bool {
    if char_width != 0.0 {
        return false;
    }
    matches!(charcode,
        0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD | 0x0610..=0x061A
        | 0x064B..=0x065F | 0x0670 | 0x06D6..=0x06DC | 0x0E31 | 0x0E34..=0x0E3A
        | 0x0E47..=0x0E4E | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF
        | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F)
}

pub fn vfont_char_apply_smallcaps(charcode: u32, is_smallcaps: bool) -> u32 {
    if is_smallcaps {
        char::from_u32(charcode)
            .and_then(|c| c.to_uppercase().next())
            .map(|c| c as u32)
            .unwrap_or(charcode)
    } else {
        charcode
    }
}

/// Input text: edit-mode buffer or the datablock string.
pub struct VFontInputTextInfo {
    pub text: Vec<char>,
    pub infos: Vec<CharInfo>,
}

pub fn vfont_input_text_info_init(
    edit_text: Option<(&[char], &[CharInfo])>,
    datablock_text: Option<(&str, &[CharInfo])>,
) -> Option<VFontInputTextInfo> {
    if let Some((text, infos)) = edit_text {
        return Some(VFontInputTextInfo {
            text: text.to_vec(),
            infos: infos.to_vec(),
        });
    }
    let (text, infos) = datablock_text?;
    Some(VFontInputTextInfo {
        text: text.chars().collect(),
        infos: infos.to_vec(),
    })
}

/// Scale-to-fit iteration state.
#[derive(Debug, Clone, Copy)]
pub struct VFontToCurveIter {
    pub iteration: usize,
    pub scale_to_fit: f32,
    pub bisect_min: f32,
    pub bisect_max: f32,
    pub ok: bool,
    pub word_wrap: bool,
    pub status: i32,
}

pub const VFONT_TO_CURVE_INIT: i32 = 0;
pub const VFONT_TO_CURVE_BISECT: i32 = 1;
pub const VFONT_TO_CURVE_SCALE_ONCE: i32 = 2;
pub const VFONT_TO_CURVE_DONE: i32 = 3;

/// Cursor query parameters.
#[derive(Debug, Clone, Copy)]
pub struct VFontCursorParams {
    pub cursor_location: [f32; 2],
    pub r_string_offset: i32,
}

/// Per-line layout summary.
#[derive(Debug, Clone, Copy, Default)]
pub struct TempLineInfo {
    pub x_min: f32,
    pub x_max: f32,
    pub char_nr: usize,
    pub wspace_nr: usize,
    pub start_index: usize,
    pub end_index: usize,
    pub baseline_y: f32,
    pub textbox_index: usize,
}

/// Where one character landed (font-size-scaled object space).
#[derive(Debug, Clone, Copy)]
pub struct CharPlacement {
    pub index: usize,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub line: usize,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct EditFontSelBox {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rotate: f32,
}

#[derive(Debug, Default)]
pub struct LayoutResult {
    pub nurbs: Vec<Nurb>,
    pub lines: Vec<TempLineInfo>,
    pub placements: Vec<CharPlacement>,
    pub selboxes: Vec<EditFontSelBox>,
    /// Cursor rectangle corners.
    pub textcurs: [[f32; 2]; 4],
    pub bounds: RectF,
    pub scale_to_fit: f32,
    pub font_size: f32,
}

struct LineDraft {
    start: usize,
    end: usize, // exclusive, excluding the newline
    width: f32, // in em units
    wspace_nr: usize,
    /// Index of the space this line wrapped at, if any. Upstream keeps
    /// a CharTrans entry for it (marked do_break/is_wrap), so it still
    /// gets a placement even though it starts no glyph on either line.
    wrap_separator: Option<usize>,
}

/// Advance width of one character in em units, including spacing/kern.
fn char_advance(
    settings: &TextSettings,
    fonts: &FontSet,
    ch: char,
    info: &CharInfo,
    placeholder: &mut VCharPlaceHolder,
) -> (f32, VChar, bool) {
    let is_smallcaps = info.flag & CU_CHINFO_SMALLCAPS != 0;
    let code = vfont_char_apply_smallcaps(ch as u32, is_smallcaps);
    let vfd = fonts.font_for(info);
    let che = vfont_char_find_or_placeholder(vfd, code, placeholder);
    let width = vfont_char_width(settings, Some(&che), is_smallcaps);
    let combining = vfont_char_is_combining(ch as u32, width);
    if combining {
        return (0.0, che, true);
    }
    // Character spacing: contract below 1, expand above (upstream xtrax).
    let xtrax = if settings.spacing < 1.0 {
        settings.spacing - 1.0
    } else {
        0.5 * settings.spacing - 0.5
    };
    let mut advance = width * (1.0 + xtrax) + info.kern;
    if ch == ' ' {
        advance *= settings.wordspace;
    }
    (advance, che, false)
}

/// Break text into lines for one text box width (em units; <= 0 = no wrap).
fn break_lines(
    settings: &TextSettings,
    fonts: &FontSet,
    text: &[char],
    infos: &[CharInfo],
    box_width_em: f32,
    word_wrap: bool,
    placeholder: &mut VCharPlaceHolder,
) -> Vec<LineDraft> {
    let info_at = |i: usize| infos.get(i).copied().unwrap_or_default();
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    let mut line_width = 0.0f32;
    let mut last_break: Option<(usize, f32)> = None; // (index after space, width)
    while i < text.len() {
        let ch = text[i];
        if ch == '\n' {
            lines.push(LineDraft {
                start,
                end: i,
                width: line_width,
                wspace_nr: text[start..i].iter().filter(|c| **c == ' ').count(),
                wrap_separator: None,
            });
            i += 1;
            start = i;
            line_width = 0.0;
            last_break = None;
            continue;
        }
        let (advance, _, _) = char_advance(settings, fonts, ch, &info_at(i), placeholder);
        if word_wrap && box_width_em > 0.0 && line_width + advance > box_width_em && i > start {
            if let Some((break_at, width_at_break)) = last_break {
                if break_at > start {
                    lines.push(LineDraft {
                        start,
                        end: break_at - 1,
                        width: width_at_break,
                        wspace_nr: text[start..break_at - 1]
                            .iter()
                            .filter(|c| **c == ' ')
                            .count(),
                        wrap_separator: Some(break_at - 1),
                    });
                    // Re-measure the remainder of the line.
                    start = break_at;
                    line_width = 0.0;
                    last_break = None;
                    i = start;
                    continue;
                }
            }
            // No break opportunity: hard wrap here.
            lines.push(LineDraft {
                start,
                end: i,
                width: line_width,
                wspace_nr: text[start..i].iter().filter(|c| **c == ' ').count(),
                wrap_separator: None,
            });
            start = i;
            line_width = 0.0;
            last_break = None;
            continue;
        }
        line_width += advance;
        if ch == ' ' {
            last_break = Some((i + 1, line_width));
        }
        i += 1;
    }
    lines.push(LineDraft {
        start,
        end: text.len(),
        width: line_width,
        wspace_nr: text[start..].iter().filter(|c| **c == ' ').count(),
        wrap_separator: None,
    });
    lines
}

/// Lay out text into curve geometry. `selection` is (start, end) inclusive
/// character indices for selection boxes; `cursor_pos` places the caret.
pub fn vfont_to_curve(
    settings: &TextSettings,
    fonts: &FontSet,
    text_info: &VFontInputTextInfo,
    selection: Option<(usize, usize)>,
    cursor_pos: Option<usize>,
) -> LayoutResult {
    let metrics = fonts.metrics();
    let ascent = vfont_metrics_ascent(&metrics);
    let descent = vfont_metrics_descent(&metrics);
    let line_height_em = metrics.em_ratio * settings.linedist;

    let boxes: Vec<TextBox> = if settings.textboxes.is_empty() {
        vec![TextBox::default()]
    } else {
        settings.textboxes.clone()
    };

    // Scale-to-fit: bisect the font scale so text fits the first box.
    // Horizontal fit when box height is zero, vertical otherwise; never
    // scale up.
    let mut iter = VFontToCurveIter {
        iteration: 0,
        scale_to_fit: 1.0,
        bisect_min: 0.0,
        bisect_max: 1.0,
        ok: false,
        word_wrap: !settings.scale_to_fit,
        status: VFONT_TO_CURVE_INIT,
    };
    let word_wrap = iter.word_wrap;
    let layout_at_scale = |scale: f32,
                           placeholder: &mut VCharPlaceHolder|
     -> (Vec<LineDraft>, f32, f32) {
        let font_size = settings.fsize * scale;
        let box0 = boxes[0];
        let width_em = if font_size != 0.0 {
            box0.w / font_size
        } else {
            0.0
        };
        let lines = break_lines(
            settings,
            fonts,
            &text_info.text,
            &text_info.infos,
            width_em,
            word_wrap,
            placeholder,
        );
        let max_width = lines.iter().map(|l| l.width).fold(0.0f32, f32::max) * font_size;
        let total_height = lines.len() as f32 * line_height_em * font_size;
        (lines, max_width, total_height)
    };

    let mut placeholder = VCharPlaceHolder::new(metrics);
    if settings.scale_to_fit && (boxes[0].w > 0.0 || boxes[0].h > 0.0) {
        iter.status = VFONT_TO_CURVE_BISECT;
        for _ in 0..FONT_TO_CURVE_SCALE_ITERATIONS {
            iter.iteration += 1;
            let (_, max_width, total_height) = layout_at_scale(iter.scale_to_fit, &mut placeholder);
            let fits = if boxes[0].h == 0.0 {
                max_width <= boxes[0].w
            } else {
                total_height <= boxes[0].h
            };
            if fits {
                iter.ok = true;
                iter.bisect_min = iter.scale_to_fit;
            } else {
                iter.bisect_max = iter.scale_to_fit;
            }
            let next = (iter.bisect_min + iter.bisect_max) * 0.5;
            if (next - iter.scale_to_fit).abs() < FONT_TO_CURVE_SCALE_THRESHOLD {
                iter.scale_to_fit = if iter.ok { iter.bisect_min } else { next };
                break;
            }
            iter.scale_to_fit = next;
        }
        iter.status = VFONT_TO_CURVE_DONE;
    }

    let font_size = settings.fsize * iter.scale_to_fit;
    let mut result = LayoutResult {
        scale_to_fit: iter.scale_to_fit,
        font_size,
        ..LayoutResult::default()
    };

    // Lines flow through text boxes: a box holds as many lines as fit its
    // height (unbounded when height is zero / single box).
    let mut remaining_start = 0usize;
    let mut line_index = 0usize;
    let info_at = |i: usize| text_info.infos.get(i).copied().unwrap_or_default();

    for (box_index, text_box) in boxes.iter().enumerate() {
        if remaining_start > text_info.text.len() {
            break;
        }
        let width_em = if font_size != 0.0 {
            text_box.w / font_size
        } else {
            0.0
        };
        let slice_text = &text_info.text[remaining_start..];
        let slice_infos: Vec<CharInfo> = (remaining_start..text_info.text.len())
            .map(&info_at)
            .collect();
        let drafts = break_lines(
            settings,
            fonts,
            slice_text,
            &slice_infos,
            width_em,
            iter.word_wrap,
            &mut placeholder,
        );
        let max_lines = if text_box.h > 0.0 && boxes.len() > 1 {
            ((text_box.h / (line_height_em * font_size)).floor() as usize).max(1)
        } else {
            usize::MAX
        };
        let take = drafts.len().min(max_lines);
        let box_lines = &drafts[..take];

        // Vertical alignment within the box.
        let total_height = box_lines.len() as f32 * line_height_em;
        let y_start = match settings.align_y {
            CU_ALIGN_Y_TOP => -ascent,
            CU_ALIGN_Y_CENTER => {
                if text_box.h > 0.0 && font_size != 0.0 {
                    -(text_box.h / font_size) * 0.5 + total_height * 0.5 - ascent
                } else {
                    total_height * 0.5 - ascent
                }
            }
            CU_ALIGN_Y_BOTTOM_BASELINE => total_height - line_height_em,
            CU_ALIGN_Y_BOTTOM => total_height - line_height_em + descent,
            _ => 0.0, // top baseline
        };

        for (line_in_box, draft) in box_lines.iter().enumerate() {
            let baseline_y = y_start - line_in_box as f32 * line_height_em;
            // Horizontal alignment (em units, relative to box x).
            let box_x_em = if font_size != 0.0 {
                (text_box.x + settings.xof) / font_size
            } else {
                0.0
            };
            let align_offset = match settings.spacemode {
                CU_ALIGN_X_MIDDLE => (width_em - draft.width) * 0.5,
                CU_ALIGN_X_RIGHT => width_em - draft.width,
                _ => 0.0,
            };
            let justify_extra = if settings.spacemode == CU_ALIGN_X_JUSTIFY
                && draft.wspace_nr > 0
                && width_em > draft.width
            {
                (width_em - draft.width) / draft.wspace_nr as f32
            } else {
                0.0
            };

            let mut x = box_x_em + align_offset;
            let y_offset = baseline_y + if font_size != 0.0 {
                (text_box.y + settings.yof) / font_size
            } else {
                0.0
            };
            let abs_start = remaining_start + draft.start;
            let abs_end = remaining_start + draft.end;
            let mut prev_underline: Option<usize> = None;

            for index in abs_start..abs_end {
                let ch = text_info.text[index];
                let info = info_at(index);
                let (advance, che, combining) =
                    char_advance(settings, fonts, ch, &info, &mut placeholder);
                let is_smallcaps = info.flag & CU_CHINFO_SMALLCAPS != 0;
                let draw_x = if combining {
                    // Over the previous character.
                    result
                        .placements
                        .last()
                        .map(|p| p.x / font_size)
                        .unwrap_or(x)
                } else {
                    x
                };
                if ch >= ' ' {
                    vfont_char_build_impl(
                        settings,
                        Some(&che),
                        &info,
                        is_smallcaps,
                        [draw_x, y_offset],
                        0.0,
                        index as i32,
                        font_size,
                        &mut result.nurbs,
                    );
                }
                if info.flag & CU_CHINFO_UNDERLINE != 0 {
                    let rect = RectF {
                        xmin: x,
                        xmax: x + advance,
                        ymin: settings.ulpos - settings.ulheight,
                        ymax: settings.ulpos,
                    };
                    let prev = prev_underline
                        .and_then(|i| result.nurbs.get_mut(i));
                    let underline = build_underline(
                        settings,
                        rect,
                        y_offset,
                        0.0,
                        index as i32,
                        info.mat_nr,
                        font_size,
                        prev,
                    );
                    result.nurbs.push(underline);
                    prev_underline = Some(result.nurbs.len() - 1);
                } else {
                    prev_underline = None;
                }
                result.placements.push(CharPlacement {
                    index,
                    x: draw_x * font_size,
                    y: y_offset * font_size,
                    width: advance * font_size,
                    line: line_index,
                });
                x += advance;
                if ch == ' ' {
                    x += justify_extra;
                }
            }

            if let Some(separator) = draft.wrap_separator {
                let index = remaining_start + separator;
                let info = info_at(index);
                let (advance, _, _) = char_advance(
                    settings,
                    fonts,
                    text_info.text[index],
                    &info,
                    &mut placeholder,
                );
                result.placements.push(CharPlacement {
                    index,
                    x: x * font_size,
                    y: y_offset * font_size,
                    width: advance * font_size,
                    line: line_index,
                });
                x += advance;
            }

            result.lines.push(TempLineInfo {
                x_min: (box_x_em + align_offset) * font_size,
                x_max: x * font_size,
                char_nr: abs_end - abs_start,
                wspace_nr: draft.wspace_nr,
                start_index: abs_start,
                end_index: abs_end,
                baseline_y: y_offset * font_size,
                textbox_index: box_index,
            });
            line_index += 1;
        }

        if take < drafts.len() {
            remaining_start += drafts[take].start;
        } else {
            remaining_start = text_info.text.len() + 1;
        }
    }

    // Bounds from placements.
    if !result.placements.is_empty() {
        let mut bounds = RectF {
            xmin: f32::INFINITY,
            xmax: f32::NEG_INFINITY,
            ymin: f32::INFINITY,
            ymax: f32::NEG_INFINITY,
        };
        for p in &result.placements {
            bounds.xmin = bounds.xmin.min(p.x);
            bounds.xmax = bounds.xmax.max(p.x + p.width);
            bounds.ymin = bounds.ymin.min(p.y - descent * font_size);
            bounds.ymax = bounds.ymax.max(p.y + ascent * font_size);
        }
        result.bounds = bounds;
    }

    // Selection boxes.
    if let Some((sel_start, sel_end)) = selection {
        for p in &result.placements {
            if p.index >= sel_start && p.index <= sel_end {
                result.selboxes.push(EditFontSelBox {
                    x: p.x,
                    y: p.y - descent * font_size,
                    w: p.width,
                    h: metrics.em_ratio * font_size,
                    rotate: 0.0,
                });
            }
        }
    }

    // Cursor rectangle at the caret position.
    if let Some(pos) = cursor_pos {
        let (cx, cy) = cursor_position(&result, pos, font_size);
        result.textcurs = [
            [cx, cy - descent * font_size],
            [cx, cy + ascent * font_size],
            [cx, cy + ascent * font_size],
            [cx, cy - descent * font_size],
        ];
    }

    result
}

fn cursor_position(result: &LayoutResult, pos: usize, font_size: f32) -> (f32, f32) {
    if let Some(p) = result.placements.iter().find(|p| p.index == pos) {
        return (p.x, p.y);
    }
    if let Some(p) = result.placements.last() {
        if pos > p.index {
            return (p.x + p.width, p.y);
        }
    }
    let _ = font_size;
    (0.0, 0.0)
}

/// Nearest text index for a cursor location in object space.
pub fn bke_vfont_cursor_to_text_index(result: &LayoutResult, cursor_location: [f32; 2]) -> i32 {
    if result.placements.is_empty() {
        return 0;
    }
    // Pick the line whose baseline is closest vertically.
    let mut best_line = 0usize;
    let mut best_dy = f32::INFINITY;
    for (i, line) in result.lines.iter().enumerate() {
        let dy = (line.baseline_y - cursor_location[1]).abs();
        if dy < best_dy {
            best_dy = dy;
            best_line = i;
        }
    }
    let line = &result.lines[best_line];
    for p in result.placements.iter().filter(|p| p.line == best_line) {
        if cursor_location[0] < p.x + p.width * 0.5 {
            return p.index as i32;
        }
    }
    line.end_index as i32
}

/// Move the caret per edit mode, using laid-out lines.
pub fn vfont_cursor_move(result: &LayoutResult, pos: usize, mode: i32, text_len: usize) -> usize {
    if result.lines.is_empty() {
        return pos.min(text_len);
    }
    let current_line = result
        .lines
        .iter()
        .position(|l| pos >= l.start_index && pos <= l.end_index)
        .unwrap_or(result.lines.len() - 1);
    let column = pos - result.lines[current_line].start_index;
    let move_to_line = |line: usize| -> usize {
        let line = &result.lines[line.min(result.lines.len() - 1)];
        (line.start_index + column).min(line.end_index)
    };
    match mode {
        FO_CURSUP => {
            if current_line == 0 {
                result.lines[0].start_index
            } else {
                move_to_line(current_line - 1)
            }
        }
        FO_CURSDOWN => {
            if current_line + 1 >= result.lines.len() {
                result.lines[current_line].end_index
            } else {
                move_to_line(current_line + 1)
            }
        }
        FO_PAGEUP => move_to_line(current_line.saturating_sub(10)),
        FO_PAGEDOWN => move_to_line(current_line + 10),
        FO_LINE_BEGIN => result.lines[current_line].start_index,
        FO_LINE_END => result.lines[current_line].end_index,
        _ => pos.min(text_len),
    }
}

/// Convenience entry: layout from plain text + infos.
pub fn bke_vfont_to_curve(
    settings: &TextSettings,
    fonts: &FontSet,
    text: &str,
    infos: &[CharInfo],
) -> LayoutResult {
    let text_info = VFontInputTextInfo {
        text: text.chars().collect(),
        infos: infos.to_vec(),
    };
    vfont_to_curve(settings, fonts, &text_info, None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn box_glyph(width: f32) -> VChar {
        let corner = |x: f32, y: f32| BezTriple {
            vec: [[x, y], [x, y], [x, y]],
            h1: HD_VECT,
            h2: HD_VECT,
            ..BezTriple::default()
        };
        VChar {
            nurbsbase: vec![Nurb {
                bezt: vec![
                    corner(0.0, 0.0),
                    corner(0.0, 0.7),
                    corner(width, 0.7),
                    corner(width, 0.0),
                ],
                cyclic: true,
                ..Nurb::default()
            }],
            width,
            bounds: RectF {
                xmin: 0.0,
                xmax: width,
                ymin: 0.0,
                ymax: 0.7,
            },
        }
    }

    fn fonts() -> FontSet {
        let mut regular = VFontData::new("test");
        for ch in "ABab ".chars() {
            regular = regular.with_glyph(ch as u32, box_glyph(0.5));
        }
        FontSet {
            regular: Some(regular),
            ..FontSet::default()
        }
    }

    #[test]
    fn placeholder_for_missing_glyph() {
        let mut placeholder = VCharPlaceHolder::new(VFontDataMetrics::default());
        let che = placeholder.ensure('X' as u32);
        assert_eq!(che.width, 0.5);
        assert_eq!(che.nurbsbase.len(), 2);
        let space = placeholder.ensure(' ' as u32);
        assert!(space.nurbsbase.is_empty());
    }

    #[test]
    fn layout_lines_and_wrap() {
        let settings = TextSettings {
            textboxes: vec![TextBox {
                x: 0.0,
                y: 0.0,
                w: 1.6,
                h: 0.0,
            }],
            ..TextSettings::default()
        };
        let result = bke_vfont_to_curve(&settings, &fonts(), "AB AB AB", &[]);
        assert!(result.lines.len() >= 2);
        assert_eq!(result.placements.len(), 8);
        assert!(!result.nurbs.is_empty());
    }

    #[test]
    fn newline_and_alignment() {
        let settings = TextSettings {
            spacemode: CU_ALIGN_X_MIDDLE,
            textboxes: vec![TextBox {
                x: 0.0,
                y: 0.0,
                w: 4.0,
                h: 0.0,
            }],
            ..TextSettings::default()
        };
        let result = bke_vfont_to_curve(&settings, &fonts(), "AB\nA", &[]);
        assert_eq!(result.lines.len(), 2);
        // "AB" width 1.0 centred in 4.0 box starts at 1.5.
        assert!((result.lines[0].x_min - 1.5).abs() < 1e-5);
        assert!(result.lines[1].baseline_y < result.lines[0].baseline_y);
    }

    #[test]
    fn cursor_index_and_motion() {
        let settings = TextSettings::default();
        let result = bke_vfont_to_curve(&settings, &fonts(), "AB\nAB", &[]);
        assert_eq!(bke_vfont_cursor_to_text_index(&result, [0.1, 0.0]), 0);
        assert_eq!(bke_vfont_cursor_to_text_index(&result, [10.0, 0.0]), 2);
        assert_eq!(vfont_cursor_move(&result, 1, FO_CURSDOWN, 5), 4);
        assert_eq!(vfont_cursor_move(&result, 4, FO_CURSUP, 5), 1);
        assert_eq!(vfont_cursor_move(&result, 4, FO_LINE_BEGIN, 5), 3);
        assert_eq!(vfont_cursor_move(&result, 3, FO_LINE_END, 5), 5);
    }

    #[test]
    fn underline_and_selection() {
        let settings = TextSettings::default();
        let infos = vec![
            CharInfo {
                flag: CU_CHINFO_UNDERLINE,
                ..CharInfo::default()
            },
            CharInfo {
                flag: CU_CHINFO_UNDERLINE,
                ..CharInfo::default()
            },
        ];
        let text_info = VFontInputTextInfo {
            text: "AB".chars().collect(),
            infos,
        };
        let result = vfont_to_curve(&settings, &fonts(), &text_info, Some((0, 1)), Some(1));
        // 2 glyph nurbs + 2 underline nurbs.
        assert_eq!(result.nurbs.len(), 4);
        assert_eq!(result.selboxes.len(), 2);
        assert!(result.textcurs[1][1] > result.textcurs[0][1]);
    }

    #[test]
    fn smallcaps_and_combining() {
        assert_eq!(vfont_char_apply_smallcaps('a' as u32, true), 'A' as u32);
        assert!(vfont_char_is_combining(0x0301, 0.0));
        assert!(!vfont_char_is_combining(0x0301, 0.5));
        assert_eq!(
            vfont_from_charinfo(&CharInfo {
                flag: CU_CHINFO_BOLD | CU_CHINFO_ITALIC,
                ..CharInfo::default()
            }),
            FontSlot::BoldItalic
        );
    }

    #[test]
    fn scale_to_fit_shrinks() {
        let settings = TextSettings {
            scale_to_fit: true,
            textboxes: vec![TextBox {
                x: 0.0,
                y: 0.0,
                w: 1.0,
                h: 0.0,
            }],
            ..TextSettings::default()
        };
        // "ABAB" is 2.0 wide at scale 1; box is 1.0 wide.
        let result = bke_vfont_to_curve(&settings, &fonts(), "ABAB", &[]);
        assert!(result.scale_to_fit < 0.6);
        assert!(result.bounds.xmax <= 1.01);
    }
}
