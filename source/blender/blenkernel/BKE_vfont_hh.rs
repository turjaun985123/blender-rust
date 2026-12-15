//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_vfont.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Vector-font text editing state and curve conversion API.
//! Omissions: FreeType glyph building and DNA Curve; edit-font state,
//! selection and clipboard logic ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_vfont.hh";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial";


#[derive(Clone, Copy, Debug, Default)]
pub struct CharTrans {
    pub offset: [f32; 2], pub rotate: f32,
    pub linenr: i16, pub charnr: i16, pub wordnr: i16,
    pub do_break: bool, pub is_overflow: bool, pub is_wrap: bool, pub is_smallcaps: bool,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct EditFontSelBox { pub x: f32, pub y: f32, pub w: f32, pub h: f32, pub rotate: f32 }
#[derive(Clone, Debug, Default)]
pub struct EditFont {
    pub textbuf: Vec<char>, pub font_size_eval: f32,
    pub textcurs: [[f32; 2]; 4], pub selboxes: Vec<EditFontSelBox>,
    pub pos: i32, pub selstart: i32, pub selend: i32,
    pub select_char_info_flag: i32, pub needs_flush_to_id: bool,
}
impl EditFont {
    pub fn len(&self) -> usize { self.textbuf.len() }
    pub fn select_get(&self) -> (i32, i32) {
        (self.selstart.min(self.selend), self.selstart.max(self.selend))
    }
    pub fn select_clamp(&mut self) {
        let n = self.len() as i32;
        self.pos = self.pos.clamp(0, n);
        self.selstart = self.selstart.clamp(0, n);
        self.selend = self.selend.clamp(0, n);
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditFontMode { Edit = 0, Curs = 1, CursUp = 2, CursDown = 3, Dupli = 4,
    PageUp = 8, PageDown = 9, LineBegin = 10, LineEnd = 11, SelChange = 12 }
pub fn curs_is_motion(mode: EditFontMode) -> bool {
    matches!(mode, EditFontMode::CursUp | EditFontMode::CursDown | EditFontMode::PageUp
        | EditFontMode::PageDown | EditFontMode::LineBegin | EditFontMode::LineEnd)
}
#[derive(Clone, Debug, Default)]
pub struct VFont { pub name: String, pub filepath: String, pub builtin: bool,
    pub data_loaded: bool, pub packed: bool }
#[derive(Default)]
pub struct VFontRegistry { fonts: Vec<VFont>, builtin_data: Option<Vec<u8>>,
    clipboard: Vec<char> }
impl VFontRegistry {
    pub fn builtin_register(&mut self, mem: &[u8]) { self.builtin_data = Some(mem.to_vec()); }
    pub fn builtin_ensure(&mut self) -> usize {
        if let Some(i) = self.fonts.iter().position(|f| f.builtin) { return i; }
        self.fonts.push(VFont { name: "Bfont".into(), builtin: true, ..Default::default() });
        self.fonts.len() - 1
    }
    pub fn is_builtin(&self, index: usize) -> bool {
        self.fonts.get(index).map(|f| f.builtin).unwrap_or(false)
    }
    pub fn load(&mut self, filepath: &str) -> usize {
        if let Some(i) = self.fonts.iter().position(|f| f.filepath == filepath) { return i; }
        let name = filepath.rsplit('/').next().unwrap_or(filepath).into();
        self.fonts.push(VFont { name, filepath: filepath.into(), ..Default::default() });
        self.fonts.len() - 1
    }
    pub fn load_exists(&self, filepath: &str) -> Option<usize> {
        self.fonts.iter().position(|f| f.filepath == filepath)
    }
    pub fn data_ensure(&mut self, index: usize) {
        if let Some(f) = self.fonts.get_mut(index) { f.data_loaded = true; }
    }
    pub fn data_free(&mut self, index: usize) {
        if let Some(f) = self.fonts.get_mut(index) { f.data_loaded = false; }
    }
    pub fn clipboard_set(&mut self, text: &[char]) { self.clipboard = text.to_vec(); }
    pub fn clipboard_get(&self) -> &[char] { &self.clipboard }
    pub fn clipboard_free(&mut self) { self.clipboard.clear(); }
}
/// Nearest text index to a cursor location over char transforms.
pub fn cursor_to_text_index(transforms: &[CharTrans], cursor: [f32; 2]) -> i32 {
    let mut best = -1i32; let mut best_dist = f32::INFINITY;
    for (i, t) in transforms.iter().enumerate() {
        let d = (t.offset[0] - cursor[0]).powi(2) + (t.offset[1] - cursor[1]).powi(2);
        if d < best_dist { best_dist = d; best = i as i32; }
    }
    best
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn registry_and_selection() {
        let mut r = VFontRegistry::default();
        let b = r.builtin_ensure();
        assert!(r.is_builtin(b));
        assert_eq!(r.builtin_ensure(), b);
        let mut e = EditFont { textbuf: "abc".chars().collect(), selstart: 3, selend: 1,
            ..Default::default() };
        assert_eq!(e.select_get(), (1, 3));
        e.pos = 99; e.select_clamp(); assert_eq!(e.pos, 3);
        assert!(curs_is_motion(EditFontMode::CursUp));
    }
}
