//! Rust port of upstream Blender `source/blender/blenfont/intern/blf.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Public API layer: font registry with reference counting and fallback
//! stack, draw-parameter resolution, batching state, measuring/drawing
//! dispatch to the layout engine, buffer color conversion, display
//! names and VFont metrics. FreeType/GPU/OCIO are recorded actions.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf.cc";
pub const ORIGINAL_LINES: u32 = 788;
pub const STATUS: &str = "written-partial: FT_Init_FreeType/FT_New_Face/FT_Done_Face, GPU matrix/batch calls and OCIO colorspace conversion recorded as actions; layout delegated to injected measurer (blf_font port)";

pub const BLF_MAX_FONT: usize = 64;
pub const PROP_NONE: i32 = 0;
pub const PROP_MONOSPACED: i32 = 1 << 0;
pub const PROP_DEFAULT: i32 = 1 << 1;
pub const PROP_LAST_RESORT: i32 = 1 << 2;
pub const DRAW_ROTATION: i32 = 1 << 0;
pub const DRAW_CLIPPING: i32 = 1 << 1;
pub const DRAW_SHADOW: i32 = 1 << 2;
pub const DRAW_ASPECT: i32 = 1 << 3;
pub const VF_ASCEND_DEFAULT: f32 = 0.8;
pub const VF_EM_DEFAULT: f32 = 1.0;
pub const VF_SCALE_DEFAULT: f32 = 1.0 / 1000.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    FontInit,
    FontExit,
    FontFree { font_id: i32 },
    GlyphCacheClear { font_id: i32 },
    FtInitFreeType,
    FtNewFace { filepath: String },
    FtDoneFace,
    FtDoneFreeType,
    GpuMatrixPush,
    GpuMatrixTranslate { pos: [i32; 3] },
    GpuMatrixScale { aspect: [f32; 3] },
    GpuMatrixRotate2d { degrees: f32 },
    GpuMatrixPop,
    BatchDraw,
    FontDraw { font_id: i32, text_len: usize },
    FontDrawMono { font_id: i32, text_len: usize },
    FontDrawBuffer { font_id: i32, text_len: usize },
    DrawSvgIcon { icon_id: u32 },
    SvgIconBitmap { icon_id: u32 },
    CharacterToCurves { font_id: i32, unicode: u32 },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct FontEntry {
    pub filepath: Option<String>,
    /// In-memory identity (pointer stand-in) + size.
    pub mem_id: u64,
    pub mem_size: usize,
    pub mem_name: Option<String>,
    pub reference_count: u32,
    pub property_flags: i32,
    pub default_weight: i32,
    pub variation_axis_tags: Vec<u32>,
    pub family_name: Option<String>,
    pub style_name: Option<String>,
    pub ascender: i32,
    pub descender: i32,
    pub bbox_ymin: i32,
    pub bbox_ymax: i32,
    pub glyph_charcodes: Vec<u32>,
}

/// Registry mirroring global_font / global_fallback_font.
/// Slot 0 is never used (Python API reserves it for the interface font).
#[derive(Clone, Debug)]
pub struct FontRegistry {
    fonts: Vec<Option<FontEntry>>,
    fallback: Vec<i32>,
    pub actions: Vec<Action>,
    pub batch_enabled: bool,
}

impl Default for FontRegistry {
    fn default() -> Self {
        Self {
            fonts: vec![None; BLF_MAX_FONT],
            fallback: Vec::new(),
            actions: Vec::new(),
            batch_enabled: false,
        }
    }
}

/// Path comparison stand-in for BLI_path_cmp: separator-insensitive,
/// trailing separators ignored.
pub fn path_cmp(a: &str, b: &str) -> bool {
    let norm = |s: &str| s.replace('\\', "/").trim_end_matches('/').to_string();
    norm(a) == norm(b)
}

impl FontRegistry {
    pub fn new() -> Self { Self::default() }

    pub fn init(&mut self) -> i32 {
        self.fonts = vec![None; BLF_MAX_FONT];
        self.fallback.clear();
        self.actions.push(Action::FontInit);
        0
    }

    pub fn exit(&mut self) {
        self.fallback.clear();
        for i in 0..BLF_MAX_FONT {
            if self.fonts[i].take().is_some() {
                self.actions.push(Action::FontFree { font_id: i as i32 });
            }
        }
        self.actions.push(Action::FontExit);
    }

    pub fn cache_clear(&mut self) {
        for i in 0..BLF_MAX_FONT {
            if self.fonts[i].is_some() {
                self.actions.push(Action::GlyphCacheClear { font_id: i as i32 });
            }
        }
    }

    pub fn get(&self, fontid: i32) -> Option<&FontEntry> {
        if fontid >= 0 && (fontid as usize) < BLF_MAX_FONT {
            self.fonts[fontid as usize].as_ref()
        } else {
            None
        }
    }

    pub fn is_loaded_id(&self, fontid: i32) -> bool {
        self.get(fontid).is_some()
    }

    fn search_by_filepath(&self, filepath: &str) -> i32 {
        for (i, font) in self.fonts.iter().enumerate() {
            if let Some(font) = font {
                if let Some(path) = &font.filepath {
                    if path_cmp(path, filepath) {
                        return i as i32;
                    }
                }
            }
        }
        -1
    }

    fn search_by_mem(&self, mem_id: u64, mem_size: usize) -> i32 {
        for (i, font) in self.fonts.iter().enumerate() {
            if let Some(font) = font {
                if font.mem_id != 0 && font.mem_id == mem_id && font.mem_size == mem_size {
                    return i as i32;
                }
            }
        }
        -1
    }

    fn search_available(&self) -> i32 {
        for i in 1..BLF_MAX_FONT {
            if self.fonts[i].is_none() {
                return i as i32;
            }
        }
        -1
    }

    fn fallback_add(&mut self, fontid: i32) {
        if !self.fallback.contains(&fontid) && self.fallback.len() < BLF_MAX_FONT {
            self.fallback.push(fontid);
        }
    }

    pub fn fallback_fonts(&self) -> &[i32] { &self.fallback }

    /// Load with property flags. `exists`/`make` stand in for the
    /// filesystem check and blf_font_new_from_filepath.
    pub fn load_ex(
        &mut self,
        filepath: &str,
        flags: i32,
        exists: impl Fn(&str) -> bool,
        make: impl FnOnce(&str, i32) -> Option<FontEntry>,
    ) -> i32 {
        let existing = self.search_by_filepath(filepath);
        let id = if existing >= 0 {
            self.fonts[existing as usize].as_mut().unwrap().reference_count += 1;
            existing
        } else {
            let slot = self.search_available();
            if slot == -1 || !exists(filepath) {
                return -1;
            }
            let Some(mut entry) = make(filepath, flags) else { return -1 };
            entry.filepath = Some(filepath.to_string());
            entry.property_flags = flags;
            entry.reference_count = 1;
            self.fonts[slot as usize] = Some(entry);
            slot
        };
        if id >= 0 && flags & PROP_DEFAULT != 0 {
            self.fallback_add(id);
        }
        id
    }

    pub fn load(&mut self, filepath: &str,
                exists: impl Fn(&str) -> bool,
                make: impl FnOnce(&str, i32) -> Option<FontEntry>) -> i32 {
        self.load_ex(filepath, PROP_NONE, exists, make)
    }

    pub fn load_mem(&mut self, name: &str, mem_id: u64, mem_size: usize,
                    make: impl FnOnce(&str, u64, usize) -> Option<FontEntry>) -> i32 {
        let existing = self.search_by_mem(mem_id, mem_size);
        if existing >= 0 {
            self.fonts[existing as usize].as_mut().unwrap().reference_count += 1;
            return existing;
        }
        let slot = self.search_available();
        if slot == -1 || mem_size == 0 {
            return -1;
        }
        let Some(mut entry) = make(name, mem_id, mem_size) else { return -1 };
        entry.mem_id = mem_id;
        entry.mem_size = mem_size;
        entry.mem_name = Some(name.to_string());
        entry.reference_count = 1;
        self.fonts[slot as usize] = Some(entry);
        slot
    }

    pub fn add_reference(&mut self, fontid: i32) {
        if let Some(font) = self.fonts.get_mut(fontid.max(0) as usize)
            .and_then(|f| f.as_mut())
        {
            if fontid >= 0 {
                font.reference_count += 1;
            }
        }
    }

    /// Decrement refcount; true when the font actually unloaded.
    pub fn unload(&mut self, fontid: i32) -> bool {
        if fontid < 0 || fontid as usize >= BLF_MAX_FONT {
            return false;
        }
        let Some(font) = self.fonts[fontid as usize].as_mut() else { return false };
        font.reference_count = font.reference_count.saturating_sub(1);
        if font.reference_count == 0 {
            self.fonts[fontid as usize] = None;
            self.fallback.retain(|&id| id != fontid);
            self.actions.push(Action::FontFree { font_id: fontid });
            return true;
        }
        false
    }

    pub fn has_glyph(&self, fontid: i32, unicode: u32) -> bool {
        self.get(fontid)
            .map_or(false, |f| f.glyph_charcodes.contains(&unicode))
    }

    pub fn default_weight(&self, fontid: i32) -> i32 {
        self.get(fontid).map_or(400, |f| {
            if f.default_weight != 0 { f.default_weight } else { 400 }
        })
    }

    pub fn has_variable_weight(&self, fontid: i32) -> bool {
        const WGHT: u32 = 0x7767_6874;
        self.get(fontid)
            .map_or(false, |f| f.variation_axis_tags.contains(&WGHT))
    }

    pub fn display_name_from_id(&self, fontid: i32) -> Option<String> {
        self.get(fontid).and_then(|f| {
            f.family_name.as_ref().map(|family| {
                format!("{} {}", family, f.style_name.as_deref().unwrap_or(""))
            })
        })
    }

    /// Display name straight from a file, own FT library upstream.
    pub fn display_name_from_file(
        &mut self,
        filepath: &str,
        probe: impl FnOnce(&str) -> Option<(String, String)>,
    ) -> Option<String> {
        self.actions.push(Action::FtInitFreeType);
        self.actions.push(Action::FtNewFace { filepath: filepath.to_string() });
        let name = probe(filepath).map(|(family, style)| format!("{family} {style}"));
        if name.is_some() {
            self.actions.push(Action::FtDoneFace);
        }
        self.actions.push(Action::FtDoneFreeType);
        name
    }

    /// (ascend_ratio, em_ratio, scale) for VFont sizing.
    pub fn vfont_metrics(&self, fontid: i32) -> Option<(f32, f32, f32)> {
        let font = self.get(fontid)?;
        let complete = font.ascender != 0 && font.descender != 0
            && font.ascender != font.descender;
        let (mut ascend, mut em) = if complete {
            (font.ascender as f32 / (font.ascender - font.descender) as f32, VF_EM_DEFAULT)
        } else {
            (VF_ASCEND_DEFAULT, VF_EM_DEFAULT)
        };
        let scale = if font.bbox_ymax != font.bbox_ymin {
            let range = (font.bbox_ymax - font.bbox_ymin) as f32;
            if complete {
                em = (font.ascender - font.descender) as f32 / range;
            }
            1.0 / range
        } else {
            VF_SCALE_DEFAULT
        };
        if !complete {
            ascend = VF_ASCEND_DEFAULT;
        }
        Some((ascend, em, scale))
    }

    // ------------------------------------------------------------- batching
    pub fn batch_draw_begin(&mut self) {
        debug_assert!(!self.batch_enabled);
        self.batch_enabled = true;
    }
    pub fn batch_draw_flush(&mut self) {
        if self.batch_enabled {
            self.actions.push(Action::BatchDraw);
        }
    }
    pub fn batch_draw_end(&mut self) {
        debug_assert!(self.batch_enabled);
        self.actions.push(Action::BatchDraw);
        self.batch_enabled = false;
    }
}

// ---------------------------------------------------------- draw params

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawParams {
    pub position: [f32; 3],
    pub color: [f32; 4],
    pub shadow: i32,
    pub shadow_offset: [i32; 2],
    pub shadow_color: [f32; 4],
    pub angle: f32,
    pub aspect: [f32; 3],
    pub clip_rect: Option<[i32; 4]>,
}
impl Default for DrawParams {
    fn default() -> Self {
        Self {
            position: [0.0; 3], color: [1.0; 4], shadow: 0,
            shadow_offset: [0; 2], shadow_color: [0.0, 0.0, 0.0, 1.0],
            angle: 0.0, aspect: [1.0; 3], clip_rect: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawResolved {
    pub flags: i32,
    pub pos: [i32; 3],
    pub aspect: [f32; 3],
    pub angle: f32,
    pub color: [u8; 4],
    pub shadow: i32,
    pub shadow_x: i32,
    pub shadow_y: i32,
    pub shadow_color: [u8; 4],
    pub clip_rec: [i32; 4],
}

pub fn rgba_float_to_uchar(color: [f32; 4]) -> [u8; 4] {
    color.map(|c| (c.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Round position to integer pixels, nudging away from half pixels.
pub fn position_round(pos: [f32; 3], aspect: Option<[f32; 3]>) -> [i32; 3] {
    let mut out = [0i32; 3];
    for i in 0..3 {
        let a = aspect.map_or(1.0, |a| a[i]);
        let mut p = pos[i];
        let remainder = p - p.floor();
        if remainder > 0.4 && remainder < 0.6 {
            if remainder < 0.5 {
                p -= 0.1 * a;
            } else {
                p += 0.1 * a;
            }
        }
        out[i] = p.round() as i32;
    }
    out
}

pub fn draw_from_params(params: &DrawParams) -> DrawResolved {
    let mut draw = DrawResolved {
        flags: 0,
        pos: [0; 3],
        aspect: [1.0; 3],
        angle: 0.0,
        color: [255, 255, 0, 255],
        shadow: 0,
        shadow_x: 0,
        shadow_y: 0,
        shadow_color: [0; 4],
        clip_rec: [0; 4],
    };
    if params.angle != 0.0 {
        draw.flags |= DRAW_ROTATION;
        draw.angle = params.angle;
    }
    if params.aspect != [1.0; 3] {
        draw.flags |= DRAW_ASPECT;
        draw.aspect = params.aspect;
    }
    if let Some(clip) = params.clip_rect {
        draw.flags |= DRAW_CLIPPING;
        draw.clip_rec = clip;
    }
    if params.shadow != 0 {
        draw.flags |= DRAW_SHADOW;
        draw.shadow = params.shadow;
        draw.shadow_x = params.shadow_offset[0];
        draw.shadow_y = params.shadow_offset[1];
        draw.shadow_color = rgba_float_to_uchar(params.shadow_color);
    }
    draw.color = rgba_float_to_uchar(params.color);
    draw.pos = position_round(
        params.position,
        if draw.flags & DRAW_ASPECT != 0 { Some(draw.aspect) } else { None },
    );
    draw
}

/// GPU matrix actions wrapping a draw (only with rotation/aspect).
pub fn draw_gpu_actions(draw: &DrawResolved) -> (Vec<Action>, Vec<Action>) {
    if draw.flags & (DRAW_ROTATION | DRAW_ASPECT) == 0 {
        return (Vec::new(), Vec::new());
    }
    let mut start = vec![
        Action::GpuMatrixPush,
        Action::GpuMatrixTranslate { pos: draw.pos },
    ];
    if draw.flags & DRAW_ASPECT != 0 {
        start.push(Action::GpuMatrixScale { aspect: draw.aspect });
    }
    if draw.flags & DRAW_ROTATION != 0 {
        start.push(Action::GpuMatrixRotate2d {
            degrees: draw.angle * 180.0 / std::f32::consts::PI,
        });
    }
    (start, vec![Action::GpuMatrixPop])
}

// ------------------------------------------------------------ measuring

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style {
    pub fontid: i32,
    pub size: f32,
    pub weight: i32,
    pub flags: i32,
    pub wrap_width: i32,
    pub wrap_mode: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResultBlf {
    pub lines: i32,
    pub width: i32,
}

/// Layout-engine dispatch surface (blf_font port implements it).
pub trait Measurer {
    fn boundbox(&mut self, style: &Style, text: &str) -> ([i32; 4], ResultBlf);
    fn width_to_strlen(&mut self, style: &Style, text: &str, width: i32) -> (usize, i32);
    fn width_to_rstrlen(&mut self, style: &Style, text: &str, width: i32) -> (usize, i32);
    fn string_wrap(&mut self, style: &Style, text: &str, max_width: i32,
                   mode: i32) -> Vec<(usize, usize)>;
    fn metrics(&mut self, style: &Style) -> [f32; 6];
}

impl FontRegistry {
    pub fn boundbox<M: Measurer>(&mut self, m: &mut M, style: &Style, text: &str)
        -> ([i32; 4], ResultBlf)
    {
        if self.is_loaded_id(style.fontid) {
            m.boundbox(style, text)
        } else {
            ([0, 0, 0, 0], ResultBlf::default())
        }
    }
    pub fn width<M: Measurer>(&mut self, m: &mut M, style: &Style, text: &str) -> f32 {
        let (box_, _) = self.boundbox(m, style, text);
        (box_[1] - box_[0]) as f32
    }
    pub fn height<M: Measurer>(&mut self, m: &mut M, style: &Style, text: &str) -> f32 {
        let (box_, _) = self.boundbox(m, style, text);
        (box_[3] - box_[2]) as f32
    }
    pub fn width_and_height<M: Measurer>(&mut self, m: &mut M, style: &Style, text: &str)
        -> (f32, f32)
    {
        let (box_, _) = self.boundbox(m, style, text);
        ((box_[1] - box_[0]) as f32, (box_[3] - box_[2]) as f32)
    }
    pub fn width_to_strlen<M: Measurer>(&mut self, m: &mut M, style: &Style,
                                        text: &str, width: f32) -> (usize, f32) {
        if self.is_loaded_id(style.fontid) {
            let (len, w) = m.width_to_strlen(style, text, width as i32);
            (len, w as f32)
        } else {
            (0, 0.0)
        }
    }
    pub fn width_to_rstrlen<M: Measurer>(&mut self, m: &mut M, style: &Style,
                                         text: &str, width: f32) -> (usize, f32) {
        if self.is_loaded_id(style.fontid) {
            let (len, w) = m.width_to_rstrlen(style, text, width as i32);
            (len, w as f32)
        } else {
            (0, 0.0)
        }
    }
    pub fn string_wrap<M: Measurer>(&mut self, m: &mut M, style: &Style, text: &str,
                                    max_width: i32, mode: i32) -> Vec<(usize, usize)> {
        if self.is_loaded_id(style.fontid) {
            m.string_wrap(style, text, max_width, mode)
        } else {
            Vec::new()
        }
    }

    /// Record a GPU text draw; no-op for missing font/empty text.
    pub fn draw(&mut self, style: &Style, params: &DrawParams, text: &str) -> bool {
        if !self.is_loaded_id(style.fontid) || text.is_empty() {
            return false;
        }
        let draw = draw_from_params(params);
        let (start, end) = draw_gpu_actions(&draw);
        self.actions.extend(start);
        self.actions.push(Action::FontDraw {
            font_id: style.fontid, text_len: text.len(),
        });
        self.actions.extend(end);
        true
    }

    pub fn draw_mono(&mut self, style: &Style, params: &DrawParams, text: &str,
                     columns: i32) -> i32 {
        if !self.is_loaded_id(style.fontid) || text.is_empty() {
            return 0;
        }
        let draw = draw_from_params(params);
        let (start, end) = draw_gpu_actions(&draw);
        self.actions.extend(start);
        self.actions.push(Action::FontDrawMono {
            font_id: style.fontid, text_len: text.len(),
        });
        self.actions.extend(end);
        columns
    }

    pub fn draw_svg_icon(&mut self, default_fontid: i32, icon_id: u32,
                         headless: bool) -> bool {
        if headless || !self.is_loaded_id(default_fontid) {
            return false;
        }
        self.actions.push(Action::DrawSvgIcon { icon_id });
        true
    }

    pub fn character_to_curves(&mut self, fontid: i32, unicode: u32) -> bool {
        if !self.is_loaded_id(fontid) {
            return false;
        }
        self.actions.push(Action::CharacterToCurves { font_id: fontid, unicode });
        true
    }
}

// --------------------------------------------------------- buffer color

pub fn srgb_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Convert sRGB draw color for float (scene-linear) and byte buffers.
/// With a byte colorspace, conversion goes linear -> that space via
/// the injected transform; otherwise bytes are plain sRGB.
pub fn buffer_color_init(
    col_init: [f32; 4],
    colorspace: Option<&str>,
    linear_to_colorspace: impl Fn([f32; 4], &str) -> [f32; 4],
) -> ([f32; 4], [u8; 4]) {
    let col_float = [
        srgb_to_linear(col_init[0]),
        srgb_to_linear(col_init[1]),
        srgb_to_linear(col_init[2]),
        col_init[3],
    ];
    let col_char = match colorspace {
        Some(space) => rgba_float_to_uchar(linear_to_colorspace(col_float, space)),
        None => rgba_float_to_uchar(col_init),
    };
    (col_float, col_char)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn entry() -> FontEntry {
        FontEntry {
            default_weight: 400,
            family_name: Some("Ahem".to_string()),
            style_name: Some("Regular".to_string()),
            ascender: 800, descender: -200, bbox_ymin: -200, bbox_ymax: 800,
            glyph_charcodes: vec![65],
            ..FontEntry::default()
        }
    }
    #[test]
    fn registry_refcount_and_fallback() {
        let mut reg = FontRegistry::new();
        reg.init();
        let id = reg.load_ex("fonts/Ahem.ttf", PROP_DEFAULT, |_| true, |_, _| Some(entry()));
        assert_eq!(id, 1, "slot 0 reserved");
        assert_eq!(reg.load("fonts\\Ahem.ttf", |_| true, |_, _| Some(entry())), id);
        assert_eq!(reg.fallback_fonts(), &[1]);
        assert!(reg.is_loaded_id(id) && reg.has_glyph(id, 65));
        assert!(!reg.unload(id));
        assert!(reg.is_loaded_id(id));
        assert!(reg.unload(id));
        assert!(!reg.is_loaded_id(id));
        assert_eq!(reg.load("missing.ttf", |_| false, |_, _| Some(entry())), -1);
        let mem = reg.load_mem("mem", 42, 100, |_, _, _| Some(entry()));
        assert_eq!(reg.load_mem("other", 42, 100, |_, _, _| Some(entry())), mem);
        assert_eq!(reg.load_mem("empty", 43, 0, |_, _, _| Some(entry())), -1);
        assert_eq!(reg.display_name_from_id(mem).unwrap(), "Ahem Regular");
        let (ascend, em, scale) = reg.vfont_metrics(mem).unwrap();
        assert!((ascend - 0.8).abs() < 1e-6);
        assert!((em - 1.0).abs() < 1e-6);
        assert!((scale - 0.001).abs() < 1e-9);
        assert_eq!(reg.default_weight(99), 400);
    }
    #[test]
    fn draw_params_and_color() {
        assert_eq!(position_round([10.5, 10.45, 10.55], None), [11, 10, 11]);
        let params = DrawParams {
            position: [1.0, 2.0, 0.0], angle: 0.5,
            shadow: 1, shadow_offset: [1, -1], ..DrawParams::default()
        };
        let draw = draw_from_params(&params);
        assert_eq!(draw.flags, DRAW_ROTATION | DRAW_SHADOW);
        assert_eq!(draw.color, [255, 255, 255, 255]);
        let (start, end) = draw_gpu_actions(&draw);
        assert_eq!(start.len(), 3);
        assert_eq!(end.len(), 1);
        let (linear, bytes) = buffer_color_init([1.0, 0.5, 0.0, 1.0], None, |c, _| c);
        assert!((linear[0] - 1.0).abs() < 1e-6);
        assert!(linear[1] < 0.5);
        assert_eq!(bytes, [255, 128, 0, 255]);
        let mut reg = FontRegistry::new();
        reg.batch_draw_begin();
        reg.batch_draw_flush();
        reg.batch_draw_end();
        assert_eq!(reg.actions.len(), 2);
    }
}
