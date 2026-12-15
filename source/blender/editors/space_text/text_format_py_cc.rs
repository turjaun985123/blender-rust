//! Python syntax highlighting for the text editor: keyword tables, numeral scanning and per-line formatting with multi-line string continuation.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_text/text_format_py.cc";
pub const ORIGINAL_LINES: u32 = 583;
pub const STATUS: &str = "written";

// Format type codes (one byte per flattened column).
pub const FMT_TYPE_WHITESPACE: u8 = b'_';
pub const FMT_TYPE_COMMENT: u8 = b'#';
pub const FMT_TYPE_SYMBOL: u8 = b'!';
pub const FMT_TYPE_NUMERAL: u8 = b'n';
pub const FMT_TYPE_STRING: u8 = b'l';
pub const FMT_TYPE_DIRECTIVE: u8 = b'd';
pub const FMT_TYPE_SPECIAL: u8 = b'v';
pub const FMT_TYPE_RESERVED: u8 = b'r';
pub const FMT_TYPE_KEYWORD: u8 = b'b';
pub const FMT_TYPE_DEFAULT: u8 = b'q';
// Continuation flags carried to the next line.
pub const FMT_CONT_NOP: u8 = 0;
pub const FMT_CONT_QUOTESINGLE: u8 = 1 << 0;
pub const FMT_CONT_QUOTEDOUBLE: u8 = 1 << 1;
pub const FMT_CONT_TRIPLE: u8 = 1 << 2;
pub const FMT_CONT_COMMENT_C: u8 = 1 << 3;
pub const FMT_CONT_ALL: u8 =
    FMT_CONT_QUOTESINGLE | FMT_CONT_QUOTEDOUBLE | FMT_CONT_TRIPLE | FMT_CONT_COMMENT_C;

pub fn text_check_identifier(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}
pub fn text_check_digit(c: char) -> bool { c.is_ascii_digit() }
pub fn text_check_whitespace(c: char) -> bool { matches!(c, ' ' | '\t' | '\r' | '\n') }
pub fn text_check_delim(c: char) -> bool {
    matches!(c, '(' | ')' | ':' | '"' | '\'' | ' ' | '~' | '!' | '%' | '^' | '&' | '*'
        | '-' | '+' | '=' | '[' | ']' | '{' | '}' | ';' | '/' | '<' | '>' | '|' | '.'
        | '#' | '\t' | ',' | '@')
}

/// Length of the sorted-table literal that prefixes `text`, if any.
/// Mirrors the upper-bound lookup: only the greatest literal not
/// exceeding `text` can be a prefix of it.
pub fn text_format_string_literal_find(table: &[&str], text: &str) -> usize {
    let idx = table.partition_point(|lit| *lit <= text);
    if idx == 0 { return 0; }
    let lit = table[idx - 1];
    if text.starts_with(lit) { lit.len() } else { 0 }
}

pub fn literals_are_sorted(table: &[&str]) -> bool {
    table.windows(2).all(|w| w[0] <= w[1])
}

/// A table hit counts only when the following character cannot extend
/// the identifier (so `definite` does not match `def`).
pub fn find_literal(table: &[&str], text: &str) -> Option<usize> {
    let n = text_format_string_literal_find(table, text);
    if n == 0 { return None; }
    match text[n..].chars().next() {
        Some(c) if text_check_identifier(c) => None,
        _ => Some(n),
    }
}

/// Expand tabs to the next tab stop; other characters occupy one column.
pub fn flatten_string(line: &str, tabnumber: usize) -> Vec<char> {
    let tab = if tabnumber == 0 { 4 } else { tabnumber };
    let mut out = Vec::new();
    for c in line.chars() {
        if c == '\t' {
            let n = tab - (out.len() % tab);
            out.extend(std::iter::repeat_n(' ', n));
        } else {
            out.push(c);
        }
    }
    out
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextLine {
    pub line: String,
    /// Format bytes plus the continuation flag that follows them.
    pub format: Option<(Vec<u8>, u8)>,
}
impl TextLine {
    pub fn new(line: &str) -> Self { Self { line: line.to_string(), format: None } }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextFormatType {
    pub extensions: &'static [&'static str],
    pub comment_line: &'static str,
}
pub const BUILTIN_KEYWORDS: &[&str] = &[
    "and", "as", "assert", "async", "await", "break",
    "case", "continue", "del", "elif", "else", "except",
    "finally", "for", "from", "global", "if", "import",
    "in", "is", "lambda", "match", "nonlocal", "not",
    "or", "pass", "raise", "return", "try", "while",
    "with", "yield",
];
pub const SPECIAL_VARS: &[&str] = &[
    "class", "def",
];
pub const BOOL_LITERALS: &[&str] = &[
    "False", "None", "True",
];

pub fn txtfmt_py_find_builtinfunc(s: &str) -> Option<usize> { find_literal(BUILTIN_KEYWORDS, s) }
pub fn txtfmt_py_find_specialvar(s: &str) -> Option<usize> { find_literal(SPECIAL_VARS, s) }
pub fn txtfmt_py_find_bool(s: &str) -> Option<usize> { find_literal(BOOL_LITERALS, s) }

/// `@name` decorator; a following space means matrix multiplication, but
/// that is already excluded because space is not an identifier char.
pub fn txtfmt_py_find_decorator(s: &str) -> Option<usize> {
    let mut chars = s.char_indices();
    if chars.next().map(|(_, c)| c) != Some('@') { return None; }
    let (_, second) = chars.next()?;
    if !text_check_identifier(second) || text_check_whitespace(second) { return None; }
    let mut end = s.len();
    for (i, c) in s.char_indices().skip(1) {
        if !text_check_identifier(c) { end = i; break; }
    }
    Some(end)
}

fn count_while(s: &str, pred: fn(char) -> bool) -> usize {
    s.chars().take_while(|&c| pred(c)).map(char::len_utf8).sum()
}
pub fn numeral_char_is_binary(c: char) -> bool { matches!(c, '0' | '1' | '_') }
pub fn numeral_char_is_octal(c: char) -> bool { matches!(c, '0'..='7' | '_') }
pub fn numeral_char_is_decimal(c: char) -> bool { matches!(c, '0'..='9' | '_') }
pub fn numeral_char_is_hexadecimal(c: char) -> bool { c.is_ascii_hexdigit() || c == '_' }
pub fn numeral_char_is_zero(c: char) -> bool { matches!(c, '0' | '_') }
pub fn numeral_count_binary(s: &str) -> usize { count_while(s, numeral_char_is_binary) }
pub fn numeral_count_octal(s: &str) -> usize { count_while(s, numeral_char_is_octal) }
pub fn numeral_count_decimal(s: &str) -> usize { count_while(s, numeral_char_is_decimal) }
pub fn numeral_count_hexadecimal(s: &str) -> usize { count_while(s, numeral_char_is_hexadecimal) }
pub fn numeral_count_zeros(s: &str) -> usize { count_while(s, numeral_char_is_zero) }

/// Length of a numeral body starting at `s` (no sign), 0 when none.
pub fn txtfmt_py_find_numeral_inner(s: &str) -> usize {
    let mut it = s.chars();
    let first = match it.next() { Some(c) => c, None => return 0 };
    let second = it.next().unwrap_or('\0');
    if first == '.' {
        if text_check_digit(second) { return 1 + numeral_count_decimal(&s[1..]); }
    } else if first == '0' {
        match second {
            'x' | 'X' => return 2 + numeral_count_hexadecimal(&s[2..]),
            'o' | 'O' => return 2 + numeral_count_octal(&s[2..]),
            'b' | 'B' => return 2 + numeral_count_binary(&s[2..]),
            '0' | '_' => return 2 + numeral_count_zeros(&s[2..]),
            _ => {}
        }
    } else if ('1'..='9').contains(&first) {
        return 1 + numeral_count_decimal(&s[1..]);
    }
    if first == '0' { 1 } else { 0 }
}

/// Numeral continuation / start depending on the previous format code:
/// exponents, fractional parts and the imaginary suffix extend a numeral.
pub fn txtfmt_py_literal_numeral(s: &str, prev_fmt: u8) -> usize {
    let mut it = s.chars();
    let first = match it.next() { Some(c) => c, None => return 0 };
    let second = it.next().unwrap_or('\0');
    if prev_fmt == FMT_TYPE_NUMERAL {
        if matches!(first, 'e' | 'E') && (text_check_digit(second) || second == '-') {
            // Note: `e-` consumes the sign via the inner scan returning 0
            // for `-`, matching the original arithmetic.
            return 1 + txtfmt_py_find_numeral_inner(&s[1..]);
        }
        if first == '.' { return txtfmt_py_find_numeral_inner(s); }
        if matches!(first, 'j' | 'J') && !text_check_digit(second) { return 1; }
    } else if prev_fmt != FMT_TYPE_DEFAULT
        && (text_check_digit(first) || (first == '.' && text_check_digit(second)))
    {
        return txtfmt_py_find_numeral_inner(s);
    }
    0
}

pub fn txtfmt_py_format_identifier(s: &str) -> u8 {
    if txtfmt_py_find_specialvar(s).is_some() { FMT_TYPE_SPECIAL }
    else if txtfmt_py_find_builtinfunc(s).is_some() { FMT_TYPE_KEYWORD }
    else if txtfmt_py_find_decorator(s).is_some() { FMT_TYPE_RESERVED }
    else { FMT_TYPE_DEFAULT }
}

fn rest(chars: &[char], i: usize) -> String { chars[i..].iter().collect() }

/// Format one line. `prev_cont` is the previous line's continuation flag.
/// Returns format bytes (one per flattened column) and the outgoing flag.
pub fn txtfmt_py_format_line(line: &str, prev_cont: u8, tabnumber: usize) -> (Vec<u8>, u8) {
    let chars = flatten_string(line, tabnumber);
    let mut fmt = vec![0u8; chars.len()];
    let mut cont = prev_cont & FMT_CONT_ALL;
    let mut prev: u8 = b' ';
    if cont & (FMT_CONT_QUOTEDOUBLE | FMT_CONT_QUOTESINGLE | FMT_CONT_TRIPLE) != 0 {
        prev = FMT_TYPE_STRING;
    }
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            fmt[i] = prev;
            if i + 1 < chars.len() { fmt[i + 1] = prev; i += 2; } else { i += 1; }
            continue;
        }
        if cont != 0 {
            if cont & FMT_CONT_TRIPLE != 0 {
                let find = if cont & FMT_CONT_QUOTEDOUBLE != 0 { '"' } else { '\'' };
                if c == find && chars.get(i + 1) == Some(&find) && chars.get(i + 2) == Some(&find) {
                    fmt[i] = FMT_TYPE_STRING;
                    fmt[i + 1] = FMT_TYPE_STRING;
                    i += 2;
                    cont = FMT_CONT_NOP;
                }
            } else {
                let find = if cont & FMT_CONT_QUOTEDOUBLE != 0 { '"' } else { '\'' };
                if c == find { cont = FMT_CONT_NOP; }
            }
            fmt[i] = FMT_TYPE_STRING;
        } else if c == '#' {
            for f in fmt.iter_mut().skip(i) { *f = FMT_TYPE_COMMENT; }
            break;
        } else if c == '"' || c == '\'' || is_string_prefix(&chars, i) {
            // Optional one/two letter prefix, then the quote itself.
            let mut q = i;
            while chars[q] != '"' && chars[q] != '\'' {
                fmt[q] = FMT_TYPE_STRING;
                q += 1;
            }
            let find = chars[q];
            cont = if find == '"' { FMT_CONT_QUOTEDOUBLE } else { FMT_CONT_QUOTESINGLE };
            if chars.get(q + 1) == Some(&find) && chars.get(q + 2) == Some(&find) {
                fmt[q] = FMT_TYPE_STRING;
                fmt[q + 1] = FMT_TYPE_STRING;
                q += 2;
                cont |= FMT_CONT_TRIPLE;
            }
            fmt[q] = FMT_TYPE_STRING;
            i = q;
        } else if c == ' ' {
            fmt[i] = FMT_TYPE_WHITESPACE;
        } else if txtfmt_py_literal_numeral(&rest(&chars, i), prev) > 0 {
            let n = txtfmt_py_literal_numeral(&rest(&chars, i), prev);
            for f in fmt.iter_mut().skip(i).take(n) { *f = FMT_TYPE_NUMERAL; }
            i += n - 1;
        } else if prev != FMT_TYPE_DEFAULT && txtfmt_py_find_bool(&rest(&chars, i)).is_some() {
            let n = txtfmt_py_find_bool(&rest(&chars, i)).unwrap();
            for f in fmt.iter_mut().skip(i).take(n) { *f = FMT_TYPE_NUMERAL; }
            i += n - 1;
        } else if c != '@' && text_check_delim(c) {
            fmt[i] = FMT_TYPE_SYMBOL;
        } else if prev == FMT_TYPE_DEFAULT {
            fmt[i] = FMT_TYPE_DEFAULT;
        } else {
            let s = rest(&chars, i);
            let (kind, n) = if let Some(n) = txtfmt_py_find_specialvar(&s) {
                (FMT_TYPE_SPECIAL, n)
            } else if let Some(n) = txtfmt_py_find_builtinfunc(&s) {
                (FMT_TYPE_KEYWORD, n)
            } else if let Some(n) = txtfmt_py_find_decorator(&s) {
                (FMT_TYPE_DIRECTIVE, n)
            } else {
                (FMT_TYPE_DEFAULT, 1)
            };
            // Keyword lengths are byte lengths of ASCII; decorator may
            // contain multi-byte chars, counted in columns here.
            let cols = s[..n].chars().count().max(1);
            for f in fmt.iter_mut().skip(i).take(cols) { *f = kind; }
            i += cols - 1;
        }
        prev = fmt[i];
        i += 1;
    }
    (fmt, cont)
}

fn is_string_prefix(chars: &[char], i: usize) -> bool {
    let c = chars[i];
    let next = chars.get(i + 1).copied().unwrap_or('\0');
    if matches!(c, 'f' | 'F' | 'r' | 'R' | 'u' | 'U') && matches!(next, '"' | '\'') {
        return true;
    }
    let pair = (matches!(c, 'f' | 'F') && matches!(next, 'r' | 'R'))
        || (matches!(c, 'r' | 'R') && matches!(next, 'f' | 'F'));
    pair && matches!(chars.get(i + 2), Some('"') | Some('\''))
}

/// Format `lines[index]`, propagating to following lines while the
/// continuation flag keeps changing (when `do_next`).
pub fn format_lines(lines: &mut [TextLine], index: usize, do_next: bool, tabnumber: usize) {
    if index >= lines.len() { return; }
    let prev_cont = if index == 0 { 0 } else {
        lines[index - 1].format.as_ref().map(|f| f.1).unwrap_or(0)
    };
    let cont_orig = lines[index].format.as_ref().map(|f| f.1).unwrap_or(0xFF);
    let (fmt, cont) = txtfmt_py_format_line(&lines[index].line.clone(), prev_cont, tabnumber);
    lines[index].format = Some((fmt, cont));
    if cont != cont_orig && do_next {
        format_lines(lines, index + 1, do_next, tabnumber);
    }
}

pub fn ed_text_format_register_py() -> TextFormatType {
    debug_assert!(literals_are_sorted(BUILTIN_KEYWORDS));
    debug_assert!(literals_are_sorted(SPECIAL_VARS));
    debug_assert!(literals_are_sorted(BOOL_LITERALS));
    TextFormatType { extensions: &["py"], comment_line: "#" }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identifiers() {
        assert_eq!(txtfmt_py_format_identifier("def f"), FMT_TYPE_SPECIAL);
        assert_eq!(txtfmt_py_format_identifier("return x"), FMT_TYPE_KEYWORD);
        assert_eq!(txtfmt_py_format_identifier("@wrap"), FMT_TYPE_RESERVED);
        assert_eq!(txtfmt_py_format_identifier("definite"), FMT_TYPE_DEFAULT);
        assert_eq!(txtfmt_py_find_bool("Truex"), None);
        assert_eq!(txtfmt_py_find_bool("True "), Some(4));
    }
    #[test]
    fn numerals() {
        assert_eq!(txtfmt_py_find_numeral_inner("0x1F_z"), 6);
        assert_eq!(txtfmt_py_find_numeral_inner("0b101"), 5);
        assert_eq!(txtfmt_py_find_numeral_inner("007"), 3);
        assert_eq!(txtfmt_py_find_numeral_inner(".5"), 2);
        assert_eq!(txtfmt_py_literal_numeral("e10", FMT_TYPE_NUMERAL), 3);
        assert_eq!(txtfmt_py_literal_numeral("j", FMT_TYPE_NUMERAL), 1);
        assert_eq!(txtfmt_py_literal_numeral("42", FMT_TYPE_DEFAULT), 0);
    }
    #[test]
    fn line_formatting() {
        let (fmt, cont) = txtfmt_py_format_line("x = True # hi", 0, 4);
        assert_eq!(cont, 0);
        assert_eq!(&fmt[4..8], b"nnnn");
        assert_eq!(fmt[9], FMT_TYPE_COMMENT);
        let (fmt, cont) = txtfmt_py_format_line("s = '''ab", 0, 4);
        assert_eq!(cont, FMT_CONT_QUOTESINGLE | FMT_CONT_TRIPLE);
        assert!(fmt[4..].iter().all(|&f| f == FMT_TYPE_STRING));
        let (_, cont) = txtfmt_py_format_line("cd''' + 1", cont, 4);
        assert_eq!(cont, 0);
        let (fmt, _) = txtfmt_py_format_line("return f\"{x}\"", 0, 4);
        assert_eq!(&fmt[..6], b"bbbbbb");
        assert_eq!(fmt[7], FMT_TYPE_STRING);
    }
    #[test]
    fn propagation() {
        let mut lines = vec![TextLine::new("a = '''"), TextLine::new("b"), TextLine::new("c'''")];
        format_lines(&mut lines, 0, true, 4);
        assert_eq!(lines[2].format.as_ref().unwrap().1, 0);
        assert_eq!(ed_text_format_register_py().extensions, &["py"]);
    }
}
