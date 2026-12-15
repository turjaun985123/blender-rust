//! Rust port of upstream Blender file `intern/cycles/test/util_string_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_string_test.cpp";
pub const ORIGINAL_LINES: u32 = 323;
pub const STATUS: &str = "written";

//! String helpers (util/string.cpp).
/// Minimal printf: %d/%i, %f, %.Nf, %s, %%.
pub fn string_printf(fmt: &str, args: &[PrintfArg]) -> String {
    let mut out = String::new();
    let mut chars = fmt.chars().peekable();
    let mut argi = 0;
    while let Some(c) = chars.next() {
        if c != '%' { out.push(c); continue; }
        let mut precision: Option<usize> = None;
        if chars.peek() == Some(&'.') {
            chars.next();
            let mut digits = String::new();
            while chars.peek().map_or(false, |c| c.is_ascii_digit()) {
                digits.push(chars.next().unwrap());
            }
            precision = digits.parse().ok();
        }
        match chars.next() {
            Some('%') => out.push('%'),
            Some('d') | Some('i') => {
                out += &format!("{}", args[argi].as_int()); argi += 1;
            }
            Some('f') => {
                out += &format!("{:.*}", precision.unwrap_or(6), args[argi].as_float());
                argi += 1;
            }
            Some('s') => { out += args[argi].as_str(); argi += 1; }
            Some(other) => { out.push('%'); out.push(other); }
            None => out.push('%'),
        }
    }
    out
}
#[derive(Clone, Debug)]
pub enum PrintfArg { Int(i64), Float(f64), Str(String) }
impl PrintfArg {
    fn as_int(&self) -> i64 { match self { Self::Int(v) => *v, _ => 0 } }
    fn as_float(&self) -> f64 { match self { Self::Float(v) => *v, _ => 0.0 } }
    fn as_str(&self) -> &str { match self { Self::Str(s) => s, _ => "" } }
}
pub fn string_iequals(a: &str, b: &str) -> bool { a.eq_ignore_ascii_case(b) }
pub fn string_split(tokens: &mut Vec<String>, s: &str) {
    string_split_sep(tokens, s, " \t", true);
}
pub fn string_split_sep(tokens: &mut Vec<String>, s: &str, separators: &str,
                        skip_empty_tokens: bool) {
    let mut start = 0usize;
    let mut len = 0usize;
    for (i, ch) in s.char_indices() {
        if !separators.contains(ch) {
            len += ch.len_utf8();
        } else {
            if !skip_empty_tokens || len > 0 {
                tokens.push(s[start..start + len].to_string());
            }
            start = i + ch.len_utf8();
            len = 0;
        }
    }
    if len > 0 {
        tokens.push(s[start..start + len].to_string());
    }
}
pub fn string_replace(haystack: &mut String, needle: &str, other: &str) {
    if needle.is_empty() { return; }
    *haystack = haystack.replace(needle, other);
}
pub fn string_startswith(s: &str, start: &str) -> bool { s.starts_with(start) }
pub fn string_endswith(s: &str, end: &str) -> bool { s.ends_with(end) }
/// Strips spaces only (not all whitespace), as upstream.
pub fn string_strip(s: &str) -> String {
    s.trim_matches(' ').to_string()
}
pub fn string_remove_trademark(s: &str) -> String {
    let mut result = s.to_string();
    string_replace(&mut result, " (TM)", "");
    string_replace(&mut result, " (R)", "");
    string_replace(&mut result, "(TM)", "");
    string_replace(&mut result, "(R)", "");
    string_strip(&result)
}
pub fn string_remove_gpu_from_cpu_name(s: &str) -> String {
    if !s.contains("AMD") { return s.to_string(); }
    let pos = s.find("w/").or_else(|| s.find("with"));
    match pos {
        Some(pos) => string_strip(&s[..pos]),
        None => s.to_string(),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn printf_cases() {
        assert_eq!(string_printf("foo bar", &[]), "foo bar");
        assert_eq!(string_printf("foo %d bar", &[PrintfArg::Int(314)]), "foo 314 bar");
        assert_eq!(string_printf("foo %f bar", &[PrintfArg::Float(3.1415)]),
                   "foo 3.141500 bar");
        assert_eq!(string_printf("foo %.1f bar", &[PrintfArg::Float(3.1415)]), "foo 3.1 bar");
    }
    #[test] fn iequals_cases() {
        assert!(!string_iequals("", "foo"));
        assert!(!string_iequals("foo", ""));
        assert!(string_iequals("foo", "foo"));
        assert!(string_iequals("XFoo", "XfoO"));
    }
    #[test] fn split_cases() {
        let mut t = Vec::new();
        string_split(&mut t, ""); assert_eq!(t.len(), 0);
        string_split(&mut t, "   \t\t \t"); assert_eq!(t.len(), 0);
        string_split(&mut t, "foo"); assert_eq!(t, ["foo"]);
        let mut t = Vec::new();
        string_split(&mut t, "foo a bar b");
        assert_eq!(t, ["foo", "a", "bar", "b"]);
        let mut t = Vec::new();
        string_split(&mut t, " \t foo \ta bar b\t  ");
        assert_eq!(t, ["foo", "a", "bar", "b"]);
    }
    #[test] fn replace_cases() {
        let mut s = String::new();
        string_replace(&mut s, "x", ""); assert_eq!(s, "");
        string_replace(&mut s, "x", "y"); assert_eq!(s, "");
        let mut s = "x".to_string();
        string_replace(&mut s, "x", ""); assert_eq!(s, "");
        let mut s = "a x b xxc".to_string();
        string_replace(&mut s, "x", ""); assert_eq!(s, "a  b c");
        let mut s = "a x b xxc".to_string();
        string_replace(&mut s, "x", "FOO"); assert_eq!(s, "a FOO b FOOFOOc");
    }
    #[test] fn endswith_strip_cases() {
        assert!(string_endswith("", ""));
        assert!(!string_endswith("", "foo"));
        assert!(string_endswith("foo", ""));
        assert!(string_endswith("foo bar", "bar"));
        assert!(!string_endswith("foo bar", "foo"));
        assert_eq!(string_strip(""), "");
        assert_eq!(string_strip("      "), "");
        assert_eq!(string_strip("foo bar"), "foo bar");
        assert_eq!(string_strip("    foo bar "), "foo bar");
    }
    #[test] fn trademark_cases() {
        assert_eq!(string_remove_trademark(""), "");
        assert_eq!(string_remove_trademark("foo bar"), "foo bar");
        assert_eq!(string_remove_trademark("foo bar(TM) zzz"), "foo bar zzz");
        assert_eq!(string_remove_trademark("foo bar(R) zzz"), "foo bar zzz");
        assert_eq!(string_remove_trademark("foo bar(TM)(R) zzz"), "foo bar zzz");
        assert_eq!(string_remove_trademark("foo bar(TM) (R) zzz"), "foo bar zzz");
        assert_eq!(string_remove_trademark("foo bar (TM) (R) zzz"), "foo bar zzz");
        assert_eq!(string_remove_trademark("foo bar (TM)"), "foo bar");
        assert_eq!(string_remove_trademark("foo bar (TM) baz"), "foo bar baz");
        assert_eq!(string_remove_trademark("foo bar (R)"), "foo bar");
        assert_eq!(string_remove_trademark("foo bar (R) baz"), "foo bar baz");
    }
    #[test] fn gpu_name_cases() {
        assert_eq!(string_remove_gpu_from_cpu_name(""), "");
        assert_eq!(string_remove_gpu_from_cpu_name("My CPU"), "My CPU");
        assert_eq!(string_remove_gpu_from_cpu_name("AMD CPU w/ Graphics"), "AMD CPU");
        assert_eq!(string_remove_gpu_from_cpu_name("AMD CPU with Graphics"), "AMD CPU");
        assert_eq!(string_remove_gpu_from_cpu_name("My CPU w/ foo"), "My CPU w/ foo");
        assert_eq!(string_remove_gpu_from_cpu_name("My CPU with foo"), "My CPU with foo");
    }
    #[test] fn startswith_endswith_basic() {
        assert!(string_startswith("", ""));
        assert!(!string_startswith("", "World"));
        assert!(string_startswith("Hello", ""));
        assert!(!string_startswith("Hello", "World"));
        assert!(string_startswith("Hello", "Hello"));
        assert!(string_startswith("Hello", "He"));
        assert!(string_startswith("Hello", "H"));
        assert!(!string_startswith("Hello", "e"));
        assert!(!string_startswith("Hello", "HelloWorld"));
        assert!(string_endswith("", ""));
        assert!(!string_endswith("", "World"));
        assert!(string_endswith("Hello", ""));
        assert!(!string_endswith("Hello", "World"));
        assert!(string_endswith("Hello", "Hello"));
        assert!(string_endswith("Hello", "lo"));
        assert!(string_endswith("Hello", "o"));
        assert!(!string_endswith("Hello", "e"));
        assert!(!string_endswith("Hello", "WorldHello"));
    }
}
