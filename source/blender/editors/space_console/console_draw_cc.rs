//! Rust port of `source/blender/editors/space_console/console_draw.cc` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_console/console_draw.cc";
pub const ORIGINAL_LINES: u32 = 345;
pub const STATUS: &str = "written-partial: font/GPU text rendering external; wrapping, textview iteration, draw-plan, cursor and picking geometry ported";

// DNA_space_enums.h, verified.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LineType { #[default] Output = 0, Input = 1, Info = 2, Error = 3 }
#[derive(Clone, Debug, Default)]
pub struct ConsoleLine { pub text: String, pub cursor: i32, pub ty: LineType }
#[derive(Clone, Debug, Default)]
pub struct SpaceConsole { pub scrollback: Vec<ConsoleLine>, pub history: Vec<ConsoleLine>,
    pub prompt: String, pub language: String, pub line_height: i32,
    pub history_index: i32, pub sel_start: i32, pub sel_end: i32,
    pub char_width_px: i32, pub line_height_px: i32 }
/// Prompt is shown before the editable (first history) line only.
pub fn console_scrollback_prompt_begin(sc: &SpaceConsole) -> String { sc.prompt.clone() }
pub fn console_scrollback_prompt_end(sc: &SpaceConsole) -> usize { sc.prompt.chars().count() }
/// Wrap offsets: byte indices where visual rows start, breaking at width
/// columns (monospace stand-in for font measurement).
pub fn console_line_wrap_offset(text: &str, cols: usize) -> Vec<usize> {
    if cols == 0 { return vec![0]; }
    let mut offsets = vec![0usize]; let mut col = 0usize;
    for (i, ch) in text.char_indices() {
        if ch == '\n' { offsets.push(i + 1); col = 0; continue; }
        if col >= cols { offsets.push(i); col = 0; }
        col += 1;
    }
    offsets
}
pub fn console_line_wrap_offset_to_xy(text: &str, byte: usize, cols: usize) -> (usize, usize) {
    let offsets = console_line_wrap_offset(text, cols);
    let row = offsets.iter().rposition(|&o| o <= byte).unwrap_or(0);
    (text[offsets[row]..byte.min(text.len())].chars().count(), row)
}
pub fn console_line_byte_to_xy(text: &str, byte: usize, cols: usize) -> (usize, usize) {
    console_line_wrap_offset_to_xy(text, byte, cols) }
/// One visual row of the textview.
#[derive(Clone, Debug, PartialEq)]
pub struct DrawLine { pub text: String, pub ty: LineType, pub is_prompt_line: bool,
    pub cursor_col: Option<usize> }
/// Build the full draw plan: scrollback rows (wrapped), then prompt+input.
pub fn console_textview_main(sc: &SpaceConsole, cols: usize) -> Vec<DrawLine> {
    let mut out = Vec::new();
    for line in &sc.scrollback { push_wrapped(&mut out, &line.text, line.ty, false, None, cols); }
    if let Some(input) = sc.history.first() {
        let full = format!("{}{}", sc.prompt, input.text);
        let cursor_byte = sc.prompt.len() + (input.cursor.max(0) as usize).min(input.text.len());
        let (ccol, crow) = console_line_byte_to_xy(&full, cursor_byte, cols);
        let start = out.len();
        push_wrapped(&mut out, &full, LineType::Input, true, None, cols);
        if let Some(row) = out.get_mut(start + crow) { row.cursor_col = Some(ccol); }
    }
    out
}
fn push_wrapped(out: &mut Vec<DrawLine>, text: &str, ty: LineType, prompt: bool,
    _c: Option<usize>, cols: usize) {
    let offsets = console_line_wrap_offset(text, cols);
    for (i, &start) in offsets.iter().enumerate() {
        let end = offsets.get(i + 1).copied().unwrap_or(text.len());
        out.push(DrawLine { text: text[start..end].trim_end_matches('\n').to_string(),
            ty, is_prompt_line: prompt, cursor_col: None });
    }
}
pub fn console_textview_height(sc: &SpaceConsole, cols: usize) -> i32 {
    let rows = console_textview_main(sc, cols).len() as i32;
    rows * sc.line_height_px.max(1)
}
/// Character index in the input line for a region mouse position.
pub fn console_char_pick(sc: &SpaceConsole, cols: usize, mval: [i32; 2],
    region_height: i32) -> Option<usize> {
    let rows = console_textview_main(sc, cols);
    if rows.is_empty() || sc.char_width_px <= 0 || sc.line_height_px <= 0 { return None; }
    let row_from_bottom = (region_height - mval[1]) / sc.line_height_px;
    let row = rows.len() as i32 - 1 - row_from_bottom;
    if row < 0 || row as usize >= rows.len() { return None; }
    let col = (mval[0] / sc.char_width_px).max(0) as usize;
    Some(col)
}
/// Region xy of a character offset in the input line (for IME/cursor).
pub fn console_cursor_region_xy_get(sc: &SpaceConsole, cols: usize, offset: usize,
    region_height: i32) -> Option<[i32; 2]> {
    let input = sc.history.first()?;
    let full = format!("{}{}", sc.prompt, input.text);
    let byte = sc.prompt.len() + offset.min(input.text.len());
    let (col, row) = console_line_byte_to_xy(&full, byte, cols);
    let total_rows = console_textview_main(sc, cols).len();
    let scrollback_rows = total_rows.saturating_sub(
        console_line_wrap_offset(&full, cols).len());
    let y = region_height - ((scrollback_rows + row + 1) as i32) * sc.line_height_px.max(1);
    Some([col as i32 * sc.char_width_px.max(1), y])
}
/// Selection rectangle in (row, col) terms, normalised.
pub fn console_textview_draw_rect_calc(sc: &SpaceConsole) -> Option<(i32, i32)> {
    if sc.sel_start == sc.sel_end { None }
    else { Some((sc.sel_start.min(sc.sel_end), sc.sel_start.max(sc.sel_end))) }
}
pub fn console_textview_const_colors(ty: LineType) -> &'static str {
    match ty { LineType::Output => "text", LineType::Input => "text_input",
        LineType::Info => "text_info", LineType::Error => "text_error" } }
#[cfg(test)]
mod tests { use super::*;
    fn sc() -> SpaceConsole { SpaceConsole { prompt: ">>> ".into(),
        scrollback: vec![ConsoleLine { text: "hello world".into(), cursor: 0, ty: LineType::Output }],
        history: vec![ConsoleLine { text: "print(1)".into(), cursor: 8, ty: LineType::Input }],
        char_width_px: 8, line_height_px: 16, ..Default::default() } }
    #[test] fn wrap_and_plan() {
        assert_eq!(console_line_wrap_offset("abcdef", 2), vec![0, 2, 4]);
        let plan = console_textview_main(&sc(), 80);
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[1].text, ">>> print(1)");
        assert_eq!(plan[1].cursor_col, Some(12));
        assert_eq!(console_textview_height(&sc(), 80), 32);
        assert!(console_cursor_region_xy_get(&sc(), 80, 0, 200).is_some());
    }
}
