//! Rust port of upstream `source/blender/blenkernel/intern/vfont.cc`.
//! The VFont datablock: lifecycle, loading (built-in or from file, with
//! auto-pack), selection range helpers and the text clipboard.
//!
//! Self-contained model: `Main` is a Vec of fonts, file reading and the
//! FreeType parse are injected callbacks, blend IO is a snapshot record.

use std::collections::HashMap;
use std::sync::Mutex;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/vfont.cc";
pub const ORIGINAL_LINES: u32 = 550;
pub const STATUS: &str = "written-partial: Main/ID/blend IO are local models; FreeType parse and file reading are injected callbacks";

pub const FO_BUILTIN_NAME: &str = "<builtin>";
/// Object type for text (`OB_FONT` in DNA_object_types.h).
pub const OB_FONT: i16 = 4;
/// `G_FILE_AUTOPACK` in BKE_global.hh.
pub const G_FILE_AUTOPACK: i32 = 1 << 0;
/// Skip packed files when walking paths (`BKE_BPATH_FOREACH_PATH_SKIP_PACKED`).
pub const BPATH_FOREACH_PATH_SKIP_PACKED: i32 = 1 << 2;

#[derive(Debug, Clone, PartialEq)]
pub struct PackedFile {
    pub data: Vec<u8>,
}

impl PackedFile {
    pub fn duplicate(&self) -> Self {
        self.clone()
    }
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

/// Glyph cache entry summary (outlines live in the vfontdata module).
#[derive(Debug, Clone, PartialEq)]
pub struct VChar {
    pub width: f32,
    pub nurb_count: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VFontData {
    pub name: String,
    pub metrics: VFontDataMetrics,
    pub characters: HashMap<u32, Option<VChar>>,
}

impl VFontData {
    pub fn copy(&self) -> Self {
        self.clone()
    }
}

/// The VFont datablock.
#[derive(Debug, Clone)]
pub struct VFont {
    pub name: String,
    pub filepath: String,
    pub data: Option<VFontData>,
    pub packedfile: Option<PackedFile>,
    /// Runtime copy of the font bytes for FreeType to read from.
    pub temp_pf: Option<PackedFile>,
    pub users: i32,
    pub is_override_library: bool,
}

impl VFont {
    pub fn new(name: impl Into<String>) -> Self {
        VFont {
            name: name.into(),
            filepath: String::new(),
            data: None,
            packedfile: None,
            temp_pf: None,
            users: 1,
            is_override_library: false,
        }
    }
}

/// Registry of the embedded font bytes (`builtin_font_data/size`).
static BUILTIN_FONT: Mutex<Option<Vec<u8>>> = Mutex::new(None);

pub fn bke_vfont_builtin_register(mem: &[u8]) {
    *BUILTIN_FONT.lock().unwrap() = Some(mem.to_vec());
}

fn packedfile_new_from_builtin() -> Option<PackedFile> {
    BUILTIN_FONT
        .lock()
        .unwrap()
        .as_ref()
        .map(|data| PackedFile { data: data.clone() })
}

pub fn bke_vfont_is_builtin(vfont: &VFont) -> bool {
    vfont.filepath == FO_BUILTIN_NAME
}

/// Parse callback: packed bytes -> font data (FreeType in production).
pub type FontParser<'a> = dyn Fn(&PackedFile) -> Option<VFontData> + 'a;
/// File-read callback: path -> packed bytes.
pub type FileReader<'a> = dyn Fn(&str) -> Option<PackedFile> + 'a;

/// Datablock init: a fresh font starts as the built-in font if available.
pub fn vfont_init_data(vfont: &mut VFont, parse: &FontParser) {
    if let Some(pf) = packedfile_new_from_builtin() {
        if let Some(vfd) = parse(&pf) {
            vfont.data = Some(vfd);
            vfont.filepath = FO_BUILTIN_NAME.to_string();
        }
    }
}

/// Copy: duplicate packed file and font data; temp file is dropped.
pub fn vfont_copy_data(dst: &mut VFont) {
    dst.temp_pf = None;
    if let Some(pf) = &dst.packedfile {
        dst.packedfile = Some(pf.duplicate());
    }
    if let Some(data) = &dst.data {
        dst.data = Some(data.copy());
    }
}

pub fn vfont_free_data(vfont: &mut VFont) {
    bke_vfont_data_free(vfont);
    vfont.packedfile = None;
}

/// Path walking: nothing to visit for packed (when skipping) or built-in.
pub fn vfont_foreach_path(vfont: &VFont, flag: i32) -> Option<String> {
    if vfont.packedfile.is_some() && flag & BPATH_FOREACH_PATH_SKIP_PACKED != 0 {
        return None;
    }
    if bke_vfont_is_builtin(vfont) {
        return None;
    }
    Some(vfont.filepath.clone())
}

/// Snapshot written to a blend file. Runtime data is cleared first;
/// library-override fonts do not store the packed file (except in undo).
#[derive(Debug, Clone, PartialEq)]
pub struct VFontBlendSnapshot {
    pub name: String,
    pub filepath: String,
    pub packedfile: Option<PackedFile>,
}

pub fn vfont_blend_write(vfont: &mut VFont, is_undo: bool) -> VFontBlendSnapshot {
    vfont.data = None;
    vfont.temp_pf = None;
    if vfont.is_override_library && !is_undo {
        vfont.packedfile = None;
    }
    VFontBlendSnapshot {
        name: vfont.name.clone(),
        filepath: vfont.filepath.clone(),
        packedfile: vfont.packedfile.clone(),
    }
}

pub fn vfont_blend_read_data(snapshot: VFontBlendSnapshot) -> VFont {
    let mut vfont = VFont::new(snapshot.name);
    vfont.filepath = snapshot.filepath;
    vfont.packedfile = snapshot.packedfile;
    vfont.data = None;
    vfont.temp_pf = None;
    vfont
}

/// Ensure `data` is loaded from wherever the bytes live. Returns false and
/// leaves data unset when the font file cannot be found (callers then show
/// placeholder glyphs; no fallback font is substituted).
pub fn bke_vfont_data_ensure(
    vfont: &mut VFont,
    parse: &FontParser,
    read_file: &FileReader,
) -> bool {
    let pf: Option<PackedFile>;
    if bke_vfont_is_builtin(vfont) {
        pf = packedfile_new_from_builtin();
    } else if let Some(packed) = &vfont.packedfile {
        pf = Some(packed.clone());
        if vfont.temp_pf.is_none() {
            vfont.temp_pf = Some(packed.duplicate());
        }
    } else {
        pf = read_file(&vfont.filepath);
        if vfont.temp_pf.is_none() {
            vfont.temp_pf = read_file(&vfont.filepath);
        }
    }
    match pf {
        Some(pf) => {
            vfont.data = parse(&pf);
            vfont.data.is_some()
        }
        None => false,
    }
}

pub fn bke_vfont_data_free(vfont: &mut VFont) {
    vfont.data = None;
    vfont.temp_pf = None;
}

/// File-name part of a path.
pub fn path_file_part(filepath: &str) -> &str {
    filepath
        .rsplit(|c| c == '/' || c == '\\')
        .next()
        .unwrap_or(filepath)
}

/// Load a font into `fonts` (the Main font list). `fileflags` carries the
/// auto-pack preference. Returns the index of the new font.
pub fn bke_vfont_load(
    fonts: &mut Vec<VFont>,
    filepath: &str,
    fileflags: i32,
    parse: &FontParser,
    read_file: &FileReader,
) -> Option<usize> {
    let is_builtin = filepath == FO_BUILTIN_NAME;
    let filename = if is_builtin {
        filepath
    } else {
        path_file_part(filepath)
    };
    let pf = if is_builtin {
        packedfile_new_from_builtin()?
    } else {
        read_file(filepath)?
    };
    let vfd = parse(&pf)?;
    let id_name = if vfd.name.is_empty() {
        filename.to_string()
    } else {
        vfd.name.clone()
    };
    let mut vfont = VFont::new(id_name);
    vfont.data = Some(vfd);
    vfont.filepath = filepath.to_string();
    if !is_builtin && fileflags & G_FILE_AUTOPACK != 0 {
        vfont.packedfile = Some(pf);
    }
    if filename != FO_BUILTIN_NAME {
        vfont.temp_pf = read_file(filepath);
    }
    fonts.push(vfont);
    Some(fonts.len() - 1)
}

/// Make a path absolute against a base directory (already-absolute and
/// `//`-relative blend paths handled simply).
pub fn path_abs(filepath: &str, base: &str) -> String {
    if let Some(rest) = filepath.strip_prefix("//") {
        format!("{}/{}", base.trim_end_matches('/'), rest)
    } else if filepath.starts_with('/') {
        filepath.to_string()
    } else if base.is_empty() {
        filepath.to_string()
    } else {
        format!("{}/{}", base.trim_end_matches('/'), filepath)
    }
}

/// Load, or return the already-loaded font with the same absolute path
/// (bumping its user count, as upstream does).
pub fn bke_vfont_load_exists_ex(
    fonts: &mut Vec<VFont>,
    filepath: &str,
    blend_base: &str,
    fileflags: i32,
    parse: &FontParser,
    read_file: &FileReader,
) -> (Option<usize>, bool) {
    let filepath_abs = path_abs(filepath, blend_base);
    for (i, vfont) in fonts.iter_mut().enumerate() {
        if path_abs(&vfont.filepath, blend_base) == filepath_abs {
            vfont.users += 1;
            return (Some(i), true);
        }
    }
    (
        bke_vfont_load(fonts, filepath, fileflags, parse, read_file),
        false,
    )
}

pub fn bke_vfont_load_exists(
    fonts: &mut Vec<VFont>,
    filepath: &str,
    blend_base: &str,
    fileflags: i32,
    parse: &FontParser,
    read_file: &FileReader,
) -> Option<usize> {
    bke_vfont_load_exists_ex(fonts, filepath, blend_base, fileflags, parse, read_file).0
}

/// The built-in font, loaded on first use. Its user count is left at zero;
/// the caller is responsible for assigning a user.
pub fn bke_vfont_builtin_ensure(
    fonts: &mut Vec<VFont>,
    parse: &FontParser,
    read_file: &FileReader,
) -> Option<usize> {
    for (i, vfont) in fonts.iter().enumerate() {
        if bke_vfont_is_builtin(vfont) {
            return Some(i);
        }
    }
    let index = bke_vfont_load(fonts, FO_BUILTIN_NAME, 0, parse, read_file)?;
    fonts[index].users -= 1;
    Some(index)
}

/// Pack the font file if not already packed. Already-packed fonts are left
/// alone even if the source file has since vanished.
pub fn bke_vfont_packfile_ensure(vfont: &mut VFont, read_file: &FileReader) -> bool {
    if vfont.packedfile.is_some() {
        return true;
    }
    vfont.packedfile = read_file(&vfont.filepath);
    vfont.packedfile.is_some()
}

/// Per-character style info (DNA `CharInfo`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct CharInfo {
    pub kern: f32,
    pub mat_nr: i16,
    pub flag: u8,
}

/// Edit-mode text state fields selection logic reads (BKE `EditFont`).
#[derive(Debug, Clone, Copy, Default)]
pub struct EditFont {
    pub len: i32,
    pub pos: i32,
    pub selstart: i32,
    pub selend: i32,
}

/// Selection range and direction: `(start, end, direction)` with direction
/// +1/-1, or `None` for no selection. Indices are 0-based inclusive.
pub fn bke_vfont_select_get(
    editfont: Option<&EditFont>,
    ob_type: i16,
) -> Option<(i32, i32, i32)> {
    let ef = editfont?;
    if ob_type != OB_FONT {
        return None;
    }
    if ef.selstart == 0 {
        return None;
    }
    let (start, end, direction) = if ef.selstart <= ef.selend {
        (ef.selstart - 1, ef.selend - 1, 1)
    } else {
        (ef.selend, ef.selstart - 2, -1)
    };
    if start == end + 1 {
        return None;
    }
    Some((start, end, direction))
}

/// Clamp cursor/selection into the text length. Note the asymmetry:
/// selstart may sit one past the end, selend may not.
pub fn bke_vfont_select_clamp(ef: &mut EditFont) {
    ef.pos = ef.pos.min(ef.len);
    ef.selstart = ef.selstart.min(ef.len + 1);
    ef.selend = ef.selend.min(ef.len);
}

/// Text clipboard: code-points plus their style info.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VFontClipboard {
    pub text: Vec<char>,
    pub info: Vec<CharInfo>,
    pub len_utf8: usize,
}

impl VFontClipboard {
    pub fn free(&mut self) {
        self.text.clear();
        self.info.clear();
        self.len_utf8 = 0;
    }
    pub fn set(&mut self, text: &[char], info: &[CharInfo]) {
        self.free();
        self.text = text.to_vec();
        self.info = info.to_vec();
        self.len_utf8 = self.text.iter().map(|c| c.len_utf8()).sum();
    }
    pub fn len_utf32(&self) -> usize {
        self.text.len()
    }
}

static CLIPBOARD: Mutex<Option<VFontClipboard>> = Mutex::new(None);

pub fn bke_vfont_clipboard_free() {
    *CLIPBOARD.lock().unwrap() = None;
}

pub fn bke_vfont_clipboard_set(text: &[char], info: &[CharInfo]) {
    let mut clipboard = VFontClipboard::default();
    clipboard.set(text, info);
    *CLIPBOARD.lock().unwrap() = Some(clipboard);
}

pub fn bke_vfont_clipboard_get() -> Option<VFontClipboard> {
    CLIPBOARD.lock().unwrap().clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(pf: &PackedFile) -> Option<VFontData> {
        if pf.data.starts_with(b"FONT") {
            Some(VFontData {
                name: "Test Sans".into(),
                metrics: VFontDataMetrics::default(),
                characters: HashMap::new(),
            })
        } else {
            None
        }
    }
    fn read(path: &str) -> Option<PackedFile> {
        if path.ends_with(".ttf") {
            Some(PackedFile {
                data: b"FONT".to_vec(),
            })
        } else {
            None
        }
    }

    #[test]
    fn load_autopack_and_exists() {
        let mut fonts = Vec::new();
        let i = bke_vfont_load(&mut fonts, "/fonts/a.ttf", G_FILE_AUTOPACK, &parse, &read)
            .unwrap();
        assert_eq!(fonts[i].name, "Test Sans");
        assert!(fonts[i].packedfile.is_some());
        assert!(fonts[i].temp_pf.is_some());

        let (j, existed) =
            bke_vfont_load_exists_ex(&mut fonts, "/fonts/a.ttf", "", 0, &parse, &read);
        assert_eq!(j, Some(i));
        assert!(existed);
        assert_eq!(fonts[i].users, 2);
        assert!(bke_vfont_load(&mut fonts, "/fonts/missing.otf", 0, &parse, &read).is_none());
    }

    #[test]
    fn builtin_lifecycle() {
        bke_vfont_builtin_register(b"FONT-builtin");
        let mut fonts = Vec::new();
        let i = bke_vfont_builtin_ensure(&mut fonts, &parse, &read).unwrap();
        assert!(bke_vfont_is_builtin(&fonts[i]));
        assert_eq!(fonts[i].users, 0);
        assert_eq!(vfont_foreach_path(&fonts[i], 0), None);
        // Second ensure reuses.
        assert_eq!(bke_vfont_builtin_ensure(&mut fonts, &parse, &read), Some(i));
        assert_eq!(fonts.len(), 1);
    }

    #[test]
    fn selection_math() {
        let ef = EditFont {
            len: 10,
            pos: 3,
            selstart: 2,
            selend: 5,
        };
        assert_eq!(bke_vfont_select_get(Some(&ef), OB_FONT), Some((1, 4, 1)));
        let rev = EditFont {
            selstart: 6,
            selend: 2,
            ..ef
        };
        assert_eq!(bke_vfont_select_get(Some(&rev), OB_FONT), Some((2, 4, -1)));
        let none = EditFont { selstart: 0, ..ef };
        assert_eq!(bke_vfont_select_get(Some(&none), OB_FONT), None);
        assert_eq!(bke_vfont_select_get(Some(&ef), 0), None);

        let mut clamp = EditFont {
            len: 4,
            pos: 99,
            selstart: 99,
            selend: 99,
        };
        bke_vfont_select_clamp(&mut clamp);
        assert_eq!((clamp.pos, clamp.selstart, clamp.selend), (4, 5, 4));
    }

    #[test]
    fn clipboard_round_trip() {
        let text: Vec<char> = "héllo".chars().collect();
        let info = vec![CharInfo::default(); text.len()];
        bke_vfont_clipboard_set(&text, &info);
        let got = bke_vfont_clipboard_get().unwrap();
        assert_eq!(got.len_utf32(), 5);
        assert_eq!(got.len_utf8, 6);
        bke_vfont_clipboard_free();
        assert!(bke_vfont_clipboard_get().is_none());
    }
}
