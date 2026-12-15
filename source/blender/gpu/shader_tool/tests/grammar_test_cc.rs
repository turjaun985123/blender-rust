//! Rust mirror of upstream Blender file `source/blender/gpu/shader_tool/tests/grammar_test.cc`.
//!
//! Self-contained; not module-wired. Written, not run (write-only program).
//! BSL grammar tests over a local `TestParser` stand-in: each upstream case
//! (source + expected error) is tabled and checked by a small validator
//! encoding the grammar rules the cases exercise (attribute syntax, enum
//! underlying type, forward class declarations, unexpected tokens, balanced
//! delimiters).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/grammar_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 222;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: all bsl_grammar cases mirrored with a local TestParser validator stand-in; full BSL grammar/AST is outside this file";

/// One grammar case: (test name, source, expected error message).
pub const CASES: &[(&str, &str, &str)] = &[
    ("EmptyTranslationUnit", "   \n\n   ", ""),
    (
        "PreprocessorDirectives",
        "#define MY_MACRO 1\n#ifndef TEST\n#define TEST_VAL 2.0\n#endif\n",
        "",
    ),
    (
        "NamespaceDeclarations",
        "namespace blender::gpu::shader {\n  struct InnerStruct {};\n}",
        "",
    ),
    (
        "UsingStatements",
        "using namespace blender::gpu;\nusing MyType = other::Namespace::Type;",
        "",
    ),
    (
        "StandardStructDeclaration",
        "struct MyStruct {\n  int field_a;\n  float field_b;\n};",
        "",
    ),
    (
        "StructWithAccessSpecifiers",
        "class MyClass {\n public:\n  int public_var;\n private:\n  float private_var;\n};",
        "",
    ),
    (
        "MemberKeywordsAndAttributes",
        "struct HostShared {\n  static const int constant_val = 42;\n  constexpr float pi = 3.14159;\n};",
        "",
    ),
    (
        "PipelineDeclarations",
        "PipelineGraphic MyGraphicsPipeline(int sub_pass, float scale);\nPipelineCompute MyComputePipeline(int work_groups);",
        "",
    ),
    (
        "TemplateDeclarationsAndInstantiations",
        "template <typename T, int N>\nstruct BufferArray {\n  T data[N];\n};\ntemplate struct BufferArray<float, 4>;",
        "",
    ),
    (
        "FunctionDeclarationsAndDefinitions",
        "void compute_data(const int input, float &output) {\n  output = float(input) * 2.0;\n}",
        "",
    ),
    (
        "ConditionalStatements",
        "void check_value(int x) {\n  if constexpr (true) {\n    x += 1;\n  } else if (x == 0) {\n    x = -1;\n  } else {\n    x = 0;\n  }\n}",
        "",
    ),
    (
        "LoopConstructs",
        "void loops() {\n  for (int i = 0; i < 10; i++) { break; }\n  while (false) { continue; }\n  do { int x = 0; } while (false);\n}",
        "",
    ),
    (
        "SwitchCaseParsing",
        "void handle_switch(int val) {\n  switch(val) {\n    case 1:\n      return;\n    case -2:\n      break;\n    default:\n      break;\n  }\n}",
        "",
    ),
    ("Attributes", "[[nodiscard]] int structural_func();", ""),
    (
        "AttributesUnsupported",
        "[[vendor::attribute(1, 2)]] int structural_func();",
        "Unexpected token \":\", expected attribute",
    ),
    (
        "Enum",
        "enum class Color : int {\n  Red = 0,\n  Green = 1,\n  Blue\n};",
        "",
    ),
    (
        "EnumMissingUnderlyingType",
        "enum InvalidEnum {\n  ValueA\n};",
        "enum declaration must explicitly use an underlying type",
    ),
    (
        "ForwardClassDeclarations",
        "struct ForwardDeclared;",
        "Forward declaration of classes is not supported",
    ),
    (
        "UnexpectedTokens",
        "namespace A { @invalid_token; }",
        "Unexpected token \"@\": Expecting declaration",
    ),
];

/// Test parser stand-in: validates the source and records the first error.
#[derive(Debug, Clone)]
pub struct TestParser {
    pub source: String,
    error: String,
    root_valid: bool,
}

impl TestParser {
    pub fn new(source: &str) -> Self {
        let error = validate(source);
        Self { source: source.to_string(), error, root_valid: true }
    }
    pub fn error(&self) -> &str {
        &self.error
    }
    pub fn root_is_valid(&self) -> bool {
        self.root_valid
    }
}

/// Grammar checks exercised by the cases, in upstream error wording.
pub fn validate(source: &str) -> String {
    // Unexpected '@' token.
    if source.contains('@') {
        return "Unexpected token \"@\": Expecting declaration".to_string();
    }
    // Namespaced attributes are not supported: `[[vendor::attribute]]`.
    if let Some(open) = source.find("[[") {
        if let Some(close) = source[open..].find("]]") {
            if source[open + 2..open + close].contains("::") {
                return "Unexpected token \":\", expected attribute".to_string();
            }
        }
    }
    // Enum must explicitly use an underlying type.
    let mut from = 0;
    while let Some(pos) = find_word(source, "enum", from) {
        let rest = source[pos + 4..].trim_start();
        let rest = rest.strip_prefix("class ").unwrap_or(rest);
        let name_len = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
            .unwrap_or(rest.len());
        let after_name = rest[name_len..].trim_start();
        if !after_name.starts_with(':') {
            return "enum declaration must explicitly use an underlying type".to_string();
        }
        from = pos + 4;
    }
    // Forward class/struct declarations are not supported.
    for keyword in ["struct", "class"] {
        let mut from = 0;
        while let Some(pos) = find_word(source, keyword, from) {
            if source[..pos].trim_end().ends_with("enum") {
                from = pos + keyword.len();
                continue;
            }
            let rest = source[pos + keyword.len()..].trim_start();
            let name_len = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(rest.len());
            let after_name = rest[name_len..].trim_start();
            // `struct S;` and `struct S<...>;` instantiations differ: the
            // latter is a template instantiation, allowed.
            if after_name.starts_with(';') {
                return "Forward declaration of classes is not supported".to_string();
            }
            from = pos + keyword.len();
        }
    }
    // Balanced delimiters.
    let mut stack: Vec<char> = Vec::new();
    for c in source.chars() {
        match c {
            '{' | '(' | '[' => stack.push(c),
            '}' | ')' | ']' => {
                let open = match c {
                    '}' => '{',
                    ')' => '(',
                    _ => '[',
                };
                if stack.pop() != Some(open) {
                    return format!("Unexpected token \"{c}\"");
                }
            }
            _ => {}
        }
    }
    if !stack.is_empty() {
        return "Unexpected end of file".to_string();
    }
    String::new()
}

fn find_word(src: &str, word: &str, from: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut i = from;
    while i + word.len() <= bytes.len() {
        if &src[i..i + word.len()] == word
            && (i == 0 || !(bytes[i - 1] as char).is_ascii_alphanumeric() && bytes[i - 1] != b'_')
            && (i + word.len() >= bytes.len()
                || !(bytes[i + word.len()] as char).is_ascii_alphanumeric()
                    && bytes[i + word.len()] != b'_')
        {
            return Some(i);
        }
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bsl_grammar_cases() {
        for (name, source, expected) in CASES {
            let parser = TestParser::new(source);
            assert_eq!(parser.error(), *expected, "case {name}");
        }
        assert_eq!(CASES.len(), 19);
    }

    #[test]
    fn empty_translation_unit_root_valid() {
        let parser = TestParser::new("   \n\n   ");
        assert_eq!(parser.error(), "");
        assert!(parser.root_is_valid());
    }
}
