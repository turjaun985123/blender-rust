//! Text editor space interface: activating a text in a screen,
//! visible-line / scroll-to-cursor geometry, cursor-to-pixel mapping,
//! text undo type registration, and comment-prefix / syntax-highlight
//! support queries. Geometry and language tables are real; screen and
//! undo execution are recorded as actions.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_text.hh";
pub const ORIGINAL_LINES: u32 = 51;
pub const STATUS: &str = "written-partial: screen activation and undo execution recorded as actions";

#[derive(Clone, Debug, PartialEq)]
pub enum TextAction {
    ActivateInScreen { text: u64 },
    RegisterUndoType(&'static str),
    UndoPushInit { text: u64 },
}

#[derive(Clone, Debug)]
pub struct SpaceText {
    pub text: Option<u64>,
    pub top_line: i32,
    pub cursor_line: i32,
    pub cursor_column: i32,
    pub line_height_px: i32,
    pub char_width_px: i32,
    pub region_height_px: i32,
    pub region_width_px: i32,
    pub show_line_numbers: bool,
    pub line_number_digits: i32,
}
impl Default for SpaceText {
    fn default() -> Self {
        Self { text: None, top_line: 0, cursor_line: 0, cursor_column: 0,
            line_height_px: 16, char_width_px: 8, region_height_px: 320,
            region_width_px: 640, show_line_numbers: true, line_number_digits: 4 }
    }
}
impl SpaceText {
    pub fn visible_lines(&self) -> i32 {
        if self.line_height_px <= 0 { return 0; }
        (self.region_height_px / self.line_height_px).max(0)
    }
    fn gutter_px(&self) -> i32 {
        if self.show_line_numbers { (self.line_number_digits + 1) * self.char_width_px } else { 0 }
    }
    /// Scroll so the cursor line is visible; `center` centres it.
    /// Returns the new top line.
    pub fn scroll_to_cursor(&mut self, center: bool) -> i32 {
        let visible = self.visible_lines().max(1);
        if center {
            self.top_line = (self.cursor_line - visible / 2).max(0);
        } else if self.cursor_line < self.top_line {
            self.top_line = self.cursor_line;
        } else if self.cursor_line >= self.top_line + visible {
            self.top_line = self.cursor_line - visible + 1;
        }
        self.top_line = self.top_line.max(0);
        self.top_line
    }
    /// Pixel location of a (line, column) cursor position inside the
    /// region; `None` when the line is scrolled out of view.
    pub fn region_location_from_cursor(&self, line: i32, column: i32) -> Option<(i32, i32)> {
        let row = line - self.top_line;
        if row < 0 || row >= self.visible_lines() { return None; }
        let x = self.gutter_px() + column.max(0) * self.char_width_px;
        // Region Y grows upward: first visible line sits at the top.
        let y = self.region_height_px - (row + 1) * self.line_height_px;
        if x > self.region_width_px { return None; }
        Some((x, y))
    }
}

pub fn space_text_visible_lines_get(space: &SpaceText) -> i32 { space.visible_lines() }

/// Activate `text` in the first text space of a screen; fails when
/// the screen has no text space.
pub fn text_activate_in_screen(space: &mut Option<SpaceText>, text: u64) -> Option<TextAction> {
    let space = space.as_mut()?;
    space.text = Some(text);
    space.top_line = 0;
    space.cursor_line = 0;
    space.cursor_column = 0;
    Some(TextAction::ActivateInScreen { text })
}

pub const TEXT_UNDO_TYPE: &str = "Text";
pub fn text_undosys_type() -> TextAction { TextAction::RegisterUndoType(TEXT_UNDO_TYPE) }
pub fn text_undo_push_init(space: &SpaceText) -> Option<TextAction> {
    space.text.map(|text| TextAction::UndoPushInit { text })
}

/// Comment line prefix by file extension (format-comment operator).
pub fn text_format_comment_line_prefix(filename: &str) -> Option<&'static str> {
    let ext = filename.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    Some(match ext.as_str() {
        "py" | "pyw" | "sh" | "bash" | "rb" | "pl" | "yaml" | "yml" | "toml" => "# ",
        "c" | "h" | "cpp" | "hh" | "hpp" | "cc" | "rs" | "js" | "ts" | "java"
            | "glsl" | "osl" | "cu" => "// ",
        "lua" | "sql" | "hs" => "-- ",
        "lisp" | "el" | "scm" => ";; ",
        "vim" => "\" ",
        "bat" | "cmd" => "REM ",
        _ => return None,
    })
}

pub fn text_is_syntax_highlight_supported(filename: &str) -> bool {
    let ext = filename.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    matches!(ext.as_str(),
        "py" | "pyw" | "c" | "h" | "cpp" | "hh" | "hpp" | "cc" | "rs" | "js"
        | "ts" | "glsl" | "osl" | "lua" | "sh" | "json" | "xml" | "html"
        | "css" | "md" | "txt" | "blend" )
        || filename.is_empty() // unsaved text defaults to Python highlighting
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scroll_and_locate() {
        let mut st = SpaceText { cursor_line: 50, ..Default::default() };
        assert_eq!(st.visible_lines(), 20);
        st.scroll_to_cursor(false);
        assert_eq!(st.top_line, 31);
        assert!(st.region_location_from_cursor(50, 3).is_some());
        assert!(st.region_location_from_cursor(0, 0).is_none());
        st.scroll_to_cursor(true);
        assert_eq!(st.top_line, 40);
    }
    #[test]
    fn language_tables() {
        assert_eq!(text_format_comment_line_prefix("script.py"), Some("# "));
        assert_eq!(text_format_comment_line_prefix("main.rs"), Some("// "));
        assert_eq!(text_format_comment_line_prefix("notes.xyz"), None);
        assert!(text_is_syntax_highlight_supported("shader.glsl"));
    }
}
