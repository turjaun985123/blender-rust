//! Internal declarations shared inside the text editor space: layout
//! metrics, move/delete type codes, operator registration names and
//! the runtime state of a text space.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_intern.hh";
pub const ORIGINAL_LINES: u32 = 236;
pub const STATUS: &str = "written";

// Layout metrics, in character widths / line heights.
pub const TXT_NUMCOL_PAD: f32 = 1.0;
pub const TXT_BODY_LPAD: f32 = 1.0;
pub const TXT_LINE_VPAD: f32 = 0.3;
pub const SUGG_LIST_SIZE: usize = 7;
pub const SUGG_LIST_WIDTH: usize = 20;
pub const TOOL_SUGG_LIST: u8 = 0x01;

/// Width of the line-numbers column in pixels.
pub fn txt_numcol_width(char_width_px: i32, line_number_display_digits: i32) -> f32 {
    char_width_px as f32 * (line_number_display_digits as f32 + 2.0 * TXT_NUMCOL_PAD)
}
/// Left edge of the body text in pixels.
pub fn txt_body_left(show_line_numbers: bool, char_width_px: i32, digits: i32) -> f32 {
    let numcol = if show_line_numbers { txt_numcol_width(char_width_px, digits) } else { 0.0 };
    numcol + TXT_BODY_LPAD * char_width_px as f32
}
/// Scroll-bar width / inset, from the widget unit.
pub fn txt_scroll_width(widget_unit: i32) -> i32 { widget_unit }
pub fn txt_scroll_space(widget_unit: i32) -> i32 { (0.1 * widget_unit as f32) as i32 }
/// Extra space between lines, and total line height, in pixels.
pub fn txt_line_spacing(line_height_px: i32) -> i32 {
    (TXT_LINE_VPAD * line_height_px as f32) as i32
}
pub fn txt_line_height(line_height_px: i32) -> i32 {
    ((1.0 + TXT_LINE_VPAD) * line_height_px as f32) as i32
}

/// Cursor movement kinds for the move / move-select operators.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum MoveType {
    LineBegin = 0,
    LineEnd = 1,
    FileTop = 2,
    FileBottom = 3,
    PrevChar = 4,
    NextChar = 5,
    PrevWord = 6,
    NextWord = 7,
    PrevLine = 8,
    NextLine = 9,
    PrevPage = 10,
    NextPage = 11,
}

/// Deletion kinds for the delete operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DeleteType {
    NextChar = 0,
    PrevChar = 1,
    NextWord = 2,
    PrevWord = 3,
}

/// Operator registration entry points declared for sibling units
/// (text_ops, text_header, text_autocomplete), in declaration order.
pub const OPERATOR_REGISTRATIONS: &[&str] = &[
    "TEXT_OT_new", "TEXT_OT_open", "TEXT_OT_reload", "TEXT_OT_unlink",
    "TEXT_OT_save", "TEXT_OT_save_as", "TEXT_OT_make_internal",
    "TEXT_OT_run_script", "TEXT_OT_paste", "TEXT_OT_copy", "TEXT_OT_cut",
    "TEXT_OT_duplicate_line", "TEXT_OT_convert_whitespace",
    "TEXT_OT_comment_toggle", "TEXT_OT_unindent", "TEXT_OT_indent",
    "TEXT_OT_indent_or_autocomplete", "TEXT_OT_line_break",
    "TEXT_OT_insert", "TEXT_OT_select_line", "TEXT_OT_select_all",
    "TEXT_OT_select_word", "TEXT_OT_move_lines", "TEXT_OT_jump",
    "TEXT_OT_move", "TEXT_OT_move_select", "TEXT_OT_delete",
    "TEXT_OT_overwrite_toggle", "TEXT_OT_scroll", "TEXT_OT_scroll_bar",
    "TEXT_OT_selection_set", "TEXT_OT_cursor_set", "TEXT_OT_line_number",
    "TEXT_OT_find", "TEXT_OT_find_set_selected", "TEXT_OT_replace",
    "TEXT_OT_replace_set_selected", "TEXT_OT_jump_to_file_at_point",
    "TEXT_OT_start_find", "TEXT_OT_to_3d_object", "TEXT_OT_resolve_conflict",
    "TEXT_OT_update_shader", "TEXT_OT_autocomplete",
];

/// Other internal entry points (drawing, wrapping, suggestion list).
pub const INTERNAL_EXPORTS: &[&str] = &[
    "draw_text_main", "space_text_cursor_region_xy_get",
    "text_update_line_edited", "text_update_edited",
    "space_text_update_character_width", "space_text_scroll_to_cursor_with_area",
    "space_text_update_cursor_moved", "space_text_wrap_width",
    "space_text_wrap_offset", "space_text_wrap_offset_in_line",
    "space_text_get_char_pos", "space_text_drawcache_tag_update",
    "space_text_free_caches", "space_text_do_suggest_select",
    "text_pop_suggest_list", "space_text_get_visible_lines",
    "space_text_get_span_wrap", "space_text_get_total_lines",
    "text_space_edit_poll",
];

/// Context members exposed to Python (`text_context_dir`).
pub const TEXT_CONTEXT_DIR: &[&str] = &["edit_text"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub ymin: i32,
    pub xmax: i32,
    pub ymax: i32,
}

/// Runtime-only state of a text space.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpaceTextRuntime {
    /// Actual line height, scaled by DPI.
    pub line_height_px: i32,
    /// Runtime computed character width.
    pub char_width_px: i32,
    /// Font descender; negative, below the baseline.
    pub descender_px: i32,
    /// Scroll-bar handle rectangle.
    pub scroll_region_handle: RectI,
    /// Selected-text region shown in the scrolling area.
    pub scroll_region_select: RectI,
    /// Digits shown in the line-numbers column.
    pub line_number_display_digits: i32,
    /// Lines this window can display.
    pub viewlines: i32,
    /// Scroll-bar pixels per line.
    pub scroll_px_per_line: f32,
    /// Sub-line smooth-scroll offsets, within one char / line.
    pub scroll_ofs_px: [i32; 2],
    /// Whether a draw cache is allocated (opaque in the original).
    pub has_drawcache: bool,
}

impl SpaceTextRuntime {
    pub fn numcol_width(&self) -> f32 {
        txt_numcol_width(self.char_width_px, self.line_number_display_digits)
    }
    pub fn body_left(&self, show_line_numbers: bool) -> f32 {
        txt_body_left(show_line_numbers, self.char_width_px, self.line_number_display_digits)
    }
    pub fn line_height(&self) -> i32 { txt_line_height(self.line_height_px) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metrics() {
        assert_eq!(txt_numcol_width(10, 3), 50.0);
        assert_eq!(txt_body_left(true, 10, 3), 60.0);
        assert_eq!(txt_body_left(false, 10, 3), 10.0);
        assert_eq!(txt_line_height(20), 26);
        assert_eq!(txt_line_spacing(20), 6);
        assert_eq!(txt_scroll_space(20), 2);
    }
    #[test]
    fn codes_and_registrations() {
        assert_eq!(MoveType::NextPage as i32, 11);
        assert_eq!(DeleteType::PrevWord as i32, 3);
        assert_eq!(OPERATOR_REGISTRATIONS.len(), 43);
        assert!(OPERATOR_REGISTRATIONS.contains(&"TEXT_OT_start_find"));
    }
}
