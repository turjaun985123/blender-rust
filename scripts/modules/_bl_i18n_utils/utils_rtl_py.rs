//! Pre-process right-to-left languages: protect formatting/escape
//! sequences with LRE/PDF controls, then FriBidi log2vis. The FriBidi
//! C library call (ctypes) is the named omission; protect_format_seq
//! is ported in full (format-token scan inlined from utils_format).
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_i18n_utils/utils_rtl.py";
pub const ORIGINAL_LINES: u32 = 245;
pub const STATUS: &str = "written-partial: FriBidi C library (fribidi_* via ctypes)";
pub const FRIBIDI_PAR_ON: u32 = 0x0000_0040;
pub const FRIBIDI_FLAG_SHAPE_MIRRORING: u32 = 0x0000_0001;
pub const FRIBIDI_FLAG_REORDER_NSM: u32 = 0x0000_0002;
pub const FRIBIDI_FLAG_REMOVE_SPECIALS: u32 = 0x0004_0000;
pub const FRIBIDI_FLAG_SHAPE_ARAB_PRES: u32 = 0x0000_0100;
pub const FRIBIDI_FLAG_SHAPE_ARAB_LIGA: u32 = 0x0000_0200;
pub const FRIBIDI_FLAGS_DEFAULT: u32 =
    FRIBIDI_FLAG_SHAPE_MIRRORING | FRIBIDI_FLAG_REORDER_NSM | FRIBIDI_FLAG_REMOVE_SPECIALS;
pub const FRIBIDI_FLAGS_ARABIC: u32 = FRIBIDI_FLAG_SHAPE_ARAB_PRES | FRIBIDI_FLAG_SHAPE_ARAB_LIGA;
pub const MENU_DETECT_REGEX: &str = r"%x\d+\|";
pub const LRE: char = '\u{202A}';
pub const PDF: char = '\u{202C}';
pub const LRO: char = '\u{202D}';
fn is_menu_msg(msg: &str) -> bool {
    // %x\d+\|
    let s: Vec<char> = msg.chars().collect();
    for i in 0..s.len().saturating_sub(2) {
        if s[i] == '%' && s[i + 1] == 'x' {
            let mut j = i + 2;
            while j < s.len() && s[j].is_ascii_digit() { j += 1; }
            if j > i + 2 && j < s.len() && s[j] == '|' { return true; }
        }
    }
    false
}
fn next_potential(s: &[char], start: usize) -> Option<usize> {
    (start..s.len()).find(|&i| s[i] == '%' || s[i] == '{' || s[i] == '}')
}
/// Length of a valid format token starting exactly at `at`, if any.
/// (Same grammar as utils_format.FormatToken with only_at_start_idx.)
fn format_token_len(s: &[char], at: usize) -> Option<usize> {
    let ln = s.len();
    if at >= ln { return None; }
    if s[at] == '{' {
        let mut tk = 1usize;
        while at + tk < ln && s[at + tk].is_ascii()
            && (s[at + tk].is_alphanumeric() || s[at + tk] == '_') { tk += 1; }
        if at + tk < ln && s[at + tk] == ':' { tk += 1; }
        while at + tk < ln && ".0123456789".contains(s[at + tk]) { tk += 1; }
        while at + tk < ln && "aAbBcdeEfFgGnopsxX?%".contains(s[at + tk]) { tk += 1; }
        if at + tk < ln && s[at + tk] == '}' { return Some(tk + 1); }
        return None;
    }
    if s[at] == '%' {
        let mut tk = 1usize;
        if at + 2 < ln && s[at + 1] == 'x' && ".0123456789".contains(s[at + 2]) {
            tk = 2;
            while at + tk < ln && ".0123456789".contains(s[at + tk]) { tk += 1; }
            if at + tk < ln && s[at + tk] == '|' { return Some(tk + 1); }
            return None;
        }
        while at + tk < ln && "-+#0".contains(s[at + tk]) { tk += 1; }
        while at + tk < ln && ".0123456789".contains(s[at + tk]) { tk += 1; }
        while at + tk < ln && "hljztL".contains(s[at + tk]) { tk += 1; }
        if at + tk < ln && "diuoxXfFeEgGaAcsp".contains(s[at + tk]) { return Some(tk + 1); }
        return None;
    }
    None
}
pub fn protect_format_seq(msg: &str) -> String {
    if msg.is_empty() { return msg.to_string(); }
    let mut msg = msg.to_string();
    if is_menu_msg(&msg) {
        let first = msg.chars().next().unwrap();
        if first != LRE && first != LRO {
            msg = format!("{LRE}{msg}");
        }
    }
    let s: Vec<char> = msg.chars().collect();
    let ln = s.len();
    let mut idx = 0usize;
    let mut ret: Vec<char> = Vec::new();
    let mut has_remaining_format = true;
    let mut has_remaining_escape = true;
    let mut last_idx_escape: i64 = -2;
    while idx < ln {
        let mut next_format: Option<usize> = None;
        let mut next_escape: Option<usize> = None;
        if has_remaining_format {
            next_format = next_potential(&s, idx);
            if next_format.is_none() { has_remaining_format = false; }
        }
        if has_remaining_escape {
            next_escape = (idx..ln).find(|&i| s[i] == '\\');
            if next_escape.is_none() { has_remaining_escape = false; }
        }
        let mut stride = 0usize;
        let mut ltr_len = 0usize;
        if !has_remaining_format && !has_remaining_escape {
            stride = ln - idx;
        } else if has_remaining_escape
            && (!has_remaining_format || next_escape < next_format) {
            let idx_esc = next_escape.unwrap();
            if idx_esc < ln - 1 && (s[idx_esc + 1] == '\\' || s[idx_esc + 1] == '\''
                || s[idx_esc + 1] == '"') {
                stride = idx_esc - idx;
                ltr_len = 2;
                last_idx_escape = idx_esc as i64;
            } else {
                stride = idx_esc - idx + 1;
            }
        } else if has_remaining_format
            && (!has_remaining_escape || next_format < next_escape) {
            let idx_fmt = next_format.unwrap();
            if idx_fmt < ln - 1
                && (s[idx_fmt] == '%' || s[idx_fmt] == '{' || s[idx_fmt] == '}')
                && s[idx_fmt + 1] == s[idx_fmt] {
                stride = idx_fmt - idx;
                ltr_len = 2;
            } else if let Some(tk_len) = format_token_len(&s, idx_fmt) {
                // Include surrounding quotes in the protected block when present.
                if idx_fmt > idx && (idx_fmt as i64) > last_idx_escape + 2
                    && idx_fmt + tk_len < ln
                    && (s[idx_fmt - 1] == '\'' || s[idx_fmt - 1] == '"')
                    && s[idx_fmt + tk_len] == s[idx_fmt - 1] {
                    stride = idx_fmt - idx - 1;
                    ltr_len = tk_len + 2;
                } else {
                    stride = idx_fmt - idx;
                    ltr_len = tk_len;
                }
            } else {
                stride = idx_fmt - idx + 1;
            }
        }
        if stride > 0 {
            ret.extend_from_slice(&s[idx..idx + stride]);
            idx += stride;
        }
        if ltr_len > 0 {
            ret.push(LRE);
            ret.extend_from_slice(&s[idx..idx + ltr_len]);
            idx += ltr_len;
            ret.push(PDF);
        }
    }
    ret.iter().collect()
}
/// Steps log2vis performs per message through FriBidi, in order.
pub const LOG2VIS_STEPS: &[&str] = &[
    "protect_format_seq",
    "fribidi_get_bidi_types",
    "fribidi_get_par_embedding_levels(FRIBIDI_PAR_ON)",
    "fribidi_get_joining_types",
    "fribidi_join_arabic",
    "fribidi_shape(FRIBIDI_FLAGS_DEFAULT|FRIBIDI_FLAGS_ARABIC)",
    "fribidi_reorder_line",
];
/// log2vis with the FriBidi transform as a callback stand-in: each
/// message is protected, then handed to `fribidi` (flags, text).
pub fn log2vis<F: FnMut(u32, &str) -> String>(msgs: &[String], mut fribidi: F) -> Vec<String> {
    let flags = FRIBIDI_FLAGS_DEFAULT | FRIBIDI_FLAGS_ARABIC;
    msgs.iter().map(|m| fribidi(flags, &protect_format_seq(m))).collect()
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn protect() {
        assert_eq!(protect_format_seq(""), "");
        assert_eq!(protect_format_seq("abc %s def"),
            format!("abc {LRE}%s{PDF} def"));
        assert_eq!(protect_format_seq("a '%.4f' b"),
            format!("a {LRE}'%.4f'{PDF} b"));
        let menu = protect_format_seq("%x12|File");
        assert!(menu.starts_with(LRE));
        assert_eq!(FRIBIDI_FLAGS_DEFAULT, 0x40003);
    } }
