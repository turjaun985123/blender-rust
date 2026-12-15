//! Multi-line textbox implementation: wrap-cache invalidation,
//! scrolling to cursor, mouse cursor placement, line jumping with
//! selection, text/placeholder wrapping with IME composition splice,
//! scroll/visible-line metrics and RNA textbox button creation.
//!
//! BLF measurement is a char-width stand-in; RNA button creation is
//! recorded as an action. All cursor/scroll/wrap logic is real.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/buttons/interface_textbox.cc";
pub const ORIGINAL_LINES: u32 = 404;
pub const STATUS: &str = "written-partial: BLF font measurement and RNA button creation recorded/stand-in";

pub const TEXTBOX_MINIMUM_VISIBLE_LINES: i32 = 1;
/// `UI_TEXT_MARGIN_X` fraction of widget unit.
pub const UI_TEXT_MARGIN_X: f32 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrCursorJumpDirection { Prev, Next }

#[derive(Clone, Debug, PartialEq)]
pub struct TextWrapCache {
    pub text: String,
    pub wrap_width: i32,
    pub aspect: f32,
    pub wrapped_lines: Vec<WrappedLine>,
}
/// A wrapped line as (start offset in full text, text without newline).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrappedLine { pub start: usize, pub text: String }
impl WrappedLine {
    pub fn end(&self) -> usize { self.start + self.text.len() }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextboxState { pub visible_lines: i32, pub scroll: i32 }
impl TextboxState {
    pub fn new(initial: i32) -> Self {
        Self { visible_lines: initial.max(TEXTBOX_MINIMUM_VISIBLE_LINES), scroll: 0 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextboxAction {
    CreateButton { prop: String, x: i32, y: i32, width: i32, height: i32 },
    RnaWarning { message: String },
    EnableFlag { flag: &'static str },
    InvalidateWrapCache { blocks: usize },
}

#[derive(Clone, Debug)]
pub struct ButtonTextBox {
    pub drawstr: String,
    pub editstr: Option<String>,
    pub placeholder: Option<String>,
    pub pos: usize,
    pub selsta: usize,
    pub selend: usize,
    pub rect: [f32; 4], // xmin, xmax, ymin, ymax
    pub block_aspect: f32,
    pub state: TextboxState,
    pub last_total_lines: i32,
    pub wrap_cache: Option<TextWrapCache>,
    pub placeholder_wrap_cache: Option<TextWrapCache>,
    pub ime_composite: Option<String>,
    pub ime_cursor_pos: i32,
    pub drawflag_no_text_padding: bool,
    pub widget_unit: f32,
    pub char_width: f32,
    pub actions: Vec<TextboxAction>,
}

impl ButtonTextBox {
    pub fn new(text: &str, width: f32) -> Self {
        Self { drawstr: text.into(), editstr: None, placeholder: None, pos: 0,
            selsta: 0, selend: 0, rect: [0.0, width, 0.0, 60.0], block_aspect: 1.0,
            state: TextboxState::new(3), last_total_lines: 1, wrap_cache: None,
            placeholder_wrap_cache: None, ime_composite: None, ime_cursor_pos: -1,
            drawflag_no_text_padding: false, widget_unit: 20.0, char_width: 7.0,
            actions: Vec::new() }
    }
    pub fn visible_lines(&self) -> i32 {
        self.state.visible_lines.max(TEXTBOX_MINIMUM_VISIBLE_LINES)
    }
    pub fn line_scroll(&self) -> i32 {
        let max_scroll = (self.last_total_lines - self.visible_lines()).max(0);
        self.state.scroll.clamp(0, max_scroll)
    }
    pub fn line_scroll_set(&mut self, line_scroll: i32) {
        self.state.scroll = line_scroll;
        self.state.scroll = self.line_scroll();
    }
    fn wrap_width(&self) -> i32 {
        let rect_w = self.rect[1] - self.rect[0];
        let w = (rect_w - 2.0 * UI_TEXT_MARGIN_X * self.widget_unit - 2.0).ceil().max(0.0);
        (w / self.block_aspect) as i32
    }
    fn effective_text(&self) -> String {
        if let Some(ime) = &self.ime_composite {
            if !ime.is_empty() {
                let edit = self.editstr.clone().unwrap_or_default();
                let pos = self.pos.min(edit.len());
                return format!("{}{}{}", &edit[..pos], ime, &edit[pos..]);
            }
        }
        self.editstr.clone().unwrap_or_else(|| self.drawstr.clone())
    }
}

/// Typographical hard-limit wrap preserving start offsets; lines do
/// not include trailing newlines (upstream workaround), and a
/// trailing newline yields an extra empty line for the cursor.
pub fn wrap_text(text: &str, width_px: i32, char_width: f32) -> Vec<WrappedLine> {
    let max_chars = if width_px > 0 && char_width > 0.0 {
        ((width_px as f32 / char_width) as usize).max(1)
    } else { usize::MAX };
    let mut lines = Vec::new();
    let mut offset = 0usize;
    for paragraph in text.split('\n') {
        let para_start = offset;
        offset += paragraph.len() + 1;
        if paragraph.is_empty() {
            lines.push(WrappedLine { start: para_start, text: String::new() });
            continue;
        }
        let mut line_start = para_start;
        let mut line = String::new();
        let mut idx = para_start;
        for word in paragraph.split_inclusive(' ') {
            let word_trim = word.trim_end_matches(' ');
            if !line.is_empty()
                && line.chars().count() + word_trim.chars().count() > max_chars
            {
                lines.push(WrappedLine { start: line_start, text: line.trim_end().to_string() });
                line = String::new();
                line_start = idx;
            }
            // Hard-break words longer than a line.
            let mut rest = word;
            let mut rest_idx = idx;
            while line.chars().count() + rest.trim_end_matches(' ').chars().count() > max_chars
                && rest.trim_end_matches(' ').chars().count() > max_chars
            {
                let room = max_chars.saturating_sub(line.chars().count()).max(1);
                let take: String = rest.chars().take(room).collect();
                line.push_str(&take);
                lines.push(WrappedLine { start: line_start, text: line.trim_end().to_string() });
                line = String::new();
                rest_idx += take.len();
                line_start = rest_idx;
                rest = &rest[take.len()..];
            }
            line.push_str(rest);
            idx += word.len();
        }
        lines.push(WrappedLine { start: line_start, text: line.trim_end().to_string() });
    }
    if lines.is_empty() {
        lines.push(WrappedLine { start: 0, text: String::new() });
    }
    lines
}

pub fn textbox_wrap_lines(textbox: &mut ButtonTextBox) -> Vec<WrappedLine> {
    let aspect = textbox.block_aspect;
    let width = textbox.wrap_width();
    let text = textbox.effective_text();
    if let Some(cache) = &textbox.wrap_cache {
        if cache.aspect == aspect && cache.wrap_width == width && cache.text == text {
            textbox.last_total_lines = cache.wrapped_lines.len() as i32;
            return cache.wrapped_lines.clone();
        }
    }
    let mut lines = wrap_text(&text, width, textbox.char_width / aspect.max(f32::EPSILON));
    if lines.is_empty() {
        lines.push(WrappedLine { start: 0, text: text.clone() });
    }
    textbox.last_total_lines = lines.len() as i32;
    textbox.wrap_cache = Some(TextWrapCache {
        text, wrap_width: width, aspect, wrapped_lines: lines.clone() });
    lines
}

pub fn textbox_wrap_placeholder(textbox: &mut ButtonTextBox) -> Vec<WrappedLine> {
    let aspect = textbox.block_aspect;
    let width = textbox.wrap_width();
    let text = textbox.placeholder.clone().unwrap_or_default();
    if let Some(cache) = &textbox.placeholder_wrap_cache {
        if cache.aspect == aspect && cache.wrap_width == width && cache.text == text {
            return cache.wrapped_lines.clone();
        }
    }
    let lines = wrap_text(&text, width, textbox.char_width / aspect.max(f32::EPSILON));
    textbox.placeholder_wrap_cache = Some(TextWrapCache {
        text, wrap_width: width, aspect, wrapped_lines: lines.clone() });
    lines
}

pub fn textbox_add_scroll(textbox: &mut ButtonTextBox, step: i32) {
    textbox_wrap_lines(textbox);
    let target = textbox.line_scroll() + step;
    textbox.line_scroll_set(target);
}

pub fn textbox_wrapped_line_index_from_char_offset(lines: &[WrappedLine], offset: usize) -> usize {
    if lines.is_empty() { return 0; }
    let mut i = 0usize;
    for (idx, line) in lines.iter().enumerate() {
        if line.start > offset {
            return idx.saturating_sub(1).min(lines.len() - 1);
        }
        i = idx + 1;
    }
    i.saturating_sub(1).min(lines.len() - 1)
}

pub fn textbox_scroll_to_cursor(textbox: &mut ButtonTextBox) {
    let lines = textbox_wrap_lines(textbox);
    let mut but_pos = textbox.pos;
    if let Some(ime) = &textbox.ime_composite {
        if !ime.is_empty() && textbox.ime_cursor_pos != -1 {
            but_pos += textbox.ime_cursor_pos as usize;
        }
    }
    let line_cursor = textbox_wrapped_line_index_from_char_offset(&lines, but_pos) as i32;
    let bounds = [textbox.line_scroll(), textbox.line_scroll() + textbox.visible_lines()];
    if bounds[0] <= line_cursor && line_cursor < bounds[1] { return; }
    if bounds[0] > line_cursor {
        textbox_add_scroll(textbox, line_cursor - bounds[0]);
    } else {
        textbox_add_scroll(textbox, line_cursor - bounds[1] + 1);
    }
}

/// Mouse click: place cursor under `xy` (window coords, y up).
pub fn textbox_textedit_set_cursor_pos(textbox: &mut ButtonTextBox, xy: (f32, f32),
                                       font_height: f32) {
    let start_y = textbox.rect[2] + textbox_vertical_padding(textbox.widget_unit, font_height)
        / textbox.block_aspect;
    let end_y = textbox.rect[3] - textbox_vertical_padding(textbox.widget_unit, font_height)
        / textbox.block_aspect;
    let lines = textbox_wrap_lines(textbox);
    let visible = textbox.visible_lines();
    let mut line_under_mouse = textbox.line_scroll()
        + ((end_y - xy.1) / (end_y - start_y).max(f32::EPSILON) * visible as f32) as i32;
    line_under_mouse = line_under_mouse.clamp(
        textbox.line_scroll(), textbox.line_scroll() + visible - 1);
    line_under_mouse = line_under_mouse.clamp(0, lines.len() as i32 - 1);
    let line = &lines[line_under_mouse as usize];
    let mut start_x = textbox.rect[0] - 1.0 / textbox.block_aspect;
    if !textbox.drawflag_no_text_padding {
        start_x += UI_TEXT_MARGIN_X * textbox.widget_unit;
    }
    let offset_chars = ((xy.0 - start_x) / textbox.char_width).round().max(0.0) as usize;
    let offset = line.text.char_indices().nth(offset_chars)
        .map_or(line.text.len(), |(i, _)| i);
    let mut position = line.start + offset;
    if let Some(ime) = &textbox.ime_composite {
        if position > textbox.pos {
            position = textbox.pos.max(position.saturating_sub(ime.len()));
        }
    }
    textbox.pos = position;
}

/// Move cursor one wrapped line up/down keeping pixel column.
pub fn textbox_jump_line(textbox: &mut ButtonTextBox, direction: StrCursorJumpDirection,
                         select: bool) {
    if textbox.selend == textbox.selsta {
        textbox.selsta = textbox.pos;
        textbox.selend = textbox.pos;
    }
    let lines = textbox_wrap_lines(textbox);
    let append_selection = textbox.selend == textbox.pos;
    let line_cursor = textbox_wrapped_line_index_from_char_offset(&lines, textbox.pos);
    let column = textbox.pos - lines[line_cursor].start;
    match direction {
        StrCursorJumpDirection::Next => {
            if line_cursor == lines.len() - 1 {
                textbox.pos = lines.last().unwrap().end();
            } else {
                let dest = &lines[line_cursor + 1];
                textbox.pos = dest.start + column.min(dest.text.len());
            }
        }
        StrCursorJumpDirection::Prev => {
            if line_cursor == 0 {
                textbox.pos = 0;
            } else {
                let dest = &lines[line_cursor - 1];
                textbox.pos = dest.start + column.min(dest.text.len());
            }
        }
    }
    if !select {
        textbox.selsta = textbox.pos;
        textbox.selend = textbox.pos;
        return;
    }
    if append_selection { textbox.selend = textbox.pos; }
    else { textbox.selsta = textbox.pos; }
    if textbox.selend < textbox.selsta {
        std::mem::swap(&mut textbox.selend, &mut textbox.selsta);
    }
}

pub fn textbox_grip_height(ui_unit_y: f32) -> f32 { ui_unit_y * 0.55 }
pub fn textbox_vertical_padding(ui_unit_y: f32, font_height_max: f32) -> f32 {
    (ui_unit_y - font_height_max) / 2.0
}
pub fn textbox_but_height(state: &TextboxState, ui_unit_y: f32, font_height_max: f32) -> i32 {
    let visible = state.visible_lines.max(TEXTBOX_MINIMUM_VISIBLE_LINES);
    let h = (font_height_max * visible as f32
        + textbox_vertical_padding(ui_unit_y, font_height_max) * 2.0).round() as i32;
    h.max(ui_unit_y as i32)
}

/// Region block stand-in for wrap-cache invalidation.
#[derive(Clone, Debug, Default)]
pub struct RegionBlock {
    pub can_refresh: bool,
    pub text_wrap_cache_count: usize,
    pub markdown_layout_cache_count: usize,
    pub textboxes: Vec<ButtonTextBox>,
    pub label_caches: usize,
}
/// Clear wrap caches in refreshable blocks only.
pub fn invalidate_text_wrap_cache(blocks: &mut [RegionBlock]) -> usize {
    let mut cleared = 0;
    for block in blocks.iter_mut() {
        if !block.can_refresh { continue; }
        block.text_wrap_cache_count = 0;
        block.markdown_layout_cache_count = 0;
        block.label_caches = 0;
        for tb in &mut block.textboxes {
            tb.wrap_cache = None;
            tb.placeholder_wrap_cache = None;
        }
        cleared += 1;
    }
    cleared
}

/// `uiDefButTextBoxR`: create textbox button for a string property.
pub fn ui_def_but_text_box_r(prop_found: bool, prop_ui_name: &str, state: &mut TextboxState,
                             x: i32, y: i32, width: i32, prop_textedit_update: bool,
                             ui_unit_y: f32, font_height_max: f32)
    -> Result<Vec<TextboxAction>, Vec<TextboxAction>>
{
    if !prop_found {
        return Err(vec![TextboxAction::RnaWarning {
            message: format!("string property not found: {prop_ui_name}") }]);
    }
    state.visible_lines = state.visible_lines.max(TEXTBOX_MINIMUM_VISIBLE_LINES);
    let mut actions = vec![TextboxAction::CreateButton {
        prop: prop_ui_name.into(), x, y, width,
        height: textbox_but_height(state, ui_unit_y, font_height_max) }];
    if prop_textedit_update {
        actions.push(TextboxAction::EnableFlag { flag: "BUT_TEXTEDIT_UPDATE" });
    }
    Ok(actions)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wrap_scroll_and_jump() {
        let mut tb = ButtonTextBox::new("one two three four five six seven", 80.0);
        let lines = textbox_wrap_lines(&mut tb);
        assert!(lines.len() > 2);
        assert_eq!(tb.last_total_lines, lines.len() as i32);
        tb.pos = lines[2].start;
        textbox_jump_line(&mut tb, StrCursorJumpDirection::Prev, false);
        assert_eq!(tb.pos, lines[1].start);
        textbox_jump_line(&mut tb, StrCursorJumpDirection::Next, true);
        assert!(tb.selend >= tb.selsta);
    }
    #[test]
    fn scroll_to_cursor_and_clamp() {
        let mut tb = ButtonTextBox::new(&"word ".repeat(60), 80.0);
        let lines = textbox_wrap_lines(&mut tb);
        tb.pos = lines.last().unwrap().start;
        textbox_scroll_to_cursor(&mut tb);
        assert!(tb.line_scroll() > 0);
        textbox_add_scroll(&mut tb, 1000);
        assert_eq!(tb.line_scroll(), tb.last_total_lines - tb.visible_lines());
    }
    #[test]
    fn ime_splice_and_placeholder() {
        let mut tb = ButtonTextBox::new("", 200.0);
        tb.editstr = Some("hello world".into());
        tb.pos = 5;
        tb.ime_composite = Some("XYZ".into());
        let lines = textbox_wrap_lines(&mut tb);
        assert!(lines[0].text.contains("helloXYZ world"));
        tb.placeholder = Some("type here".into());
        assert_eq!(textbox_wrap_placeholder(&mut tb)[0].text, "type here");
    }
    #[test]
    fn create_button_and_invalidate() {
        let mut state = TextboxState::new(0);
        let ok = ui_def_but_text_box_r(true, "name", &mut state, 0, 0, 100, true, 20.0, 14.0);
        assert_eq!(ok.unwrap().len(), 2);
        assert!(ui_def_but_text_box_r(false, "x", &mut state, 0, 0, 1, false, 20.0, 14.0).is_err());
        let mut blocks = vec![RegionBlock { can_refresh: true, text_wrap_cache_count: 3,
            ..Default::default() },
            RegionBlock { can_refresh: false, text_wrap_cache_count: 3, ..Default::default() }];
        assert_eq!(invalidate_text_wrap_cache(&mut blocks), 1);
        assert_eq!(blocks[1].text_wrap_cache_count, 3);
    }
}
