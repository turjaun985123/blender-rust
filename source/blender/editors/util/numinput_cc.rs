//! Rust equivalent of upstream `source/blender/editors/util/numinput.cc`.
//! Numeric-input state machine with a small expression evaluator standing
//! in for the Python/unit-aware upstream evaluator.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/numinput.cc";
pub const ORIGINAL_LINES: u32 = 676;
pub const STATUS: &str = "written-partial: unit conversion/formatting and Python expression evaluation replaced by built-in arithmetic evaluator";

pub const NUM_STR_REP_LEN: usize = 64;
pub const NUM_MAX_ELEMENTS: usize = 3;
pub const NUM_AFFECT_ALL: i16 = 1 << 0;
pub const NUM_EDIT_FULL: i16 = 1 << 9;
pub const NUM_FAKE_EDITED: i16 = 1 << 10;
pub const NUM_NULL_ONE: i16 = 1 << 0;
pub const NUM_NO_NEGATIVE: i16 = 1 << 1;
pub const NUM_NO_ZERO: i16 = 1 << 2;
pub const NUM_NO_FRACTION: i16 = 1 << 3;
pub const NUM_INT_INPUT_VALUE: i16 = 1 << 4;
pub const NUM_EDITED: i16 = 1 << 9;
pub const NUM_INVALID: i16 = 1 << 10;
pub const NUM_NEGATE: i16 = 1 << 11;
pub const NUM_INVERSE: i16 = 1 << 12;
pub const NUM_MODAL_INCREMENT_UP: i32 = 18;
pub const NUM_MODAL_INCREMENT_DOWN: i32 = 19;

pub fn ed_numinput_double_is_int(value: f64) -> bool {
    let v = value.abs();
    if !v.is_finite() || v >= u64::MAX as f64 { return false; }
    v == (v as u64) as f64
}
#[derive(Clone, Debug)]
pub struct NumInput {
    pub idx_max: usize, pub unit_sys: i32,
    pub unit_type: [i32; NUM_MAX_ELEMENTS], pub unit_use_radians: bool,
    pub flag: i16, pub val_flag: [i16; NUM_MAX_ELEMENTS],
    pub val: [f32; NUM_MAX_ELEMENTS], pub val_no_units: [f64; NUM_MAX_ELEMENTS],
    pub val_org: [f32; NUM_MAX_ELEMENTS], pub val_inc: [f32; NUM_MAX_ELEMENTS],
    pub idx: usize, pub text: String, pub str_cur: usize,
}
impl Default for NumInput {
    fn default() -> Self {
        Self { idx_max: 0, unit_sys: 0, unit_type: [0; 3], unit_use_radians: false,
               flag: 0, val_flag: [0; 3], val: [0.0; 3], val_no_units: [0.0; 3],
               val_org: [0.0; 3], val_inc: [1.0; 3], idx: 0,
               text: String::new(), str_cur: 0 }
    }
}
pub fn init_num_input(n: &mut NumInput) { *n = NumInput::default(); }
pub fn has_num_input(n: &NumInput) -> bool {
    if n.flag & NUM_FAKE_EDITED != 0 { return true; }
    (0..=n.idx_max).any(|i| n.val_flag[i] & NUM_EDITED != 0)
}
fn effective_index(n: &NumInput, j: usize) -> usize {
    if n.flag & NUM_AFFECT_ALL != 0 && n.idx != j && n.val_flag[j] & NUM_EDITED == 0 {
        0
    } else { j }
}
pub fn apply_num_input(n: &mut NumInput, vec: &mut [f32]) -> bool {
    if !has_num_input(n) {
        for j in 0..=n.idx_max.min(vec.len().saturating_sub(1)) { n.val_org[j] = vec[j]; }
        return false;
    }
    for j in 0..=n.idx_max {
        if j >= vec.len() { break; }
        let val = if n.flag & NUM_FAKE_EDITED != 0 {
            n.val[j]
        } else {
            let i = effective_index(n, j);
            let mut v = if n.val_flag[i] & NUM_EDITED == 0
                && n.val_flag[i] & NUM_NULL_ONE != 0 { 1.0 } else { n.val[i] };
            if n.val_flag[i] & NUM_NO_NEGATIVE != 0 && v < 0.0 { v = 0.0; }
            if n.val_flag[i] & NUM_NO_FRACTION != 0 && v != v.floor() {
                v = (v + 0.5).floor();
                if n.val_flag[i] & NUM_NO_ZERO != 0 && v == 0.0 { v = 1.0; }
            } else if n.val_flag[i] & NUM_NO_ZERO != 0 && v == 0.0 {
                v = 0.0001;
            }
            v
        };
        vec[j] = val;
    }
    n.flag &= !NUM_FAKE_EDITED;
    true
}
pub fn output_num_input(n: &NumInput) -> Vec<String> {
    (0..=n.idx_max).map(|j| {
        let i = effective_index(n, j);
        if n.val_flag[i] & NUM_EDITED == 0 {
            return if i == n.idx { "|NONE|".into() } else { "NONE".into() };
        }
        if i == n.idx {
            let (head, tail) = match (n.val_flag[i] & NUM_NEGATE != 0,
                                      n.val_flag[i] & NUM_INVERSE != 0) {
                (true, true) => ("-1/(", ")"), (true, false) => ("-(", ")"),
                (false, true) => ("1/(", ")"), (false, false) => ("", ""),
            };
            let (before, after) = n.text.split_at(n.str_cur.min(n.text.len()));
            let shown = if n.val_flag[i] & NUM_INVALID != 0 {
                "Invalid".to_string()
            } else { format!("{}", n.val[i]) };
            format!("[{head}{before}|{after}{tail}] = {shown}")
        } else {
            format!("{}", n.val[i])
        }
    }).collect()
}
/// Recursive-descent arithmetic: + - * / ^ parentheses, unary minus.
pub fn user_string_to_number(text: &str) -> Option<f64> {
    let bytes: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    if bytes.is_empty() { return None; }
    let mut pos = 0usize;
    fn expr(b: &[char], p: &mut usize) -> Option<f64> {
        let mut v = term(b, p)?;
        while *p < b.len() && (b[*p] == '+' || b[*p] == '-') {
            let op = b[*p]; *p += 1;
            let r = term(b, p)?;
            v = if op == '+' { v + r } else { v - r };
        }
        Some(v)
    }
    fn term(b: &[char], p: &mut usize) -> Option<f64> {
        let mut v = factor(b, p)?;
        while *p < b.len() && (b[*p] == '*' || b[*p] == '/') {
            let op = b[*p]; *p += 1;
            let r = factor(b, p)?;
            if op == '/' && r == 0.0 { return None; }
            v = if op == '*' { v * r } else { v / r };
        }
        Some(v)
    }
    fn factor(b: &[char], p: &mut usize) -> Option<f64> {
        let mut v = atom(b, p)?;
        if *p < b.len() && b[*p] == '^' {
            *p += 1;
            v = v.powf(factor(b, p)?);
        }
        Some(v)
    }
    fn atom(b: &[char], p: &mut usize) -> Option<f64> {
        if *p >= b.len() { return None; }
        match b[*p] {
            '-' => { *p += 1; Some(-atom(b, p)?) }
            '+' => { *p += 1; atom(b, p) }
            '(' => { *p += 1; let v = expr(b, p)?;
                     if *p < b.len() && b[*p] == ')' { *p += 1; Some(v) } else { None } }
            c if c.is_ascii_digit() || c == '.' => {
                let start = *p;
                while *p < b.len() && (b[*p].is_ascii_digit() || b[*p] == '.') { *p += 1; }
                b[start..*p].iter().collect::<String>().parse().ok()
            }
            _ => None,
        }
    }
    let v = expr(&bytes, &mut pos)?;
    if pos == bytes.len() && v.is_finite() { Some(v) } else { None }
}
fn refresh_value(n: &mut NumInput) {
    let i = n.idx;
    match user_string_to_number(&n.text) {
        Some(v) => {
            n.val[i] = v as f32; n.val_no_units[i] = v;
            n.val_flag[i] |= NUM_EDITED; n.val_flag[i] &= !NUM_INVALID;
            if ed_numinput_double_is_int(v) { n.val_flag[i] |= NUM_INT_INPUT_VALUE; }
            else { n.val_flag[i] &= !NUM_INT_INPUT_VALUE; }
        }
        None => {
            n.val_flag[i] |= NUM_EDITED | NUM_INVALID;
        }
    }
}
pub fn editstr_insert_at_cursor(n: &mut NumInput, buf: &str) -> bool {
    if n.text.len() + buf.len() >= NUM_STR_REP_LEN { return false; }
    let at = n.str_cur.min(n.text.len());
    n.text.insert_str(at, buf);
    n.str_cur = at + buf.len();
    true
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumEvent {
    Char(char), Backspace, Delete, Left, Right, Home, End,
    Tab, IncrementUp, IncrementDown, Negate, Inverse, Reset,
}
/// Returns true when the event was consumed as numeric input.
pub fn handle_num_input(n: &mut NumInput, event: NumEvent) -> bool {
    match event {
        NumEvent::Char(c) if c.is_ascii_digit() || "+-*/^().".contains(c) => {
            if editstr_insert_at_cursor(n, &c.to_string()) { refresh_value(n); }
            true
        }
        NumEvent::Char(_) => false,
        NumEvent::Backspace => {
            if n.str_cur > 0 {
                n.str_cur -= 1; n.text.remove(n.str_cur); refresh_value(n);
            }
            true
        }
        NumEvent::Delete => {
            if n.str_cur < n.text.len() { n.text.remove(n.str_cur); refresh_value(n); }
            true
        }
        NumEvent::Left => { n.str_cur = n.str_cur.saturating_sub(1); true }
        NumEvent::Right => { n.str_cur = (n.str_cur + 1).min(n.text.len()); true }
        NumEvent::Home => { n.str_cur = 0; true }
        NumEvent::End => { n.str_cur = n.text.len(); true }
        NumEvent::Tab => {
            n.idx = if n.idx >= n.idx_max { 0 } else { n.idx + 1 };
            n.text = format!("{}", n.val[n.idx]);
            n.str_cur = n.text.len();
            true
        }
        NumEvent::IncrementUp | NumEvent::IncrementDown => {
            let i = n.idx;
            let step = n.val_inc[i]
                * if event == NumEvent::IncrementUp { 1.0 } else { -1.0 };
            if n.val_flag[i] & NUM_EDITED == 0 { n.val[i] = n.val_org[i]; }
            n.val[i] += step;
            n.val_flag[i] |= NUM_EDITED;
            n.text = format!("{}", n.val[i]); n.str_cur = n.text.len();
            true
        }
        NumEvent::Negate => {
            let i = n.idx; n.val[i] = -n.val[i];
            n.val_flag[i] |= NUM_EDITED | NUM_NEGATE; true
        }
        NumEvent::Inverse => {
            let i = n.idx;
            if n.val[i] != 0.0 { n.val[i] = 1.0 / n.val[i]; }
            n.val_flag[i] |= NUM_EDITED | NUM_INVERSE; true
        }
        NumEvent::Reset => {
            let i = n.idx; n.val[i] = n.val_org[i];
            n.val_flag[i] &= !(NUM_EDITED | NUM_INVALID | NUM_NEGATE | NUM_INVERSE);
            n.text.clear(); n.str_cur = 0; true
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn is_int() {
        assert!(ed_numinput_double_is_int(3.0));
        assert!(!ed_numinput_double_is_int(3.5));
        assert!(!ed_numinput_double_is_int(f64::INFINITY));
    }
    #[test] fn typing_and_apply() {
        let mut n = NumInput::default(); init_num_input(&mut n);
        for c in "1+2*3".chars() { assert!(handle_num_input(&mut n, NumEvent::Char(c))); }
        assert!(has_num_input(&n));
        let mut v = [0.0f32];
        assert!(apply_num_input(&mut n, &mut v));
        assert_eq!(v[0], 7.0);
        assert!(output_num_input(&n)[0].contains("= 7"));
    }
    #[test] fn constraints() {
        let mut n = NumInput::default();
        n.val_flag[0] = NUM_EDITED | NUM_NO_NEGATIVE | NUM_NO_FRACTION;
        n.val[0] = -2.6;
        let mut v = [0.0f32];
        apply_num_input(&mut n, &mut v);
        assert_eq!(v[0], 0.0);
        assert_eq!(user_string_to_number("(2+3)^2"), Some(25.0));
        assert_eq!(user_string_to_number("1/0"), None);
    }
}
