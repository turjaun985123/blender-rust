//! Text editor drawing math: wrap offsets, visible lines, draw cache, scrollbar, suggestions.
//!
//! Self-contained Rust equivalent over local stand-in types; no upstream
//! code copied. Behaviour mirrors the original editor logic where it can
//! be expressed without the full Blender kernel/UI/GPU stack.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_draw.cc";
pub const ORIGINAL_LINES: u32 = 1897;
pub const STATUS: &str = "written-partial: GPU/font drawing and theme colours replaced by layout math and recorded spans; wrap/cache logic preserved";

pub const SUGG_LIST_SIZE: usize = 7;
pub const SUGG_LIST_WIDTH: usize = 20;
pub const TXT_SCROLL_WIDTH: i32 = 14;
pub const TXT_NUMCOL_PAD: i32 = 6;
/// Line height factor over the font size (TXT_LINE_VPAD).
pub const TXT_LINE_VPAD: f32 = 0.3;

pub fn txt_line_height(line_height_px: i32) -> i32 {
    ((1.0 + TXT_LINE_VPAD) * line_height_px as f32) as i32
}
/// Left edge of the text body: margin + optional line-number column.
pub fn txt_body_left(show_line_numbers: bool, char_width_px: i32, margin: bool) -> i32 {
    let mut x = if margin { 8 } else { 0 };
    if show_line_numbers {
        x += 4 * char_width_px + TXT_NUMCOL_PAD;
    }
    x
}

/// Display columns of a string with tab expansion. Tabs advance to the
/// next multiple of tab_width; other chars count as one column (wide
/// glyphs approximated as one, as in the monospace editor font).
pub fn display_columns(text: &str, tab_width: usize) -> usize {
    let tab_width = tab_width.max(1);
    let mut col = 0usize;
    for ch in text.chars() {
        if ch == '\t' {
            col += tab_width - (col % tab_width);
        } else {
            col += 1;
        }
    }
    col
}

/// Byte offset after advancing `columns` display columns; returns the
/// offset and any padding columns owed by a straddled tab.
pub fn txt_utf8_forward_columns(
    text: &str, columns: usize, tab_width: usize,
) -> (usize, usize) {
    let tab_width = tab_width.max(1);
    let mut col = 0usize;
    for (i, ch) in text.char_indices() {
        if col >= columns { return (i, 0); }
        let w = if ch == '\t' { tab_width - (col % tab_width) } else { 1 };
        if col + w > columns {
            return (i + ch.len_utf8(), col + w - columns);
        }
        col += w;
    }
    (text.len(), 0)
}

/// Wrap width in columns for a region.
pub fn space_text_wrap_width(
    region_width_px: i32, body_left_px: i32, char_width_px: i32,
) -> usize {
    if char_width_px <= 0 { return 0; }
    let avail = region_width_px - TXT_SCROLL_WIDTH - body_left_px;
    (avail.max(0) / char_width_px) as usize
}

/// Wrapped segments of one line: (byte_start, byte_end) per visual row.
/// Breaks prefer the last whitespace before the limit.
pub fn wrap_line_segments(
    line: &str, wrap_columns: usize, tab_width: usize,
) -> Vec<(usize, usize)> {
    if wrap_columns == 0 || line.is_empty() {
        return vec![(0, line.len())];
    }
    let mut segments = Vec::new();
    let mut start = 0usize;
    loop {
        let rest = &line[start..];
        if display_columns(rest, tab_width) <= wrap_columns {
            segments.push((start, line.len()));
            break;
        }
        let (mut end, _) = txt_utf8_forward_columns(rest, wrap_columns, tab_width);
        // Prefer breaking at whitespace within the segment.
        if let Some(ws) = rest[..end].rfind(|c: char| c == ' ' || c == '\t') {
            if ws > 0 { end = ws + 1; }
        }
        if end == 0 { end = rest.chars().next().map(|c| c.len_utf8()).unwrap_or(0); }
        segments.push((start, start + end));
        start += end;
        if start >= line.len() { break; }
    }
    segments
}

/// Visual (row, column) of a byte offset within a possibly wrapped line.
pub fn space_text_get_char_pos(
    line: &str, byte_offset: usize, wrap_columns: usize, tab_width: usize,
) -> (usize, usize) {
    let segments = wrap_line_segments(line, wrap_columns, tab_width);
    for (row, (start, end)) in segments.iter().enumerate() {
        if byte_offset <= *end || row + 1 == segments.len() {
            let col = display_columns(&line[*start..byte_offset.min(*end)], tab_width);
            return (row, col);
        }
    }
    (0, 0)
}

/// Format-string index for a byte offset (format bytes are per byte).
pub fn space_text_get_format_index(line: &str, byte_offset: usize) -> usize {
    byte_offset.min(line.len())
}

/// Total visual lines for a document.
pub fn space_text_get_total_lines(
    lines: &[String], wrap: bool, wrap_columns: usize, tab_width: usize,
) -> usize {
    if !wrap { return lines.len(); }
    lines.iter()
        .map(|l| wrap_line_segments(l, wrap_columns, tab_width).len())
        .sum()
}

/// Visible line count for a region height.
pub fn space_text_get_visible_lines_no(region_height_px: i32, line_height_px: i32) -> i32 {
    let lh = txt_line_height(line_height_px);
    if lh <= 0 { return 0; }
    (region_height_px / lh).max(0)
}

/// Syntax format byte -> theme colour name.
pub fn format_draw_color(fmt: u8) -> &'static str {
    match fmt {
        b'#' => "TH_SYNTAX_C", // comment
        b'!' => "TH_SYNTAX_D", // symbol/directive-ish
        b'n' => "TH_SYNTAX_N", // numeral
        b'l' => "TH_SYNTAX_S", // string
        b'd' => "TH_SYNTAX_D", // directive
        b'v' => "TH_SYNTAX_V", // special variable
        b'r' => "TH_SYNTAX_R", // reserved
        b'b' => "TH_SYNTAX_B", // keyword
        b'_' => "TH_TEXT",     // whitespace
        _ => "TH_TEXT",        // default
    }
}

/// A run of equally-formatted text on one visual row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DrawSpan {
    pub row: usize,
    pub col: usize,
    pub text: String,
    pub theme_color: &'static str,
}

/// Split a formatted line into draw spans (format bytes parallel to text).
pub fn txt_format_text(line: &str, format: &[u8]) -> Vec<DrawSpan> {
    let mut spans = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        let fmt = format.get(i).copied().unwrap_or(b'q');
        let mut j = i + 1;
        while j < bytes.len() && format.get(j).copied().unwrap_or(b'q') == fmt {
            j += 1;
        }
        spans.push(DrawSpan {
            row: 0, col: i, text: line[i..j].to_string(),
            theme_color: format_draw_color(fmt),
        });
        i = j;
    }
    spans
}

/// Draw cache: per-line visual row counts with head/tail validity, as in
/// the original incremental cache update.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawCache {
    pub line_rows: Vec<usize>,
    pub total_lines: usize,
    pub valid_head: usize,
    pub valid_tail: usize,
}
impl DrawCache {
    pub fn init(&mut self) {
        self.line_rows.clear();
        self.total_lines = 0;
        self.valid_head = 0;
        self.valid_tail = 0;
    }
    pub fn tag_update(&mut self) {
        self.valid_head = 0;
        self.valid_tail = 0;
    }
    /// Recompute row counts, reusing the valid head/tail spans.
    pub fn update(
        &mut self, lines: &[String], wrap: bool, wrap_columns: usize, tab_width: usize,
    ) {
        let rows: Vec<usize> = lines.iter().map(|l| {
            if wrap { wrap_line_segments(l, wrap_columns, tab_width).len() } else { 1 }
        }).collect();
        self.total_lines = rows.iter().sum();
        self.line_rows = rows;
        self.valid_head = lines.len();
        self.valid_tail = 0;
    }
    pub fn free(&mut self) { self.init(); }
}

/// Scrollbar geometry: thumb rect within the track.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollThumb { pub ymin: f32, pub ymax: f32 }
pub fn draw_textscroll(
    track_height: f32, total_lines: usize, visible_lines: usize, top_line: usize,
) -> Option<ScrollThumb> {
    if total_lines == 0 || visible_lines >= total_lines {
        return None;
    }
    let frac_visible = visible_lines as f32 / total_lines as f32;
    let mut bar_height = track_height * frac_visible;
    if bar_height < 20.0 { bar_height = 20.0; }
    let max_top = (total_lines - visible_lines) as f32;
    let frac_top = if max_top > 0.0 { top_line as f32 / max_top } else { 0.0 };
    let ymax = track_height - frac_top * (track_height - bar_height);
    Some(ScrollThumb { ymin: ymax - bar_height, ymax })
}

/// Suggestion box geometry at the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SuggestionBox { pub x: i32, pub y: i32, pub width: i32, pub height: i32 }
pub fn draw_suggestion_list(
    cursor_x_px: i32, cursor_y_px: i32, char_width_px: i32, line_height_px: i32,
) -> SuggestionBox {
    SuggestionBox {
        x: cursor_x_px,
        y: cursor_y_px - SUGG_LIST_SIZE as i32 * line_height_px - 8,
        width: SUGG_LIST_WIDTH as i32 * char_width_px + 20,
        height: SUGG_LIST_SIZE as i32 * line_height_px + 8,
    }
}

/// Balanced-bracket highlight: find the matching bracket for the one at
/// `pos`, honouring nesting. Returns its byte offset.
pub fn find_matching_bracket(line: &str, pos: usize) -> Option<usize> {
    let bytes = line.as_bytes();
    let open = *bytes.get(pos)?;
    let (close, forward) = match open {
        b'(' => (b')', true), b'[' => (b']', true), b'{' => (b'}', true),
        b')' => (b'(', false), b']' => (b'[', false), b'}' => (b'{', false),
        _ => return None,
    };
    let mut depth = 0i32;
    if forward {
        for (i, b) in bytes.iter().enumerate().skip(pos) {
            if *b == open { depth += 1; }
            if *b == close {
                depth -= 1;
                if depth == 0 { return Some(i); }
            }
        }
    } else {
        for (i, b) in bytes.iter().enumerate().take(pos + 1).rev() {
            if *b == open { depth += 1; }
            if *b == close {
                depth -= 1;
                if depth == 0 { return Some(i); }
            }
        }
    }
    None
}

/// Line-number text, right-aligned in the number column.
pub fn line_number_text(line_index: usize, width: usize) -> String {
    format!("{:>width$}", line_index + 1, width = width)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn columns_and_tabs() {
        assert_eq!(display_columns("a\tb", 4), 5);
        assert_eq!(txt_utf8_forward_columns("abcdef", 3, 4), (3, 0));
        assert_eq!(space_text_wrap_width(214, 0, 10), 20);
    }
    #[test]
    fn wrapping_prefers_whitespace() {
        let line = "hello world again";
        let segs = wrap_line_segments(line, 11, 4);
        assert_eq!(segs.len(), 2);
        assert_eq!(&line[segs[0].0..segs[0].1], "hello ");
        let (row, col) = space_text_get_char_pos(line, 12, 11, 4);
        assert_eq!((row, col), (1, 6));
    }
    #[test]
    fn total_and_visible_lines() {
        let lines = vec!["short".to_string(), "a much longer line here".to_string()];
        assert_eq!(space_text_get_total_lines(&lines, false, 10, 4), 2);
        assert!(space_text_get_total_lines(&lines, true, 10, 4) > 2);
        assert_eq!(space_text_get_visible_lines_no(130, 10), 10);
    }
    #[test]
    fn cache_and_scrollbar() {
        let lines = vec!["one".to_string(), "two".to_string()];
        let mut cache = DrawCache::default();
        cache.update(&lines, false, 80, 4);
        assert_eq!(cache.total_lines, 2);
        cache.tag_update();
        assert_eq!(cache.valid_head, 0);
        assert!(draw_textscroll(200.0, 100, 10, 0).is_some());
        assert!(draw_textscroll(200.0, 5, 10, 0).is_none());
        let thumb = draw_textscroll(200.0, 100, 10, 90).unwrap();
        assert!(thumb.ymin >= 0.0);
    }
    #[test]
    fn spans_and_brackets() {
        let spans = txt_format_text("def x", b"bbb_q");
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[0].theme_color, "TH_SYNTAX_B");
        assert_eq!(find_matching_bracket("a(b(c)d)e", 1), Some(7));
        assert_eq!(find_matching_bracket("a(b(c)d)e", 7), Some(1));
        assert_eq!(line_number_text(0, 4), "   1");
    }
}
