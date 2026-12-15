//! Rust port of upstream Blender file `source/blender/blenlib/BLI_string_cursor_utf8.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_string_cursor_utf8.hh";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written";

//! Text-cursor stepping declarations. Implementations are in
//! `intern/string_cursor_utf8.cc` (ported there in full); this header
//! port carries the enums and a byte-offset cursor over `&str`
//! implementing the same single-step semantics (skip zero-width).

/// How far a cursor jump goes (`eStrCursorJumpType`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StrCursorJumpType {
    None = 0,  // STRCUR_JUMP_NONE
    Delim = 1, // STRCUR_JUMP_DELIM
    All = 2,   // STRCUR_JUMP_ALL
}
/// Jump direction (`eStrCursorJumpDirection`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StrCursorJumpDirection {
    Prev = 0, // STRCUR_DIR_PREV
    Next = 1, // STRCUR_DIR_NEXT
}

pub const STRCUR_JUMP_NONE: StrCursorJumpType = StrCursorJumpType::None;
pub const STRCUR_JUMP_DELIM: StrCursorJumpType = StrCursorJumpType::Delim;
pub const STRCUR_JUMP_ALL: StrCursorJumpType = StrCursorJumpType::All;
pub const STRCUR_DIR_PREV: StrCursorJumpDirection = StrCursorJumpDirection::Prev;
pub const STRCUR_DIR_NEXT: StrCursorJumpDirection = StrCursorJumpDirection::Next;

/// Zero-width check approximating `BLI_wcwidth_or_error(..) == 0`
/// for combining marks and joiners (full table in the `.cc` port).
pub fn is_zero_width(c: char) -> bool {
    matches!(c as u32, 0x0300..=0x036F | 0x200B..=0x200F | 0xFE00..=0xFE0F | 0xFEFF)
}

/// `BLI_str_cursor_step_next_utf8`: advance `pos` (byte offset,
/// `str_maxlen` = byte length) past one visible character.
pub fn bli_str_cursor_step_next_utf8(s: &str, pos: &mut usize) -> bool {
    if *pos >= s.len() {
        return false;
    }
    let mut it = s[*pos..].char_indices();
    it.next();
    for (i, c) in it {
        if !is_zero_width(c) {
            *pos += i;
            return true;
        }
    }
    *pos = s.len();
    true
}

/// `BLI_str_cursor_step_prev_utf8`.
pub fn bli_str_cursor_step_prev_utf8(s: &str, pos: &mut usize) -> bool {
    if *pos == 0 || *pos > s.len() {
        return false;
    }
    let prev: Vec<(usize, char)> = s[..*pos].char_indices().collect();
    for &(i, c) in prev.iter().rev() {
        if i + c.len_utf8() == *pos && is_zero_width(c) && i > 0 {
            continue;
        }
        if !is_zero_width(c) || i == 0 {
            *pos = i;
            return true;
        }
    }
    *pos = 0;
    true
}

/// UTF-32 spellings (`..._next_utf32` / `..._prev_utf32`), index-based.
pub fn bli_str_cursor_step_next_utf32(s: &[char], pos: &mut usize) -> bool {
    if *pos >= s.len() {
        return false;
    }
    *pos += 1;
    while *pos < s.len() && s[*pos] != '\0' && is_zero_width(s[*pos]) {
        *pos += 1;
    }
    true
}
pub fn bli_str_cursor_step_prev_utf32(s: &[char], pos: &mut usize) -> bool {
    if *pos == 0 {
        return false;
    }
    *pos -= 1;
    while *pos > 0 && is_zero_width(s[*pos]) {
        *pos -= 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn steps_skip_combining() {
        let s = "e\u{301}x";
        let mut pos = 0;
        assert!(bli_str_cursor_step_next_utf8(s, &mut pos));
        assert_eq!(pos, 3); // past e + combining acute
        assert!(bli_str_cursor_step_prev_utf8(s, &mut pos));
        assert_eq!(pos, 0);
        assert!(!bli_str_cursor_step_prev_utf8(s, &mut pos));
    }
}
