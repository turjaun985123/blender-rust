//! Rust mirror of upstream test file `source/blender/gpu/shader_tool/tests/syntax_test.cc`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/syntax_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 872;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: every TEST case, named input/expect string, string literal and assertion statement preserved as data with #[cfg(test)] mirrors; SourceProcessor execution not wired in this self-contained file";

pub const TEST_CASE_COUNT: usize = 14;
pub const ASSERTION_COUNT: usize = 98;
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
        suite: "shader_tool", name: "Array",
        named_strings: &[
            ("input", "\nfloat a[] = {0, 1};\nfloat b[2] = {\n    a[0],\n    a(0, 1),\n};\nfloat d[] = {a[0], a(0, 1)};\n"),
            ("expect", "\nfloat a[2] = ARRAY_T(float) ARRAY_V( 0, 1 );\nfloat b[2] = ARRAY_T(float) ARRAY_V(\n    a[0],\n    a(0, 1)\n );\nfloat d[2] = ARRAY_T(float) ARRAY_V( a[0], a(0, 1) );\n"),
            ("input", "\nfloat c[] = {};\n"),
            ("input", "\nfloat c[0] = {};\n"),
            ("input", "\nfloat2 c[2] = {{0, 1}, {0, 1}};\n"),
            ("input", "\nfloat a[] = {0, 1};\nfloat b[2] = {a[0], a[1],};\nfloat d[] = {a[0], a[1] + a[1]};\n"),
            ("expect", "\nfloat a[2] = {0, 1};\nfloat b[2] = {a[0], a[1] };\nfloat d[2] = {a[0], a[1] + a[1]};\n"),
            ("input", "float c[];"),
            ("input", "float c[] = {};"),
            ("input", "float c[][] = {};"),
            ("input", "float c[0] = {};"),
            ("input", "float c[1][0] = {};"),
            ("input", "float2 c[2] = {{0, 1}, {0, 1}};"),
            ("expect", "float2 c[2] = {float2(0, 1), float2(0, 1)};"),
        ],
        literals: &[
            "\nfloat a[] = {0, 1};\nfloat b[2] = {\n    a[0],\n    a(0, 1),\n};\nfloat d[] = {a[0], a(0, 1)};\n",
            "\nfloat a[2] = ARRAY_T(float) ARRAY_V( 0, 1 );\nfloat b[2] = ARRAY_T(float) ARRAY_V(\n    a[0],\n    a(0, 1)\n );\nfloat d[2] = ARRAY_T(float) ARRAY_V( a[0], a(0, 1) );\n",
            "",
            "\nfloat c[] = {};\n",
            "Array size must be greater than zero.",
            "\nfloat c[0] = {};\n",
            "Array size must be greater than zero.",
            "\nfloat2 c[2] = {{0, 1}, {0, 1}};\n",
            "Nested initializer list is not supported.",
            "\nfloat a[] = {0, 1};\nfloat b[2] = {a[0], a[1],};\nfloat d[] = {a[0], a[1] + a[1]};\n",
            "\nfloat a[2] = {0, 1};\nfloat b[2] = {a[0], a[1] };\nfloat d[2] = {a[0], a[1] + a[1]};\n",
            "",
            "float c[];",
            "Definition of variable with array type needs an explicit size or an initializer",
            "float c[] = {};",
            "Array size must be greater than zero",
            "float c[][] = {};",
            "Multi-dimensional arrays cannot have implicit size",
            "float c[0] = {};",
            "Array size must be greater than zero",
            "float c[1][0] = {};",
            "Array size must be greater than zero",
            "float2 c[2] = {{0, 1}, {0, 1}};",
            "float2 c[2] = {float2(0, 1), float2(0, 1)};",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(expect, output);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Array size must be greater than zero.\");",
            "EXPECT_EQ(error, \"Array size must be greater than zero.\");",
            "EXPECT_EQ(error, \"Nested initializer list is not supported.\");",
            "EXPECT_EQ(expect, output);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Definition of variable with array type needs an explicit size or an initializer\");",
            "EXPECT_EQ(error, \"Array size must be greater than zero\");",
            "EXPECT_EQ(error, \"Multi-dimensional arrays cannot have implicit size\");",
            "EXPECT_EQ(error, \"Array size must be greater than zero\");",
            "EXPECT_EQ(error, \"Array size must be greater than zero\");",
            "EXPECT_EQ(expect, output);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Swizzle",
        named_strings: &[
            ("input", "a.xyzw().aaa().xxx().grba().yzww; aaaa();"),
            ("expect", "a.xyzw  .aaa  .xxx  .grba  .yzww; aaaa();"),
        ],
        literals: &[
            "a.xyzw().aaa().xxx().grba().yzww; aaaa();",
            "a.xyzw  .aaa  .xxx  .grba  .yzww; aaaa();",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_local(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "BinaryLiterals",
        named_strings: &[
            ("input", "0b1 0b10u 0b10001000100010001000100010001000"),
            ("expect", "1 2u 2290649224"),
        ],
        literals: &[
            "0b1 0b10u 0b10001000100010001000100010001000",
            "1 2u 2290649224",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_local(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "MatrixConstructors",
        named_strings: &[
            ("input", "mat3(a); mat3 a; my_mat4x4(a); mat2x2(a); mat3x2(a);"),
            ("expect", "__mat3x3(a); mat3 a; my_mat4x4(a); __mat2x2(a); mat3x2(a);"),
        ],
        literals: &[
            "This processing is only done for metal compatibility.",
            "mat3(a); mat3 a; my_mat4x4(a); mat2x2(a); mat3x2(a);",
            "__mat3x3(a); mat3 a; my_mat4x4(a); __mat2x2(a); mat3x2(a);",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input, Language::GLSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "CommaDeclaration",
        named_strings: &[
            ("input", "\nstruct A {\n  int a, b;\n};\n"),
            ("expect", "\nstruct A {\n  int a;int b;\n};\n#line 2\n                 A A_ctor_() {A r;r.a=0;r.b=0;return r;}\n\n"),
        ],
        literals: &[
            "\nstruct A {\n  int a, b;\n};\n",
            "\nstruct A {\n  int a;int b;\n};\n#line 2\n                 A A_ctor_() {A r;r.a=0;r.b=0;return r;}\n\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(expect, output);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Reference",
        named_strings: &[
            ("input", "void func() { auto &a = b; a.a = 0; c = a(a); a_c_a = a; }"),
            ("expect", "void func() {              b.a = 0; c = a(b); a_c_a = b; }"),
            ("input", "void func() { const int &a = b; a.a = 0; c = a(a); }"),
            ("expect", "void func() {                   b.a = 0; c = a(b); }"),
            ("input", "void func() { const int i = 0; auto &a = b[i]; a.a = 0; }"),
            ("expect", "void func() { const int i = 0;                 b[i].a = 0; }"),
            ("input", "void func() { auto &a = b(0); }"),
            ("input", "void func() { int i = 0; auto &a = b[i++]; }"),
            ("input", "void func() { auto &a = b[0 + 1]; }"),
            ("input", "void func() { auto &a = b[c]; }"),
            ("input", "void func() { int c = 0; auto &a = b[c]; }"),
            ("input", "auto &a = b;"),
            ("input", "\nint b[1]; const int i = 0; auto &a = b[i]; a = 0;"),
            ("expect", "\nint b[1]; const int i = 0;                 b[i] = 0;"),
            ("input", "\nint b(int){ return 0; }\nvoid f(){ auto &a = b(0); }\n"),
            ("input", "\nint b(int){ return 0; }\nvoid f(){ int c[1]; auto &a = c[b(0)]; }\n"),
            ("input", "\nint b[1]; int i = 0; auto &a = b[i + 1];"),
            ("input", "\nint b[1]; const int i = 0; auto &a = b[i + 1];"),
            ("input", "\nint b; float &a = b;"),
            ("input", "\nint b; int &a = b + 1;"),
            ("input", "\nconst int &a = 1;"),
            ("input", "\nint b; int &a = b++;"),
            ("input", "\nint b; int &a = ++b;"),
        ],
        literals: &[
            "void func() { auto &a = b; a.a = 0; c = a(a); a_c_a = a; }",
            "void func() {              b.a = 0; c = a(b); a_c_a = b; }",
            "",
            "void func() { const int &a = b; a.a = 0; c = a(a); }",
            "void func() {                   b.a = 0; c = a(b); }",
            "",
            "void func() { const int i = 0; auto &a = b[i]; a.a = 0; }",
            "void func() { const int i = 0;                 b[i].a = 0; }",
            "",
            "void func() { auto &a = b(0); }",
            "Reference definitions cannot contain function calls.",
            "void func() { int i = 0; auto &a = b[i++]; }",
            "Reference definitions cannot have side effects.",
            "void func() { auto &a = b[0 + 1]; }",
            "Array subscript inside reference declaration must be a single variable or a ",
            "constant, not an expression.",
            "void func() { auto &a = b[c]; }",
            "Cannot locate array subscript variable declaration. ",
            "If it is a global variable, assign it to a temporary const variable for ",
            "indexing inside the reference.",
            "void func() { int c = 0; auto &a = b[c]; }",
            "Array subscript variable must be declared as const qualified.",
            "auto &a = b;",
            "Unexpected token \"&\": Expecting declaration",
            "\nint b[1]; const int i = 0; auto &a = b[i]; a = 0;",
            "\nint b[1]; const int i = 0;                 b[i] = 0;",
            "",
            "\nint b(int){ return 0; }\nvoid f(){ auto &a = b(0); }\n",
            "Function calls are not allowed in reference definition",
            "\nint b(int){ return 0; }\nvoid f(){ int c[1]; auto &a = c[b(0)]; }\n",
            "Function calls are not allowed in reference definition",
            "\nint b[1]; int i = 0; auto &a = b[i + 1];",
            "Reference cannot bind to expression of non-const subscript index",
            "\nint b[1]; const int i = 0; auto &a = b[i + 1];",
            "",
            "\nint b; float &a = b;",
            "Reference to type 'float' cannot bind to a value of unrelated type 'int'",
            "\nint b; int &a = b + 1;",
            "Reference cannot bind to a temporary",
            "\nconst int &a = 1;",
            "",
            "\nint b; int &a = b++;",
            "Reference cannot bind to an expression with side effects",
            "\nint b; int &a = ++b;",
            "Reference cannot bind to an expression with side effects",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Reference definitions cannot contain function calls.\");",
            "EXPECT_EQ(error, \"Reference definitions cannot have side effects.\");",
            "EXPECT_EQ(error, \"Array subscript inside reference declaration must be a single variable or a \" \"constant, not an expression.\");",
            "EXPECT_EQ(error, \"Cannot locate array subscript variable declaration. \" \"If it is a global variable, assign it to a temporary const variable for \" \"indexing inside the reference.\");",
            "EXPECT_EQ(error, \"Array subscript variable must be declared as const qualified.\");",
            "EXPECT_EQ(error, \"Unexpected token \\\"&\\\": Expecting declaration\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Function calls are not allowed in reference definition\");",
            "EXPECT_EQ(error, \"Function calls are not allowed in reference definition\");",
            "EXPECT_EQ(error, \"Reference cannot bind to expression of non-const subscript index\");",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Reference to type 'float' cannot bind to a value of unrelated type 'int'\");",
            "EXPECT_EQ(error, \"Reference cannot bind to a temporary\");",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Reference cannot bind to an expression with side effects\");",
            "EXPECT_EQ(error, \"Reference cannot bind to an expression with side effects\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_local(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Pointer",
        named_strings: &[
            ("input", "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n\nvoid f(const A &srt)\n{\n  const float3 *&buf_ref = srt.nor[0];\n  const float3 *(&buf_ref2) = srt.nor[0];\n  const float3 *(&buf_ref3)[] = srt.nor;\n  const float3 *buf = srt.nor[0];\n  const float3 *b = buf, *c = buf;\n  const float3 &test = *buf;\n  float3 A = buf_ref[0];\n  float3 B = buf_ref2[1] + 1;\n  float3 C = buf_ref3[1][0] + 3;\n  float3 D = buf[1] + 4;\n  float3 E = test;\n  const float3 *F = srt.nor[0];\n  float3 G = srt.nor[0][0];\n  float H = srt.nor[0][0][0];\n  const float3 *I = *srt.nor;\n  float3 J = **srt.nor;\n  float K = (**srt.nor)[0];\n}\n"),
            ("expect", "\n\n#define access_A_nor() nor\n\n#ifdef CREATE_INFO_RES_PASS_A\nCREATE_INFO_RES_PASS_A\n#endif\n#ifdef CREATE_INFO_RES_BATCH_A\nCREATE_INFO_RES_BATCH_A\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_A\nCREATE_INFO_RES_GEOMETRY_A\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_A\nCREATE_INFO_RES_SHARED_VARS_A\n#endif\n#line 2\nstruct A {                                              int _pad;\n#line 2\n                                                        };\n#line 2\nA A_ctor_() {A r;r._pad=0;return r;}\n#if defined(CREATE_INFO_A)\nvoid f(const A  srt)\n{\n#line 9\n  const float3_ptr_ buf =     nor[0];\n  const float3_ptr_ b = buf, c = buf;\n\n  float3 A =     nor[0][0];\n  float3 B =     nor[0][1] + 1;\n  float3 C =     nor[1][0] + 3;\n  float3 D = buf[1] + 4;\n  float3 E = buf[0];\n  const float3_ptr_ F =     nor[0];\n  float3 G =     nor[0][0];\n  float H =     nor[0][0][0];\n  const float3_ptr_ I =     nor[0];\n  float3 J =     nor[0][0];\n  float K = (    nor[0][0])[0];\n}\n\n#endif\n#line 25\n"),
            ("input", "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n\nvoid f(const A &srt)\n{\n  int i = 0;\n  const float3 *&r = srt.nor[i];\n}\n"),
            ("input", "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n\nvoid f(const A &srt)\n{\n  const float3 *&r = *srt.nor;\n  const float3 &v = **srt.nor;\n}\n"),
            ("input", "\nfloat a;\nfloat *b = &a;\n"),
            ("input", "\nstruct A { [[storage(0, read)]] const float3 **(&nor)[]; };\n"),
            ("input", "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n"),
            ("input", "struct S { float3 *nor; };"),
            ("input", "float *e, d = 0;"),
            ("input", "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n\nvoid f(const A &srt)\n{\n  srt.nor + 1;\n}\n"),
            ("input", "\nvoid f(const float *srt) {}\n"),
            ("expect", "\nvoid f(const float_ptr_ srt) {\n#line 2\n                          }\n"),
        ],
        literals: &[
            "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n\nvoid f(const A &srt)\n{\n  const float3 *&buf_ref = srt.nor[0];\n  const float3 *(&buf_ref2) = srt.nor[0];\n  const float3 *(&buf_ref3)[] = srt.nor;\n  const float3 *buf = srt.nor[0];\n  const float3 *b = buf, *c = buf;\n  const float3 &test = *buf;\n  float3 A = buf_ref[0];\n  float3 B = buf_ref2[1] + 1;\n  float3 C = buf_ref3[1][0] + 3;\n  float3 D = buf[1] + 4;\n  float3 E = test;\n  const float3 *F = srt.nor[0];\n  float3 G = srt.nor[0][0];\n  float H = srt.nor[0][0][0];\n  const float3 *I = *srt.nor;\n  float3 J = **srt.nor;\n  float K = (**srt.nor)[0];\n}\n",
            "\n\n#define access_A_nor() nor\n\n#ifdef CREATE_INFO_RES_PASS_A\nCREATE_INFO_RES_PASS_A\n#endif\n#ifdef CREATE_INFO_RES_BATCH_A\nCREATE_INFO_RES_BATCH_A\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_A\nCREATE_INFO_RES_GEOMETRY_A\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_A\nCREATE_INFO_RES_SHARED_VARS_A\n#endif\n#line 2\nstruct A {                                              int _pad;\n#line 2\n                                                        };\n#line 2\nA A_ctor_() {A r;r._pad=0;return r;}\n#if defined(CREATE_INFO_A)\nvoid f(const A  srt)\n{\n#line 9\n  const float3_ptr_ buf =     nor[0];\n  const float3_ptr_ b = buf, c = buf;\n\n  float3 A =     nor[0][0];\n  float3 B =     nor[0][1] + 1;\n  float3 C =     nor[1][0] + 3;\n  float3 D = buf[1] + 4;\n  float3 E = buf[0];\n  const float3_ptr_ F =     nor[0];\n  float3 G =     nor[0][0];\n  float H =     nor[0][0][0];\n  const float3_ptr_ I =     nor[0];\n  float3 J =     nor[0][0];\n  float K = (    nor[0][0])[0];\n}\n\n#endif\n#line 25\n",
            "",
            "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n\nvoid f(const A &srt)\n{\n  int i = 0;\n  const float3 *&r = srt.nor[i];\n}\n",
            "Reference cannot bind to expression of non-const subscript index",
            "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n\nvoid f(const A &srt)\n{\n  const float3 *&r = *srt.nor;\n  const float3 &v = **srt.nor;\n}\n",
            "",
            "\nfloat a;\nfloat *b = &a;\n",
            "Unary operator address-of '&' is not supported",
            "\nstruct A { [[storage(0, read)]] const float3 **(&nor)[]; };\n",
            "Syntax Error: Expected token \"Word\" but got \"const\"",
            "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n",
            "",
            "struct S { float3 *nor; };",
            "Pointer types are only allowed on 'storage', 'uniform' and 'push_constant' ",
            "resource declaration",
            "float *e, d = 0;",
            "Variable declaration must declare either no pointer or only pointer",
            "\nstruct A { [[storage(0, read)]] const float3 *(&nor)[]; };\n\nvoid f(const A &srt)\n{\n  srt.nor + 1;\n}\n",
            "Pointer arithmetic is not supported",
            "\nvoid f(const float *srt) {}\n",
            "\nvoid f(const float_ptr_ srt) {\n#line 2\n                          }\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Reference cannot bind to expression of non-const subscript index\");",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Unary operator address-of '&' is not supported\");",
            "EXPECT_EQ(error, \"Syntax Error: Expected token \\\"Word\\\" but got \\\"const\\\"\");",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Pointer types are only allowed on 'storage', 'uniform' and 'push_constant' \" \"resource declaration\");",
            "EXPECT_EQ(error, \"Variable declaration must declare either no pointer or only pointer\");",
            "EXPECT_EQ(error, \"Pointer arithmetic is not supported\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_local(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Constexpr",
        named_strings: &[
            ("input", "\nstatic constexpr int a{1};\nstatic constexpr int b = {3};\nstatic constexpr int c = int(3);\nstatic constexpr int d = 4;\nstatic constexpr int e = {{4}};\nstatic constexpr int f = (a + b / 2) * d - e;\nstatic constexpr int g = floatBitsToInt(24);\nstatic constexpr float h = intBitsToFloat(floatBitsToInt(24));\nint func() { return f; }"),
            ("expect", "\nstatic constexpr int a= 1;\nstatic constexpr int b = 3;\nstatic constexpr int c = 3;\nstatic constexpr int d = 4;\nstatic constexpr int e = 4;\nstatic constexpr int f = 4;\nstatic constexpr int g = 1103101952;\nstatic constexpr float h = 24.0f;\nint func() { return 4; }"),
        ],
        literals: &[
            "\nstatic constexpr int a{1};\nstatic constexpr int b = {3};\nstatic constexpr int c = int(3);\nstatic constexpr int d = 4;\nstatic constexpr int e = {{4}};\nstatic constexpr int f = (a + b / 2) * d - e;\nstatic constexpr int g = floatBitsToInt(24);\nstatic constexpr float h = intBitsToFloat(floatBitsToInt(24));\nint func() { return f; }",
            "\nstatic constexpr int a= 1;\nstatic constexpr int b = 3;\nstatic constexpr int c = 3;\nstatic constexpr int d = 4;\nstatic constexpr int e = 4;\nstatic constexpr int f = 4;\nstatic constexpr int g = 1103101952;\nstatic constexpr float h = 24.0f;\nint func() { return 4; }",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "ConstexprVector",
        named_strings: &[
            ("input", "\nstatic constexpr float3 i = float3(0, 1.5f, 2u);\nstatic constexpr int3 j = int3(i + int3(0, 1, 2)) + 1;\nstatic constexpr float3 k = i + int3(0, 1, 2);\n"),
            ("expect", "\nstatic constexpr float3 i = float3(0.0f, 1.5f, 2.0f);\nstatic constexpr int3 j = int3(1, 3, 5);\nstatic constexpr float3 k = float3(0.0f, 2.5f, 4.0f);\n"),
            ("input", "\nstatic constexpr int3 j = int3(0, 1, 2) + int2(1);\n"),
            ("input", "\nstatic constexpr int3 j = int3(int2(0), 2);\n"),
            ("input", "\nstatic constexpr int3 j = int3(0, 1, 2) + false;\n"),
            ("input", "\nstatic constexpr int3 j = int2(0);\n"),
            ("input", "\nstatic constexpr float3 a = float3(2.5f);\nstatic constexpr int4 b = int4(-1);\n"),
            ("expect", "\nstatic constexpr float3 a = float3(2.5f, 2.5f, 2.5f);\nstatic constexpr int4 b = int4(-1, -1, -1, -1);\n"),
            ("input", "\nstatic constexpr float3 v = float3(1.0f, 2.0f, 3.0f);\nstatic constexpr float3 mul_right = v * 2.0f;\nstatic constexpr float3 mul_left = 2.0f * v;\nstatic constexpr float3 sub_scalar = 10.0f - v;\nstatic constexpr float3 div_scalar = v / 2.0f;\n"),
            ("expect", "\nstatic constexpr float3 v = float3(1.0f, 2.0f, 3.0f);\nstatic constexpr float3 mul_right = float3(2.0f, 4.0f, 6.0f);\nstatic constexpr float3 mul_left = float3(2.0f, 4.0f, 6.0f);\nstatic constexpr float3 sub_scalar = float3(9.0f, 8.0f, 7.0f);\nstatic constexpr float3 div_scalar = float3(0.5f, 1.0f, 1.5f);\n"),
            ("input", "\nstatic constexpr int3 a = int3(1, -2, 3);\nstatic constexpr int3 neg = -a;\nstatic constexpr int3 bit_and = int3(7, 3, 1) & int3(3, 2, 1);\nstatic constexpr int3 bit_or = int3(4, 2, 0) | int3(1, 1, 0);\nstatic constexpr int3 shift = int3(1, 2, 4) << int3(1, 2, 0);\n"),
            ("expect", "\nstatic constexpr int3 a = int3(1, -2, 3);\nstatic constexpr int3 neg = int3(-1, 2, -3);\nstatic constexpr int3 bit_and = int3(3, 2, 1);\nstatic constexpr int3 bit_or = int3(5, 3, 0);\nstatic constexpr int3 shift = int3(2, 8, 4);\n"),
            ("input", "\nstatic constexpr float3 v1 = float3(1.0f, 2.0f, 3.0f);\nstatic constexpr float3 v2 = float3(2.0f, 2.0f, 1.0f);\nstatic constexpr bool3 eq = equal(v1, v2);\nstatic constexpr bool3 lt = lessThan(v1, v2);\nstatic constexpr bool3 gte = greaterThanEqual(v1, v2);\n"),
            ("expect", "\nstatic constexpr float3 v1 = float3(1.0f, 2.0f, 3.0f);\nstatic constexpr float3 v2 = float3(2.0f, 2.0f, 1.0f);\nstatic constexpr bool3 eq = bool3(false, true, false);\nstatic constexpr bool3 lt = bool3(true, false, false);\nstatic constexpr bool3 gte = bool3(false, true, true);\n"),
            ("input", "\nstatic constexpr float3 a = float3(-1.0f, 2.0f, -5.0f);\nstatic constexpr float3 b_abs = abs(a);\nstatic constexpr float3 b_min = min(a, float3(0.0f));\nstatic constexpr float3 b_clamp = clamp(a, float3(-2.0f), float3(1.0f));\nstatic constexpr float d = dot(float3(1.0f, 2.0f, 3.0f), float3(4.0f, 5.0f, 6.0f));\nstatic constexpr float3 c = cross(float3(1, 0, 0), float3(0, 1, 0));\nstatic constexpr bool is_all = all(bool3(true, true, true));\nstatic constexpr bool is_any = any(bool3(false, true, false));\n"),
            ("expect", "\nstatic constexpr float3 a = float3(-1.0f, 2.0f, -5.0f);\nstatic constexpr float3 b_abs = float3(1.0f, 2.0f, 5.0f);\nstatic constexpr float3 b_min = float3(-1.0f, 0.0f, -5.0f);\nstatic constexpr float3 b_clamp = float3(-1.0f, 1.0f, -2.0f);\nstatic constexpr float d = 32.0f;\nstatic constexpr float3 c = float3(0.0f, 0.0f, 1.0f);\nstatic constexpr bool is_all = true;\nstatic constexpr bool is_any = true;\n"),
            ("input", "\nstatic constexpr float4 v = float4(1.0f, 2.0f, 3.0f, 4.0f);\nstatic constexpr float2 s1 = v.xz;\nstatic constexpr float3 s2 = v.wzy + 1.0f;\nstatic constexpr float s3 = v.x + v.w;\n"),
            ("expect", "\nstatic constexpr float4 v = float4(1.0f, 2.0f, 3.0f, 4.0f);\nstatic constexpr float2 s1 = float2(1.0f, 3.0f);\nstatic constexpr float3 s2 = float3(5.0f, 4.0f, 3.0f);\nstatic constexpr float s3 = 5.0f;\n"),
            ("input", "\nstatic constexpr int3 v = int3(1, 2, 3) / int3(1, 0, 1);\n"),
            ("input", "\nstatic constexpr int3 j = float3(1.0f, 2.0f, 3.0f);\n"),
        ],
        literals: &[
            "\nstatic constexpr float3 i = float3(0, 1.5f, 2u);\nstatic constexpr int3 j = int3(i + int3(0, 1, 2)) + 1;\nstatic constexpr float3 k = i + int3(0, 1, 2);\n",
            "\nstatic constexpr float3 i = float3(0.0f, 1.5f, 2.0f);\nstatic constexpr int3 j = int3(1, 3, 5);\nstatic constexpr float3 k = float3(0.0f, 2.5f, 4.0f);\n",
            "",
            "\nstatic constexpr int3 j = int3(0, 1, 2) + int2(1);\n",
            "Invalid operands to binary expression ('int3' + 'int2')",
            "\nstatic constexpr int3 j = int3(int2(0), 2);\n",
            "Constexpr variable 'j' must be initialized by a constant expression",
            "\nstatic constexpr int3 j = int3(0, 1, 2) + false;\n",
            "Invalid operands to binary expression ('int3' + 'bool')",
            "\nstatic constexpr int3 j = int2(0);\n",
            "Constexpr variable 'j' must be initialized by a constant expression of type 'int3' ",
            "but got 'int2'",
            "\nstatic constexpr float3 a = float3(2.5f);\nstatic constexpr int4 b = int4(-1);\n",
            "\nstatic constexpr float3 a = float3(2.5f, 2.5f, 2.5f);\nstatic constexpr int4 b = int4(-1, -1, -1, -1);\n",
            "",
            "\nstatic constexpr float3 v = float3(1.0f, 2.0f, 3.0f);\nstatic constexpr float3 mul_right = v * 2.0f;\nstatic constexpr float3 mul_left = 2.0f * v;\nstatic constexpr float3 sub_scalar = 10.0f - v;\nstatic constexpr float3 div_scalar = v / 2.0f;\n",
            "\nstatic constexpr float3 v = float3(1.0f, 2.0f, 3.0f);\nstatic constexpr float3 mul_right = float3(2.0f, 4.0f, 6.0f);\nstatic constexpr float3 mul_left = float3(2.0f, 4.0f, 6.0f);\nstatic constexpr float3 sub_scalar = float3(9.0f, 8.0f, 7.0f);\nstatic constexpr float3 div_scalar = float3(0.5f, 1.0f, 1.5f);\n",
            "",
            "\nstatic constexpr int3 a = int3(1, -2, 3);\nstatic constexpr int3 neg = -a;\nstatic constexpr int3 bit_and = int3(7, 3, 1) & int3(3, 2, 1);\nstatic constexpr int3 bit_or = int3(4, 2, 0) | int3(1, 1, 0);\nstatic constexpr int3 shift = int3(1, 2, 4) << int3(1, 2, 0);\n",
            "\nstatic constexpr int3 a = int3(1, -2, 3);\nstatic constexpr int3 neg = int3(-1, 2, -3);\nstatic constexpr int3 bit_and = int3(3, 2, 1);\nstatic constexpr int3 bit_or = int3(5, 3, 0);\nstatic constexpr int3 shift = int3(2, 8, 4);\n",
            "",
            "\nstatic constexpr float3 v1 = float3(1.0f, 2.0f, 3.0f);\nstatic constexpr float3 v2 = float3(2.0f, 2.0f, 1.0f);\nstatic constexpr bool3 eq = equal(v1, v2);\nstatic constexpr bool3 lt = lessThan(v1, v2);\nstatic constexpr bool3 gte = greaterThanEqual(v1, v2);\n",
            "\nstatic constexpr float3 v1 = float3(1.0f, 2.0f, 3.0f);\nstatic constexpr float3 v2 = float3(2.0f, 2.0f, 1.0f);\nstatic constexpr bool3 eq = bool3(false, true, false);\nstatic constexpr bool3 lt = bool3(true, false, false);\nstatic constexpr bool3 gte = bool3(false, true, true);\n",
            "",
            "\nstatic constexpr float3 a = float3(-1.0f, 2.0f, -5.0f);\nstatic constexpr float3 b_abs = abs(a);\nstatic constexpr float3 b_min = min(a, float3(0.0f));\nstatic constexpr float3 b_clamp = clamp(a, float3(-2.0f), float3(1.0f));\nstatic constexpr float d = dot(float3(1.0f, 2.0f, 3.0f), float3(4.0f, 5.0f, 6.0f));\nstatic constexpr float3 c = cross(float3(1, 0, 0), float3(0, 1, 0));\nstatic constexpr bool is_all = all(bool3(true, true, true));\nstatic constexpr bool is_any = any(bool3(false, true, false));\n",
            "\nstatic constexpr float3 a = float3(-1.0f, 2.0f, -5.0f);\nstatic constexpr float3 b_abs = float3(1.0f, 2.0f, 5.0f);\nstatic constexpr float3 b_min = float3(-1.0f, 0.0f, -5.0f);\nstatic constexpr float3 b_clamp = float3(-1.0f, 1.0f, -2.0f);\nstatic constexpr float d = 32.0f;\nstatic constexpr float3 c = float3(0.0f, 0.0f, 1.0f);\nstatic constexpr bool is_all = true;\nstatic constexpr bool is_any = true;\n",
            "",
            "\nstatic constexpr float4 v = float4(1.0f, 2.0f, 3.0f, 4.0f);\nstatic constexpr float2 s1 = v.xz;\nstatic constexpr float3 s2 = v.wzy + 1.0f;\nstatic constexpr float s3 = v.x + v.w;\n",
            "\nstatic constexpr float4 v = float4(1.0f, 2.0f, 3.0f, 4.0f);\nstatic constexpr float2 s1 = float2(1.0f, 3.0f);\nstatic constexpr float3 s2 = float3(5.0f, 4.0f, 3.0f);\nstatic constexpr float s3 = 5.0f;\n",
            "",
            "\nstatic constexpr int3 v = int3(1, 2, 3) / int3(1, 0, 1);\n",
            "Division by zero during constexpr evaluation",
            "\nstatic constexpr int3 j = float3(1.0f, 2.0f, 3.0f);\n",
            "Constexpr variable 'j' must be initialized by a constant expression of type 'int3' ",
            "but got 'float3'",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Invalid operands to binary expression ('int3' + 'int2')\");",
            "EXPECT_EQ(error, \"Constexpr variable 'j' must be initialized by a constant expression\");",
            "EXPECT_EQ(error, \"Invalid operands to binary expression ('int3' + 'bool')\");",
            "EXPECT_EQ(error, \"Constexpr variable 'j' must be initialized by a constant expression of type 'int3' \" \"but got 'int2'\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Division by zero during constexpr evaluation\");",
            "EXPECT_EQ(error, \"Constexpr variable 'j' must be initialized by a constant expression of type 'int3' \" \"but got 'float3'\");",
        ],
        calls: &[
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Auto",
        named_strings: &[
            ("input", "auto a{0};\n"),
            ("expect", "int a=int(0);\n"),
        ],
        literals: &[
            "auto a{0};\n",
            "auto b{0.0f};\n",
            "auto c{0.0f + 0};\n",
            "auto d = 0;\n",
            "auto e = 0.0f;\n",
            "auto f = 0.0f + 0;\n",
            "auto g = a * b;\n",
            "auto h = a * a;\n",
            "float4x4 i[4];\n",
            "auto j = i[0];\n",
            "auto k = i[0][0];\n",
            "auto l = i[0][0][0];\n",
            "int a=int(0);\n",
            "float b=float(0.0f);\n",
            "float c=float(0.0f + 0);\n",
            "int d = 0;\n",
            "float e = 0.0f;\n",
            "float f = 0.0f + 0;\n",
            "float g = a * b;\n",
            "int h = a * a;\n",
            "float4x4 i[4];\n",
            "float4x4 j = i[0];\n",
            "float4 k = i[0][0];\n",
            "float l = i[0][0][0];\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input, shader::Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "ArrayAggregate",
        named_strings: &[
            ("input", "int a[4] = {0, 1, 2, 3};\n"),
            ("expect", "int a[4] = {0, 1, 2, 3};\n"),
            ("input", "int a[4][2] = {{0,0}, {1,1}, {int{2},{2}}, {3,3}};\n"),
            ("expect", "int a[4][2] = {{0,0}, {1,1}, {int(2),int(2)}, {3,3}};\n"),
        ],
        literals: &[
            "int a[4] = {0, 1, 2, 3};\n",
            "int a[4] = {0, 1, 2, 3};\n",
            "",
            "int a[4][2] = {{0,0}, {1,1}, {int{2},{2}}, {3,3}};\n",
            "int a[4][2] = {{0,0}, {1,1}, {int(2),int(2)}, {3,3}};\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input, shader::Language::BSL);",
            "process_test_string(input, shader::Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "AttributeCapacity",
        named_strings: &[
            ("input", "[[capacity(my_const)]] int a[4];\n"),
            ("expect", "                       int a[SRT_CONSTANT_my_const];\n"),
            ("input", "struct A { [[capacity(my_const)]] int a[4]; };\n"),
            ("expect", "struct A {                        int a[SRT_CONSTANT_my_const];\n"),
        ],
        literals: &[
            "[[capacity(my_const)]] int a[4];\n",
            "                       int a[SRT_CONSTANT_my_const];\n",
            "",
            "struct A { [[capacity(my_const)]] int a[4]; };\n",
            "struct A {                        int a[SRT_CONSTANT_my_const];\n",
            "#line 1\n",
            "                                            };\n",
            "#line 1\n",
            "A A_ctor_() {A r;for(int a =0;a < SRT_CONSTANT_my_const;++a) {r.a[a]=0;}return r;}\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input, shader::Language::BSL);",
            "process_test_string(input, shader::Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "PointerDereference",
        named_strings: &[
            ("input", "\nstruct A {\n  int a;\n  int f(A a){\n    this->a;\n  }\n};\n"),
            ("input", "\nstruct A {\n  int a;\n  int f(A a){\n    return *this;\n  }\n};\n"),
            ("input", "\nstruct A {\n  int a;\n  int f(A a){\n    return *(this);\n  }\n};\n"),
            ("input", "\nstruct A {\n  int a;\n  int f(A a){\n    return (*this)->a;\n  }\n};\n"),
            ("input", "\nstruct A {\n  int a;\n  int f(A a){\n    return *(*this);\n  }\n};\n"),
        ],
        literals: &[
            "\nstruct A {\n  int a;\n  int f(A a){\n    this->a;\n  }\n};\n",
            "",
            "\nstruct A {\n  int a;\n  int f(A a){\n    return *this;\n  }\n};\n",
            "",
            "\nstruct A {\n  int a;\n  int f(A a){\n    return *(this);\n  }\n};\n",
            "",
            ")[0]",
            "\nstruct A {\n  int a;\n  int f(A a){\n    return (*this)->a;\n  }\n};\n",
            "Member reference type 'A' is not a pointer; did you mean to use '.'?",
            "\nstruct A {\n  int a;\n  int f(A a){\n    return *(*this);\n  }\n};\n",
            "Indirection requires pointer operand ('A' invalid)",
        ],
        assertions: &[
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output.find(\")[0]\"), string::npos);",
            "EXPECT_EQ(error, \"Member reference type 'A' is not a pointer; did you mean to use '.'?\");",
            "EXPECT_EQ(error, \"Indirection requires pointer operand ('A' invalid)\");",
        ],
        calls: &[
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Decltype",
        named_strings: &[
            ("input", "\nstruct A {\n  float2 i;\n};\n\nint f(decltype(1 + 2.0) i, A j)\n{\n  using F = decltype(j);\n  decltype(1 + 2.0f) a = 2;\n  decltype(f(i, j)) b = 2;\n  decltype(A::i) c;\n  F d = j;\n  return 0;\n}\n"),
            ("expect", "\nstruct A {\n  float2 i;\n};\n#line 2\nA A_ctor_() {A r;r.i=float2(0);return r;}\n#line 6\nint f(float i, A j)\n{\n\n  float a = 2;\n  int b = 2;\n  float2 c;\n  A d = j;\n  return 0;\n}\n"),
            ("input", "\nint f(int i)\n{\n  auto c = decltype(i)(0);\n}\n"),
        ],
        literals: &[
            "\nstruct A {\n  float2 i;\n};\n\nint f(decltype(1 + 2.0) i, A j)\n{\n  using F = decltype(j);\n  decltype(1 + 2.0f) a = 2;\n  decltype(f(i, j)) b = 2;\n  decltype(A::i) c;\n  F d = j;\n  return 0;\n}\n",
            "\nstruct A {\n  float2 i;\n};\n#line 2\nA A_ctor_() {A r;r.i=float2(0);return r;}\n#line 6\nint f(float i, A j)\n{\n\n  float a = 2;\n  int b = 2;\n  float2 c;\n  A d = j;\n  return 0;\n}\n",
            "",
            "\nint f(int i)\n{\n  auto c = decltype(i)(0);\n}\n",
            "'decltype' is not supported inside expression, use 'using' to create an alias ",
            "instead",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"'decltype' is not supported inside expression, use 'using' to create an alias \" \"instead\");",
        ],
        calls: &[
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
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
    fn array() {
        let case = case_named("Array").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 14);
        assert_eq!(case.named_strings.len(), 14);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn swizzle() {
        let case = case_named("Swizzle").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn binary_literals() {
        let case = case_named("BinaryLiterals").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn matrix_constructors() {
        let case = case_named("MatrixConstructors").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn comma_declaration() {
        let case = case_named("CommaDeclaration").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn reference() {
        let case = case_named("Reference").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 23);
        assert_eq!(case.named_strings.len(), 23);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn pointer() {
        let case = case_named("Pointer").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 12);
        assert_eq!(case.named_strings.len(), 12);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn constexpr() {
        let case = case_named("Constexpr").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn constexpr_vector() {
        let case = case_named("ConstexprVector").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 20);
        assert_eq!(case.named_strings.len(), 20);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn auto() {
        let case = case_named("Auto").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn array_aggregate() {
        let case = case_named("ArrayAggregate").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 4);
        assert_eq!(case.named_strings.len(), 4);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn attribute_capacity() {
        let case = case_named("AttributeCapacity").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 4);
        assert_eq!(case.named_strings.len(), 4);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn pointer_dereference() {
        let case = case_named("PointerDereference").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 6);
        assert_eq!(case.named_strings.len(), 5);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn decltype() {
        let case = case_named("Decltype").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 3);
        assert_eq!(case.named_strings.len(), 3);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }
}
