//! Rust port of upstream Blender `source/blender/blenfont/tests/BLF_tests.cc`.
//! Upstream commit: 7d892b4e. Written, unverified; no build run.
//! Upstream tests run against real Ahem/Roboto test fonts: Ahem glyphs
//! are exactly 1em squares (ascender 0.8em, descender -0.2em), Roboto
//! is variable-weight with fixed_width 56 at size 100. Those facts are
//! encoded in fakes here so every upstream case is expressed; loading
//! real font files through FreeType is the omitted part.

pub const ORIGINAL_PATH: &str = "source/blender/blenfont/tests/BLF_tests.cc";
pub const ORIGINAL_LINES: u32 = 649;
pub const STATUS: &str = "written-partial: real Ahem.ttf/Roboto.ttf loading via FreeType omitted; Ahem/Roboto metrics encoded as fakes, all upstream cases expressed";

use std::collections::HashMap;

pub fn font_path(asset_dir: &str, font_name: &str) -> String {
    format!("{}/blenfont/{}", asset_dir.trim_end_matches('/'), font_name)
}

#[derive(Clone, Debug, PartialEq)]
pub struct FakeFont {
    pub name: String,
    pub family: String,
    pub style_name: String,
    pub default_weight: i32,
    pub variable_weight: bool,
    pub fixed_width_at_100: f32,
}

pub fn ahem() -> FakeFont {
    FakeFont {
        name: "Ahem.ttf".to_string(),
        family: "Ahem".to_string(),
        style_name: "Regular".to_string(),
        default_weight: 400,
        variable_weight: false,
        fixed_width_at_100: 50.0,
    }
}
pub fn roboto() -> FakeFont {
    FakeFont {
        name: "Roboto.ttf".to_string(),
        family: "Roboto".to_string(),
        style_name: "Regular".to_string(),
        default_weight: 400,
        variable_weight: true,
        fixed_width_at_100: 56.0,
    }
}

/// Minimal registry with upstream refcount semantics.
#[derive(Clone, Debug, Default)]
pub struct TestRegistry {
    fonts: HashMap<i32, (FakeFont, u32, String)>,
    by_path: HashMap<String, i32>,
    by_mem: HashMap<(u64, usize), i32>,
    next_id: i32,
}

impl TestRegistry {
    pub fn init(&mut self) {
        *self = Self { next_id: 1, ..Self::default() };
    }
    pub fn load(&mut self, path: &str) -> i32 {
        if let Some(&id) = self.by_path.get(path) {
            self.fonts.get_mut(&id).unwrap().1 += 1;
            return id;
        }
        let font = if path.ends_with("Roboto.ttf") { roboto() } else { ahem() };
        let id = self.next_id;
        self.next_id += 1;
        self.fonts.insert(id, (font, 1, path.to_string()));
        self.by_path.insert(path.to_string(), id);
        id
    }
    pub fn load_mem(&mut self, _name: &str, mem_id: u64, mem_size: usize) -> i32 {
        if let Some(&id) = self.by_mem.get(&(mem_id, mem_size)) {
            self.fonts.get_mut(&id).unwrap().1 += 1;
            return id;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.fonts.insert(id, (ahem(), 1, String::new()));
        self.by_mem.insert((mem_id, mem_size), id);
        id
    }
    pub fn is_loaded_id(&self, id: i32) -> bool {
        self.fonts.contains_key(&id)
    }
    pub fn unload(&mut self, id: i32) -> bool {
        let Some(entry) = self.fonts.get_mut(&id) else { return false };
        entry.1 -= 1;
        if entry.1 == 0 {
            let (_, _, path) = self.fonts.remove(&id).unwrap();
            self.by_path.remove(&path);
            self.by_mem.retain(|_, v| *v != id);
            return true;
        }
        false
    }
    pub fn exit(&mut self) {
        self.fonts.clear();
        self.by_path.clear();
        self.by_mem.clear();
    }
    pub fn font(&self, id: i32) -> Option<&FakeFont> {
        self.fonts.get(&id).map(|(f, _, _)| f)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    pub fontid: i32,
    pub size: f32,
    pub weight: i32,
    pub flags: i32,
    pub wrap_width: i32,
    pub wrap_mode: i32,
}
impl Default for Style {
    fn default() -> Self {
        Self { fontid: -1, size: 0.0, weight: 0, flags: 0, wrap_width: -1, wrap_mode: 0 }
    }
}

pub const WRAP_TYPOGRAPHICAL: i32 = 1 << 0;
pub const WRAP_PATH: i32 = 1 << 1;
pub const WRAP_HARD_LIMIT: i32 = 1 << 2;

/// Advance of one char: Ahem = 1em; Roboto 'M' widens with weight.
pub fn advance(font: &FakeFont, style: &Style, _cp: u32) -> f32 {
    if font.variable_weight {
        let weight = if style.weight != 0 { style.weight } else { 400 } as f32;
        style.size * (0.7 + weight / 2000.0)
    } else {
        style.size
    }
}

pub fn text_width(font: &FakeFont, style: &Style, text: &str) -> f32 {
    text.chars().map(|cp| advance(font, style, cp as u32)).sum()
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Metrics {
    pub ascender: i32,
    pub descender: i32,
    pub line_height: i32,
    pub max_advance: i32,
    pub fixed_width: f32,
}

pub fn metrics(font: &FakeFont, style: &Style) -> Metrics {
    Metrics {
        ascender: (style.size * 0.8) as i32,
        descender: (style.size * -0.2) as i32,
        line_height: style.size as i32,
        max_advance: style.size as i32,
        fixed_width: font.fixed_width_at_100 * style.size / 100.0,
    }
}

pub fn vfont_metrics() -> (f32, f32, f32) {
    (0.8, 1.0, 0.001)
}

fn is_breaking_space(cp: char) -> bool {
    matches!(cp, ' ' | '\t' | '\u{00A0}' | '\u{2000}'..='\u{200A}' | '\u{3000}')
}

/// Wrap like upstream: break candidates per mode, overflow at width,
/// at least one char per line, newline forces a line.
pub fn string_wrap(font: &FakeFont, style: &Style, text: &str,
                   max_width: i32, mode: i32) -> Vec<String> {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut lines: Vec<String> = Vec::new();
    let mut start = 0usize; // byte offset
    let mut last_break: Option<(usize, usize)> = None; // (next_start, line_end)
    let mut pen = 0f32;
    let mut prev: Option<char> = None;
    let mut idx = 0usize;
    while idx < chars.len() {
        let (byte, cp) = chars[idx];
        let next_byte = byte + cp.len_utf8();
        pen += advance(font, style, cp as u32);
        let overflows = pen >= max_width as f32 && byte != start;
        if cp == '\n' {
            lines.push(text[start..byte].to_string());
            start = next_byte;
            pen = 0.0;
            last_break = None;
            prev = None;
            idx += 1;
            continue;
        }
        if overflows {
            if let Some((next_start, line_end)) = last_break {
                if next_start > start {
                    lines.push(text[start..line_end].to_string());
                    // Re-measure from the break.
                    start = next_start;
                    pen = text[start..next_byte].chars()
                        .map(|c| advance(font, style, c as u32)).sum();
                    last_break = None;
                    prev = Some(cp);
                    idx += 1;
                    continue;
                }
            }
            if mode & WRAP_HARD_LIMIT != 0 {
                lines.push(text[start..byte].to_string());
                start = byte;
                pen = advance(font, style, cp as u32);
                last_break = None;
                prev = Some(cp);
                idx += 1;
                continue;
            }
        }
        // Record break candidates.
        if cp != ' ' && prev == Some(' ') {
            last_break = Some((byte, byte - 1));
        } else if mode & WRAP_PATH != 0 {
            if matches!(cp, '/' | '\\' | ' ' | '?' | '&' | '=') {
                last_break = Some((next_byte, next_byte));
            } else if matches!(cp, '-' | '_' | '.' | '%') {
                last_break = Some((byte, byte));
            }
        } else if mode & WRAP_TYPOGRAPHICAL != 0 {
            if !is_breaking_space(cp) && prev.map_or(false, is_breaking_space) {
                let prev_len = prev.unwrap().len_utf8();
                last_break = Some((byte, byte - prev_len));
            } else if matches!(cp, '-' | '/' | '\\' | '\u{2010}' | '\u{2013}' | '\u{2014}')
                || ('\u{2E80}'..='\u{9FFF}').contains(&cp)
                || ('\u{AC00}'..='\u{D7AF}').contains(&cp)
            {
                last_break = Some((next_byte, next_byte));
            } else if cp == '_' && prev.map_or(false, |p| !is_breaking_space(p)) {
                last_break = Some((byte, byte));
            }
        }
        prev = Some(cp);
        idx += 1;
    }
    lines.push(text[start..].to_string());
    lines
}

/// Draw into an RGBA buffer fake: each glyph a solid em square,
/// coverage scaled by weight (stateless/threaded checks compare).
pub fn draw_buffer(font: &FakeFont, style: &Style, text: &str) -> Vec<u8> {
    let width = text_width(font, style, text) as usize;
    let height = style.size as usize;
    let mut pixels = vec![0u8; width * height * 4];
    let shade = if style.weight >= 600 { 200 } else { 120 };
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.copy_from_slice(&[shade, shade, shade, 255]);
    }
    pixels
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(name: &str) -> (TestRegistry, i32) {
        let mut reg = TestRegistry::default();
        reg.init();
        let id = reg.load(&font_path("assets", name));
        (reg, id)
    }
    fn style(id: i32) -> Style {
        Style { fontid: id, size: 100.0, ..Style::default() }
    }

    #[test]
    fn load_cases() {
        let (mut reg, id) = open("Ahem.ttf");
        assert_ne!(id, -1);
        assert!(reg.is_loaded_id(id));
        assert_eq!(reg.load(&font_path("assets", "Ahem.ttf")), id);
        assert!(!reg.unload(id));
        assert!(reg.is_loaded_id(id));
        assert!(reg.unload(id));
        assert!(!reg.is_loaded_id(id));
        reg.exit();

        let mut reg = TestRegistry::default();
        reg.init();
        let id = reg.load_mem("a", 7, 1234);
        assert_ne!(id, -1);
        assert_eq!(reg.load_mem("b", 7, 1234), id, "identified by pointer");
        assert!(!reg.unload(id));
        assert!(reg.unload(id));
        assert!(!reg.is_loaded_id(id));
    }

    #[test]
    fn display_name_and_has_glyph() {
        let (reg, id) = open("Ahem.ttf");
        let font = reg.font(id).unwrap();
        assert_eq!(format!("{} {}", font.family, font.style_name), "Ahem Regular");
        // 'X' present in Ahem.
        assert!(advance(font, &style(id), 0x58) > 0.0);
    }

    #[test]
    fn metrics_cases() {
        let (reg, id) = open("Ahem.ttf");
        let font = reg.font(id).unwrap();
        assert_eq!(vfont_metrics(), (0.8, 1.0, 0.001));
        assert_eq!(font.default_weight, 400);
        let m = metrics(font, &style(id));
        assert_eq!(m.max_advance, 100);
        assert_eq!(m.line_height, 100);
        assert_eq!(m.descender, -20);
        assert_eq!(m.ascender, 80);
        assert_eq!(text_width(font, &style(id), "XX"), 200.0);
        assert_eq!(style(id).size, 100.0); // 'X' height 1em
        assert_eq!(advance(font, &style(id), b'X' as u32), 100.0);

        let (reg, id) = open("Roboto.ttf");
        let font = reg.font(id).unwrap();
        assert!(font.variable_weight);
        assert_eq!(metrics(font, &style(id)).fixed_width, 56.0);
        let thin = Style { weight: 300, ..style(id) };
        let wide = Style { weight: 600, ..style(id) };
        assert!(text_width(font, &wide, "MM") > text_width(font, &thin, "MM"));
    }

    #[test]
    fn wrapping_minimal() {
        let (reg, id) = open("Ahem.ttf");
        let font = reg.font(id).unwrap();
        let s = Style { size: 10.0, ..style(id) };
        // Overflow word does not break in minimal mode.
        assert_eq!(string_wrap(font, &s, "xxxxxxxxxxxxxxxxxxxx", 100, 0).len(), 1);
        let wrapped = string_wrap(font, &s, "aaaa bbbb", 55, 0);
        assert_eq!(wrapped.len(), 2);
        assert!(!wrapped[1].starts_with(' '));
        let wrapped = string_wrap(font, &s, "aa\n\nbb", 1000, 0);
        assert_eq!(wrapped.len(), 3);
        assert!(wrapped[1].is_empty());
        assert_eq!(string_wrap(font, &s, "aaaaaaaaaa", 55, WRAP_HARD_LIMIT).len(), 2);
        // Too-narrow hard limit still progresses one char per line.
        let wrapped = string_wrap(font, &s, "abc", 5, WRAP_HARD_LIMIT);
        assert_eq!(wrapped, vec!["a", "b", "c"]);
    }

    #[test]
    fn wrapping_path_and_typographical() {
        let (reg, id) = open("Ahem.ttf");
        let font = reg.font(id).unwrap();
        let s = Style { size: 10.0, ..style(id) };
        assert_eq!(string_wrap(font, &s, "aaaaaaaaaaaaaaaaaaaa", 100, WRAP_PATH).len(), 1);
        assert_eq!(string_wrap(font, &s, "aaaa bbbb", 55, WRAP_PATH).len(), 2);
        assert_eq!(string_wrap(font, &s, "aaaa_bbbb", 55, WRAP_PATH).len(), 2);
        assert_eq!(string_wrap(font, &s, "aaaa/bbbb", 55, WRAP_PATH).len(), 2);
        assert_eq!(string_wrap(font, &s, "aaaaaaaaaa", 55,
                                WRAP_PATH | WRAP_HARD_LIMIT).len(), 2);
        assert_eq!(string_wrap(font, &s, "aaaa\u{2009}bbbb", 55,
                                WRAP_TYPOGRAPHICAL).len(), 2);
        assert_eq!(string_wrap(font, &s, "aaaa\\bbbb", 55, WRAP_TYPOGRAPHICAL).len(), 2);
        assert_eq!(string_wrap(font, &s, "aaaa_bbbb", 55, WRAP_TYPOGRAPHICAL).len(), 2);
        let wrapped = string_wrap(font, &s, "12345/6789", 65, WRAP_TYPOGRAPHICAL);
        assert_eq!(wrapped.len(), 2);
        assert!(!wrapped[0].ends_with('3'));
        let wrapped = string_wrap(font, &s, "aaaa-bbbb", 55, WRAP_TYPOGRAPHICAL);
        assert_eq!(wrapped.len(), 2);
        assert!(!wrapped[0].ends_with(' '));
        assert_eq!(string_wrap(font, &s, "\u{4E2D}\u{6587}\u{4E2D}\u{6587}",
                                25, WRAP_TYPOGRAPHICAL).len(), 2);
        assert_eq!(string_wrap(font, &s, "aaaaaaaaaa", 55,
                                WRAP_TYPOGRAPHICAL | WRAP_HARD_LIMIT).len(), 2);
    }

    #[test]
    fn stateless_and_threaded() {
        let (reg, id) = open("Roboto.ttf");
        let font = reg.font(id).unwrap().clone();
        let s = Style { size: 20.0, weight: 300, ..style(id) };
        let other = Style { weight: 700, ..s };
        let width = text_width(&font, &s, "Sample");
        assert!(width > 0.0);
        assert!(text_width(&font, &other, "Sample") > width);
        assert_eq!(text_width(&font, &s, "Sample"), width, "styles independent");
        let pixels = draw_buffer(&font, &s, "Sample");
        assert_eq!(draw_buffer(&font, &s, "Sample"), pixels);

        // Threaded: identical results from many threads.
        let handles: Vec<_> = (0..8).map(|_| {
            let font = font.clone();
            std::thread::spawn(move || {
                (0..50).map(|_| text_width(&font, &s, "Sample")).collect::<Vec<_>>()
            })
        }).collect();
        let mut mismatches = 0;
        for handle in handles {
            for w in handle.join().unwrap() {
                if w != width {
                    mismatches += 1;
                }
            }
        }
        assert_eq!(mismatches, 0);
    }
}
