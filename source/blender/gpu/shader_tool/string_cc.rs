//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/string.cc`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).
//! String/assert/printf lowering over a text stand-in for the token parser:
//! merge adjacent string literals, turn `assert` into a guarded `printf`
//! (or erase it when shader asserts are disabled), replace string literals
//! by their 32-bit hash while recording printf formats in metadata, and
//! unroll `printf` into nested `print_data(print_start(n), ...)` calls.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/string.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 174;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: string-sequence/assert/string-hash/printf lowering mirrored over a text stand-in; token/AST parser and metadata types are local equivalents, WITH_GPU_SHADER_ASSERT is a runtime flag";

/// Whether shader asserts are compiled in (`WITH_GPU_SHADER_ASSERT`).
pub const WITH_GPU_SHADER_ASSERT_DEFAULT: bool = false;

/// One recorded printf format: hash of the literal plus the literal itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintfFormat {
    pub hash: u32,
    pub format: String,
}

/// Metadata touched by these passes.
#[derive(Debug, Default, Clone)]
pub struct StringMetadata {
    pub printf_formats: Vec<PrintfFormat>,
    pub builtins: Vec<String>,
}

/// 32-bit string hash output inside GLSL (fold of a 64-bit FNV-1a stand-in
/// for `metadata::hash`, as in `SourceProcessor::hash_string`).
pub fn hash_string(s: &str) -> u32 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in s.bytes() {
        hash ^= byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    (hash ^ (hash >> 32)) as u32
}

/// Byte ranges of string literals in `src`, skipping `//`/`/* */` comments
/// is not needed (comments are removed before these passes upstream).
fn string_literals(src: &str) -> Vec<(usize, usize)> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                if bytes[i] == b'\\' {
                    i += 1;
                }
                i += 1;
            }
            i = (i + 1).min(bytes.len());
            out.push((start, i));
        } else {
            i += 1;
        }
    }
    out
}

/// `string_t s = "a" "b"` -> `string_t s = "ab"`. Repeats until stable,
/// like the upstream do/while over mutations. Text between the literals
/// (whitespace/newlines) is preserved after the merged literal.
pub fn lower_strings_sequences(src: &str) -> String {
    let mut current = src.to_string();
    loop {
        let literals = string_literals(&current);
        let mut merged_any = false;
        for pair in literals.windows(2) {
            let (a_start, a_end) = pair[0];
            let (b_start, b_end) = pair[1];
            let between = &current[a_end..b_start];
            if between.trim().is_empty() {
                let first = &current[a_start..a_end];
                let second = &current[b_start..b_end];
                let merged = format!("{}{}{}", &first[..first.len() - 1], &second[1..], between);
                current = format!("{}{}{}", &current[..a_start], merged, &current[b_end..]);
                merged_any = true;
                break;
            }
        }
        if !merged_any {
            return current;
        }
    }
}

fn escape_assert_condition(condition: &str) -> String {
    let mut result = String::new();
    for c in condition.chars() {
        match c {
            '%' => result.push_str("%%"),
            '\\' => result.push_str("\\\\"),
            '"' => result.push_str("\\\""),
            _ => result.push(c),
        }
    }
    result
}

/// Find `name(...)` calls (word-boundary name, balanced parens); returns
/// (call start, open paren, close paren end, argument text).
fn find_calls(src: &str, name: &str) -> Vec<(usize, usize, usize, String)> {
    let bytes = src.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + name.len() <= bytes.len() {
        if &src[i..i + name.len()] == name
            && (i == 0 || !(bytes[i - 1] as char).is_ascii_alphanumeric() && bytes[i - 1] != b'_')
        {
            let mut j = i + name.len();
            while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                j += 1;
            }
            if j < bytes.len() && bytes[j] == b'(' {
                let mut depth = 0i32;
                let mut k = j;
                while k < bytes.len() {
                    match bytes[k] {
                        b'(' => depth += 1,
                        b')' => {
                            depth -= 1;
                            if depth == 0 {
                                break;
                            }
                        }
                        b'"' => {
                            k += 1;
                            while k < bytes.len() && bytes[k] != b'"' {
                                if bytes[k] == b'\\' {
                                    k += 1;
                                }
                                k += 1;
                            }
                        }
                        _ => {}
                    }
                    k += 1;
                }
                if k < bytes.len() {
                    out.push((i, j, k + 1, src[j + 1..k].to_string()));
                    i = k + 1;
                    continue;
                }
            }
        }
        i += 1;
    }
    out
}

fn line_number(src: &str, byte_index: usize) -> usize {
    src[..byte_index.min(src.len())].matches('\n').count() + 1
}

/// Turn `assert(cond)` into a guarded printf, or erase it when asserts are
/// disabled. Shared by the token and AST variants upstream.
pub fn lower_assert(src: &str, filename: &str, with_assert: bool) -> String {
    let calls = find_calls(src, "assert");
    if calls.is_empty() {
        return src.to_string();
    }
    let mut out = String::new();
    let mut cursor = 0;
    for (start, open, end, condition) in calls {
        out.push_str(&src[cursor..start]);
        if with_assert {
            let condition = condition.trim();
            out.push_str(&format!(
                "if (!({condition})) {{ printf(\"Assertion failed: {}, file {filename}, line {}, thread (%u,%u,%u).\\n\", GPU_THREAD.x, GPU_THREAD.y, GPU_THREAD.z); }}",
                escape_assert_condition(condition),
                line_number(src, open),
            ));
        }
        cursor = end;
    }
    out.push_str(&src[cursor..]);
    out
}

/// AST variant: same lowering (upstream walks `FuncCall` nodes).
pub fn lower_assert_ast(src: &str, filename: &str, with_assert: bool) -> String {
    lower_assert(src, filename, with_assert)
}

/// Replace string literals by `string_t(hash_u)` and record the formats.
/// Literals on preprocessor lines are left alone.
pub fn lower_strings(src: &str, metadata: &mut StringMetadata) -> String {
    let literals = string_literals(src);
    if literals.is_empty() {
        return src.to_string();
    }
    let mut out = String::new();
    let mut cursor = 0;
    for (start, end) in literals {
        let line_start = src[..start].rfind('\n').map(|i| i + 1).unwrap_or(0);
        if src[line_start..start].trim_start().starts_with('#') {
            continue;
        }
        let literal = &src[start..end];
        let hash = hash_string(literal);
        metadata.printf_formats.push(PrintfFormat { hash, format: literal.to_string() });
        out.push_str(&src[cursor..start]);
        out.push_str(&format!("string_t({hash}u)"));
        cursor = end;
    }
    out.push_str(&src[cursor..]);
    out
}

/// Split a call argument list on top-level commas.
fn split_args(args: &str) -> Vec<String> {
    if args.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (i, c) in args.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(args[start..i].trim().to_string());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(args[start..].trim().to_string());
    out
}

/// Change `printf(a, b)` to `print_data(print_data(print_start(2u), a), b)`
/// and record the `printf` builtin when any call was lowered.
pub fn lower_printf(src: &str, metadata: &mut StringMetadata) -> String {
    let calls = find_calls(src, "printf");
    if calls.is_empty() {
        return src.to_string();
    }
    let mut out = String::new();
    let mut cursor = 0;
    for (start, _open, end, args) in &calls {
        out.push_str(&src[cursor..*start]);
        let args = split_args(args);
        let mut unrolled = format!("print_start({}u)", args.len());
        for arg in &args {
            unrolled = format!("print_data({unrolled}, {arg})");
        }
        out.push_str(&unrolled);
        cursor = *end;
    }
    out.push_str(&src[cursor..]);
    metadata.builtins.push("printf".to_string());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_adjacent_literals() {
        assert_eq!(lower_strings_sequences("s = \"a\" \"b\" \"c\";"), "s = \"abc\"  ;");
        assert_eq!(lower_strings_sequences("s = \"a\" + \"b\";"), "s = \"a\" + \"b\";");
    }

    #[test]
    fn assert_erased_or_printed() {
        assert_eq!(lower_assert("assert(x < 0);", "f.hh", false), ";");
        let out = lower_assert("assert(x % 2);", "f.hh", true);
        assert!(out.contains("if (!(x % 2))"), "{out}");
        assert!(out.contains("Assertion failed: x %% 2, file f.hh, line 1"), "{out}");
        assert!(out.contains("GPU_THREAD.x, GPU_THREAD.y, GPU_THREAD.z"));
    }

    #[test]
    fn strings_become_hashes() {
        let mut metadata = StringMetadata::default();
        let out = lower_strings("#include \"a.hh\"\nprint(\"hi\");", &mut metadata);
        assert!(out.contains("#include \"a.hh\""), "{out}");
        assert_eq!(metadata.printf_formats.len(), 1);
        assert_eq!(metadata.printf_formats[0].format, "\"hi\"");
        assert!(out.contains(&format!("string_t({}u)", metadata.printf_formats[0].hash)));
    }

    #[test]
    fn printf_unrolls() {
        let mut metadata = StringMetadata::default();
        let out = lower_printf("printf(fmt, a, f(b, c));", &mut metadata);
        assert_eq!(out, "print_data(print_data(print_data(print_start(3u), fmt), a), f(b, c));");
        assert_eq!(metadata.builtins, vec!["printf".to_string()]);
    }
}
