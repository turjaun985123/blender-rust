// Multiline label wrapping with cross-redraw cache reuse: trim the
// text, compute wrap width from rect minus icon padding over aspect,
// reuse a matching cache (own or inherited from the old block),
// otherwise wrap hard-limit style and register the new cache.
//
// BLF font measurement is a stand-in average-char-width model; cache
// keying/reuse/invalidation logic mirrors upstream exactly.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/buttons/interface_label.cc";
pub const ORIGINAL_LINES: u32 = 71;
pub const STATUS: &str = "written-partial: BLF font measurement/wrapping is a char-width stand-in";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonType { Label, TextBox, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonLabelType { Normal, Multiline, Markdown }

#[derive(Clone, Debug, PartialEq)]
pub struct TextWrapCache {
    pub text: String,
    pub wrap_width: i32,
    pub aspect: f32,
    pub wrapped_lines: Vec<String>,
}
impl TextWrapCache {
    pub fn matches(&self, aspect: f32, wrap_width: i32, text: &str) -> bool {
        self.aspect == aspect && self.wrap_width == wrap_width && self.text == text
    }
}

#[derive(Clone, Debug)]
pub struct ButtonLabel {
    pub button_type: ButtonType,
    pub label_type: ButtonLabelType,
    pub text: String,
    pub rect_width: f32,
    pub block_aspect: f32,
    pub wrap_cache: Option<TextWrapCache>,
    pub old_block_caches: Vec<TextWrapCache>,
    pub block_caches: Vec<TextWrapCache>,
    /// Average glyph width in px at aspect 1 (BLF stand-in).
    pub char_width: f32,
}

impl ButtonLabel {
    pub fn new(text: &str) -> Self {
        Self { button_type: ButtonType::Label, label_type: ButtonLabelType::Multiline,
            text: text.into(), rect_width: 200.0, block_aspect: 1.0, wrap_cache: None,
            old_block_caches: Vec::new(), block_caches: Vec::new(), char_width: 7.0 }
    }
}

pub fn button_label_is_multiline(button: &ButtonLabel) -> bool {
    button.button_type == ButtonType::Label && button.label_type == ButtonLabelType::Multiline
}

/// Hard-limit wrap: break at word boundaries, hard-break long words.
pub fn string_wrap_hard_limit(text: &str, width_px: i32, char_width: f32) -> Vec<String> {
    if width_px <= 0 || char_width <= 0.0 { return vec![text.to_string()]; }
    let max_chars = ((width_px as f32 / char_width) as usize).max(1);
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        if paragraph.is_empty() { lines.push(String::new()); continue; }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let mut word = word;
            loop {
                let sep = if line.is_empty() { 0 } else { 1 };
                if line.chars().count() + sep + word.chars().count() <= max_chars {
                    if sep == 1 { line.push(' '); }
                    line.push_str(word);
                    break;
                }
                if line.is_empty() {
                    // Hard-break an over-long word.
                    let take: String = word.chars().take(max_chars).collect();
                    let rest: String = word.chars().skip(max_chars).collect();
                    lines.push(take);
                    if rest.is_empty() { break; }
                    // Leak-free recursion via owned remainder handling:
                    let wrapped = string_wrap_hard_limit(&rest, width_px, char_width);
                    lines.extend(wrapped);
                    break;
                }
                lines.push(std::mem::take(&mut line));
            }
        }
        if !line.is_empty() || lines.is_empty() { lines.push(line); }
    }
    if lines.is_empty() { lines.push(String::new()); }
    lines
}

/// `label_multiline_wrap_lines`.
pub fn label_multiline_wrap_lines(button: &mut ButtonLabel, icon_pad: i32) {
    let aspect = button.block_aspect;
    let width = ((button.rect_width.ceil() as i32 - icon_pad).max(0) as f32 / aspect) as i32;
    let text = button.text.trim().to_string();

    // Sometimes blocks are updated from old blocks before resolving the
    // layout, so the button could have acquired an old wrap cache.
    if let Some(cache) = &button.wrap_cache {
        if !cache.matches(aspect, width, &text) {
            button.wrap_cache = None;
        }
    }
    if button.wrap_cache.is_none() {
        if let Some(pos) = button.old_block_caches.iter()
            .position(|c| c.matches(aspect, width, &text))
        {
            button.wrap_cache = Some(button.old_block_caches.remove(pos));
        }
    }
    if let Some(cache) = &button.wrap_cache {
        button.block_caches.push(cache.clone());
        return;
    }
    let wrapped = string_wrap_hard_limit(&text, width, button.char_width / aspect.max(f32::EPSILON));
    let cache = TextWrapCache { text, wrap_width: width, aspect, wrapped_lines: wrapped };
    button.block_caches.push(cache.clone());
    button.wrap_cache = Some(cache);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps_and_caches() {
        let mut b = ButtonLabel::new("  hello brave new world  ");
        b.rect_width = 70.0;
        label_multiline_wrap_lines(&mut b, 0);
        let cache = b.wrap_cache.clone().unwrap();
        assert_eq!(cache.text, "hello brave new world");
        assert!(cache.wrapped_lines.len() > 1);
        assert_eq!(b.block_caches.len(), 1);
        // Second call reuses cache, registers again.
        label_multiline_wrap_lines(&mut b, 0);
        assert_eq!(b.block_caches.len(), 2);
        assert_eq!(b.wrap_cache.unwrap().wrapped_lines, cache.wrapped_lines);
    }
    #[test]
    fn inherits_old_block_cache_and_invalidates() {
        let mut b = ButtonLabel::new("hello world");
        b.rect_width = 100.0;
        b.old_block_caches.push(TextWrapCache {
            text: "hello world".into(), wrap_width: 100, aspect: 1.0,
            wrapped_lines: vec!["hello world".into()] });
        label_multiline_wrap_lines(&mut b, 0);
        assert!(b.old_block_caches.is_empty());
        assert_eq!(b.wrap_cache.as_ref().unwrap().wrapped_lines, ["hello world"]);
        // Width change invalidates.
        b.rect_width = 40.0;
        label_multiline_wrap_lines(&mut b, 0);
        assert_eq!(b.wrap_cache.as_ref().unwrap().wrap_width, 40);
    }
    #[test]
    fn hard_breaks_long_words() {
        let lines = string_wrap_hard_limit("abcdefghij", 21, 7.0);
        assert_eq!(lines, ["abc", "def", "ghi", "j"]);
    }
}
