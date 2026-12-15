//! Validate `type name[/*MAX_NAME*/ 64]` size comments against the actual define/enum values.
//!
//! Converted from upstream Blender `tools/check_source/static_check_size_comments.py` (commit 7d892b4e).
//! Execution (subprocesses, network, external tools) is recorded as
//! action/command values or supplied by caller closures; the decision
//! logic itself is implemented here.

pub const ORIGINAL_PATH: &str = "tools/check_source/static_check_size_comments.py";
pub const ORIGINAL_LINES: u32 = 280;
pub const STATUS: &str = "written";


use std::collections::BTreeMap;

pub const SOURCE_DIRS: &[&str] = &["source"];
pub const SOURCE_EXT: &[&str] = &[
    ".c", ".h", ".cpp", ".hpp", ".cc", ".hh", ".cxx", ".hxx", ".inl", ".m", ".mm", ".glsl",
];
pub const SHOW_SUCCESS: bool = true;

pub fn is_text(filename: &str) -> bool {
    SOURCE_EXT.iter().any(|ext| filename.ends_with(ext))
}

/// Define id -> list of `(relative path split, literal value)`.
pub type GlobalDefines = BTreeMap<String, Vec<(Vec<String>, String)>>;

fn strip_value_comments(value: &str) -> &str {
    let value = value.split("//").next().unwrap_or(value);
    value.split("/*").next().unwrap_or(value)
}

/// Extract `#define ID value` and enum-style `ID = value` entries.
pub fn extract_defines(defines: &mut GlobalDefines, filepath_rel: &str, data_src: &str) {
    let path_split: Vec<String> = filepath_rel.split('/').map(|s| s.to_string()).collect();
    for line in data_src.lines() {
        let trimmed = line.trim_start();
        let entry: Option<(String, String)> = if let Some(rest) = trimmed
            .strip_prefix('#')
            .map(str::trim_start)
            .and_then(|r| r.strip_prefix("define"))
            .filter(|r| r.starts_with(|c: char| c == ' ' || c == '\t'))
        {
            let rest = rest.trim_start();
            let name_end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            let (name, value) = rest.split_at(name_end);
            if !name.is_empty() && value.starts_with(|c: char| c == ' ' || c == '\t') {
                Some((name.to_string(), value.trim().to_string()))
            } else {
                None
            }
        } else {
            // Enum-like: `ID = value,` at line start (single spaces
            // around `=` upstream).
            let mut parts = trimmed.splitn(2, " = ");
            match (parts.next(), parts.next()) {
                (Some(name), Some(value))
                    if !name.is_empty()
                        && name.chars().next().map(|c| c.is_ascii_alphabetic() || c == '_').unwrap_or(false)
                        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') =>
                {
                    Some((
                        name.to_string(),
                        value.split(',').next().unwrap_or(value).trim().to_string(),
                    ))
                }
                _ => None,
            }
        };
        if let Some((name, value)) = entry {
            let value = strip_value_comments(&value).trim().to_string();
            defines.entry(name).or_default().push((path_split.clone(), value));
        }
    }
}

/// Path closeness score: more shared prefix and less nesting is
/// better (smaller tuple wins).
pub fn path_score_distance(a: &[String], b: &[String]) -> (i64, i64) {
    let mut shared = 0usize;
    for i in 0..a.len().min(b.len()) {
        if a[i] != b[i] {
            break;
        }
        shared += 1;
    }
    let nested = a.len().max(b.len()) - shared;
    (-(shared as i64), nested as i64)
}

/// Evaluate an integer expression over `+ - * / % ( )` and literals
/// (upstream uses Python `eval` with integer division). Returns None
/// on any parse/arithmetic failure.
pub fn eval_int_expr(expr: &str) -> Option<i64> {
    struct Parser<'a> {
        chars: Vec<char>,
        pos: usize,
        _marker: std::marker::PhantomData<&'a ()>,
    }
    impl Parser<'_> {
        fn peek(&self) -> Option<char> {
            self.chars.get(self.pos).copied()
        }
        fn bump(&mut self) -> Option<char> {
            let c = self.peek()?;
            self.pos += 1;
            Some(c)
        }
        fn skip_ws(&mut self) {
            while matches!(self.peek(), Some(c) if c.is_whitespace()) {
                self.pos += 1;
            }
        }
        fn expr(&mut self) -> Option<i64> {
            let mut value = self.term()?;
            loop {
                self.skip_ws();
                match self.peek() {
                    Some('+') => {
                        self.bump();
                        value = value.checked_add(self.term()?)?;
                    }
                    Some('-') => {
                        self.bump();
                        value = value.checked_sub(self.term()?)?;
                    }
                    _ => return Some(value),
                }
            }
        }
        fn term(&mut self) -> Option<i64> {
            let mut value = self.factor()?;
            loop {
                self.skip_ws();
                match self.peek() {
                    Some('*') => {
                        self.bump();
                        value = value.checked_mul(self.factor()?)?;
                    }
                    Some('/') => {
                        self.bump();
                        // Integer division; `//` already normalised.
                        if self.peek() == Some('/') {
                            self.bump();
                        }
                        let rhs = self.factor()?;
                        if rhs == 0 {
                            return None;
                        }
                        value /= rhs;
                    }
                    Some('%') => {
                        self.bump();
                        let rhs = self.factor()?;
                        if rhs == 0 {
                            return None;
                        }
                        value %= rhs;
                    }
                    Some('<') => {
                        // Shifts appear in size defines.
                        self.bump();
                        if self.bump() != Some('<') {
                            return None;
                        }
                        value = value.checked_shl(self.factor()? as u32)?;
                    }
                    Some('>') => {
                        self.bump();
                        if self.bump() != Some('>') {
                            return None;
                        }
                        value = value.checked_shr(self.factor()? as u32)?;
                    }
                    Some('|') => {
                        self.bump();
                        value |= self.factor()?;
                    }
                    Some('&') => {
                        self.bump();
                        value &= self.factor()?;
                    }
                    Some('^') => {
                        self.bump();
                        value ^= self.factor()?;
                    }
                    _ => return Some(value),
                }
            }
        }
        fn factor(&mut self) -> Option<i64> {
            self.skip_ws();
            match self.bump()? {
                '(' => {
                    let value = self.expr()?;
                    self.skip_ws();
                    if self.bump() != Some(')') {
                        return None;
                    }
                    Some(value)
                }
                '-' => Some(-self.factor()?),
                '+' => self.factor(),
                '~' => Some(!self.factor()?),
                c if c.is_ascii_digit() => {
                    let mut text = c.to_string();
                    while matches!(self.peek(), Some(d) if d.is_ascii_alphanumeric()) {
                        text.push(self.bump()?);
                    }
                    parse_int_literal(&text)
                }
                _ => None,
            }
        }
    }
    let mut parser = Parser { chars: expr.chars().collect(), pos: 0, _marker: Default::default() };
    let value = parser.expr()?;
    parser.skip_ws();
    if parser.pos != parser.chars.len() {
        return None;
    }
    Some(value)
}

fn parse_int_literal(text: &str) -> Option<i64> {
    let text = text.trim_end_matches(['u', 'U', 'l', 'L']);
    if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        i64::from_str_radix(hex, 16).ok()
    } else {
        text.parse().ok()
    }
}

/// Resolve a define expression, substituting other defines (closest
/// path wins on duplicates). Returns `(value, failed lookups)`; the
/// value is `default` when any lookup fails.
pub fn eval_define(
    defines: &GlobalDefines,
    value_literal: &str,
    default: &str,
    filepath_ref_split: &[String],
    depth: usize,
) -> (String, Vec<String>) {
    if depth > 64 {
        return (default.to_string(), vec![value_literal.to_string()]);
    }
    let mut failed: Vec<String> = Vec::new();
    let mut substituted = String::new();
    let mut current = String::new();
    let flush = |current: &mut String,
                 substituted: &mut String,
                 failed: &mut Vec<String>| {
        if current.is_empty() {
            return;
        }
        let token = std::mem::take(current);
        if token.chars().all(|c| c.is_ascii_digit()) {
            substituted.push_str(&token);
            return;
        }
        match defines.get(&token) {
            None => {
                failed.push(token.clone());
                substituted.push_str(&token);
            }
            Some(values) => {
                let (other_path, other_literal) = if values.len() == 1 {
                    &values[0]
                } else {
                    values
                        .iter()
                        .min_by_key(|(path, _)| path_score_distance(filepath_ref_split, path))
                        .unwrap()
                };
                let (evaluated, other_failed) =
                    eval_define(defines, other_literal, "", other_path, depth + 1);
                if !evaluated.is_empty() {
                    substituted.push_str(&evaluated);
                } else {
                    failed.extend(other_failed);
                    substituted.push_str(&token);
                }
            }
        }
    };
    for c in value_literal.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            current.push(c);
        } else {
            flush(&mut current, &mut substituted, &mut failed);
            substituted.push(c);
        }
    }
    flush(&mut current, &mut substituted, &mut failed);

    if !failed.is_empty() {
        return (default.to_string(), failed);
    }
    match eval_int_expr(&substituted) {
        Some(value) => (value.to_string(), failed),
        None => (default.to_string(), vec![value_literal.to_string()]),
    }
}

/// One `[/*ID*/ N]` occurrence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SizeComment {
    pub id: String,
    pub literal: String,
    pub line: usize,
    pub column: usize,
}

pub fn find_size_comments(data_src: &str) -> Vec<SizeComment> {
    let mut out = Vec::new();
    let bytes = data_src.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'[' && bytes[i + 1] == b'/' && bytes.get(i + 2) == Some(&b'*') {
            if let Some(close_rel) = data_src[i..].find("*/") {
                let id = &data_src[i + 3..i + close_rel];
                let rest = &data_src[i + close_rel + 2..];
                let rest_trimmed = rest.trim_start();
                let digits: String =
                    rest_trimmed.chars().take_while(|c| c.is_ascii_digit()).collect();
                if !digits.is_empty()
                    && rest_trimmed[digits.len()..].starts_with(']')
                    && !id.contains(']')
                {
                    let line = data_src[..i].matches('\n').count();
                    let line_start = data_src[..i].rfind('\n').map(|n| n + 1).unwrap_or(0);
                    out.push(SizeComment {
                        id: id.to_string(),
                        literal: digits,
                        line,
                        column: i + 1 - line_start,
                    });
                    i += close_rel + 2;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

/// Validate all size comments in one file; returns report lines.
pub fn validate_sizes(defines: &GlobalDefines, filepath_rel: &str, data_src: &str) -> Vec<String> {
    let filepath_split: Vec<String> = filepath_rel.split('/').map(|s| s.to_string()).collect();
    let mut lines = Vec::new();
    for comment in find_size_comments(data_src) {
        let location = format!("{filepath_rel}:{}:{}:", comment.line + 1, comment.column);
        if comment.id.trim().len() != comment.id.len() {
            lines.push(format!("WARN: {location} comment includes white-space"));
            continue;
        }
        let (value_eval, failed) =
            eval_define(defines, &comment.id, "", &filepath_split, 0);
        if !failed.is_empty() {
            lines.push(format!("WARN: {location} [{}] unknown", failed.join(", ")));
            continue;
        }
        if comment.literal != value_eval {
            lines.push(format!(
                "WARN: {location} {} mismatch ({} != {value_eval})",
                comment.id, comment.literal
            ));
            continue;
        }
        if SHOW_SUCCESS {
            lines.push(format!("OK:  {location} {}={},", comment.id, comment.literal));
        }
    }
    lines
}

/// Sort multi-definition lists for predictable tie-breaking (upstream
/// does this between the extract and validate passes).
pub fn sort_defines(defines: &mut GlobalDefines) {
    for values in defines.values_mut() {
        if values.len() > 1 {
            values.sort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extract_and_validate() {
        let mut defines = GlobalDefines::new();
        extract_defines(&mut defines, "source/a.h", "#define MAX_NAME 64\n#define HALF (MAX_NAME / 2)\n");
        extract_defines(&mut defines, "source/b.h", "enum { ENUM_SIZE = 32, };\n");
        sort_defines(&mut defines);
        let ok = validate_sizes(&defines, "source/a.c", "char name[/*MAX_NAME*/ 64];\nchar h[/*HALF*/ 32];\n");
        assert!(ok.iter().all(|l| l.starts_with("OK")), "{ok:?}");
        let bad = validate_sizes(&defines, "source/a.c", "char name[/*MAX_NAME*/ 63];\nchar x[/*NOPE*/ 1];\nchar y[/* MAX_NAME */ 64];\n");
        assert!(bad[0].contains("mismatch"));
        assert!(bad[1].contains("unknown"));
        assert!(bad[2].contains("white-space"));
        assert_eq!(eval_int_expr("(1 << 6) + 2"), Some(66));
        assert_eq!(path_score_distance(&["a".into(), "b".into()], &["a".into(), "c".into()]), (-1, 1));
    }
}
