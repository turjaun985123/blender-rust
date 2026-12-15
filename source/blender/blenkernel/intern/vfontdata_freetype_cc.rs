//! Rust port of upstream `source/blender/blenkernel/intern/vfontdata_freetype.cc`.
//! Bridges FreeType (via BLF) and the vector-font data structures: font
//! metrics, per-character bezier outlines, and copying.
//!
//! Self-contained model: the FreeType side is a trait (`FreeTypeFont`) that
//! a real BLF/FreeType binding can implement; the caching, fallback and
//! copy logic from upstream is implemented against it. A tiny built-in
//! stub font is included so the logic is exercisable in tests.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/vfontdata_freetype.cc";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str =
    "written-partial: FreeType/BLF is a trait boundary (no real font parsing); glyph outlines come from the trait impl";

/// Default metrics (BLF_api.hh).
pub const BLF_VFONT_METRICS_SCALE_DEFAULT: f32 = 1.0 / 1000.0;
pub const BLF_VFONT_METRICS_EM_RATIO_DEFAULT: f32 = 1.0;
pub const BLF_VFONT_METRICS_ASCEND_RATIO_DEFAULT: f32 = 0.8;

/// One bezier triple: left handle, centre, right handle (2D points).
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

/// A glyph outline spline (subset of DNA `Nurb` used by fonts).
#[derive(Debug, Clone, PartialEq)]
pub struct Nurb {
    pub bezt: Vec<BezTriple>,
    pub resolu: i16,
    pub cyclic: bool,
    pub mat_nr: i16,
    pub charidx: i32,
}

impl Default for Nurb {
    fn default() -> Self {
        Nurb {
            bezt: Vec::new(),
            resolu: 8,
            cyclic: false,
            mat_nr: 0,
            charidx: 0,
        }
    }
}

/// Axis-aligned bounds (`rctf`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RectF {
    pub xmin: f32,
    pub xmax: f32,
    pub ymin: f32,
    pub ymax: f32,
}

/// One cached character. Absence in the map means "not loaded yet"; a
/// `None` value means "known not to exist in this font".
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
        let mut m = VFontDataMetrics {
            scale: 0.0,
            em_ratio: 0.0,
            ascend_ratio: 0.0,
        };
        bke_vfontdata_metrics_get_defaults(&mut m);
        m
    }
}

pub fn bke_vfontdata_metrics_get_defaults(metrics: &mut VFontDataMetrics) {
    metrics.scale = BLF_VFONT_METRICS_SCALE_DEFAULT;
    metrics.em_ratio = BLF_VFONT_METRICS_EM_RATIO_DEFAULT;
    metrics.ascend_ratio = BLF_VFONT_METRICS_ASCEND_RATIO_DEFAULT;
}

/// Loaded font data: name, metrics and the character cache.
#[derive(Debug, Clone, PartialEq)]
pub struct VFontData {
    pub characters: HashMap<u32, Option<VChar>>,
    pub name: String,
    pub metrics: VFontDataMetrics,
}

impl VFontData {
    pub fn new(name: impl Into<String>) -> Self {
        let mut characters = HashMap::new();
        characters.reserve(255);
        VFontData {
            characters,
            name: name.into(),
            metrics: VFontDataMetrics::default(),
        }
    }
}

/// Packed font bytes (DNA `PackedFile` subset).
#[derive(Debug, Clone, PartialEq)]
pub struct PackedFile {
    pub data: Vec<u8>,
}

/// What upstream gets from BLF/FreeType. Implementations parse real font
/// bytes; `load` returning `None` mirrors `BLF_load_mem` failing.
pub trait FreeTypeFont: Sized {
    fn load(data: &[u8]) -> Option<Self>;
    fn display_name(&self) -> String;
    /// (ascend_ratio, em_ratio, scale); `None` uses defaults.
    fn vfont_metrics(&self) -> Option<(f32, f32, f32)>;
    /// Convert one character to curves. `use_fallback` allows a fallback
    /// font stack for missing glyphs (only for the built-in font).
    fn character_to_curves(
        &self,
        character: u32,
        scale: f32,
        use_fallback: bool,
    ) -> Option<VChar>;
}

/// Strip invalid UTF-8 sequences in place, like
/// `BLI_str_utf8_invalid_strip` on a fixed buffer.
pub fn strip_invalid_utf8(name: &str) -> String {
    String::from_utf8_lossy(name.as_bytes()).into_owned()
}

/// Build `VFontData` from packed font bytes. Generic over the FreeType
/// backend so tests can substitute a stub.
pub fn bke_vfontdata_from_freetypefont<F: FreeTypeFont>(pf: &PackedFile) -> Option<VFontData> {
    let font = F::load(&pf.data)?;
    let mut vfd = VFontData::new(strip_invalid_utf8(&font.display_name()));
    match font.vfont_metrics() {
        Some((ascend_ratio, em_ratio, scale)) => {
            vfd.metrics = VFontDataMetrics {
                scale,
                em_ratio,
                ascend_ratio,
            };
        }
        None => bke_vfontdata_metrics_get_defaults(&mut vfd.metrics),
    }
    Some(vfd)
}

/// Deep copy, including every cached character (and known-missing marks).
pub fn bke_vfontdata_copy(src: &VFontData) -> VFontData {
    let mut characters = HashMap::with_capacity(src.characters.len());
    for (code, che) in &src.characters {
        characters.insert(*code, che.as_ref().map(bke_vfontdata_char_copy));
    }
    VFontData {
        characters,
        name: src.name.clone(),
        metrics: src.metrics,
    }
}

pub fn bke_vfontdata_char_copy(src: &VChar) -> VChar {
    VChar {
        nurbsbase: src.nurbsbase.clone(),
        width: src.width,
        bounds: src.bounds,
    }
}

/// The font fields character loading needs (DNA `VFont` subset).
#[derive(Debug, Clone)]
pub struct VFont {
    pub filepath: String,
    pub data: Option<VFontData>,
    pub temp_pf: Option<PackedFile>,
}

pub const FO_BUILTIN_NAME: &str = "<builtin>";

impl VFont {
    pub fn is_builtin(&self) -> bool {
        self.filepath == FO_BUILTIN_NAME
    }
}

/// Load one character through FreeType and cache the result — including
/// caching failure as `None` so the font is not re-opened for it.
/// `builtin_data` supplies the embedded font bytes for the built-in font.
/// Returns the cached character, if it exists.
pub fn bke_vfontdata_char_from_freetypefont<F: FreeTypeFont>(
    vfont: &mut VFont,
    character: u32,
    builtin_data: Option<&[u8]>,
) -> Option<VChar> {
    let is_builtin = vfont.is_builtin();
    // Fallback stack only for the default/built-in font, so a deliberately
    // chosen font renders predictably with placeholders for missing glyphs.
    let use_fallback = is_builtin;

    let bytes: Vec<u8> = if is_builtin {
        builtin_data?.to_vec()
    } else {
        vfont.temp_pf.as_ref()?.data.clone()
    };
    let font = F::load(&bytes)?;
    let data = vfont.data.as_mut()?;
    let che = font.character_to_curves(character, data.metrics.scale, use_fallback);
    data.characters.insert(character, che.clone());
    che
}

/// Minimal stub backend: recognises a magic header, provides box glyphs
/// for printable ASCII. Exists so cache/copy logic is testable without
/// FreeType; not a font parser.
pub struct StubFreeTypeFont {
    name: String,
}

impl FreeTypeFont for StubFreeTypeFont {
    fn load(data: &[u8]) -> Option<Self> {
        if data.starts_with(b"STUBFONT") {
            Some(StubFreeTypeFont {
                name: "Stub Font".to_string(),
            })
        } else {
            None
        }
    }
    fn display_name(&self) -> String {
        self.name.clone()
    }
    fn vfont_metrics(&self) -> Option<(f32, f32, f32)> {
        None
    }
    fn character_to_curves(
        &self,
        character: u32,
        scale: f32,
        use_fallback: bool,
    ) -> Option<VChar> {
        let printable = (0x20..0x7f).contains(&character);
        if !printable && !use_fallback {
            return None;
        }
        let w = 600.0 * scale;
        let h = 700.0 * scale;
        let corner = |x: f32, y: f32| BezTriple {
            vec: [[x, y], [x, y], [x, y]],
            ..BezTriple::default()
        };
        Some(VChar {
            nurbsbase: vec![Nurb {
                bezt: vec![
                    corner(0.0, 0.0),
                    corner(0.0, h),
                    corner(w, h),
                    corner(w, 0.0),
                ],
                cyclic: true,
                ..Nurb::default()
            }],
            width: w,
            bounds: RectF {
                xmin: 0.0,
                xmax: w,
                ymin: 0.0,
                ymax: h,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_load() {
        let pf = PackedFile {
            data: b"STUBFONT....".to_vec(),
        };
        let vfd = bke_vfontdata_from_freetypefont::<StubFreeTypeFont>(&pf).unwrap();
        assert_eq!(vfd.name, "Stub Font");
        assert_eq!(vfd.metrics.scale, 0.001);
        assert_eq!(vfd.metrics.ascend_ratio, 0.8);
        let bad = PackedFile { data: vec![1, 2, 3] };
        assert!(bke_vfontdata_from_freetypefont::<StubFreeTypeFont>(&bad).is_none());
    }

    #[test]
    fn char_load_caches_missing() {
        let mut vfont = VFont {
            filepath: "/tmp/x.ttf".into(),
            data: Some(VFontData::new("x")),
            temp_pf: Some(PackedFile {
                data: b"STUBFONT".to_vec(),
            }),
        };
        let a = bke_vfontdata_char_from_freetypefont::<StubFreeTypeFont>(&mut vfont, b'A' as u32, None);
        assert!(a.is_some());
        // Non-builtin: no fallback, missing glyph cached as None.
        let missing =
            bke_vfontdata_char_from_freetypefont::<StubFreeTypeFont>(&mut vfont, 0x4e2d, None);
        assert!(missing.is_none());
        let data = vfont.data.as_ref().unwrap();
        assert!(matches!(data.characters.get(&0x4e2d), Some(None)));
        assert!(matches!(data.characters.get(&(b'A' as u32)), Some(Some(_))));

        let copy = bke_vfontdata_copy(data);
        assert_eq!(copy.characters.len(), 2);
        assert_eq!(copy.name, "x");
    }

    #[test]
    fn builtin_uses_fallback() {
        let mut vfont = VFont {
            filepath: FO_BUILTIN_NAME.into(),
            data: Some(VFontData::new("builtin")),
            temp_pf: None,
        };
        let che = bke_vfontdata_char_from_freetypefont::<StubFreeTypeFont>(
            &mut vfont,
            0x4e2d,
            Some(b"STUBFONT"),
        );
        assert!(che.is_some());
    }
}
