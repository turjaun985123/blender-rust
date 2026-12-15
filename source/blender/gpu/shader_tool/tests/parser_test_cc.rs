//! Rust mirror of upstream test file `source/blender/gpu/shader_tool/tests/parser_test.cc`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/parser_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 240;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: every TEST case, named input/expect string, string literal and assertion statement preserved as data with #[cfg(test)] mirrors; SourceProcessor execution not wired in this self-contained file";

pub const TEST_CASE_COUNT: usize = 3;
pub const ASSERTION_COUNT: usize = 21;
pub const LOCAL_HELPERS: &[&str] = &[];

/// One upstream TEST case, preserved as data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestCase {
    pub suite: &'static str,
    pub name: &'static str,
    /// Named string variables in declaration order (input / expect / scopes / ...).
    pub named_strings: &'static [(&'static str, &'static str)],
    /// Every string literal in the case body, in order.
    pub literals: &'static [&'static str],
    /// Assertion statements (EXPECT_* / ASSERT_*), whitespace-normalized;
    /// raw-string bodies are summarized by length since the full text is
    /// already preserved in `named_strings` / `literals`.
    pub assertions: &'static [&'static str],
    /// Processor entry-point calls used by the case.
    pub calls: &'static [&'static str],
}

pub const TEST_CASES: &[TestCase] = &[
    TestCase {
        suite: "shader_tool", name: "Parser",
        named_strings: &[
            ("input", "\n1;\n1.0;\n2e10;\n2e10f;\n2.e10f;\n2.0e-1f;\n2.0e-1;\n2.0e-1f;\n0xFF;\n0xFFu;\n0+8;\n"),
            ("expect", "\n1;1;1;1;1;1;1;1;1;1;1+1;"),
            ("input", "\n[[a(0,1,b), c, d(t)]]\n"),
            ("expect", "\n[[A(1,1,A),A,A(A)]]"),
            ("scopes", "GABbcmmmbbcm"),
            ("input", "\ntemplate<typename F>;\ntemplate<test<>>;\ntemplate<>;\ntemplate test<1, 2>;\na << b;\na >> b;\na >= b;\na == b;\na <= b;\na <<= b;\na >>= b;\n"),
            ("expect", "\nt<BA>;t<A<>>;t<>;tA<1,1>;AwA;AWA;AGA;AEA;ALA;A5A;A6A;"),
            ("input", "\nstruct T {\n    int t = 1;\n};\nclass B {\n    T t;\n};\n"),
            ("expect", "\nsA{AA=1;};SA{AA;};"),
            ("input", "\na /* Comment */\n//\na\n/* //\n*/\na\n// a\na\n"),
            ("expect", "\nAZZAZAZA"),
            ("input", "\nnamespace T {}\nnamespace T::U::V {}\n"),
            ("expect", "\nnA{}nA::A::A{}"),
            ("expect_scopes", "GNN"),
            ("input", "\nvoid f(int t = 0) {\n  int i = 0, u = 2, v = {1.0f};\n  {\n    v = i = u, v++;\n    if (v == i) {\n      return;\n    }\n  }\n}\n"),
            ("expect", "\nAA(AA=1){AA=1,A=1,A={1};{A=A=A,AP;i(AEA){r;}}}"),
            ("input", "\nA\n#line 100\nB\n"),
            ("expect", "\nA#A1A"),
            ("input", "\nconst bool foo;\n[[a]] int bar[0];\n"),
            ("expect", "\nmatch(, const, bool, , foo, , ;)\nmatch([a], , int, , bar, [0], ;)\n"),
            ("result", "\n"),
        ],
        literals: &[
            "\n1;\n1.0;\n2e10;\n2e10f;\n2.e10f;\n2.0e-1f;\n2.0e-1;\n2.0e-1f;\n0xFF;\n0xFFu;\n0+8;\n",
            "\n1;1;1;1;1;1;1;1;1;1;1+1;",
            "\n[[a(0,1,b), c, d(t)]]\n",
            "\n[[A(1,1,A),A,A(A)]]",
            "GABbcmmmbbcm",
            "\ntemplate<typename F>;\ntemplate<test<>>;\ntemplate<>;\ntemplate test<1, 2>;\na << b;\na >> b;\na >= b;\na == b;\na <= b;\na <<= b;\na >>= b;\n",
            "\nt<BA>;t<A<>>;t<>;tA<1,1>;AwA;AWA;AGA;AEA;ALA;A5A;A6A;",
            "\nstruct T {\n    int t = 1;\n};\nclass B {\n    T t;\n};\n",
            "\nsA{AA=1;};SA{AA;};",
            "\na /* Comment */\n//\na\n/* //\n*/\na\n// a\na\n",
            "\nAZZAZAZA",
            "\nnamespace T {}\nnamespace T::U::V {}\n",
            "\nnA{}nA::A::A{}",
            "GNN",
            "\nvoid f(int t = 0) {\n  int i = 0, u = 2, v = {1.0f};\n  {\n    v = i = u, v++;\n    if (v == i) {\n      return;\n    }\n  }\n}\n",
            "\nAA(AA=1){AA=1,A=1,A={1};{A=A=A,AP;i(AEA){r;}}}",
            "float i;",
            "A ",
            "B  ",
            "float A B  i;",
            "\nA\n#line 100\nB\n",
            "\nA#A1A",
            "A",
            "B",
            "\nconst bool foo;\n[[a]] int bar[0];\n",
            "\nmatch(, const, bool, , foo, , ;)\nmatch([a], , int, , bar, [0], ;)\n",
            "\n",
            "match(",
            ", ",
            ", ",
            ", ",
            ", ",
            ", ",
            ", ",
            ")\n",
        ],
        assertions: &[
            "EXPECT_EQ(Lexer(input, err_handler).token_types_str(), expect);",
            "EXPECT_EQ(Parser(input, err_handler).token_types_str(), expect);",
            "EXPECT_EQ(Parser(input, err_handler).scope_types_str, scopes);",
            "EXPECT_EQ(Lexer(input, err_handler).token_types_str(), expect);",
            "EXPECT_EQ(Lexer(input, err_handler).token_types_str(), expect);",
            "EXPECT_EQ(Lexer(input, err_handler).token_types_str(), expect);",
            "EXPECT_EQ(Parser(input, err_handler).token_types_str(), expect);",
            "EXPECT_EQ(Parser(input, err_handler).scope_types_str, expect_scopes);",
            "EXPECT_EQ(Lexer(input, err_handler).token_types_str(), expect);",
            "EXPECT_EQ(parser.result_get(), \"float A B i;\");",
            "EXPECT_EQ(parser.token_types_str(), expect);",
            "EXPECT_EQ(A.str(), \"A\");",
            "EXPECT_EQ(B.str(), \"B\");",
            "EXPECT_EQ(A.line_number(), 2);",
            "EXPECT_EQ(B.line_number(), 100);",
            "EXPECT_EQ(expect, result);",
        ],
        calls: &[
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Cleanup",
        named_strings: &[
            ("input", "\n#line 2\nint b = 0;\n\n#if 0\n\nint a = 1;\n#elif 1\n#line 321\n#line 321\nint a = 0;\n#endif\n"),
            ("expect", "\nint b = 0;\n\n#if 0\n#elif 1\n#line 321\nint a = 0;\n#endif\n"),
        ],
        literals: &[
            "\n#line 2\nint b = 0;\n\n#if 0\n\nint a = 1;\n#elif 1\n#line 321\n#line 321\nint a = 0;\n#endif\n",
            "\nint b = 0;\n\n#if 0\n#elif 1\n#line 321\nint a = 0;\n#endif\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Comments",
        named_strings: &[
            ("input", "\nfloat a = 1.0; //* comment\nfloat b = 2.0; // textures/*.png\nfloat c = 3.0; /* block // comment */\n"),
            ("expect", "\nfloat a = 1.0;\nfloat b = 2.0;\nfloat c = 3.0;\n"),
            ("input", "\nfloat a = 1.0; /* never closed\n"),
        ],
        literals: &[
            "\nfloat a = 1.0; //* comment\nfloat b = 2.0; // textures/*.png\nfloat c = 3.0; /* block // comment */\n",
            "\nfloat a = 1.0;\nfloat b = 2.0;\nfloat c = 3.0;\n",
            "",
            "\nfloat a = 1.0; /* never closed\n",
            "Malformed multi-line comment.",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Malformed multi-line comment.\");",
        ],
        calls: &[
            "process_test_string(input, Language::GLSL);",
            "process_test_string(input, Language::GLSL);",
        ],
    },
];
/// Look up a preserved case by its upstream TEST name.
pub fn case_named(name: &str) -> Option<&'static TestCase> {
    TEST_CASES.iter().find(|c| c.name == name)
}
/// All preserved inputs of a case, in order.
pub fn inputs_of(case: &TestCase) -> Vec<&'static str> {
    case.named_strings.iter().filter(|(k, _)| *k == "input").map(|(_, v)| *v).collect()
}
/// All preserved expected outputs of a case, in order.
pub fn expects_of(case: &TestCase) -> Vec<&'static str> {
    case.named_strings.iter()
        .filter(|(k, _)| k.starts_with("expect"))
        .map(|(_, v)| *v)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_inventory_matches() {
        assert_eq!(TEST_CASES.len(), TEST_CASE_COUNT);
        let total: usize = TEST_CASES.iter().map(|c| c.assertions.len()).sum();
        assert_eq!(total, ASSERTION_COUNT);
    }

    #[test]
    fn parser() {
        let case = case_named("Parser").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 16);
        assert_eq!(case.named_strings.len(), 21);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn cleanup() {
        let case = case_named("Cleanup").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn comments() {
        let case = case_named("Comments").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 3);
        assert_eq!(case.named_strings.len(), 3);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }
}
