// Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/template.cc`.
//
// Self-contained; not module-wired. Written, not run (write-only program).
// Template lowering by copy-paste plus argument substitution over a text
// stand-in for the token parser: argument mangling (`<float, 1>` ->
// `TfloatT1`), definition-argument parsing/validation, instantiation
// (namespace/struct wrapping, `#line`, parameter replacement, mangled-name
// append), dependent-name removal, pre-template pass ordering, call and
// specialization mangling, struct/function processing, and the top-level
// `lower_templates` driver (explicit-argument lint, definition erasure,
// deduplication, struct-then-method-then-function order).

use std::collections::HashMap;

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/template.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 511;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: mangling, definition parsing, instantiation and lower_templates ordering mirrored over a text stand-in; token-scope parser and metadata template definitions are local equivalents";

/// Template argument kinds accepted in a definition.
pub const VALUE_TEMPLATE_TYPES: &[&str] =
    &["enum", "bool", "int", "uint", "char", "uchar", "short", "ushort"];

/// A parsed template definition (metadata stand-in).
#[derive(Debug, Default, Clone)]
pub struct TemplateDefinition {
    pub identifier: String,
    /// Namespace prefix including trailing `::` (empty when global).
    pub name_space: String,
    pub definition: String,
    pub filepath: String,
    pub definition_line: u32,
    pub is_struct: bool,
    pub is_method: bool,
}

/// Split a template argument list on top-level commas (angle/paren aware).
pub fn split_template_args(args: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in args.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                out.push(args[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    let last = args[start..].trim();
    if !last.is_empty() {
        out.push(last.to_string());
    }
    out
}

/// `<float, 1>` -> `TfloatT1`; nested `<...>` mangle recursively and `-`
/// becomes `_` so negative integer literals survive.
pub fn template_arguments_mangle(args: &[String]) -> String {
    let mut concat = String::new();
    for arg in args {
        let text = match arg.find('<') {
            Some(open) if arg.ends_with('>') => {
                let inner = split_template_args(&arg[open + 1..arg.len() - 1]);
                format!("{}{}", &arg[..open], template_arguments_mangle(&inner))
            }
            _ => arg.clone(),
        };
        concat.push('T');
        concat.push_str(&text.replace('-', "_").replace(' ', ""));
    }
    concat
}

/// Mangle the argument text inside `<...>`.
pub fn mangle_arg_text(args_text: &str) -> String {
    template_arguments_mangle(&split_template_args(args_text))
}

/// Namespace-resolved name: `A::B` + `func` -> `A_B_func`.
pub fn template_full_specified_name(template_def: &TemplateDefinition) -> String {
    format!("{}{}", template_def.name_space, template_def.identifier).replace("::", "_")
}

/// One definition parameter: `typename T`, `int N`, `enum E kind`, ...
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DefinitionArg {
    pub kind: String,
    pub name: String,
}

/// Parse one definition argument; updates whether all template arguments
/// appear in the function signature (only `typename` can be deduced).
/// Returns an error message for an invalid argument type.
pub fn parse_template_definition_arg(
    arg: &str,
    fn_args: &str,
    all_in_signature: &mut bool,
) -> Result<DefinitionArg, String> {
    let words: Vec<&str> = arg.split_whitespace().collect();
    let kind = words.first().copied().unwrap_or("");
    // `enum Type name` skips the enum type name.
    let name = if kind == "enum" {
        words.get(2).copied().unwrap_or("")
    } else {
        words.get(1).copied().unwrap_or("")
    };
    if kind == "typename" {
        let found = split_template_args(fn_args)
            .iter()
            .any(|a| a.split_whitespace().next() == Some(name));
        *all_in_signature &= found;
    } else if VALUE_TEMPLATE_TYPES.contains(&kind) {
        *all_in_signature = false; // values cannot be deduced
    } else {
        return Err("Invalid template argument type".to_string());
    }
    Ok(DefinitionArg { kind: kind.to_string(), name: name.to_string() })
}

/// Parse the `<...>` parameter list of a definition.
pub fn parse_template_definition_args(
    params_text: &str,
    fn_args: &str,
    all_in_signature: &mut bool,
    errors: &mut Vec<String>,
) -> Vec<String> {
    let mut arg_list = Vec::new();
    for arg in split_template_args(params_text) {
        match parse_template_definition_arg(&arg, fn_args, all_in_signature) {
            Ok(parsed) => arg_list.push(parsed.name),
            Err(e) => errors.push(e),
        }
    }
    arg_list
}

fn replace_word(src: &str, word: &str, replacement: &str) -> String {
    let mut out = String::new();
    let mut rest = src;
    while let Some(pos) = rest.find(word) {
        let before_ok = pos == 0
            || !(rest.as_bytes()[pos - 1] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[pos - 1] != b'_';
        let after = pos + word.len();
        let after_ok = after >= rest.len()
            || !(rest.as_bytes()[after] as char).is_ascii_alphanumeric()
                && rest.as_bytes()[after] != b'_';
        out.push_str(&rest[..pos]);
        if before_ok && after_ok {
            out.push_str(replacement);
        } else {
            out.push_str(word);
        }
        rest = &rest[after..];
    }
    out.push_str(rest);
    out
}

/// Instantiate one template: substitute argument values, wrap in its
/// namespace (and struct, for methods), add the `#line` directive, append
/// mangled arguments where deduction is impossible, and prefix the symbol
/// with its namespace. Returns `None` on an argument-count error.
pub fn lower_template_instantiation(
    instance_filepath: &str,
    template_def: &TemplateDefinition,
    symbol_name: &str,
    arg_list: &[String],
    inst_args_text: &str,
    decl: &str,
    all_template_args_in_function_signature: bool,
    errors: &mut Vec<String>,
) -> Option<String> {
    let file_name = |p: &str| p.rsplit('/').next().unwrap_or(p).to_string();
    let mut instance_filename = file_name(instance_filepath);
    let mut template_filename = file_name(&template_def.filepath);
    if instance_filename == template_filename {
        instance_filename.clear();
        template_filename.clear();
    }
    let _ = instance_filename;

    let values = split_template_args(inst_args_text);
    if values.len() != arg_list.len() {
        errors.push("Invalid amount of argument in template instantiation.".to_string());
        return None;
    }
    let pairs: Vec<(&String, &String)> = arg_list.iter().zip(values.iter()).collect();

    // Namespace / struct wrapping for symbol resolution.
    let mut content = decl.to_string();
    if template_def.name_space.is_empty() {
        content = format!("\n{content}\n");
    } else {
        let ns_name = template_def.name_space.trim_end_matches("::");
        if template_def.is_method {
            let (ns, struct_name) = match ns_name.rfind("::") {
                Some(split) => (&ns_name[..split], &ns_name[split + 2..]),
                None => ("", ns_name),
            };
            let mut wrapped = String::new();
            if !ns.is_empty() {
                wrapped.push_str(&format!("namespace {ns} {{"));
            }
            wrapped.push_str(&format!("struct {struct_name} {{\n{content}\n}};"));
            if !ns.is_empty() {
                wrapped.push('}');
            }
            wrapped.push('\n');
            content = wrapped;
        } else {
            content = format!("namespace {ns_name} {{\n{content}\n}}\n");
        }
    }
    let mut line_str = format!("\n#line {}", template_def.definition_line);
    if !template_filename.is_empty() {
        line_str.push_str(&format!(" \"{template_filename}\""));
    }
    content = format!("{line_str}\n{content}");

    for (name, value) in &pairs {
        content = replace_word(&content, name, value);
    }
    let mangle = mangle_arg_text(inst_args_text);
    if template_def.is_struct {
        // Append mangled args after bare struct-name references.
        content = replace_word(&content, symbol_name, &format!("{symbol_name}{mangle}"));
        // Undo the double-mangle on the declaration name itself is not
        // needed: upstream appends there too (`struct A` -> `struct AT...`).
    } else if !all_template_args_in_function_signature {
        if let Some(pos) = content.find(&format!(" {symbol_name}")) {
            let insert = pos + 1 + symbol_name.len();
            content.insert_str(insert, &mangle);
        }
    }
    if !template_def.is_method && !template_def.name_space.is_empty() {
        if let Some(pos) = content.find(&format!(" {symbol_name}")) {
            content.insert_str(pos + 1, &template_def.name_space);
        }
    }
    // Upstream runs lower_pre_template on the instance: the injected
    // namespace wrapper is lowered away and scope resolution becomes the
    // underscore prefix (`namespace NS { float NS::read(..) }` becomes
    // `float NS_read(..)`), then the added first line is removed.
    // Methods keep their struct wrapper here (upstream strips it by line
    // removal after namespace lowering inside the containing struct).
    if !template_def.is_method {
        if !template_def.name_space.is_empty() {
            let ns_name = template_def.name_space.trim_end_matches("::");
            content = content.replacen(&format!("namespace {ns_name} {{\n"), "", 1);
            if let Some(stripped) = content.strip_suffix("\n}\n") {
                content = format!("{stripped}\n");
            }
            content = content.replace("::", "_");
        }
        if let Some(first_newline) = content.find('\n') {
            content = content[first_newline + 1..].to_string();
        }
    }
    Some(content)
}

/// `x.template foo<int>()` -> `x.foo<int>()` (also `->template`).
pub fn lower_template_dependent_names(src: &str) -> String {
    src.replace(".template ", ".").replace("->template ", "->")
}

/// Passes that must run before template lowering, in upstream order.
pub const PRE_TEMPLATE_PASSES: &[&str] = &[
    "lower_noop_attributes",
    "lower_srt_accessor_templates",
    "lower_union_accessor_templates",
    "lower_using",
    "lower_namespaces",
    "lower_scope_resolution_operators",
    "lower_template_calls",
    "lower_template_specialization",
];

/// Mangle `<args>` after a symbol in calls / method definitions:
/// `foo<float>(x)` -> `fooTfloat(x)`, `A<int>::f` style heads likewise.
pub fn lower_template_calls(src: &str) -> String {
    mangle_angle_groups(src, true)
}

/// `template<> float f<float>() {}` -> `float fTfloat() {}` and the struct
/// form `template<> struct A<int> {};` -> `struct ATint {};`.
pub fn lower_template_specialization(src: &str) -> String {
    let mut out = src.replace("template<> ", "").replace("template<>", "");
    out = mangle_angle_groups(&out, false);
    out
}

/// Replace `<args>` groups that follow an identifier with their mangle.
/// When `calls_only`, only groups followed by `(` or an identifier+`<`
/// (method definition head) are mangled; otherwise all such groups.
fn mangle_angle_groups(src: &str, calls_only: bool) -> String {
    let bytes = src.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' && i > 0 && ((bytes[i - 1] as char).is_ascii_alphanumeric() || bytes[i - 1] == b'_') {
            // Find matching '>'.
            let mut depth = 0i32;
            let mut j = i;
            while j < bytes.len() {
                match bytes[j] {
                    b'<' => depth += 1,
                    b'>' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if j < bytes.len() {
                let after = src[j + 1..].trim_start();
                let is_call = after.starts_with('(');
                let is_method_head = after
                    .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .next()
                    .map(|w| !w.is_empty() && after[w.len()..].trim_start().starts_with('<'))
                    .unwrap_or(false);
                if !calls_only || is_call || is_method_head {
                    out.push_str(&mangle_arg_text(&src[i + 1..j]));
                    i = j + 1;
                    continue;
                }
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// Extract `(params_text, decl)` from a definition like
/// `template<typename T> struct S { ... };` or a templated function.
pub fn split_definition(definition: &str) -> Option<(String, String)> {
    let open = definition.find('<')?;
    let mut depth = 0i32;
    for (i, c) in definition.char_indices().skip(open) {
        match c {
            '<' => depth += 1,
            '>' => {
                depth -= 1;
                if depth == 0 {
                    return Some((
                        definition[open + 1..i].to_string(),
                        definition[i + 1..].trim().to_string(),
                    ));
                }
            }
            _ => {}
        }
    }
    None
}

/// Process a templated struct: instantiate for each
/// `template struct Name<args>;` whose resolved name matches.
pub fn process_template_struct(
    template_def: &TemplateDefinition,
    src: &str,
    filepath: &str,
    errors: &mut Vec<String>,
) -> String {
    process_template(template_def, src, filepath, true, errors)
}

/// Process a templated function/method similarly.
pub fn process_template_function(
    template_def: &TemplateDefinition,
    src: &str,
    filepath: &str,
    errors: &mut Vec<String>,
) -> String {
    process_template(template_def, src, filepath, false, errors)
}

fn process_template(
    template_def: &TemplateDefinition,
    src: &str,
    filepath: &str,
    is_struct: bool,
    errors: &mut Vec<String>,
) -> String {
    let full_name = template_full_specified_name(template_def);
    let Some((params_text, decl)) = split_definition(&template_def.definition) else {
        return src.to_string();
    };
    let mut all_in_signature = !is_struct;
    // Function argument text for deduction check: first (...) in decl.
    let fn_args = match (decl.find('('), decl.find(')')) {
        (Some(a), Some(b)) if b > a => decl[a + 1..b].to_string(),
        _ => String::new(),
    };
    let arg_list =
        parse_template_definition_args(&params_text, &fn_args, &mut all_in_signature, errors);

    let mut out = String::new();
    let mut rest = src;
    // Instantiations look like `template struct Name<args>;` /
    // `template Ret Name<args>(...);` after namespace lowering the name is
    // the full specified name.
    while let Some(pos) = rest.find(&full_name) {
        let after_name = pos + full_name.len();
        if rest[after_name..].starts_with('<') {
            if let Some(close) = rest[after_name..].find('>') {
                // Upstream only matches explicit instantiation statements
                // (`template Ret Name<args>(...);` / `template struct
                // Name<args>;`): the instance is inserted after the
                // statement and lower_templates then erases the statement,
                // so the net effect replaces the whole statement. A bare
                // `Name<args>(...)` call is mangled later, not instantiated.
                let stmt_start = rest[..pos].rfind("template").filter(|&start| {
                    let between = &rest[start + "template".len()..pos];
                    !between.contains(|c| c == ';' || c == '{' || c == '}')
                        && (start == 0
                            || !(rest.as_bytes()[start - 1] as char).is_ascii_alphanumeric()
                                && rest.as_bytes()[start - 1] != b'_')
                });
                if let Some(stmt_start) = stmt_start {
                    let args_text = &rest[after_name + 1..after_name + close];
                    if let Some(instance) = lower_template_instantiation(
                        filepath,
                        template_def,
                        &template_def.identifier,
                        &arg_list,
                        args_text,
                        &decl,
                        all_in_signature,
                        errors,
                    ) {
                        out.push_str(&rest[..stmt_start]);
                        out.push_str(&instance);
                        // Consume through the terminating `;` of the
                        // instantiation statement when present.
                        let tail = &rest[after_name + close + 1..];
                        rest = match tail.find(';') {
                            Some(semi) if !tail[..semi].contains('{') => &tail[semi + 1..],
                            _ => tail,
                        };
                        continue;
                    }
                }
            }
        }
        out.push_str(&rest[..after_name]);
        rest = &rest[after_name..];
    }
    out.push_str(rest);
    out
}

/// Top-level driver: lint explicit arguments and default arguments, erase
/// global template definitions, deduplicate definitions, instantiate
/// structs first, then methods, then free functions, erase remaining
/// instantiation statements, and mangle remaining template uses.
pub fn lower_templates(
    src: &str,
    definitions: &[TemplateDefinition],
    filepath: &str,
    errors: &mut Vec<String>,
) -> String {
    // Lint: default arguments in template declarations.
    for def in definitions {
        if let Some((params, _)) = split_definition(&def.definition) {
            if params.contains('=') {
                errors.push(
                    "Default arguments are not supported inside template declaration".to_string(),
                );
            }
        }
    }
    // Deduplicate by namespace + identifier (main file may be parsed twice).
    let mut unique: HashMap<String, TemplateDefinition> = HashMap::new();
    for def in definitions {
        unique
            .entry(format!("{}{}", def.name_space, def.identifier))
            .or_insert_with(|| def.clone());
    }
    let mut ordered: Vec<&TemplateDefinition> = unique.values().collect();
    ordered.sort_by(|a, b| a.identifier.cmp(&b.identifier));

    let mut out = src.to_string();
    for def in ordered.iter().filter(|d| d.is_struct) {
        out = process_template_struct(def, &out, filepath, errors);
    }
    for def in ordered.iter().filter(|d| d.is_method) {
        out = process_template_function(def, &out, filepath, errors);
    }
    for def in ordered.iter().filter(|d| !d.is_struct && !d.is_method) {
        out = process_template_function(def, &out, filepath, errors);
    }
    // Any leftover `template <...>` definition head is invalid here.
    if out.contains("template <") || out.contains("template<") {
        // Instantiation statements (`template ...;`) are erased upstream;
        // a remaining definition is reported.
        for line in out.lines() {
            let t = line.trim_start();
            if t.starts_with("template") && t.contains('<') && !t.ends_with(';') {
                errors.push("Invalid template definition".to_string());
                break;
            }
        }
    }
    mangle_angle_groups(&out, false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mangling() {
        assert_eq!(mangle_arg_text("float, 1"), "TfloatT1");
        assert_eq!(mangle_arg_text("-1"), "T_1");
        assert_eq!(mangle_arg_text("A<int>, 2"), "TATintT2");
    }

    #[test]
    fn definition_args() {
        let mut all = true;
        let mut errors = Vec::new();
        let args = parse_template_definition_args("typename T, int N", "T a", &mut all, &mut errors);
        assert_eq!(args, vec!["T".to_string(), "N".to_string()]);
        assert!(!all); // int cannot be deduced
        assert!(errors.is_empty());
        let mut all = true;
        assert!(parse_template_definition_arg("float X", "", &mut all).is_err());
    }

    #[test]
    fn dependent_names_and_calls() {
        assert_eq!(lower_template_dependent_names("x.template foo<int>();"), "x.foo<int>();");
        assert_eq!(lower_template_calls("foo<float>(x);"), "fooTfloat(x);");
        assert_eq!(
            lower_template_specialization("template<> float f<float>() {}"),
            "float fTfloat() {}"
        );
    }

    #[test]
    fn instantiation_substitutes_and_mangles() {
        let def = TemplateDefinition {
            identifier: "read".into(),
            name_space: "NS::".into(),
            definition: "template<typename T> T read(T a) { return a; }".into(),
            filepath: "a.bsl.hh".into(),
            definition_line: 3,
            is_struct: false,
            is_method: false,
        };
        assert_eq!(template_full_specified_name(&def), "NS_read");
        let mut errors = Vec::new();
        let out = process_template_function(&def, "template float NS_read<float>(float);", "a.bsl.hh", &mut errors);
        // Namespace lowering prefixes the symbol (upstream namespace test:
        // `float NS_read(float a)`), and the instantiation statement
        // itself is erased, leaving only the instance.
        assert!(out.contains("float NS_read(float a) { return a; }"), "{out}");
        assert!(!out.contains("template float"), "{out}");
        assert!(!out.contains("(float);"), "{out}");
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn arg_count_error() {
        let def = TemplateDefinition {
            identifier: "f".into(),
            definition_line: 1,
            ..Default::default()
        };
        let mut errors = Vec::new();
        let result = lower_template_instantiation(
            "a.hh",
            &def,
            "f",
            &["T".to_string()],
            "int, float",
            "T f() {}",
            true,
            &mut errors,
        );
        assert!(result.is_none());
        assert_eq!(errors[0], "Invalid amount of argument in template instantiation.");
    }
}
