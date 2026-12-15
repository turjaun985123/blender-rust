//! Rust port of upstream Blender file `source/blender/blenlib/intern/string_cursor_utf8.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/string_cursor_utf8.cc";
pub const ORIGINAL_LINES: u32 = 430;
pub const STATUS: &str = "written";

//! Cursor movement over UTF-8/UTF-32 text: single steps skip
//! zero-width characters; jumps stop at delimiter-category changes
//! (`cursor_delim_type_unicode`); bounds expand to the surrounding
//! word, hugging the lower-priority category at boundaries.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StrCursorJumpType {
    None = 0,
    Delim = 1,
    All = 2,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StrCursorJumpDirection {
    Prev = 0,
    Next = 1,
}
use StrCursorJumpDirection::{Next, Prev};
use StrCursorJumpType::{All, Delim, None as JumpNone};

/// Delimiter categories, ordered by bounds-expansion priority
/// (`eStrCursorDelimType`); whitespace hugs least.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
enum DelimType {
    None = 0,
    Alphanumeric = 1,
    Punct = 2,
    Brace = 3,
    Operator = 4,
    Quote = 5,
    Other = 6,
    Whitespace = 7,
}

fn cursor_delim_type_unicode(uch: u32) -> DelimType {
    use DelimType::*;
    match uch {
        0x2C | 0x2E | 0x2026 | 0x3002 | 0xFF0C | 0xFF61 => Punct,
        0x7B | 0x7D | 0x5B | 0x5D | 0x28 | 0x29 | 0x3010 | 0x3011 | 0xFF08 | 0xFF09 => Brace,
        0x2B | 0x2D | 0x3D | 0x7E | 0x25 | 0x2F | 0x3C | 0x3E | 0x5E | 0x2A | 0x26 | 0x7C
        | 0x2014 | 0x300A | 0x300B | 0xFF0F | 0xFF5E => Operator,
        0x27 | 0x22 | 0x60 | 0xB4 | 0x2018 | 0x2019 | 0x201C | 0x201D => Quote,
        0x20 | 0x09 | 0x0A => Whitespace,
        0x5C | 0x40 | 0x23 | 0x24 | 0x3A | 0x3B | 0x3F | 0x21 | 0xA3 | 0x80 | 0x3001
        | 0xFF01 | 0xFF64 | 0xFF65 | 0xFF1A | 0xFF1B | 0xFF1F => Other,
        _ => Alphanumeric,
    }
}

fn is_zero_width(cp: u32) -> bool {
    // Combining marks / joiners: wcwidth == 0 subset.
    matches!(cp, 0x0300..=0x036F | 0x0483..=0x0489 | 0x0591..=0x05BD
        | 0x0610..=0x061A | 0x064B..=0x065F | 0x0670 | 0x1AB0..=0x1AFF
        | 0x1DC0..=0x1DFF | 0x200B..=0x200F | 0x20D0..=0x20FF
        | 0xFE00..=0xFE0F | 0xFE20..=0xFE2F | 0xFEFF)
}

/// Code points with byte offsets, for the UTF-8 entry points.
fn code_points(s: &str) -> Vec<(usize, u32)> {
    s.char_indices().map(|(i, c)| (i, c as u32)).collect()
}

/// `BLI_str_cursor_step_next_utf8` (pos = byte offset).
pub fn bli_str_cursor_step_next_utf8(s: &str, pos: &mut usize) -> bool {
    if *pos >= s.len() {
        return false;
    }
    let cps = code_points(s);
    let idx = cps.iter().position(|&(i, _)| i >= *pos).unwrap_or(cps.len());
    for &(i, cp) in cps.iter().skip(idx + 1) {
        if cp != 0 && !is_zero_width(cp) {
            *pos = i;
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
    let cps = code_points(s);
    let before: Vec<&(usize, u32)> = cps.iter().filter(|&&(i, _)| i < *pos).collect();
    for &&(i, cp) in before.iter().rev() {
        if !is_zero_width(cp) || i == 0 {
            *pos = i;
            return true;
        }
    }
    *pos = 0;
    true
}
/// `BLI_str_cursor_step_next_utf32` (pos = code-point index).
pub fn bli_str_cursor_step_next_utf32(s: &[u32], pos: &mut usize) -> bool {
    if *pos >= s.len() {
        return false;
    }
    *pos += 1;
    while *pos < s.len() && s[*pos] != 0 && is_zero_width(s[*pos]) {
        *pos += 1;
    }
    true
}
/// `BLI_str_cursor_step_prev_utf32`.
pub fn bli_str_cursor_step_prev_utf32(s: &[u32], pos: &mut usize) -> bool {
    if *pos == 0 {
        return false;
    }
    *pos -= 1;
    while *pos > 0 && is_zero_width(s[*pos]) {
        *pos -= 1;
    }
    true
}

/// Generic jump over a code-point sequence with position mapping.
fn step_generic(
    cps: &[u32],
    pos: &mut usize,
    direction: StrCursorJumpDirection,
    jump: StrCursorJumpType,
    use_init_step: bool,
) {
    let len = cps.len();
    let pos_orig = *pos;
    match direction {
        Next => {
            if use_init_step {
                bli_str_cursor_step_next_utf32(cps, pos);
            } else {
                debug_assert_eq!(jump, Delim);
            }
            if jump != JumpNone {
                let delim = if *pos < len {
                    cursor_delim_type_unicode(cps[*pos])
                } else {
                    DelimType::None
                };
                while *pos < len {
                    if bli_str_cursor_step_next_utf32(cps, pos) {
                        if *pos == len {
                            break;
                        }
                        if jump != All && delim != cursor_delim_type_unicode(cps[*pos]) {
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
        }
        Prev => {
            if use_init_step {
                bli_str_cursor_step_prev_utf32(cps, pos);
            } else {
                debug_assert_eq!(jump, Delim);
            }
            if jump != JumpNone {
                let delim = if *pos > 0 {
                    cursor_delim_type_unicode(cps[*pos - 1])
                } else {
                    DelimType::None
                };
                while *pos > 0 {
                    let pos_prev = *pos;
                    if bli_str_cursor_step_prev_utf32(cps, pos) {
                        if jump != All && delim != cursor_delim_type_unicode(cps[*pos]) {
                            if pos_orig - *pos >= 1 {
                                *pos = pos_prev;
                            }
                            break;
                        }
                    } else {
                        break;
                    }
                }
            }
        }
    }
}

/// `BLI_str_cursor_step_utf32`.
pub fn bli_str_cursor_step_utf32(
    s: &[u32],
    pos: &mut usize,
    direction: StrCursorJumpDirection,
    jump: StrCursorJumpType,
    use_init_step: bool,
) {
    step_generic(s, pos, direction, jump, use_init_step);
}

/// `BLI_str_cursor_step_utf8` (pos = byte offset). Note upstream
/// reads the delimiter at byte `pos - 1` when jumping prev, which
/// for multi-byte chars lands inside the char; the code-point
/// version here uses the char before the cursor.
pub fn bli_str_cursor_step_utf8(
    s: &str,
    pos: &mut usize,
    direction: StrCursorJumpDirection,
    jump: StrCursorJumpType,
    use_init_step: bool,
) {
    let cps_with_offsets = code_points(s);
    let cps: Vec<u32> = cps_with_offsets.iter().map(|&(_, cp)| cp).collect();
    let mut index = cps_with_offsets
        .iter()
        .position(|&(i, _)| i >= *pos)
        .unwrap_or(cps.len());
    step_generic(&cps, &mut index, direction, jump, use_init_step);
    *pos = if index < cps.len() {
        cps_with_offsets[index].0
    } else {
        s.len()
    };
}

/// Bounds expansion shared by UTF-8/UTF-32 forms.
fn bounds_generic(cps: &[u32], pos: usize) -> (usize, usize) {
    let prev = if pos > 0 {
        cursor_delim_type_unicode(cps[pos - 1])
    } else {
        DelimType::None
    };
    let next = if pos < cps.len() {
        cursor_delim_type_unicode(cps[pos])
    } else {
        DelimType::None
    };
    let (mut start, mut end) = (pos, pos);
    if prev != DelimType::None && (prev <= next || next == DelimType::None) {
        step_generic(cps, &mut start, Prev, Delim, false);
    }
    if next != DelimType::None && (next <= prev || prev == DelimType::None) {
        step_generic(cps, &mut end, Next, Delim, false);
    }
    (start, end)
}

/// `BLI_str_cursor_step_bounds_utf32`: (start, end) indices.
pub fn bli_str_cursor_step_bounds_utf32(s: &[u32], pos: usize) -> (usize, usize) {
    bounds_generic(s, pos)
}
/// `BLI_str_cursor_step_bounds_utf8`: (start, end) byte offsets.
pub fn bli_str_cursor_step_bounds_utf8(s: &str, pos: usize) -> (usize, usize) {
    let with_offsets = code_points(s);
    let cps: Vec<u32> = with_offsets.iter().map(|&(_, cp)| cp).collect();
    let index = with_offsets
        .iter()
        .position(|&(i, _)| i >= pos)
        .unwrap_or(cps.len());
    let (start, end) = bounds_generic(&cps, index);
    let to_byte = |i: usize| {
        if i < with_offsets.len() {
            with_offsets[i].0
        } else {
            s.len()
        }
    };
    (to_byte(start), to_byte(end))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn word_jumps_and_bounds() {
        let s = "foo bar_baz";
        let mut pos = 0;
        bli_str_cursor_step_utf8(s, &mut pos, Next, Delim, true);
        assert_eq!(pos, 3); // end of "foo"
        bli_str_cursor_step_utf8(s, &mut pos, Next, Delim, true);
        assert_eq!(pos, 11); // '_' is alphanumeric category upstream
        bli_str_cursor_step_utf8(s, &mut pos, Prev, Delim, true);
        assert_eq!(pos, 4);
        assert_eq!(bli_str_cursor_step_bounds_utf8(s, 5), (4, 11));
        assert_eq!(bli_str_cursor_step_bounds_utf8(s, 3), (0, 3));
        let cps: Vec<u32> = s.chars().map(|c| c as u32).collect();
        assert_eq!(bli_str_cursor_step_bounds_utf32(&cps, 5), (4, 11));
    }
}
