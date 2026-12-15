//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/enum.cc`.
//! Self-contained; not module-wired. Written, not run (write-only program).
//! Lowers C++ enum declarations to GLSL defines + constexpr constants,
//! preserving line numbers. Token/scope parser is a text stand-in here.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/enum.cc";
pub const ORIGINAL_LINES: u32 = 249;
pub const STATUS: &str = "written-partial: token-pattern parser (text stand-in)";

pub const LINTED_STRUCT_SUFFIX: &str = "_host_shared_";
pub const NAMESPACE_SEPARATOR: &str = "_";
pub const PLACEHOLDER_VALUE: &str = "=__auto__";

#[derive(Clone, Debug, Default)]
pub struct SourceProcessor {
    pub errors: Vec<String>,
}
impl SourceProcessor {
    pub fn report_error(&mut self, message: &str) {
        self.errors.push(message.to_string());
    }

    /// Token-pattern version (`lower_enums`): requires an explicit
    /// underlying type; auto values chain from the previous enumerator.
    pub fn lower_enums(&mut self, source: &str) -> String {
        self.lower_enums_impl(source, false)
    }
    /// AST version (`lower_enums_ast`): same lowering, enumerators keep
    /// their original lines via in-place rewriting.
    pub fn lower_enums_ast(&mut self, source: &str) -> String {
        self.lower_enums_impl(source, true)
    }

    fn lower_enums_impl(&mut self, source: &str, _ast: bool) -> String {
        let mut out = String::with_capacity(source.len());
        let mut rest = source;
        loop {
            let Some(start) = find_enum_decl(rest) else {
                out.push_str(rest);
                break;
            };
            out.push_str(&rest[..start]);
            let decl = &rest[start..];
            match parse_enum_decl(decl) {
                Some(parsed) => {
                    out.push_str(&self.emit_enum(&parsed));
                    rest = &decl[parsed.consumed..];
                }
                None => {
                    // Missing underlying type or malformed.
                    if decl.starts_with("enum") {
                        self.report_error(
                            "enum declaration must explicitly use an underlying type");
                    }
                    // Copy the keyword and continue scanning after it.
                    out.push_str("enum");
                    rest = &decl[4..];
                }
            }
        }
        if contains_word(&out, "enum") {
            self.report_error(
                "invalid enum declaration, likely missing underlying type");
        }
        out
    }

    fn emit_enum(&mut self, parsed: &EnumDecl) -> String {
        let is_unsigned = matches!(parsed.underlying.as_str(),
            "uchar" | "ushort" | "uint" | "uint32_t");
        let suffix = if is_unsigned { "u" } else { "" };
        let class_prefix = if parsed.is_class {
            format!("{}{}", parsed.name, NAMESPACE_SEPARATOR)
        } else { String::new() };

        let mut out = String::new();
        if parsed.host_shared {
            if parsed.underlying != "uint32_t" && parsed.underlying != "int32_t" {
                self.report_error(
                    "Host shared enum declaration must use uint32_t or int32_t \
                     underlying type");
                return out;
            }
            out += &format!("#define {}{} {}\n",
                            parsed.name, LINTED_STRUCT_SUFFIX, parsed.name);
        }
        if !parsed.name.is_empty() {
            out += &format!("{} {}_ctor_() {{ return {}(0); }}\n",
                            parsed.name, parsed.name, parsed.name);
            out += &format!("#define {} {}\n", parsed.name, parsed.underlying);
        }
        let mut previous: Option<String> = None;
        for (name, value) in &parsed.values {
            let full_name = format!("{class_prefix}{name}");
            let value = match value {
                Some(v) => format!("= {v}"),
                None => match &previous {
                    None => format!("= 0{suffix}"),
                    Some(prev) => format!("= {prev} + 1{suffix}"),
                },
            };
            out += &format!("static constexpr {} {} {};\n",
                            parsed.underlying, full_name, value);
            previous = Some(full_name);
        }
        // Preserve line count of the original declaration.
        let emitted_lines = out.matches('\n').count();
        if parsed.lines > emitted_lines {
            out += &"\n".repeat(parsed.lines - emitted_lines);
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct EnumDecl {
    pub is_class: bool,
    pub host_shared: bool,
    pub name: String,
    pub underlying: String,
    pub values: Vec<(String, Option<String>)>,
    pub consumed: usize,
    pub lines: usize,
}

fn is_ident_start(c: u8) -> bool { c.is_ascii_alphabetic() || c == b'_' }
fn is_ident(c: u8) -> bool { c.is_ascii_alphanumeric() || c == b'_' }

pub fn contains_word(s: &str, word: &str) -> bool {
    find_word(s, word).is_some()
}
pub fn find_word(s: &str, word: &str) -> Option<usize> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + word.len() <= bytes.len() {
        if &s[i..i + word.len()] == word
            && (i == 0 || !is_ident(bytes[i - 1]))
            && (i + word.len() == bytes.len() || !is_ident(bytes[i + word.len()])) {
            return Some(i);
        }
        i += 1;
    }
    None
}
fn find_enum_decl(s: &str) -> Option<usize> {
    // Also catch `[[host_shared]] enum ...` attribute form.
    let plain = find_word(s, "enum");
    if let Some(pos) = plain {
        let before = &s[..pos];
        if let Some(attr) = before.rfind("[[") {
            let between = &before[attr..];
            if between.contains("]]")
                && between.rsplit("]]").next().unwrap_or("").trim().is_empty() {
                return Some(attr);
            }
        }
        return Some(pos);
    }
    None
}

fn skip_ws(s: &str, mut i: usize) -> usize {
    while i < s.len() && s.as_bytes()[i].is_ascii_whitespace() { i += 1; }
    i
}
fn read_ident(s: &str, i: usize) -> Option<(&str, usize)> {
    let bytes = s.as_bytes();
    if i >= s.len() || !is_ident_start(bytes[i]) { return None; }
    let mut j = i + 1;
    while j < s.len() && is_ident(bytes[j]) { j += 1; }
    Some((&s[i..j], j))
}

/// Parse `[[host_shared]]? enum (class)? Name : type { A, B = 1, };`
pub fn parse_enum_decl(s: &str) -> Option<EnumDecl> {
    let mut i = skip_ws(s, 0);
    let mut host_shared = false;
    if s[i..].starts_with("[[") {
        let end = s[i..].find("]]")? + i;
        host_shared = s[i..end].contains("host_shared");
        i = skip_ws(s, end + 2);
    }
    if !s[i..].starts_with("enum") { return None; }
    i = skip_ws(s, i + 4);
    let mut is_class = false;
    if s[i..].starts_with("class")
        && !is_ident(s.as_bytes().get(i + 5).copied().unwrap_or(b' ')) {
        is_class = true;
        i = skip_ws(s, i + 5);
    }
    if s[i..].starts_with("[[") {
        let end = s[i..].find("]]")? + i;
        host_shared = host_shared || s[i..end].contains("host_shared");
        i = skip_ws(s, end + 2);
    }
    let (name, next) = read_ident(s, i)?;
    let name = name.to_string();
    i = skip_ws(s, next);
    if s.as_bytes().get(i) != Some(&b':') {
        return None; // Missing underlying type.
    }
    i = skip_ws(s, i + 1);
    let (underlying, next) = read_ident(s, i)?;
    let underlying = underlying.to_string();
    i = skip_ws(s, next);
    if s.as_bytes().get(i) != Some(&b'{') { return None; }
    let body_start = i + 1;
    let body_end = s[body_start..].find('}')? + body_start;
    let body = &s[body_start..body_end];
    let mut values = Vec::new();
    for part in body.split(',') {
        let part = part.trim();
        if part.is_empty() { continue; }
        match part.split_once('=') {
            Some((n, v)) => values.push((
                n.trim().to_string(), Some(v.trim().to_string()))),
            None => values.push((part.to_string(), None)),
        }
    }
    i = skip_ws(s, body_end + 1);
    if s.as_bytes().get(i) == Some(&b';') { i += 1; }
    let lines = s[..i].matches('\n').count();
    Some(EnumDecl {
        is_class, host_shared, name, underlying, values,
        consumed: i, lines,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lowers_enums() {
        let mut proc = SourceProcessor::default();
        let out = proc.lower_enums(
            "enum MyEnum : uint {\n  ENUM_1 = 0u,\n  ENUM_2,\n  ENUM_3,\n};\n");
        assert!(out.contains("#define MyEnum uint"));
        assert!(out.contains("static constexpr uint ENUM_1 = 0u;"));
        assert!(out.contains("static constexpr uint ENUM_2 = ENUM_1 + 1u;"));
        assert!(out.contains("MyEnum MyEnum_ctor_()"));
        assert!(proc.errors.is_empty());
        let mut proc = SourceProcessor::default();
        let _ = proc.lower_enums("enum Bad { A };\n");
        assert!(!proc.errors.is_empty());
        let mut proc = SourceProcessor::default();
        let out = proc.lower_enums_ast(
            "[[host_shared]] enum class E : uint32_t { A, B };\n");
        assert!(out.contains("#define E_host_shared_ E"));
        assert!(out.contains("static constexpr uint32_t E_A = 0u;"));
    }
}
