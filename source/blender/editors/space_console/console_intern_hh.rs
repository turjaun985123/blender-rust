//! Rust port of `source/blender/editors/space_console/console_intern.hh` (write-only program; stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_console/console_intern.hh";
pub const ORIGINAL_LINES: u32 = 88;
pub const STATUS: &str = "written";

//! Internal declarations shared by console draw/ops/space files.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpaceConsoleRuntime { pub char_width_px: i32, pub line_height_px: i32 }
/// Move types, in upstream enum order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveType { LineBegin = 0, LineEnd = 1, PrevChar = 2, NextChar = 3,
    PrevWord = 4, NextWord = 5 }
/// Delete types, in upstream enum order.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeleteType { NextChar = 0, PrevChar = 1, NextWord = 2, PrevWord = 3,
    Selection = 4, NextSel = 5, PrevSel = 6 }
pub const MOVE_ITEMS: &[(i32, &str)] = &[(0,"LINE_BEGIN"),(1,"LINE_END"),
    (2,"PREVIOUS_CHARACTER"),(3,"NEXT_CHARACTER"),(4,"PREVIOUS_WORD"),(5,"NEXT_WORD")];
pub const DELETE_ITEMS: &[(i32, &str)] = &[(0,"NEXT_CHARACTER"),(1,"PREVIOUS_CHARACTER"),
    (2,"NEXT_WORD"),(3,"PREVIOUS_WORD")];
/// DNA_space_enums.h eConsoleLine_Type, verified.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ConsoleLineType { #[default] Output = 0, Input = 1, Info = 2, Error = 3 }
pub const LINE_TYPE_ITEMS: &[(i32, &str)] = &[(0,"OUTPUT"),(1,"INPUT"),(2,"INFO"),(3,"ERROR")];
pub const OPERATOR_DECLS: &[&str] = &["CONSOLE_OT_move","CONSOLE_OT_delete","CONSOLE_OT_insert",
 "CONSOLE_OT_indent","CONSOLE_OT_indent_or_autocomplete","CONSOLE_OT_unindent",
 "CONSOLE_OT_history_append","CONSOLE_OT_scrollback_append","CONSOLE_OT_clear",
 "CONSOLE_OT_clear_line","CONSOLE_OT_history_cycle","CONSOLE_OT_copy","CONSOLE_OT_paste",
 "CONSOLE_OT_select_set","CONSOLE_OT_select_all","CONSOLE_OT_select_word"];
pub const DRAW_DECLS: &[&str] = &["console_textview_main","console_textview_height",
 "console_char_pick","console_cursor_region_xy_get","console_scrollback_prompt_begin",
 "console_scrollback_prompt_end"];
pub const OPS_DECLS: &[&str] = &["console_history_free","console_scrollback_free",
 "console_history_add_str","console_scrollback_add_str","console_history_verify",
 "console_textview_update_rect"];
#[cfg(test)]
mod tests { use super::*;
    #[test] fn enum_values() {
        assert_eq!(MoveType::NextWord as i32, 5);
        assert_eq!(DeleteType::PrevSel as i32, 6);
        assert_eq!(ConsoleLineType::Error as i32, 3);
        assert_eq!(OPERATOR_DECLS.len(), 16);
    }
}
