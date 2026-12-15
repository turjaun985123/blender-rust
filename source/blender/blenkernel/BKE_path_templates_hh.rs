//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_path_templates.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Path templates like `{blend_name}_{frame:04}` substituted from a
//! typed variable map, with validation errors.
//! Omissions: RNA/project/scene/node variable harvesting (callers add
//! variables); format-specifier support is a common subset
//! (zero-pad width, sign, `.Nf`, width) of the upstream grammar.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_path_templates.hh";
pub const ORIGINAL_LINES: u32 = 489;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;

pub const TEMPLATE_EXPRESSION_ABBREVIATION: &str = "{\u{2026}}";

#[derive(Clone, Debug, Default)]
pub struct VariableMap {
    strings: HashMap<String, String>,
    filepaths: HashMap<String, String>,
    integers: HashMap<String, i64>,
    floats: HashMap<String, f64>,
}
impl VariableMap {
    pub fn new() -> Self { Self::default() }
    pub fn contains(&self, name: &str) -> bool {
        self.strings.contains_key(name) || self.filepaths.contains_key(name)
            || self.integers.contains_key(name) || self.floats.contains_key(name)
    }
    pub fn remove(&mut self, name: &str) -> bool {
        self.strings.remove(name).is_some() | self.filepaths.remove(name).is_some()
            | self.integers.remove(name).is_some() | self.floats.remove(name).is_some()
    }
    fn add(map: &mut HashMap<String, String>, name: &str, value: &str) -> bool {
        if map.contains_key(name) { return false; }
        map.insert(name.into(), value.into()); true
    }
    pub fn add_string(&mut self, name: &str, value: &str) -> bool {
        if self.contains(name) { return false; } Self::add(&mut self.strings, name, value)
    }
    pub fn add_filepath(&mut self, name: &str, value: &str) -> bool {
        if self.contains(name) { return false; } Self::add(&mut self.filepaths, name, value)
    }
    pub fn add_integer(&mut self, name: &str, value: i64) -> bool {
        if self.contains(name) { return false; }
        self.integers.insert(name.into(), value); true
    }
    pub fn add_float(&mut self, name: &str, value: f64) -> bool {
        if self.contains(name) { return false; }
        self.floats.insert(name.into(), value); true
    }
    pub fn get_string(&self, name: &str) -> Option<&str> { self.strings.get(name).map(|s| s.as_str()) }
    pub fn get_filepath(&self, name: &str) -> Option<&str> { self.filepaths.get(name).map(|s| s.as_str()) }
    pub fn get_integer(&self, name: &str) -> Option<i64> { self.integers.get(name).copied() }
    pub fn get_float(&self, name: &str) -> Option<f64> { self.floats.get(name).copied() }
    pub fn add_filename_only(&mut self, var_name: &str, full_path: &str, fallback: &str) -> bool {
        let name = std::path::Path::new(full_path).file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty()).unwrap_or_else(|| fallback.into());
        self.add_string(var_name, &name)
    }
    pub fn add_path_up_to_file(&mut self, var_name: &str, full_path: &str, fallback: &str) -> bool {
        let dir = std::path::Path::new(full_path).parent()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty()).unwrap_or_else(|| fallback.into());
        self.add_filepath(var_name, &dir)
    }
    fn format_variable(&self, name: &str, format: Option<&str>) -> Option<Result<String, ErrorType>> {
        if let Some(v) = self.strings.get(name).or_else(|| self.filepaths.get(name)) {
            return Some(Ok(v.clone()));
        }
        if let Some(v) = self.integers.get(name) {
            return Some(match format {
                None => Ok(v.to_string()),
                Some(f) => format_int(f, *v).ok_or(ErrorType::FormatSpecifier),
            });
        }
        if let Some(v) = self.floats.get(name) {
            return Some(match format {
                None => Ok(format!("{v}")),
                Some(f) => format_float(f, *v).ok_or(ErrorType::FormatSpecifier),
            });
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorType { UnescapedCurlyBrace, VariableSyntax, FormatSpecifier, UnknownVariable }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TemplateError { pub error_type: ErrorType, pub byte_range: (usize, usize) }
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpressionInfo {
    pub byte_range: (usize, usize),
    pub variable_name: String,
    pub format_specifier: Option<String>,
}

fn valid_variable_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !name.chars().next().unwrap().is_ascii_digit()
}
/// Next `{name}` / `{name:format}` expression at or after `offset`.
/// Escaped `{{` and `}}` are skipped. Returns None if none (or malformed).
pub fn next_template_variable_expression(text: &str, starting_offset: usize)
    -> Option<ExpressionInfo> {
    let bytes = text.as_bytes();
    let mut i = starting_offset;
    while i < bytes.len() {
        if bytes[i] == b'{' {
            if bytes.get(i + 1) == Some(&b'{') { i += 2; continue; }
            let close = text[i..].find('}')? + i;
            let inner = &text[i + 1..close];
            let (name, format) = match inner.split_once(':') {
                Some((n, f)) => (n, Some(f.to_string())),
                None => (inner, None),
            };
            return Some(ExpressionInfo { byte_range: (i, close + 1),
                variable_name: name.to_string(), format_specifier: format });
        }
        if bytes[i] == b'}' && bytes.get(i + 1) == Some(&b'}') { i += 2; continue; }
        i += 1;
    }
    None
}
pub fn path_template_escape(text: &str) -> String {
    text.replace('{', "{{").replace('}', "}}")
}
pub fn path_contains_template_syntax(path: &str) -> bool {
    next_template_variable_expression(path, 0).is_some()
}
/// Collect all template errors in `path` against known variables.
pub fn path_validate_template(path: &str, variables: &VariableMap) -> Vec<TemplateError> {
    let mut errors = Vec::new();
    let bytes = path.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'{' if bytes.get(i + 1) == Some(&b'{') => i += 2,
            b'}' if bytes.get(i + 1) == Some(&b'}') => i += 2,
            b'}' => { errors.push(TemplateError { error_type: ErrorType::UnescapedCurlyBrace,
                        byte_range: (i, i + 1) }); i += 1; }
            b'{' => {
                match path[i..].find('}') {
                    None => { errors.push(TemplateError {
                        error_type: ErrorType::UnescapedCurlyBrace,
                        byte_range: (i, path.len()) }); break; }
                    Some(rel) => {
                        let close = i + rel;
                        let inner = &path[i + 1..close];
                        let (name, format) = match inner.split_once(':') {
                            Some((n, f)) => (n, Some(f)), None => (inner, None),
                        };
                        if !valid_variable_name(name) {
                            errors.push(TemplateError { error_type: ErrorType::VariableSyntax,
                                byte_range: (i, close + 1) });
                        } else if !variables.contains(name) {
                            errors.push(TemplateError { error_type: ErrorType::UnknownVariable,
                                byte_range: (i, close + 1) });
                        } else if let Some(f) = format {
                            let ok = variables.format_variable(name, Some(f))
                                .map(|r| r.is_ok()).unwrap_or(false);
                            if !ok { errors.push(TemplateError {
                                error_type: ErrorType::FormatSpecifier,
                                byte_range: (i, close + 1) }); }
                        }
                        i = close + 1;
                    }
                }
            }
            _ => i += 1,
        }
    }
    errors
}
/// Substitute variables; on error returns errors and the original path.
pub fn path_apply_template(path: &str, variables: &VariableMap)
    -> Result<String, Vec<TemplateError>> {
    let errors = path_validate_template(path, variables);
    if !errors.is_empty() { return Err(errors); }
    let mut out = String::new();
    let mut rest = path;
    loop {
        // Handle escapes and expressions in order.
        let expr = next_template_variable_expression(rest, 0);
        let escape_pos = [rest.find("{{"), rest.find("}}")].into_iter().flatten().min();
        match (expr, escape_pos) {
            (Some(e), Some(ep)) if ep < e.byte_range.0 => {
                out.push_str(&rest[..ep]);
                out.push(rest.as_bytes()[ep] as char);
                rest = &rest[ep + 2..];
            }
            (Some(e), _) => {
                out.push_str(&rest[..e.byte_range.0]);
                let value = variables.format_variable(&e.variable_name,
                    e.format_specifier.as_deref()).unwrap().unwrap();
                out.push_str(&value);
                rest = &rest[e.byte_range.1..];
            }
            (None, Some(ep)) => {
                out.push_str(&rest[..ep]);
                out.push(rest.as_bytes()[ep] as char);
                rest = &rest[ep + 2..];
            }
            (None, None) => { out.push_str(rest); break; }
        }
    }
    Ok(out)
}
pub fn path_template_error_to_string(error: &TemplateError, path: &str) -> String {
    let snippet = &path[error.byte_range.0.min(path.len())..error.byte_range.1.min(path.len())];
    let what = match error.error_type {
        ErrorType::UnescapedCurlyBrace => "unescaped curly brace",
        ErrorType::VariableSyntax => "invalid variable syntax",
        ErrorType::FormatSpecifier => "invalid format specifier",
        ErrorType::UnknownVariable => "unknown variable",
    };
    format!("{what} at {}..{}: {snippet}", error.byte_range.0, error.byte_range.1)
}
/// Format an integer with a spec like `04`, `+04`, `6`, `-6`.
pub fn format_int(spec: &str, value: i64) -> Option<String> {
    let (spec, sign) = match spec.strip_prefix('+') {
        Some(s) => (s, true), None => (spec, false),
    };
    if spec.is_empty() { return Some(if sign && value >= 0 { format!("+{value}") }
                                       else { value.to_string() }); }
    let zero_pad = spec.starts_with('0') && spec.len() > 1;
    let width: usize = spec.parse().ok()?;
    let body = if sign && value >= 0 { format!("+{value}") } else { value.to_string() };
    if body.len() >= width { return Some(body); }
    if zero_pad {
        let (prefix, digits) = if let Some(d) = body.strip_prefix('-') { ("-", d) }
            else if let Some(d) = body.strip_prefix('+') { ("+", d) } else { ("", body.as_str()) };
        Some(format!("{prefix}{}{digits}", "0".repeat(width - body.len())))
    } else {
        Some(format!("{}{body}", " ".repeat(width - body.len())))
    }
}
/// Format a float with a spec like `.2f`, `08.2f`, `.0f`.
pub fn format_float(spec: &str, value: f64) -> Option<String> {
    let spec = spec.strip_suffix('f').unwrap_or(spec);
    let (width_part, precision) = match spec.split_once('.') {
        Some((w, p)) => (w, p.parse::<usize>().ok()?),
        None => (spec, 6),
    };
    let body = format!("{value:.precision$}");
    if width_part.is_empty() { return Some(body); }
    let zero_pad = width_part.starts_with('0') && width_part.len() > 1;
    let width: usize = width_part.parse().ok()?;
    if body.len() >= width { return Some(body); }
    if zero_pad && !body.starts_with('-') {
        Some(format!("{}{body}", "0".repeat(width - body.len())))
    } else if zero_pad {
        Some(format!("-{}{}", "0".repeat(width - body.len()), &body[1..]))
    } else {
        Some(format!("{}{body}", " ".repeat(width - body.len())))
    }
}
/// General variables every path gets (subset of upstream general set).
pub fn add_template_variables_general(variables: &mut VariableMap, blend_name: &str) {
    variables.add_string("blend_name", blend_name);
}
pub fn add_template_variables_for_render_path(variables: &mut VariableMap,
                                              frame: i64, scene_name: &str) {
    variables.add_integer("frame", frame);
    variables.add_string("scene_name", scene_name);
}
pub fn add_template_variables_for_node(variables: &mut VariableMap, node_name: &str) {
    variables.add_string("node_name", node_name);
}
#[cfg(test)]
mod tests { use super::*; #[test] fn templates() {
    let mut vars = VariableMap::new();
    vars.add_string("blend_name", "shot");
    vars.add_integer("frame", 7);
    vars.add_float("ratio", 0.5);
    assert_eq!(path_apply_template("{blend_name}_{frame:04}.png", &vars).unwrap(),
               "shot_0007.png");
    assert_eq!(path_apply_template("{{literal}} {ratio:.2f}", &vars).unwrap(),
               "{literal} 0.50");
    assert_eq!(path_validate_template("{nope}", &vars)[0].error_type,
               ErrorType::UnknownVariable);
    assert_eq!(path_validate_template("a}b", &vars)[0].error_type,
               ErrorType::UnescapedCurlyBrace);
    assert!(path_contains_template_syntax("{frame}"));
    assert_eq!(path_template_escape("{x}"), "{{x}}");
} }
