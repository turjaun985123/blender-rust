//! Multiline label button API: type check + wrap-lines entry point.
//! The wrap cache model lives here so both header consumers and the
//! implementation share it; BLF text measurement is a stand-in
//! char-width model in the implementation file.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/buttons/interface_label.hh";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonType { Label, TextBox, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonLabelType { Normal, Multiline, Markdown }

/// Cached wrapped lines, keyed by (aspect, wrap width, text).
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
    /// Caches inherited from the previous redraw's block.
    pub old_block_caches: Vec<TextWrapCache>,
    /// Caches registered on the current block.
    pub block_caches: Vec<TextWrapCache>,
}

impl ButtonLabel {
    pub fn new(text: &str, label_type: ButtonLabelType) -> Self {
        Self { button_type: ButtonType::Label, label_type, text: text.into(),
            rect_width: 200.0, block_aspect: 1.0, wrap_cache: None,
            old_block_caches: Vec::new(), block_caches: Vec::new() }
    }
}

pub fn button_label_is_multiline(button: &ButtonLabel) -> bool {
    button.button_type == ButtonType::Label && button.label_type == ButtonLabelType::Multiline
}
pub fn button_label_is_markdown(button: &ButtonLabel) -> bool {
    button.button_type == ButtonType::Label && button.label_type == ButtonLabelType::Markdown
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn type_checks() {
        let b = ButtonLabel::new("hi", ButtonLabelType::Multiline);
        assert!(button_label_is_multiline(&b));
        assert!(!button_label_is_markdown(&b));
        let cache = TextWrapCache { text: "hi".into(), wrap_width: 10, aspect: 1.0,
                                    wrapped_lines: vec!["hi".into()] };
        assert!(cache.matches(1.0, 10, "hi"));
        assert!(!cache.matches(2.0, 10, "hi"));
    }
}
