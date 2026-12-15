//! Multi-line text-box button API: scrolling, cursor placement and
//! line jumping, wrapping (incl. placeholder), grip/padding metrics
//! and per-region persistent textbox state.
//!
//! State/scroll/line-index logic is real here; wrapping and cursor
//! pixel math live in the implementation mirror.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/buttons/interface_textbox.hh";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

pub const TEXTBOX_MINIMUM_VISIBLE_LINES: i32 = 1;
pub const TEXTBOX_DEFAULT_VISIBLE_LINES: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StrCursorJumpDirection { Prev, Next }

/// Persistent per-region state, keyed by idname.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextboxState {
    pub visible_lines: i32,
    pub scroll: i32,
}
impl TextboxState {
    pub fn new(initial_visible_lines: i32) -> Self {
        Self { visible_lines: initial_visible_lines.max(TEXTBOX_MINIMUM_VISIBLE_LINES), scroll: 0 }
    }
    pub fn visible_lines(&self) -> i32 {
        self.visible_lines.max(TEXTBOX_MINIMUM_VISIBLE_LINES)
    }
    /// Clamped scroll for a given total line count.
    pub fn line_scroll(&self, last_total_lines: i32) -> i32 {
        let max_scroll = (last_total_lines - self.visible_lines()).max(0);
        self.scroll.clamp(0, max_scroll)
    }
    pub fn line_scroll_set(&mut self, line_scroll: i32, last_total_lines: i32) {
        self.scroll = line_scroll;
        self.scroll = self.line_scroll(last_total_lines);
    }
}

/// Region-owned list of textbox states (`textbox_ensure_state`).
#[derive(Clone, Debug, Default)]
pub struct RegionTextboxStates {
    pub states: Vec<(String, TextboxState)>,
}
impl RegionTextboxStates {
    pub fn ensure_state(&mut self, idname: &str, initial_visible_lines: i32) -> &mut TextboxState {
        if let Some(pos) = self.states.iter().position(|(id, _)| id == idname) {
            return &mut self.states[pos].1;
        }
        self.states.push((idname.to_string(), TextboxState::new(initial_visible_lines)));
        &mut self.states.last_mut().unwrap().1
    }
}

/// Index of the wrapped line containing char `offset`, given each
/// line's start offset in the full string.
pub fn textbox_wrapped_line_index_from_char_offset(line_starts: &[usize], offset: usize) -> usize {
    if line_starts.is_empty() { return 0; }
    let mut i = 0usize;
    for (idx, start) in line_starts.iter().enumerate() {
        if *start > offset {
            i = idx.saturating_sub(1);
            return i.min(line_starts.len() - 1);
        }
        i = idx + 1;
    }
    i.saturating_sub(1).min(line_starts.len() - 1)
}

/// Grip (resize handle) height at the bottom of the textbox.
pub fn textbox_grip_height(ui_unit_y: f32) -> f32 { ui_unit_y * 0.55 }
/// Top/bottom text padding, aligning with single-line text buttons.
pub fn textbox_vertical_padding(ui_unit_y: f32, font_height_max: f32) -> f32 {
    (ui_unit_y - font_height_max) / 2.0
}
/// Button height for a state: visible lines plus padding, at least one unit.
pub fn textbox_but_height(state: &TextboxState, ui_unit_y: f32, font_height_max: f32) -> i32 {
    let visible = state.visible_lines();
    let h = (font_height_max * visible as f32
        + textbox_vertical_padding(ui_unit_y, font_height_max) * 2.0).round() as i32;
    h.max(ui_unit_y as i32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn state_clamping() {
        let mut s = TextboxState::new(0);
        assert_eq!(s.visible_lines(), 1);
        s.visible_lines = 3;
        s.line_scroll_set(99, 10);
        assert_eq!(s.scroll, 7);
        s.line_scroll_set(-2, 10);
        assert_eq!(s.scroll, 0);
    }
    #[test]
    fn ensure_state_reuses() {
        let mut region = RegionTextboxStates::default();
        region.ensure_state("notes", 3).scroll = 2;
        assert_eq!(region.ensure_state("notes", 5).scroll, 2);
        assert_eq!(region.states.len(), 1);
    }
    #[test]
    fn line_index_and_metrics() {
        let starts = [0usize, 10, 25];
        assert_eq!(textbox_wrapped_line_index_from_char_offset(&starts, 0), 0);
        assert_eq!(textbox_wrapped_line_index_from_char_offset(&starts, 10), 1);
        assert_eq!(textbox_wrapped_line_index_from_char_offset(&starts, 999), 2);
        assert_eq!(textbox_grip_height(20.0), 11.0);
        assert_eq!(textbox_vertical_padding(20.0, 14.0), 3.0);
    }
}
