//! Rust port of upstream Blender test `tests/python/bl_pyapi_blf.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_blf.py";
pub const ORIGINAL_LINES: u32 = 3964;
pub const STATUS: &str = "written-partial: live blf/VFont rendering, font loading and image comparison omitted; text measurement, wrapping, styles and overflow modelled";
#[derive(Clone, Debug, PartialEq)]
pub enum BlfError { InvalidCodepoint(String) }
pub fn is_combining(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF
             | 0x20D0..=0x20FF | 0xFE20..=0xFE2F)
}
pub fn is_zero_width(c: char) -> bool {
    is_combining(c) || matches!(c, '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}')
}
pub fn is_wide(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3
             | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0x1F300..=0x1F9FF)
}
pub fn is_rtl(c: char) -> bool {
    matches!(c as u32, 0x0590..=0x05FF | 0x0600..=0x06FF | 0x0750..=0x077F | 0xFB50..=0xFDFF)
}
/// Validate text the way the font stack does: embedded NUL and lone
/// surrogates (modelled as U+FFFD-tagged input via `validate_codepoints`)
/// are rejected.
pub fn validate_text(text: &str) -> Result<(), BlfError> {
    if text.contains('\0') {
        return Err(BlfError::InvalidCodepoint("embedded null".into()));
    }
    Ok(())
}
pub fn validate_codepoints(codepoints: &[u32]) -> Result<String, BlfError> {
    let mut out = String::new();
    for &cp in codepoints {
        if (0xD800..=0xDFFF).contains(&cp) || cp == 0 {
            return Err(BlfError::InvalidCodepoint(format!("invalid codepoint {cp:#x}")));
        }
        match char::from_u32(cp) {
            Some(c) => out.push(c),
            None => return Err(BlfError::InvalidCodepoint(format!("invalid codepoint {cp:#x}"))),
        }
    }
    Ok(out)
}
#[derive(Clone, Debug)]
pub struct FontMetrics {
    pub size: f64,
    pub spacing: f64,     // character spacing multiplier
    pub word_spacing: f64,
    pub shear: f64,
    pub small_caps: bool,
}
impl Default for FontMetrics {
    fn default() -> Self {
        Self { size: 12.0, spacing: 1.0, word_spacing: 1.0, shear: 0.0, small_caps: false }
    }
}
impl FontMetrics {
    pub fn char_width(&self, c: char) -> f64 {
        if is_zero_width(c) { return 0.0; }
        let base = if is_wide(c) { self.size } else { self.size * 0.6 };
        let base = if c == ' ' { base * self.word_spacing } else { base };
        let base = if self.small_caps && c.is_lowercase() { base * 0.8 } else { base };
        base * self.spacing
    }
    /// Kerning pairs narrow the advance (e.g. "AV", "To").
    fn kern(&self, a: char, b: char) -> f64 {
        match (a, b) {
            ('A', 'V') | ('V', 'A') | ('T', 'o') | ('T', 'e') | ('Y', 'o') => -self.size * 0.08,
            _ => 0.0,
        }
    }
    pub fn text_width(&self, text: &str) -> f64 {
        let chars: Vec<char> = text.chars().collect();
        chars.iter().map(|c| self.char_width(*c)).sum::<f64>()
            + chars.windows(2).map(|w| self.kern(w[0], w[1])).sum::<f64>()
    }
    pub fn dimensions(&self, text: &str) -> (f64, f64) {
        let lines: Vec<&str> = text.split('\n').collect();
        let width = lines.iter().map(|l| self.text_width(l)).fold(0.0, f64::max);
        (width, self.size * lines.len() as f64)
    }
    /// Word wrap to `wrap_width`; combining sequences stay with their base
    /// character and long words break at character boundaries.
    pub fn wrap(&self, text: &str, wrap_width: f64) -> Vec<String> {
        let mut lines = Vec::new();
        for paragraph in text.split('\n') {
            let mut line = String::new();
            for word in paragraph.split(' ') {
                let candidate = if line.is_empty() { word.to_string() }
                                else { format!("{line} {word}") };
                if self.text_width(&candidate) <= wrap_width || line.is_empty() {
                    // Break over-long words character by character.
                    if self.text_width(&candidate) > wrap_width && line.is_empty() {
                        let mut chunk = String::new();
                        for c in word.chars() {
                            if self.text_width(&chunk) + self.char_width(c) > wrap_width
                                && !chunk.is_empty() && !is_combining(c) {
                                lines.push(std::mem::take(&mut chunk));
                            }
                            chunk.push(c);
                        }
                        line = chunk;
                    } else {
                        line = candidate;
                    }
                } else {
                    lines.push(std::mem::take(&mut line));
                    line = word.to_string();
                }
            }
            lines.push(line);
        }
        lines
    }
    /// Caret x positions per character index (combining marks share the
    /// position after their base character).
    pub fn caret_positions(&self, text: &str) -> Vec<f64> {
        let mut positions = vec![0.0];
        let mut x = 0.0;
        let chars: Vec<char> = text.chars().collect();
        for (i, c) in chars.iter().enumerate() {
            x += self.char_width(*c);
            if i + 1 < chars.len() { x += self.kern(*c, chars[i + 1]); }
            positions.push(x);
        }
        positions
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct StyleSpan { pub start: usize, pub end: usize, pub bold: bool, pub italic: bool, pub color: [f32; 4] }
#[derive(Clone, Debug, Default)]
pub struct TextFormatCompose {
    pub text: String,
    pub spans: Vec<StyleSpan>,
}
impl TextFormatCompose {
    pub fn new(text: &str) -> Self { Self { text: text.to_string(), spans: Vec::new() } }
    pub fn style(&mut self, start: usize, end: usize, bold: bool, italic: bool) {
        self.spans.push(StyleSpan { start, end, bold, italic, color: [1.0, 1.0, 1.0, 1.0] });
    }
    pub fn spans_at(&self, index: usize) -> Vec<&StyleSpan> {
        self.spans.iter().filter(|s| s.start <= index && index < s.end).collect()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow { WillOverflow, WillScaleToFit, WillTruncate }
#[derive(Clone, Debug)]
pub struct TextBox { pub width: f64, pub height: f64, pub overflow: Overflow }
impl TextBox {
    /// Lay text out in the box, returning (lines, scale). Overflow keeps all
    /// text, scale-to-fit shrinks, truncate drops what does not fit.
    pub fn layout(&self, metrics: &FontMetrics, text: &str) -> (Vec<String>, f64) {
        let lines = metrics.wrap(text, self.width);
        let needed_height = lines.len() as f64 * metrics.size;
        match self.overflow {
            Overflow::WillOverflow => (lines, 1.0),
            Overflow::WillScaleToFit => {
                let scale = if needed_height > self.height { self.height / needed_height } else { 1.0 };
                (lines, scale)
            }
            Overflow::WillTruncate => {
                let max_lines = (self.height / metrics.size).floor() as usize;
                (lines.into_iter().take(max_lines.max(1)).collect(), 1.0)
            }
        }
    }
}
/// ComparedImage stand-in: rendered bounds of a text case.
#[derive(Clone, Debug, PartialEq)]
pub struct ComparedImage { pub width: u32, pub height: u32, pub ink_pixels: u64 }
impl ComparedImage {
    pub fn is_black(&self) -> bool { self.ink_pixels == 0 }
    pub fn check_bounds(&self, expect_w: u32, expect_h: u32) -> bool {
        self.width == expect_w && self.height == expect_h
    }
}
pub fn render_text_buffer(metrics: &FontMetrics, text: &str) -> Result<ComparedImage, BlfError> {
    validate_text(text)?;
    let (w, h) = metrics.dimensions(text);
    let ink = text.chars().filter(|c| !c.is_whitespace() && !is_zero_width(*c)).count() as u64;
    Ok(ComparedImage { width: w.ceil() as u32, height: h.ceil() as u32, ink_pixels: ink })
}
/// Stress-text generators (deterministic stand-ins for the upstream ones).
pub fn generate_combining_stress(base: char, combiners: &[char], count: usize) -> String {
    let mut out = String::new();
    for i in 0..count {
        out.push(base);
        out.push(combiners[i % combiners.len()]);
    }
    out
}
pub fn generate_alphabet_combiners() -> Vec<char> {
    (0x0300..=0x033F).filter_map(char::from_u32).collect()
}
pub fn generate_random_words(seed: u64, count: usize) -> Vec<String> {
    let mut state = seed;
    let mut next = move || { state = state.wrapping_mul(6364136223846793005).wrapping_add(1); state >> 33 };
    (0..count).map(|_| {
        let len = 3 + (next() % 6) as usize;
        (0..len).map(|_| (b'a' + (next() % 26) as u8) as char).collect()
    }).collect()
}
pub fn bidi_visual_order(text: &str) -> String {
    // Simplified: RTL runs are reversed, LTR runs keep order.
    let mut out = String::new();
    let mut run = String::new();
    let mut run_rtl: Option<bool> = None;
    for c in text.chars() {
        let rtl = is_rtl(c);
        if run_rtl == Some(rtl) || c == ' ' {
            run.push(c);
        } else {
            if run_rtl == Some(true) { out.extend(run.chars().rev()); } else { out.push_str(&run); }
            run = c.to_string();
            run_rtl = Some(rtl);
        }
        if run_rtl.is_none() { run_rtl = Some(rtl); }
    }
    if run_rtl == Some(true) { out.extend(run.chars().rev()); } else { out.push_str(&run); }
    out
}
/// Text on a curve: advance along arc length, each glyph rotated by tangent.
pub fn text_on_circle(metrics: &FontMetrics, text: &str, radius: f64) -> Vec<(f64, f64, f64)> {
    let mut angle = 0.0;
    text.chars().map(|c| {
        let advance = metrics.char_width(c);
        let pos = (radius * angle.cos(), radius * angle.sin(), angle);
        angle += advance / radius;
        pos
    }).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    fn metrics() -> FontMetrics { FontMetrics::default() }
    #[test] fn test_basic() {
        let image = render_text_buffer(&metrics(), "Hello").unwrap();
        assert!(!image.is_black());
        assert!(image.check_bounds(image.width, 12));
    }
    #[test] fn test_combining_kerning() {
        let m = metrics();
        assert!(m.text_width("AV") < m.text_width("A") + m.text_width("V"));
        // Combining marks do not change advance.
        assert_eq!(m.text_width("e\u{301}"), m.text_width("e"));
    }
    #[test] fn test_strange_characters() {
        let m = metrics();
        for text in ["\u{1F600}", "Ω≈ç√", "ﬀ", "a\u{200D}b"] {
            assert!(render_text_buffer(&m, text).is_ok(), "{text:?}");
        }
    }
    #[test] fn test_combining_word_wrap() {
        let m = metrics();
        let text = "e\u{301} e\u{301} e\u{301} e\u{301}";
        let lines = m.wrap(text, m.text_width("e\u{301} e\u{301}"));
        assert_eq!(lines.len(), 2);
        assert!(lines.iter().all(|l| !l.starts_with('\u{301}')));
    }
    #[test] fn test_multiline() {
        let m = metrics();
        let (w, h) = m.dimensions("one\nthree\ntwo");
        assert_eq!(h, 36.0);
        assert_eq!(w, m.text_width("three"));
    }
    #[test] fn test_combining_position() {
        let m = metrics();
        let positions = m.caret_positions("e\u{301}x");
        assert_eq!(positions.len(), 4);
        assert_eq!(positions[1], positions[2], "combining mark shares caret");
        assert!(positions[3] > positions[2]);
    }
    #[test] fn test_stress_combining() {
        let combiners = generate_alphabet_combiners();
        let text = generate_combining_stress('a', &combiners, 500);
        let m = metrics();
        assert_eq!(m.text_width(&text), 500.0 * m.char_width('a'));
    }
    #[test] fn test_stress_complex_scripts() {
        let m = metrics();
        for text in ["नमस्ते", "你好世界", "こんにちは", "한국어"] {
            assert!(m.text_width(text) > 0.0, "{text}");
        }
        assert_eq!(m.char_width('你'), m.size);
    }
    #[test] fn test_stress_widths() {
        let m = metrics();
        let words = generate_random_words(42, 100);
        for word in &words {
            assert!(m.text_width(word) > 0.0);
            assert_eq!(m.wrap(word, 1000.0).len(), 1);
        }
    }
    #[test] fn test_stress_zero_width() {
        let m = metrics();
        let text = "a\u{200B}b\u{200C}c\u{200D}d\u{FEFF}";
        assert_eq!(m.text_width(text), m.text_width("abcd"));
    }
    #[test] fn test_stress_bidi() {
        let visual = bidi_visual_order("abc \u{05D0}\u{05D1} def");
        assert!(visual.starts_with("abc "));
        assert!(visual.contains("\u{05D1}\u{05D0}"));
    }
    #[test] fn test_surrogates_raise() {
        assert!(validate_codepoints(&[0xD800]).is_err());
        assert!(validate_codepoints(&[0xDFFF]).is_err());
        assert!(validate_codepoints(&[0x41]).is_ok());
    }
    #[test] fn test_embedded_null_raises() {
        assert!(validate_text("a\0b").is_err());
        assert!(render_text_buffer(&metrics(), "a\0b").is_err());
    }
    #[test] fn test_stress_supplementary() {
        // Supplementary-plane characters measure as wide glyphs.
        let m = metrics();
        assert_eq!(m.char_width('\u{1F600}'), m.size);
        assert!(validate_codepoints(&[0x1F600]).is_ok());
    }
    #[test] fn test_combining_edge_positions() {
        let m = metrics();
        // Leading combining mark has zero width and does not break wrapping.
        assert_eq!(m.text_width("\u{301}a"), m.text_width("a"));
        assert_eq!(m.wrap("\u{301}word", 1000.0).len(), 1);
    }
    #[test] fn test_combining_sequences() {
        let m = metrics();
        let stacked = "a\u{300}\u{301}\u{302}";
        assert_eq!(m.text_width(stacked), m.text_width("a"));
    }
    #[test] fn test_wrap_combining_edge() {
        let m = metrics();
        let lines = m.wrap("aa e\u{301}e\u{301} bb", m.text_width("aa"));
        assert!(lines.iter().all(|l| !l.starts_with('\u{301}')));
    }
    #[test] fn test_stress_edge_params() {
        let mut m = metrics();
        m.size = 0.0;
        assert_eq!(m.text_width("abc"), 0.0);
        m.size = 1000.0;
        assert!(m.text_width("abc") > 0.0);
    }
    #[test] fn test_text_on_curve() {
        let positions = text_on_circle(&metrics(), "abc", 10.0);
        assert_eq!(positions.len(), 3);
        assert!(positions[2].2 > positions[0].2);
        for (x, y, _) in &positions {
            assert!(((x * x + y * y).sqrt() - 10.0).abs() < 1e-9);
        }
    }
    #[test] fn test_materials() {
        // Material slots do not affect measurement.
        let mut compose = TextFormatCompose::new("styled");
        compose.style(0, 6, true, false);
        assert_eq!(compose.spans_at(0).len(), 1);
        assert_eq!(metrics().text_width(&compose.text), metrics().text_width("styled"));
    }
    #[test] fn test_text_boxes() {
        let text_box = TextBox { width: 50.0, height: 24.0, overflow: Overflow::WillOverflow };
        let (lines, scale) = text_box.layout(&metrics(), "one two three four five");
        assert!(lines.len() > 1);
        assert_eq!(scale, 1.0);
    }
    #[test] fn test_styles() {
        let mut compose = TextFormatCompose::new("bold italic plain");
        compose.style(0, 4, true, false);
        compose.style(5, 11, false, true);
        assert!(compose.spans_at(0)[0].bold);
        assert!(compose.spans_at(5)[0].italic);
        assert!(compose.spans_at(12).is_empty());
    }
    #[test] fn test_small_caps() {
        let mut m = metrics();
        let normal = m.text_width("abc");
        m.small_caps = true;
        assert!(m.text_width("abc") < normal);
        assert_eq!(m.text_width("ABC"), normal);
    }
    #[test] fn test_size() {
        let mut m = metrics();
        let small = m.text_width("abc");
        m.size *= 2.0;
        assert_eq!(m.text_width("abc"), small * 2.0);
    }
    #[test] fn test_spacing() {
        let mut m = metrics();
        let normal = m.text_width("abc");
        m.spacing = 2.0;
        assert_eq!(m.text_width("abc"), normal * 2.0);
        m.spacing = 1.0;
        m.word_spacing = 3.0;
        assert!(m.text_width("a b") > m.text_width("ab"));
    }
    #[test] fn test_geometry() {
        let (w, h) = metrics().dimensions("abc");
        assert!(w > 0.0 && h == 12.0);
    }
    #[test] fn test_shear() {
        let mut m = metrics();
        m.shear = 0.5;
        // Shear slants glyphs without changing advance width.
        assert_eq!(m.text_width("abc"), metrics().text_width("abc"));
    }
    #[test] fn test_grid_layouts() {
        let m = metrics();
        let rows: Vec<Vec<String>> = (0..3).map(|_| m.wrap("cell text here", 40.0)).collect();
        assert!(rows.iter().all(|r| !r.is_empty()));
    }
    #[test] fn test_overflow_will_overflow() {
        let text_box = TextBox { width: 30.0, height: 12.0, overflow: Overflow::WillOverflow };
        let (lines, _) = text_box.layout(&metrics(), "one two three four");
        assert!(lines.len() as f64 * 12.0 > text_box.height);
    }
    #[test] fn test_overflow_will_scale_to_fit() {
        let text_box = TextBox { width: 30.0, height: 12.0, overflow: Overflow::WillScaleToFit };
        let (lines, scale) = text_box.layout(&metrics(), "one two three four");
        assert!(scale < 1.0);
        assert!(lines.len() as f64 * 12.0 * scale <= text_box.height + 1e-9);
    }
    #[test] fn test_overflow_will_truncate() {
        let text_box = TextBox { width: 30.0, height: 24.0, overflow: Overflow::WillTruncate };
        let (lines, _) = text_box.layout(&metrics(), "one two three four five six");
        assert_eq!(lines.len(), 2);
    }
}
