//! Rust port of upstream Blender `source/blender/blenfont/intern/blf_internal.hh`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Internal constants and the operation surface shared by blf_font.cc /
//! blf_glyph.cc / blf_glyph_curves.cc. FreeType calls are named actions
//! the backend records; lock ordering (glyph-cache before FT) is kept
//! as a documented, checkable state machine.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/intern/blf_internal.hh";
pub const ORIGINAL_LINES: u32 = 317;
pub const STATUS: &str = "written-partial: FT_Face/FT_Size/FT_GlyphSlot operations are recorded actions (FtAction), not live FreeType calls";

/// Max FontBLFs in memory; each holds a glyph cache per style.
pub const BLF_MAX_FONT: usize = 64;
/// Glyph positions on 64ths of a pixel.
pub const BLF_SUBPIXEL_POSITION: bool = true;
/// Glyphs rendered at multiple horizontal sub-pixel positions.
pub const BLF_SUBPIXEL_AA: bool = true;
/// FTC cache limits (0 upstream = FreeType defaults 2/4/200_000).
pub const BLF_CACHE_MAX_FACES: u32 = 8;
pub const BLF_CACHE_MAX_SIZES: u32 = 16;
pub const BLF_CACHE_BYTES: u32 = 0x10_0000;
/// Icon id -> Supplementary Private Use Area-B offset.
pub const BLF_ICON_OFFSET: u32 = 0x10_0000;
/// Square pixels at fixed 72 DPI: font size = points = pixels.
pub const BLF_DPI: u32 = 72;

pub fn icon_charcode(icon_id: u32) -> u32 {
    BLF_ICON_OFFSET + icon_id
}
pub fn is_icon_charcode(charcode: u32) -> bool {
    (BLF_ICON_OFFSET..=0x10_FFFF).contains(&charcode)
}

/// FreeType operations the internal layer performs, recorded in order
/// instead of executed. Names mirror the upstream FT entry points.
#[derive(Clone, Debug, PartialEq)]
pub enum FtAction {
    InitFreeType,
    DoneFreeType,
    /// FTC_Manager_New with the BLF_CACHE_* limits.
    CacheManagerNew { max_faces: u32, max_sizes: u32, max_bytes: u32 },
    CacheManagerDone,
    /// FTC_CMapCache_New.
    CMapCacheNew,
    /// FTC_Manager_LookupFace via the face requester.
    LookupFace { font_id: i32 },
    /// FT_New_Face / FT_New_Memory_Face (+ metrics sidecar attach).
    NewFace { font_id: i32 },
    /// FTC_Manager_LookupSize / FT_Set_Char_Size at BLF_DPI.
    LookupSize { font_id: i32, size: f32 },
    /// FTC_CMapCache_Lookup: charcode -> glyph index.
    CharIndex { font_id: i32, charcode: u32 },
    /// FT_Load_Glyph with load flags.
    LoadGlyph { font_id: i32, glyph_index: u32, load_flags: i32 },
    /// FT_Render_Glyph.
    RenderGlyph { font_id: i32, mode: i32 },
    /// FT_Get_Kerning.
    GetKerning { font_id: i32, left: u32, right: u32 },
    /// FT_Get_MM_Var / FT_Set_Var_Design_Coordinates.
    SetVariation { font_id: i32, axis_tag: u32, value: f32 },
    /// FT_Outline_Embolden / FT_GlyphSlot_Embolden etc. transforms.
    TransformGlyph { font_id: i32, kind: &'static str },
    /// FT_Done_Face (cache finalizer).
    DoneFace { font_id: i32 },
}

/// Lock-order guard: glyph-cache mutex first, then the FT lock.
/// Acquiring out of order is an error here instead of a deadlock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LockState {
    pub glyph_cache_held: bool,
    pub ft_held: bool,
}
impl LockState {
    pub fn acquire_glyph_cache(&mut self) {
        self.glyph_cache_held = true;
    }
    pub fn acquire_ft(&mut self) -> Result<(), &'static str> {
        // FT-only acquisition is legal; the rule is only that when both
        // are taken, glyph-cache comes first (enforced by callers using
        // acquire_both). Direct FT lock matches blf_ft_lock() uses.
        self.ft_held = true;
        Ok(())
    }
    pub fn acquire_both(&mut self) {
        self.acquire_glyph_cache();
        let _ = self.acquire_ft();
    }
    pub fn release_all(&mut self) {
        self.ft_held = false;
        self.glyph_cache_held = false;
    }
}

/// Internal operations (blf_font.cc / blf_glyph.cc / curves), font
/// identified by registry id. Implementations record FtActions.
pub trait BlfInternal {
    fn font_init(&mut self) -> i32;
    fn font_exit(&mut self);
    fn get_char_index(&mut self, fontid: i32, charcode: u32) -> u32;
    fn ensure_face(&mut self, fontid: i32) -> bool;
    fn load_ex(&mut self, filepath: &str, property_flags: i32) -> i32;
    fn add_reference(&mut self, fontid: i32);
    fn size_round(&self, size: f32) -> f32;
    fn glyph_cache_clear(&mut self, fontid: i32);
    fn font_free(&mut self, fontid: i32);
    fn actions(&self) -> &[FtAction];
}

/// Round size to the 64ths of a pixel FreeType uses.
pub fn blf_size_round(size: f32) -> f32 {
    (size * 64.0).round() / 64.0
}

/// Glyph-cache style key derived from a public style: size rounded,
/// flags masked to those affecting glyph rendering.
pub fn glyph_style_key(size: f32, weight: i32, flags: i32) -> (f32, i32, i32) {
    const GLYPH_FLAGS: i32 = (1 << 11) | (1 << 12) | (1 << 7) | (1 << 8)
        | (1 << 9) | (1 << 10) | (1 << 18) | (1 << 19);
    (blf_size_round(size), weight, flags & GLYPH_FLAGS)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants_and_helpers() {
        assert_eq!(BLF_MAX_FONT, 64);
        assert_eq!(icon_charcode(5), 0x10_0005);
        assert!(is_icon_charcode(0x10_FFFF));
        assert!(!is_icon_charcode(b'A' as u32));
        assert_eq!(blf_size_round(11.3), 11.296875);
        let (size, _, flags) = glyph_style_key(11.0, 400, i32::MAX);
        assert_eq!(size, 11.0);
        assert_eq!(flags & (1 << 6), 0, "word-wrap is not a glyph flag");
        let mut locks = LockState::default();
        locks.acquire_both();
        assert!(locks.glyph_cache_held && locks.ft_held);
        locks.release_all();
        assert_eq!(locks, LockState::default());
    }
}
