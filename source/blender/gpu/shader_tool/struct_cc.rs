// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/struct.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only program).
// Struct/class lowering over a text stand-in for the token parser:
// `class` -> `struct`, constructor/forward-declaration lints, generated
// default constructors (`ctor_`), implicit-member `this->` insertion with
// shadowing lint, `this` keyword lowering, method definitions moved out of
// structs (static folding, `_` prefix, `this_` parameter, prototypes),
// `_ctor` fixup, method calls `a.fn(b)` -> `_fn(a, b)`, structured
// bindings, and method forward-declaration relocation.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/struct.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 603;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: class/constructor/default-ctor/implicit-member/this/method/call/binding lowering mirrored over a text stand-in; token-scope parser and symbol table are local equivalents";

pub const NAMESPACE_SEPARATOR: &str = "_";
pub const METHOD_CALL_PREFIX: &str = "_";

/// Built-in types whose default value is `Type(0)` in generated ctors.
pub const BUILTIN_CTOR_TYPES: &[&str] = &[
    "bool32_t", "float2", "packed_float2", "float3", "packed_float3", "float4", "packed_float4",
    "float2x2", "float2x3", "float2x4", "float3x2", "float3x3", "float3x4", "float4x2",
    "float4x3", "float4x4", "int2", "int3", "packed_int3", "int4", "uint2", "uint3",
    "packed_uint3", "uint4", "bool2", "bool3", "bool4",
];

/// A parsed struct declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructDecl {
    pub name: String,
    /// Byte range of the whole declaration including trailing `;`.
    pub start: usize,
    pub end: usize,
    /// Byte range of the body between braces.
    pub body_start: usize,
    pub body_end: usize,
    pub attributes: String,
    pub is_class: bool,
}

fn is_word_byte(b: u8) -> bool {
    (b as char).is_ascii_alphanumeric() || b == b'_'
}

fn find_word(src: &str, word: &str, from: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut i = from;
    while i + word.len() <= bytes.len() {
        if &src[i..i + word.len()] == word
            && (i == 0 || !is_word_byte(bytes[i - 1]))
            && (i + word.len() >= bytes.len() || !is_word_byte(bytes[i + word.len()]))
        {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn matching_brace(src: &str, open: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut depth = 0i32;
    let mut i = open;
    while i < bytes.len() {
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            b'"' => {
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// Find top-level `struct Name { ... };` / `class Name { ... };` decls.
pub fn find_structs(src: &str) -> Vec<StructDecl> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < src.len() {
        let next_struct = find_word(src, "struct", i);
        let next_class = find_word(src, "class", i);
        let (pos, is_class) = match (next_struct, next_class) {
            (Some(a), Some(b)) => if a < b { (a, false) } else { (b, true) },
            (Some(a), None) => (a, false),
            (None, Some(b)) => (b, true),
            (None, None) => break,
        };
        // Skip `enum class`.
        if is_class && src[..pos].trim_end().ends_with("enum") {
            i = pos + 5;
            continue;
        }
        let after_kw = pos + if is_class { 5 } else { 6 };
        let rest = &src[after_kw..];
        let name_start = after_kw + (rest.len() - rest.trim_start().len());
        let name_end = src[name_start..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .map(|o| name_start + o)
            .unwrap_or(src.len());
        let name = src[name_start..name_end].to_string();
        // Attributes immediately before the keyword: `[[...]] struct`.
        let before = src[..pos].trim_end();
        let attributes = if before.ends_with("]]") {
            match before.rfind("[[") {
                Some(a) => before[a..].to_string(),
                None => String::new(),
            }
        } else {
            String::new()
        };
        match src[name_end..].find('{') {
            Some(open_off) => {
                let open = name_end + open_off;
                // Inheritance / forward declaration have no body here.
                if src[name_end..open].contains(';') {
                    i = name_end;
                    continue;
                }
                match matching_brace(src, open) {
                    Some(close) => {
                        let mut end = close + 1;
                        if src[end..].trim_start().starts_with(';') {
                            end += src[end..].len() - src[end..].trim_start().len() + 1;
                        }
                        out.push(StructDecl {
                            name,
                            start: pos,
                            end,
                            body_start: open + 1,
                            body_end: close,
                            attributes,
                            is_class,
                        });
                        i = end;
                    }
                    None => break,
                }
            }
            None => break,
        }
    }
    out
}

/// `class` -> `struct` (except `enum class`).
pub fn lower_classes(src: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    while let Some(pos) = find_word(src, "class", cursor) {
        if src[..pos].trim_end().ends_with("enum") {
            out.push_str(&src[cursor..pos + 5]);
            cursor = pos + 5;
            continue;
        }
        out.push_str(&src[cursor..pos]);
        out.push_str("struct ");
        // Upstream `parser.replace(token, "struct ")` replaces the token
        // span including its trailing whitespace (str_index_last), so the
        // original space after `class` must not be emitted again.
        cursor = pos + 5;
        while cursor < src.len() && src.as_bytes()[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
    }
    out.push_str(&src[cursor..]);
    out
}

/// Constructors (method named like its struct) are not supported.
pub fn lint_constructors(src: &str, errors: &mut Vec<String>) {
    for decl in find_structs(src) {
        let body = &src[decl.body_start..decl.body_end];
        if find_word(body, &decl.name, 0).map(|p| body[p + decl.name.len()..].trim_start().starts_with('(')).unwrap_or(false) {
            errors.push("Constructors are not supported.".to_string());
        }
    }
}

/// Forward declaration of types is not supported (global `struct S;`).
pub fn lint_forward_declared_structs(src: &str, errors: &mut Vec<String>) {
    let mut i = 0;
    while let Some(pos) = find_word(src, "struct", i) {
        let rest = src[pos + 6..].trim_start();
        let name_len = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(rest.len());
        if rest[name_len..].trim_start().starts_with(';') {
            errors.push("Forward declaration of types are not supported.".to_string());
        }
        i = pos + 6;
    }
}

/// Member declarations of a struct body: (type, name, array text).
pub fn struct_members(body: &str) -> Vec<(String, String, Option<String>)> {
    let mut out = Vec::new();
    for stmt in body.split(';') {
        let stmt = stmt.trim();
        if stmt.is_empty() || stmt.contains('(') || stmt.contains('{') || stmt.contains('}') {
            continue;
        }
        let stmt = stmt.trim_start_matches("public:").trim_start_matches("private:").trim_start_matches("protected:").trim();
        let (decl, array) = match (stmt.find('['), stmt.rfind(']')) {
            (Some(a), Some(b)) if b > a => (&stmt[..a], Some(stmt[a + 1..b].trim().to_string())),
            _ => (stmt, None),
        };
        let words: Vec<&str> = decl.split_whitespace().collect();
        if words.len() >= 2 {
            let name = words[words.len() - 1].trim_start_matches('&').trim_start_matches('*');
            let ty = words[words.len() - 2];
            if ty != "static" && !name.is_empty() {
                out.push((ty.to_string(), name.to_string(), array));
            }
        }
    }
    out
}

pub fn default_value(ty: &str) -> String {
    match ty {
        "float" => "0.0f".to_string(),
        "uint" | "uchar" => "0u".to_string(),
        "int" | "char" => "0".to_string(),
        "bool" => "false".to_string(),
        _ if BUILTIN_CTOR_TYPES.contains(&ty) => format!("{ty}(0)"),
        _ => format!("{ty}{{}}"),
    }
}

/// Generated default constructor body for one struct.
pub fn default_constructor(name: &str, body: &str) -> String {
    let members = struct_members(body);
    let mut decl = String::new();
    for (ty, member, array) in &members {
        match array {
            Some(len) => match len.parse::<usize>() {
                Ok(n) if n > 0 => {
                    for i in 0..n {
                        decl.push_str(&format!("r.{member}[{i}]={};", default_value(ty)));
                    }
                }
                _ => {
                    decl.push_str(&format!(
                        "for(int i=0;i < {len};i++){{r.{member}[i]={};}}",
                        default_value(ty)
                    ));
                }
            },
            None => decl.push_str(&format!("r.{member}={};", default_value(ty))),
        }
    }
    if members.is_empty() {
        decl.push_str("r._pad=0;");
    }
    format!("static {name} ctor_() {{{name} r;{decl}return r;}}")
}

/// Insert `ctor_()` at the start of every struct body without attributes
/// (host-shared structures are skipped upstream).
pub fn lower_default_constructors(src: &str) -> String {
    let structs = find_structs(src);
    let mut out = String::new();
    let mut cursor = 0;
    for decl in structs {
        if !decl.attributes.is_empty() {
            continue;
        }
        out.push_str(&src[cursor..decl.body_start]);
        out.push_str(&default_constructor(&decl.name, &src[decl.body_start..decl.body_end]));
        cursor = decl.body_start;
    }
    out.push_str(&src[cursor..]);
    out
}

/// Method declarations inside a struct body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MethodDecl {
    pub is_static: bool,
    pub return_type: String,
    pub name: String,
    pub args: String,
    pub is_const: bool,
    pub body: String,
    /// Byte range inside the body text.
    pub start: usize,
    pub end: usize,
}

pub fn struct_methods(body: &str) -> Vec<MethodDecl> {
    let mut out = Vec::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        // Find a `{` that opens a method body: preceded by `)` (+ const).
        if bytes[i] == b'{' {
            if let Some(close) = matching_brace(body, i) {
                let head = body[..i].trim_end();
                let head = head.strip_suffix("const").map(|h| h.trim_end()).unwrap_or(head);
                if head.ends_with(')') {
                    if let Some(open_paren) = head.rfind('(') {
                        let before = head[..open_paren].trim_end();
                        let words: Vec<&str> = before.split_whitespace().collect();
                        if words.len() >= 2 {
                            let name = words[words.len() - 1].to_string();
                            let is_static = words.contains(&"static");
                            let return_type = words
                                .iter()
                                .filter(|w| **w != "static" && **w != "virtual")
                                .nth_back(1)
                                .unwrap_or(&"void")
                                .to_string();
                            let start = body[..i]
                                .rfind(|c| c == ';' || c == '}')
                                .map(|p| p + 1)
                                .unwrap_or(0);
                            let start = start + (body[start..i].len() - body[start..i].trim_start().len());
                            out.push(MethodDecl {
                                is_static,
                                return_type,
                                name,
                                args: head[open_paren + 1..head.len() - 1].trim().to_string(),
                                is_const: body[..i].trim_end().ends_with("const"),
                                body: body[i + 1..close].to_string(),
                                start,
                                end: close + 1,
                            });
                        }
                    }
                }
                i = close + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Make members referenced with `this->` inside non-static methods, and
/// lint locals/parameters shadowing members.
pub fn lower_implicit_member(src: &str, errors: &mut Vec<String>) -> String {
    let mut out = src.to_string();
    // Process from the end so byte ranges stay valid.
    for decl in find_structs(src).into_iter().rev() {
        let body = &src[decl.body_start..decl.body_end];
        let members: Vec<String> = struct_members(body)
            .into_iter()
            .filter(|(ty, _, _)| ty != "ShaderCreateInfo")
            .map(|(_, name, _)| name)
            .collect();
        let methods = struct_methods(body);
        let method_names: Vec<String> =
            methods.iter().filter(|m| !m.is_static).map(|m| m.name.clone()).collect();
        let mut new_body = body.to_string();
        for method in methods.iter().filter(|m| !m.is_static).rev() {
            // Shadowing: parameter/local declared with a member name.
            for member in &members {
                for text in [&method.args, &method.body] {
                    let words: Vec<&str> = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
                    for pair in words.windows(2) {
                        if pair[1] == member && !pair[0].is_empty() && pair[0] != "return" {
                            errors.push("Class member shadowing.".to_string());
                        }
                    }
                }
            }
            let mut new_method_body = method.body.clone();
            for name in members.iter().chain(method_names.iter()) {
                new_method_body = insert_this(&new_method_body, name);
            }
            // Splice the rewritten method body back (body range within method).
            let method_text = &new_body[method.start..method.end];
            if let Some(open) = method_text.find('{') {
                let replaced = format!(
                    "{}{}{}",
                    &method_text[..open + 1],
                    new_method_body,
                    &method_text[method_text.len() - 1..]
                );
                new_body.replace_range(method.start..method.end, &replaced);
            }
        }
        out.replace_range(decl.body_start..decl.body_end, &new_body);
    }
    out
}

fn insert_this(src: &str, name: &str) -> String {
    let mut out = String::new();
    let mut cursor = 0;
    while let Some(pos) = find_word(src, name, cursor) {
        let before = src[..pos].trim_end();
        let already = before.ends_with('.') || before.ends_with("->") || before.ends_with("::");
        out.push_str(&src[cursor..pos]);
        if !already {
            out.push_str("this->");
        }
        out.push_str(name);
        cursor = pos + name.len();
    }
    out.push_str(&src[cursor..]);
    out
}

/// `(*this)` / `*this;` -> `this_`, `this->` -> `this_.`.
pub fn lower_this_keyword(src: &str) -> String {
    src.replace("(*this)", "(this_)")
        .replace("*this;", "this_;")
        .replace("this->", "this_.")
}

/// Move method definitions outside structs: static methods fold into
/// `Struct_name`, instance methods get `_name` plus a `this_` parameter
/// (const by value, otherwise by reference; resource tables keep their
/// attribute), prototypes are emitted when there is more than one method.
pub fn lower_method_definitions(src: &str, errors: &mut Vec<String>) -> String {
    let src = lower_this_keyword(src);
    // Inheritance and const-return lints.
    for decl in find_structs(&src) {
        let between = &src[decl.start..decl.body_start];
        if between.contains(':') && !between.contains("[[") {
            errors.push("class inheritance is not supported".to_string());
        }
    }
    let mut out = String::new();
    let mut cursor = 0;
    for decl in find_structs(&src) {
        let body = &src[decl.body_start..decl.body_end];
        let methods = struct_methods(body);
        if methods.is_empty() {
            continue;
        }
        let is_resource_table = decl.attributes.contains("resource_table");
        // Struct text without methods (and without the SRT attribute).
        let mut struct_body = body.to_string();
        for method in methods.iter().rev() {
            struct_body.replace_range(method.start..method.end, "");
        }
        out.push_str(&src[cursor..decl.start]);
        out.push_str(&format!("struct {} {{{}}};", decl.name, struct_body));

        let mut lowered: Vec<String> = Vec::new();
        for method in &methods {
            if method.name.starts_with('_') {
                errors.push("function name starting with an underscore are reserved".to_string());
            }
            if method.is_static {
                lowered.push(format!(
                    "{} {}{}{}({}) {{{}}}",
                    method.return_type,
                    decl.name,
                    NAMESPACE_SEPARATOR,
                    method.name,
                    method.args,
                    method.body
                ));
            } else {
                if method.name.len() > 1
                    && (method.name.chars().all(|c| "xyzw".contains(c))
                        || method.name.chars().all(|c| "rgba".contains(c)))
                {
                    errors.push("Method name matching swizzles accessor are forbidden.".to_string());
                }
                let prefix = if is_resource_table { "[[resource_table]] " } else { "" };
                let this_param = if method.is_const && !is_resource_table {
                    format!("{prefix}const {} this_", decl.name)
                } else {
                    format!("{prefix}{} &this_", decl.name)
                };
                let args = if method.args.is_empty() {
                    this_param
                } else {
                    format!("{this_param}, {}", method.args)
                };
                lowered.push(format!(
                    "{} {}{}({}) {{{}}}",
                    method.return_type, METHOD_CALL_PREFIX, method.name, args, method.body
                ));
            }
        }
        if lowered.len() > 1 {
            out.push_str("\n#ifndef GPU_METAL\n");
            for method in &lowered {
                if let Some(open) = method.find('{') {
                    out.push_str(method[..open].trim_end());
                    out.push_str(";\n");
                }
            }
            out.push_str("#endif\n");
        }
        for method in &lowered {
            out.push_str(method);
            out.push('\n');
        }
        cursor = decl.end;
    }
    out.push_str(&src[cursor..]);
    out
}

/// `_ctor(Type, args) _rotc()` fixup: first comma becomes `)`.
pub fn lower_constructors(src: &str, errors: &mut Vec<String>) -> String {
    let mut out = src.to_string();
    let mut cursor = 0;
    while let Some(pos) = find_word(&out, "_ctor", cursor) {
        let rest = &out[pos + 5..];
        match rest.find(',') {
            Some(comma) => {
                let at = pos + 5 + comma;
                out.replace_range(at..at + 1, ")");
                cursor = at + 1;
            }
            None => {
                errors.push("Compiler error: expecting comma".to_string());
                break;
            }
        }
    }
    out
}

/// `a.fn(b)` -> `_fn(a, b)` (or `fn(a, b)` without prefix). Receiver chains
/// of members/subscripts/calls are kept whole. Repeats until stable.
pub fn lower_method_calls(src: &str, with_prefix: bool) -> String {
    let mut current = src.to_string();
    loop {
        match lower_one_method_call(&current, with_prefix) {
            Some(next) => current = next,
            None => return current,
        }
    }
}

fn lower_one_method_call(src: &str, with_prefix: bool) -> Option<String> {
    let bytes = src.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'.' {
            let name_start = i + 1;
            let mut name_end = name_start;
            while name_end < bytes.len() && is_word_byte(bytes[name_end]) {
                name_end += 1;
            }
            if name_end > name_start && name_end < bytes.len() && bytes[name_end] == b'(' {
                // Receiver: walk back over word / ] / ) chains.
                let mut start = i;
                loop {
                    if start == 0 {
                        break;
                    }
                    let prev = bytes[start - 1];
                    if is_word_byte(prev) {
                        while start > 0 && is_word_byte(bytes[start - 1]) {
                            start -= 1;
                        }
                        if start >= 1 && bytes[start - 1] == b'.' {
                            start -= 1;
                            continue;
                        }
                        break;
                    } else if prev == b']' || prev == b')' {
                        let open = if prev == b']' { b'[' } else { b'(' };
                        let mut depth = 0i32;
                        let mut j = start;
                        while j > 0 {
                            j -= 1;
                            if bytes[j] == prev {
                                depth += 1;
                            } else if bytes[j] == open {
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                        }
                        start = j;
                        continue;
                    } else {
                        break;
                    }
                }
                if start < i {
                    let receiver = &src[start..i];
                    let func = &src[name_start..name_end];
                    let has_no_arg = src[name_end + 1..].trim_start().starts_with(')');
                    let prefix = if with_prefix { METHOD_CALL_PREFIX } else { "" };
                    return Some(format!(
                        "{}{prefix}{func}({receiver}{}{}",
                        &src[..start],
                        if has_no_arg { "" } else { ", " },
                        &src[name_end + 1..]
                    ));
                }
            }
        }
        i += 1;
    }
    None
}

/// `auto [a, b] = fn();` -> `S _u0 = fn(); Type a=_u0.member; ...` given
/// the struct type and its members (inferred upstream from symbol tables).
pub fn lower_structured_binding(
    src: &str,
    struct_type: &str,
    members: &[(String, String)],
    index: usize,
    errors: &mut Vec<String>,
) -> String {
    let Some(auto_pos) = find_word(src, "auto", 0) else {
        return src.to_string();
    };
    let Some(open) = src[auto_pos..].find('[').map(|o| auto_pos + o) else {
        return src.to_string();
    };
    let Some(close) = src[open..].find(']').map(|o| open + o) else {
        return src.to_string();
    };
    let names: Vec<String> = src[open + 1..close]
        .split(',')
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .collect();
    if members.is_empty() {
        errors.push("Couldn't find type to unpack.".to_string());
        return src.to_string();
    }
    if names.len() > members.len() {
        errors.push("Too many parameters in structured binding".to_string());
    }
    if names.len() < members.len() {
        errors.push("Missing parameters in structured binding".to_string());
    }
    let var = format!("_u{index}");
    let mut assignments = String::new();
    for (name, (ty, member)) in names.iter().zip(members.iter()) {
        assignments.push_str(&format!(";{ty} {name}={var}.{member}"));
    }
    // Replace `auto [..]` with `Type _uN`, append assignments before `;`.
    let mut out = format!("{}{} {}{}", &src[..auto_pos], struct_type, var, &src[close + 1..]);
    if let Some(semi) = out[auto_pos..].find(';').map(|o| auto_pos + o) {
        out.insert_str(semi, &assignments);
    }
    out
}

/// Move `#pragma member_forward_decl Class` + forward declaration to just
/// after the class, guarded by `#ifndef GPU_METAL`.
pub fn lower_method_forward_declaration(src: &str, errors: &mut Vec<String>) -> String {
    let Some(pragma) = src.find("#pragma member_forward_decl") else {
        return src.to_string();
    };
    let line_end = src[pragma..].find('\n').map(|o| pragma + o).unwrap_or(src.len());
    let cls_name = src[pragma..line_end].split_whitespace().last().unwrap_or("").to_string();
    let after = &src[line_end..];
    let fwd_end = after.find(';').map(|o| line_end + o + 1).unwrap_or(src.len());
    let fwd_decl = src[line_end..fwd_end].trim().to_string();
    if fwd_decl.is_empty() {
        errors.push(
            "Compiler error: expecting forward declaration after 'pragma member_forward_decl'"
                .to_string(),
        );
        return src.to_string();
    }
    let without = format!("{}{}", &src[..pragma], &src[fwd_end..]);
    match find_structs(&without).into_iter().find(|d| d.name == cls_name) {
        Some(decl) => format!(
            "{}\n#ifndef GPU_METAL\n{}\n#endif\n{}",
            &without[..decl.end],
            fwd_decl,
            &without[decl.end..]
        ),
        None => {
            errors.push(format!(
                "Compiler error: can't locate class instantiation of '{cls_name}'"
            ));
            src.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classes_and_lints() {
        assert_eq!(lower_classes("class S {}; enum class E : int {};"), "struct S {}; enum class E : int {};");
        let mut errors = Vec::new();
        lint_constructors("struct S { S() {} };", &mut errors);
        lint_forward_declared_structs("struct S;", &mut errors);
        assert_eq!(errors.len(), 2);
    }

    #[test]
    fn default_ctor_generation() {
        let out = lower_default_constructors("struct A { int a; uint b; float3 c; int d[2]; };");
        assert!(out.contains("static A ctor_() {A r;r.a=0;r.b=0u;r.c=float3(0);r.d[0]=0;r.d[1]=0;return r;}"), "{out}");
        let empty = lower_default_constructors("struct E {};");
        assert!(empty.contains("r._pad=0;"), "{empty}");
    }

    #[test]
    fn method_definitions_move_out() {
        let mut errors = Vec::new();
        let out = lower_method_definitions(
            "struct A { int a; float fn1() { return this->a; } static float fn3() { return 0; } };",
            &mut errors,
        );
        assert!(out.contains("float _fn1(A &this_)"), "{out}");
        assert!(out.contains("float A_fn3()"), "{out}");
        assert!(out.contains("#ifndef GPU_METAL"), "{out}");
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn implicit_member_and_calls() {
        let mut errors = Vec::new();
        let out = lower_implicit_member("struct A { int a; float fn() { return a; } };", &mut errors);
        assert!(out.contains("return this->a;"), "{out}");
        assert_eq!(lower_method_calls("x = a.b.fn(1);", true), "x = _fn(a.b, 1);");
        assert_eq!(lower_method_calls("a.fn();", false), "fn(a);");
        assert_eq!(lower_this_keyword("return *this; this->x;"), "return this_; this_.x;");
    }

    #[test]
    fn structured_binding_and_forward_decl() {
        let mut errors = Vec::new();
        let out = lower_structured_binding(
            "auto [a, b] = fn();",
            "S",
            &[("int".into(), "x".into()), ("float".into(), "y".into())],
            0,
            &mut errors,
        );
        assert_eq!(out, "S _u0 = fn();int a=_u0.x;float b=_u0.y;");
        let out = lower_method_forward_declaration(
            "#pragma member_forward_decl A\nvoid _f(A this_);\nstruct A { int x; };\n",
            &mut errors,
        );
        assert!(out.contains("#ifndef GPU_METAL\nvoid _f(A this_);"), "{out}");
        assert!(errors.is_empty(), "{errors:?}");
    }
}
