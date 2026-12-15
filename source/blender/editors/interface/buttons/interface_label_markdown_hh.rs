//! Markdown label layout types: laid-out items (text spans, rules,
//! quote bars, code boxes), the layout cache key/layout/cache, and
//! the resolve/link-buttons/draw/dev-config/invalidate API.
//!
//! Parsing/drawing live in the implementation file; item geometry
//! helpers and cache-key logic are real here.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/buttons/interface_label_markdown.hh";
pub const ORIGINAL_LINES: u32 = 153;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
impl Rctf {
    pub fn size_x(&self) -> f32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> f32 { self.ymax - self.ymin }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.xmin && x <= self.xmax && y >= self.ymin && y <= self.ymax
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeContext { None, CodeSpan, CodeBlock }

/// A text span on a single line with a specific format. Baseline
/// position in pixels.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownItemText {
    pub x: f32,
    pub y: f32,
    pub size_px: f32,
    pub fontid: i32,
    pub weight: i32,
    pub italic: bool,
    pub is_in_quote: bool,
    pub code_context: CodeContext,
    pub text: String,
    pub url: Option<String>,
}
impl Default for MarkdownItemText {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, size_px: 0.0, fontid: 0, weight: 400, italic: false,
            is_in_quote: false, code_context: CodeContext::None,
            text: String::new(), url: None }
    }
}
impl MarkdownItemText {
    pub fn is_link(&self) -> bool { self.url.is_some() }
    pub fn is_bold(&self) -> bool { self.weight >= 600 }
    /// Approximate span width (char-width stand-in for BLF).
    pub fn approx_width(&self) -> f32 {
        self.text.chars().count() as f32 * self.size_px * 0.5
    }
    pub fn bounds(&self, ascender: f32, descender: f32) -> Rctf {
        Rctf { xmin: self.x, xmax: self.x + self.approx_width(),
               ymin: self.y + descender, ymax: self.y + ascender }
    }
}

/// Horizontal separator line; `y` is its vertical center in pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkdownItemHorizontalRule { pub y: f32 }

/// Vertical bar next to a quote block; `y` is the top, extending down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkdownItemQuoteLine { pub x: f32, pub y: f32, pub height: f32 }
impl MarkdownItemQuoteLine {
    pub fn bottom(&self) -> f32 { self.y - self.height }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBoxKind { Block, Inline }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkdownItemCodeBox { pub rect: Rctf, pub kind: CodeBoxKind }
impl Default for MarkdownItemCodeBox {
    fn default() -> Self { Self { rect: Rctf::default(), kind: CodeBoxKind::Block } }
}

/// One rendering instruction from the markdown layout pass.
#[derive(Clone, Debug, PartialEq)]
pub enum MarkdownItem {
    Text(MarkdownItemText),
    HorizontalRule(MarkdownItemHorizontalRule),
    QuoteLine(MarkdownItemQuoteLine),
    CodeBox(MarkdownItemCodeBox),
}
impl MarkdownItem {
    pub fn top_y(&self) -> f32 {
        match self {
            Self::Text(t) => t.y,
            Self::HorizontalRule(r) => r.y,
            Self::QuoteLine(q) => q.y,
            Self::CodeBox(c) => c.rect.ymax,
        }
    }
}

/// Everything that impacts layout; a change generally relayouts.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownLayoutCacheKey {
    pub text: String,
    pub wrap_width_px: i32,
    pub pixels_per_point: f32,
    pub markdown_layout_generation: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkdownLayout {
    pub items: Vec<MarkdownItem>,
    /// Height of laid-out content in pixels.
    pub content_height: f32,
}
impl MarkdownLayout {
    pub fn text_items(&self) -> impl Iterator<Item = &MarkdownItemText> {
        self.items.iter().filter_map(|i| match i {
            MarkdownItem::Text(t) => Some(t), _ => None,
        })
    }
    pub fn links(&self) -> Vec<&MarkdownItemText> {
        self.text_items().filter(|t| t.is_link()).collect()
    }
}

/// Drawing is two-phase: parse+layout during layout resolve, then
/// draw from the cached instructions across redraws.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownLayoutCache {
    pub key: MarkdownLayoutCacheKey,
    pub md_layout: MarkdownLayout,
}
impl MarkdownLayoutCache {
    pub fn matches(&self, key: &MarkdownLayoutCacheKey) -> bool { &self.key == key }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonType { Label, Other }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonLabelType { Normal, Multiline, Markdown }

#[derive(Clone, Debug)]
pub struct ButtonLabel {
    pub button_type: ButtonType,
    pub label_type: ButtonLabelType,
    pub text: String,
    pub rect: Rctf,
    pub markdown_cache: Option<MarkdownLayoutCache>,
}
impl ButtonLabel {
    pub fn new(text: &str) -> Self {
        Self { button_type: ButtonType::Label, label_type: ButtonLabelType::Markdown,
            text: text.into(), rect: Rctf::default(), markdown_cache: None }
    }
}

pub fn button_label_is_markdown(button: &ButtonLabel) -> bool {
    button.button_type == ButtonType::Label && button.label_type == ButtonLabelType::Markdown
}

/// Recorded draw/dev-config actions (execution in the .cc mirror).
#[derive(Clone, Debug, PartialEq)]
pub enum MarkdownAction {
    Resolve { text: String },
    CreateLinkButtons { links: usize },
    Draw { color: [u8; 4], rect: [i32; 4] },
    DevConfig,
    Invalidate,
}
pub fn label_markdown_draw_action(color: [u8; 4], rect: [i32; 4]) -> MarkdownAction {
    MarkdownAction::Draw { color, rect }
}
pub fn label_markdown_layout_invalidate_action() -> MarkdownAction {
    MarkdownAction::Invalidate
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layout_links_and_bounds() {
        let mut layout = MarkdownLayout::default();
        layout.items.push(MarkdownItem::Text(MarkdownItemText {
            text: "docs".into(), size_px: 12.0, url: Some("https://example.org".into()),
            ..Default::default() }));
        layout.items.push(MarkdownItem::HorizontalRule(MarkdownItemHorizontalRule { y: -20.0 }));
        assert_eq!(layout.links().len(), 1);
        assert!(layout.links()[0].is_link());
        let b = ButtonLabel::new("# Hi");
        assert!(button_label_is_markdown(&b));
    }
    #[test]
    fn cache_key_equality() {
        let key = MarkdownLayoutCacheKey { text: "x".into(), wrap_width_px: 100,
            pixels_per_point: 2.0, markdown_layout_generation: 1 };
        let cache = MarkdownLayoutCache { key: key.clone(), md_layout: MarkdownLayout::default() };
        assert!(cache.matches(&key));
        let mut other = key.clone();
        other.markdown_layout_generation = 2;
        assert!(!cache.matches(&other));
    }
}
