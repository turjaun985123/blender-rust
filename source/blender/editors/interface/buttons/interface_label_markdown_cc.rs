//! Markdown label layouter: parses markdown (headings, paragraphs,
//! ordered/unordered/nested lists, quotes, fenced code, rules, and
//! emphasis/strong/code/link spans) into positioned draw items with
//! md4c-style block/span semantics, word wrapping, margins from the
//! `md_style` tables, layout caching with generation invalidation,
//! invisible link buttons, themed drawing (recorded) and the dev
//! config panel tables.
//!
//! md4c parsing and BLF/GPU drawing are stand-ins/recorded; the
//! layout arithmetic, wrapping, spacing and cache logic are real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/buttons/interface_label_markdown.cc";
pub const ORIGINAL_LINES: u32 = 2057;
pub const STATUS: &str = "written-partial: md4c parser and BLF/GPU drawing stand-in/recorded; dev-config panel recorded as tables/actions";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MdBlockSpacing { pub margin_top: f32, pub margin_bottom: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MdHeaderStyle {
    pub size_factor: f32, pub weight: i32, pub italic: bool,
    pub margin_top: f32, pub margin_bottom: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MdListSpacing {
    pub margin_top: f32, pub margin_bottom: f32,
    pub item_spacing_loose: f32, pub item_spacing_tight: f32,
    pub nested_margin_top: f32,
}

/// `md_style` tables (margins in line-height multiples unless _px).
pub mod md_style {
    use super::{MdBlockSpacing, MdHeaderStyle, MdListSpacing};
    pub const HEADERS: [MdHeaderStyle; 6] = [
        MdHeaderStyle { size_factor: 1.50, weight: 700, italic: false, margin_top: 1.00, margin_bottom: 0.50 },
        MdHeaderStyle { size_factor: 1.40, weight: 600, italic: false, margin_top: 0.50, margin_bottom: 0.50 },
        MdHeaderStyle { size_factor: 1.20, weight: 600, italic: false, margin_top: 0.50, margin_bottom: 0.25 },
        MdHeaderStyle { size_factor: 1.10, weight: 600, italic: false, margin_top: 0.50, margin_bottom: 0.25 },
        MdHeaderStyle { size_factor: 1.00, weight: 600, italic: false, margin_top: 0.50, margin_bottom: 0.25 },
        MdHeaderStyle { size_factor: 1.00, weight: 500, italic: false, margin_top: 0.50, margin_bottom: 0.25 },
    ];
    pub const PARAGRAPH: MdBlockSpacing = MdBlockSpacing { margin_top: 0.25, margin_bottom: 0.50 };
    pub const QUOTE: MdBlockSpacing = MdBlockSpacing { margin_top: 0.50, margin_bottom: 0.75 };
    pub const QUOTE_BAR_PADDING: f32 = 0.10;
    pub const CODE_BLOCK: MdBlockSpacing = MdBlockSpacing { margin_top: 0.50, margin_bottom: 0.75 };
    pub const CODE_BLOCK_PADDING_X: f32 = 10.0;
    pub const CODE_BLOCK_PADDING_Y: f32 = 8.0;
    pub const CODE_SPAN_PADDING_X: f32 = 4.0;
    pub const CODE_SPAN_PADDING_Y: f32 = 2.0;
    pub const HORIZONTAL_RULE: MdBlockSpacing = MdBlockSpacing { margin_top: 0.50, margin_bottom: 0.50 };
    pub const LIST: MdListSpacing = MdListSpacing { margin_top: 0.50, margin_bottom: 1.00,
        item_spacing_loose: 0.50, item_spacing_tight: 0.25, nested_margin_top: 0.25 };
    pub const LIST_INDENT_PX: f32 = 18.0;
    pub const LIST_MARKER_PADDING_PX: f32 = 4.0;
    pub const HORIZONTAL_RULE_PADDING: f32 = 0.25;
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rctf { pub xmin: f32, pub xmax: f32, pub ymin: f32, pub ymax: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeContext { None, CodeSpan, CodeBlock }
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownItemText {
    pub x: f32, pub y: f32, pub size_px: f32, pub fontid: i32,
    pub weight: i32, pub italic: bool, pub is_in_quote: bool,
    pub code_context: CodeContext, pub text: String, pub url: Option<String>,
}
impl Default for MarkdownItemText {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, size_px: 12.0, fontid: 0, weight: 400, italic: false,
            is_in_quote: false, code_context: CodeContext::None,
            text: String::new(), url: None }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkdownItemHorizontalRule { pub y: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MarkdownItemQuoteLine { pub x: f32, pub y: f32, pub height: f32 }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CodeBoxKind { Block, Inline }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MarkdownItemCodeBox { pub rect: Rctf, pub kind: CodeBoxKind }
#[derive(Clone, Debug, PartialEq)]
pub enum MarkdownItem {
    Text(MarkdownItemText),
    HorizontalRule(MarkdownItemHorizontalRule),
    QuoteLine(MarkdownItemQuoteLine),
    CodeBox(MarkdownItemCodeBox),
}
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownLayoutCacheKey {
    pub text: String, pub wrap_width_px: i32,
    pub pixels_per_point: f32, pub markdown_layout_generation: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MarkdownLayout { pub items: Vec<MarkdownItem>, pub content_height: f32 }
#[derive(Clone, Debug, PartialEq)]
pub struct MarkdownLayoutCache { pub key: MarkdownLayoutCacheKey, pub md_layout: MarkdownLayout }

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
    pub block_aspect: f32,
    pub markdown_cache: Option<MarkdownLayoutCache>,
    pub height: f32,
}
impl ButtonLabel {
    pub fn new(text: &str, width: f32) -> Self {
        Self { button_type: ButtonType::Label, label_type: ButtonLabelType::Markdown,
            text: text.into(), rect: Rctf { xmin: 0.0, xmax: width, ymin: 0.0, ymax: 20.0 },
            block_aspect: 1.0, markdown_cache: None, height: 20.0 }
    }
}
pub fn button_label_is_markdown(button: &ButtonLabel) -> bool {
    button.button_type == ButtonType::Label && button.label_type == ButtonLabelType::Markdown
}

/// Font metrics stand-in (BLF): ascender/descender/line-height from size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontConfig {
    pub fontid: i32,
    pub default_size: f32,
    pub default_weight: i32,
    pub bold_weight: i32,
}
impl FontConfig {
    pub fn line_height(&self, size_px: f32) -> f32 { size_px * 1.25 }
    pub fn ascender(&self, size_px: f32) -> f32 { size_px * 0.8 }
    pub fn descender(&self, size_px: f32) -> f32 { -size_px * 0.2 }
    pub fn text_width(&self, text: &str, size_px: f32, weight: i32) -> f32 {
        let bold_fac = if weight >= 600 { 1.05 } else { 1.0 };
        text.chars().count() as f32 * size_px * 0.5 * bold_fac
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Span {
    text: String, weight: i32, italic: bool,
    code: bool, url: Option<String>,
}

/// Inline parsing: **strong**, *em*/_em_, `code`, [text](url).
fn parse_spans(text: &str, base_weight: i32, bold_weight: i32) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut rest = text;
    let mut plain = String::new();
    let flush = |plain: &mut String, spans: &mut Vec<Span>| {
        if !plain.is_empty() {
            spans.push(Span { text: std::mem::take(plain), weight: base_weight,
                              italic: false, code: false, url: None });
        }
    };
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix("**") {
            if let Some(end) = r.find("**") {
                flush(&mut plain, &mut spans);
                spans.push(Span { text: r[..end].into(), weight: bold_weight,
                                  italic: false, code: false, url: None });
                rest = &r[end + 2..];
                continue;
            }
        }
        if rest.starts_with('`') {
            if let Some(end) = rest[1..].find('`') {
                flush(&mut plain, &mut spans);
                spans.push(Span { text: rest[1..1 + end].into(), weight: base_weight,
                                  italic: false, code: true, url: None });
                rest = &rest[end + 2..];
                continue;
            }
        }
        if rest.starts_with('[') {
            if let Some(close) = rest.find("](") {
                if let Some(end) = rest[close..].find(')') {
                    flush(&mut plain, &mut spans);
                    spans.push(Span { text: rest[1..close].into(), weight: base_weight,
                        italic: false, code: false,
                        url: Some(rest[close + 2..close + end].into()) });
                    rest = &rest[close + end + 1..];
                    continue;
                }
            }
        }
        if (rest.starts_with('*') || rest.starts_with('_')) && rest.len() > 2 {
            let marker = &rest[..1];
            if let Some(end) = rest[1..].find(marker) {
                if end > 0 {
                    flush(&mut plain, &mut spans);
                    spans.push(Span { text: rest[1..1 + end].into(), weight: base_weight,
                                      italic: true, code: false, url: None });
                    rest = &rest[end + 2..];
                    continue;
                }
            }
        }
        let ch = rest.chars().next().unwrap();
        plain.push(ch);
        rest = &rest[ch.len_utf8()..];
    }
    flush(&mut plain, &mut spans);
    spans
}

#[derive(Clone, Debug, PartialEq)]
enum Block {
    Header { level: usize, text: String },
    Paragraph { text: String },
    UnorderedItem { depth: usize, text: String, loose: bool },
    OrderedItem { depth: usize, number: i64, delimiter: char, text: String, loose: bool },
    Quote { text: String },
    CodeBlock { text: String },
    HorizontalRule,
}

fn parse_blocks(text: &str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut lines = text.lines().peekable();
    let mut para: Vec<&str> = Vec::new();
    let flush_para = |para: &mut Vec<&str>, blocks: &mut Vec<Block>| {
        if !para.is_empty() {
            blocks.push(Block::Paragraph { text: para.join(" ") });
            para.clear();
        }
    };
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            flush_para(&mut para, &mut blocks);
            let mut code = Vec::new();
            for l in lines.by_ref() {
                if l.trim().starts_with("```") { break; }
                code.push(l);
            }
            blocks.push(Block::CodeBlock { text: code.join("\n") });
            continue;
        }
        if trimmed.is_empty() { flush_para(&mut para, &mut blocks); continue; }
        if trimmed == "---" || trimmed == "***" || trimmed == "___" {
            flush_para(&mut para, &mut blocks);
            blocks.push(Block::HorizontalRule);
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix('#') {
            let level = 1 + rest.chars().take_while(|c| *c == '#').count();
            let content = trimmed[level..].trim();
            if level <= 6 && !content.is_empty() {
                flush_para(&mut para, &mut blocks);
                blocks.push(Block::Header { level, text: content.into() });
                continue;
            }
        }
        if let Some(rest) = trimmed.strip_prefix('>') {
            flush_para(&mut para, &mut blocks);
            blocks.push(Block::Quote { text: rest.trim().into() });
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let depth = indent / 2;
        if let Some(rest) = trimmed.strip_prefix("- ").or_else(|| trimmed.strip_prefix("* "))
            .or_else(|| trimmed.strip_prefix("+ "))
        {
            flush_para(&mut para, &mut blocks);
            let loose = lines.peek().map_or(false, |l| l.trim().is_empty());
            blocks.push(Block::UnorderedItem { depth, text: rest.into(), loose });
            continue;
        }
        // Ordered: "1. text" or "1) text".
        let digits: String = trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !digits.is_empty() {
            let after = &trimmed[digits.len()..];
            if (after.starts_with(". ") || after.starts_with(") ")) && digits.len() <= 9 {
                flush_para(&mut para, &mut blocks);
                let loose = lines.peek().map_or(false, |l| l.trim().is_empty());
                blocks.push(Block::OrderedItem { depth,
                    number: digits.parse().unwrap_or(1),
                    delimiter: after.chars().next().unwrap(),
                    text: after[2..].into(), loose });
                continue;
            }
        }
        para.push(trimmed);
    }
    flush_para(&mut para, &mut blocks);
    blocks
}

/// The layouter: flow cursor moving down (y decreases), pending
/// spacing collapsed between blocks like upstream.
pub struct MarkdownLayouter {
    pub font: FontConfig,
    pub wrap_width: f32,
    pub items: Vec<MarkdownItem>,
    flow_bottom: Option<f32>,
    pending_spacing: f32,
}

impl MarkdownLayouter {
    pub fn new(font: FontConfig, wrap_width: f32) -> Self {
        Self { font, wrap_width, items: Vec::new(), flow_bottom: None, pending_spacing: 0.0 }
    }
    fn line_height(&self) -> f32 { self.font.line_height(self.font.default_size) }
    fn spacing_px(&self, multiplier: f32) -> f32 { multiplier * self.line_height() }
    fn block_top(&mut self, margin_top: f32) -> f32 {
        let top = match self.flow_bottom {
            None => 0.0,
            Some(bottom) => bottom - self.pending_spacing.max(self.spacing_px(margin_top)),
        };
        self.pending_spacing = 0.0;
        top
    }
    fn finish_block(&mut self, bottom: f32, margin_bottom: f32) {
        self.flow_bottom = Some(bottom);
        self.pending_spacing = self.spacing_px(margin_bottom);
    }

    /// Lay out wrapped inline text starting at x, top baseline area `top`.
    /// Returns the bottom y.
    fn layout_text(&mut self, text: &str, start_x: f32, top: f32, size_px: f32,
                   weight: i32, italic: bool, in_quote: bool, code_block: bool) -> f32 {
        let end_x = self.wrap_width;
        let mut x = start_x;
        let mut baseline = top - self.font.ascender(size_px);
        let line_h = self.font.line_height(size_px)
            + if code_block { 0.0 } else { 0.0 };
        let spans = if code_block {
            vec![Span { text: text.into(), weight, italic, code: true, url: None }]
        } else {
            parse_spans(text, weight, self.font.bold_weight)
        };
        for span in spans {
            // Split span into words, keeping spaces attached.
            let mut words: Vec<&str> = Vec::new();
            let mut rest = span.text.as_str();
            while !rest.is_empty() {
                match rest.find(' ') {
                    Some(i) => { words.push(&rest[..=i]); rest = &rest[i + 1..]; }
                    None => { words.push(rest); rest = ""; }
                }
            }
            for word in words {
                let w = self.font.text_width(word, size_px, span.weight)
                    + if span.code && !code_block { md_style::CODE_SPAN_PADDING_X * 2.0 } else { 0.0 };
                if x > start_x && x + w > end_x {
                    baseline -= line_h;
                    x = start_x;
                }
                let display = if x == start_x { word.trim_start() } else { word };
                if display.is_empty() { continue; }
                let item = MarkdownItemText {
                    x: x + if span.code && !code_block { md_style::CODE_SPAN_PADDING_X } else { 0.0 },
                    y: baseline, size_px, fontid: self.font.fontid,
                    weight: span.weight, italic: italic || span.italic,
                    is_in_quote: in_quote,
                    code_context: if code_block { CodeContext::CodeBlock }
                                  else if span.code { CodeContext::CodeSpan }
                                  else { CodeContext::None },
                    text: display.to_string(), url: span.url.clone(),
                };
                if span.code && !code_block {
                    self.items.push(MarkdownItem::CodeBox(MarkdownItemCodeBox {
                        rect: Rctf { xmin: x, xmax: x + w,
                            ymin: baseline + self.font.descender(size_px) - md_style::CODE_SPAN_PADDING_Y,
                            ymax: baseline + self.font.ascender(size_px) + md_style::CODE_SPAN_PADDING_Y },
                        kind: CodeBoxKind::Inline }));
                }
                self.items.push(MarkdownItem::Text(item));
                x += w;
            }
        }
        baseline + self.font.descender(size_px)
    }

    pub fn layout(&mut self, text: &str) -> MarkdownLayout {
        let blocks = parse_blocks(text);
        let mut prev_was_list = false;
        for block in blocks {
            match block {
                Block::Header { level, text } => {
                    let style = md_style::HEADERS[level - 1];
                    let top = self.block_top(style.margin_top);
                    let size = self.font.default_size * style.size_factor;
                    let bottom = self.layout_text(&text, 0.0, top, size, style.weight,
                                                  style.italic, false, false);
                    self.finish_block(bottom, style.margin_bottom);
                    prev_was_list = false;
                }
                Block::Paragraph { text } => {
                    let top = self.block_top(md_style::PARAGRAPH.margin_top);
                    let bottom = self.layout_text(&text, 0.0, top, self.font.default_size,
                                                  self.font.default_weight, false, false, false);
                    self.finish_block(bottom, md_style::PARAGRAPH.margin_bottom);
                    prev_was_list = false;
                }
                Block::Quote { text } => {
                    let top = self.block_top(md_style::QUOTE.margin_top);
                    let bar_pad = md_style::QUOTE_BAR_PADDING * self.line_height();
                    let start_x = bar_pad + 4.0;
                    let bottom = self.layout_text(&text, start_x, top, self.font.default_size,
                                                  self.font.default_weight, true, true, false);
                    self.items.push(MarkdownItem::QuoteLine(MarkdownItemQuoteLine {
                        x: bar_pad / 2.0, y: top, height: top - bottom }));
                    self.finish_block(bottom, md_style::QUOTE.margin_bottom);
                    prev_was_list = false;
                }
                Block::CodeBlock { text } => {
                    let top = self.block_top(md_style::CODE_BLOCK.margin_top);
                    let pad_x = md_style::CODE_BLOCK_PADDING_X;
                    let pad_y = md_style::CODE_BLOCK_PADDING_Y;
                    let mut bottom = top - pad_y;
                    for line in text.lines() {
                        bottom = self.layout_text(line, pad_x, bottom, self.font.default_size,
                                                  self.font.default_weight, false, false, true);
                    }
                    self.items.push(MarkdownItem::CodeBox(MarkdownItemCodeBox {
                        rect: Rctf { xmin: 0.0, xmax: self.wrap_width,
                                     ymin: bottom - pad_y, ymax: top },
                        kind: CodeBoxKind::Block }));
                    self.finish_block(bottom - pad_y, md_style::CODE_BLOCK.margin_bottom);
                    prev_was_list = false;
                }
                Block::HorizontalRule => {
                    let top = self.block_top(md_style::HORIZONTAL_RULE.margin_top);
                    let padding = self.spacing_px(md_style::HORIZONTAL_RULE_PADDING);
                    let rule_y = top - padding;
                    self.items.push(MarkdownItem::HorizontalRule(
                        MarkdownItemHorizontalRule { y: rule_y }));
                    self.finish_block(rule_y - padding, md_style::HORIZONTAL_RULE.margin_bottom);
                    prev_was_list = false;
                }
                Block::UnorderedItem { depth, text, loose } => {
                    self.layout_list_item(depth, "•", &text, loose, prev_was_list);
                    prev_was_list = true;
                }
                Block::OrderedItem { depth, number, delimiter, text, loose } => {
                    let marker = format!("{number}{delimiter}");
                    self.layout_list_item(depth, &marker, &text, loose, prev_was_list);
                    prev_was_list = true;
                }
            }
        }
        let content_height = self.flow_bottom.map_or(0.0, |b| -b);
        MarkdownLayout { items: std::mem::take(&mut self.items), content_height }
    }

    fn layout_list_item(&mut self, depth: usize, marker: &str, text: &str,
                        loose: bool, prev_was_list: bool) {
        let margin_top = if prev_was_list {
            if loose { md_style::LIST.item_spacing_loose }
            else { md_style::LIST.item_spacing_tight }
        } else { md_style::LIST.margin_top };
        let top = self.block_top(margin_top);
        let indent = depth as f32 * md_style::LIST_INDENT_PX;
        let marker_w = self.font.text_width(marker, self.font.default_size, self.font.default_weight);
        let content_x = indent + md_style::LIST_INDENT_PX;
        self.items.push(MarkdownItem::Text(MarkdownItemText {
            x: content_x - md_style::LIST_MARKER_PADDING_PX - marker_w,
            y: top - self.font.ascender(self.font.default_size),
            size_px: self.font.default_size, weight: self.font.default_weight,
            text: marker.to_string(), ..Default::default() }));
        let bottom = self.layout_text(text, content_x, top, self.font.default_size,
                                      self.font.default_weight, false, false, false);
        self.finish_block(bottom, md_style::LIST.margin_bottom);
    }
}

static LAYOUT_GENERATION: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
pub fn markdown_layout_generation() -> i32 {
    LAYOUT_GENERATION.load(std::sync::atomic::Ordering::Relaxed)
}
/// Discard cached layouts when interface fonts change.
pub fn label_markdown_layout_invalidate() {
    LAYOUT_GENERATION.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

pub fn markdown_layout_key_for_button(button: &ButtonLabel, pixels_per_point: f32)
    -> MarkdownLayoutCacheKey
{
    MarkdownLayoutCacheKey {
        text: button.text.clone(),
        wrap_width_px: ((button.rect.xmax - button.rect.xmin) / button.block_aspect) as i32,
        pixels_per_point,
        markdown_layout_generation: markdown_layout_generation(),
    }
}

/// Parse + lay out, reusing cache; adjusts button height.
pub fn label_markdown_resolve(button: &mut ButtonLabel, font: FontConfig) {
    let key = markdown_layout_key_for_button(button, 1.0 / button.block_aspect);
    if let Some(cache) = &button.markdown_cache {
        if cache.key == key {
            button.height = cache.md_layout.content_height * button.block_aspect;
            return;
        }
    }
    let mut layouter = MarkdownLayouter::new(font, key.wrap_width_px as f32);
    let md_layout = layouter.layout(&button.text);
    button.height = md_layout.content_height * button.block_aspect;
    button.markdown_cache = Some(MarkdownLayoutCache { key, md_layout });
}

/// Invisible link buttons over link spans (recorded rects + urls).
#[derive(Clone, Debug, PartialEq)]
pub struct LinkButton { pub rect: Rctf, pub url: String }
pub fn label_markdown_create_link_buttons(button: &ButtonLabel, font: FontConfig)
    -> Vec<LinkButton>
{
    let Some(cache) = &button.markdown_cache else { return Vec::new() };
    let aspect = button.block_aspect;
    cache.md_layout.items.iter().filter_map(|item| match item {
        MarkdownItem::Text(t) if t.url.is_some() => {
            let width = font.text_width(&t.text, t.size_px, t.weight) * aspect;
            let x = button.rect.xmin + t.x * aspect;
            let y = button.rect.ymax + (t.y + font.descender(t.size_px)) * aspect;
            let h = (font.ascender(t.size_px) - font.descender(t.size_px)) * aspect;
            Some(LinkButton { rect: Rctf { xmin: x, xmax: x + width, ymin: y, ymax: y + h },
                              url: t.url.clone().unwrap() })
        }
        _ => None,
    }).collect()
}

/// Themed draw colors with red-alert blending (recorded draw).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarkdownDrawColors {
    pub text: [u8; 4], pub link: [u8; 4], pub quote_dimmed: [u8; 4],
    pub code_span_fill: [u8; 4], pub code_box_fill: [u8; 4],
    pub code_box_border: [u8; 4], pub code_box_text: [u8; 4],
}
pub fn blend_ubv(a: [u8; 4], b: [u8; 4], fac: f32) -> [u8; 4] {
    let mut out = [0u8; 4];
    for i in 0..4 {
        out[i] = (a[i] as f32 * (1.0 - fac) + b[i] as f32 * fac).round().clamp(0.0, 255.0) as u8;
    }
    out
}
pub fn markdown_draw_colors(text: [u8; 4], link: [u8; 4], panel_back: [u8; 4],
                            code_fill: [u8; 4], code_border: [u8; 4], code_text: [u8; 4],
                            red_alert: Option<[u8; 4]>) -> MarkdownDrawColors {
    let mut colors = MarkdownDrawColors {
        text, link,
        quote_dimmed: blend_ubv(text, panel_back, 0.3),
        code_span_fill: blend_ubv(code_fill, panel_back, 0.20),
        code_box_fill: code_fill, code_box_border: code_border, code_box_text: code_text,
    };
    if let Some(alert) = red_alert {
        let fac = alert[3] as f32 / 255.0;
        colors.link = blend_ubv(colors.link, alert, fac);
        colors.quote_dimmed = blend_ubv(colors.quote_dimmed, alert, fac);
        colors.code_box_text = blend_ubv(colors.code_box_text, alert, fac);
    }
    colors
}

#[derive(Clone, Debug, PartialEq)]
pub enum MarkdownDrawAction {
    Text { text: String, x: f32, y: f32, color: [u8; 4], weight: i32, italic: bool },
    Rule { y: f32, half_width: f32 },
    QuoteLine { x: f32, y_top: f32, y_bottom: f32, half_width: f32 },
    CodeBox { rect: Rctf, kind: CodeBoxKind, corner_radius: f32 },
}
pub fn label_markdown_draw(button: &ButtonLabel, colors: &MarkdownDrawColors,
                           rect: Rctf, pixels_per_point: f32, corner_radius: f32)
    -> Vec<MarkdownDrawAction>
{
    let Some(cache) = &button.markdown_cache else { return Vec::new() };
    cache.md_layout.items.iter().map(|item| match item {
        MarkdownItem::Text(t) => MarkdownDrawAction::Text {
            text: t.text.clone(), x: rect.xmin + t.x, y: rect.ymax + t.y,
            color: if t.url.is_some() { colors.link }
                   else if t.is_in_quote { colors.quote_dimmed }
                   else if t.code_context == CodeContext::CodeBlock { colors.code_box_text }
                   else { colors.text },
            weight: t.weight, italic: t.italic },
        MarkdownItem::HorizontalRule(r) => MarkdownDrawAction::Rule {
            y: rect.ymax + r.y,
            half_width: 0.5 * pixels_per_point.round().max(1.0) },
        MarkdownItem::QuoteLine(q) => MarkdownDrawAction::QuoteLine {
            x: rect.xmin + q.x, y_top: rect.ymax + q.y,
            y_bottom: rect.ymax + q.y - q.height,
            half_width: pixels_per_point.round().max(1.0) },
        MarkdownItem::CodeBox(c) => MarkdownDrawAction::CodeBox {
            rect: Rctf { xmin: rect.xmin + c.rect.xmin, xmax: rect.xmin + c.rect.xmax,
                         ymin: rect.ymax + c.rect.ymin, ymax: rect.ymax + c.rect.ymax },
            kind: c.kind, corner_radius },
    }).collect()
}

/// Serialize `md_style` back to source (dev config "copy" feature).
pub fn markdown_md_style_to_source() -> String {
    let mut s = String::from("namespace md_style {\n\nstatic std::array<MdHeaderStyle, 6> headers = {{\n");
    for h in md_style::HEADERS {
        s.push_str(&format!(
            "    MdHeaderStyle{{.size_factor = {:.2}f, .weight = {}, .italic = {}, .margin_top = {:.2}f, .margin_bottom = {:.2}f}},\n",
            h.size_factor, h.weight, h.italic, h.margin_top, h.margin_bottom));
    }
    s.push_str("}};\n");
    s.push_str(&format!("static MdBlockSpacing paragraph = {{.margin_top = {:.2}f, .margin_bottom = {:.2}f}};\n",
        md_style::PARAGRAPH.margin_top, md_style::PARAGRAPH.margin_bottom));
    s.push_str(&format!("static float list_indent_px = {:.2}f;\n", md_style::LIST_INDENT_PX));
    s.push_str("\n};  // namespace md_style\n");
    s
}

/// Dev-config panel tables: (label, min, max, step, precision, tip).
pub struct DevConfigColumn {
    pub label: &'static str, pub min: f32, pub max: f32,
    pub step: f32, pub precision: i32, pub tip: &'static str,
}
pub const DEV_CONFIG_GENERAL: &[DevConfigColumn] = &[
    DevConfigColumn { label: "Paragraph Top", min: 0.0, max: 2.0, step: 0.05, precision: 2, tip: "Paragraph margin top" },
    DevConfigColumn { label: "Paragraph Bottom", min: 0.0, max: 2.0, step: 0.05, precision: 2, tip: "Paragraph margin bottom" },
    DevConfigColumn { label: "Quote Top", min: 0.0, max: 2.0, step: 0.05, precision: 2, tip: "Quote margin top" },
    DevConfigColumn { label: "Quote Bottom", min: 0.0, max: 2.0, step: 0.05, precision: 2, tip: "Quote margin bottom" },
    DevConfigColumn { label: "List Indent", min: 0.0, max: 64.0, step: 1.0, precision: 0, tip: "List indent in pixels" },
];
pub const DEV_CONFIG_CODE_BLOCK: &[DevConfigColumn] = &[
    DevConfigColumn { label: "Padding X", min: 0.0, max: 32.0, step: 1.0, precision: 0, tip: "Code block padding X" },
    DevConfigColumn { label: "Padding Y", min: 0.0, max: 32.0, step: 1.0, precision: 0, tip: "Code block padding Y" },
];
pub const DEV_CONFIG_CODE_SPAN: &[DevConfigColumn] = &[
    DevConfigColumn { label: "Padding X", min: 0.0, max: 16.0, step: 0.5, precision: 1, tip: "Code span padding X" },
    DevConfigColumn { label: "Padding Y", min: 0.0, max: 16.0, step: 0.5, precision: 1, tip: "Code span padding Y" },
];
pub fn label_markdown_dev_config() -> Vec<&'static str> {
    vec!["Headers", "General", "Code Block", "Code Span"]
}

#[cfg(test)]
mod tests {
    use super::*;
    fn font() -> FontConfig {
        FontConfig { fontid: 0, default_size: 12.0, default_weight: 400, bold_weight: 700 }
    }
    #[test]
    fn layout_blocks_and_spans() {
        let mut b = ButtonLabel::new(
            "# Title\n\nHello **bold** and [link](https://example.org) and `code`.\n\n- one\n- two\n\n> quoted\n\n---\n\n```\nlet x = 1;\n```",
            300.0);
        label_markdown_resolve(&mut b, font());
        let cache = b.markdown_cache.clone().unwrap();
        assert!(cache.md_layout.content_height > 100.0);
        let texts: Vec<&str> = cache.md_layout.items.iter().filter_map(|i| match i {
            MarkdownItem::Text(t) => Some(t.text.as_str()), _ => None }).collect();
        assert!(texts.iter().any(|t| t.contains("Title")));
        assert!(texts.iter().any(|t| t.contains("bold")));
        assert!(cache.md_layout.items.iter().any(|i| matches!(i, MarkdownItem::HorizontalRule(_))));
        assert!(cache.md_layout.items.iter().any(|i| matches!(i, MarkdownItem::QuoteLine(_))));
        let links = label_markdown_create_link_buttons(&b, font());
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].url, "https://example.org");
    }
    #[test]
    fn cache_reuse_and_invalidate() {
        let mut b = ButtonLabel::new("hello world this wraps", 60.0);
        label_markdown_resolve(&mut b, font());
        let h1 = b.height;
        label_markdown_resolve(&mut b, font());
        assert_eq!(b.height, h1);
        label_markdown_layout_invalidate();
        label_markdown_resolve(&mut b, font());
        assert_eq!(b.height, h1);
    }
    #[test]
    fn wrapping_and_style_source() {
        let mut layouter = MarkdownLayouter::new(font(), 60.0);
        let layout = layouter.layout("one two three four five six");
        let lines = layout.items.iter().filter(|i| matches!(i, MarkdownItem::Text(_))).count();
        assert!(lines > 1);
        assert!(markdown_md_style_to_source().contains("size_factor = 1.50f"));
        assert_eq!(label_markdown_dev_config().len(), 4);
    }
}
