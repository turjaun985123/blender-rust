// Rust mirror of upstream test file `source/blender/gpu/shader_tool/tests/shader_preprocess_test.cc`.
//
// Self-contained Rust mirror; not module-wired. Written, not run
// (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/shader_preprocess_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3187;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: every TEST case, named input/expect string, string literal and assertion statement preserved as data with #[cfg(test)] mirrors; SourceProcessor execution not wired in this self-contained file";

pub const TEST_CASE_COUNT: usize = 28;
pub const ASSERTION_COUNT: usize = 242;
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
        ],
        assertions: &[
            "EXPECT_EQ(expect, output);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Array size must be greater than zero.\");",
            "EXPECT_EQ(error, \"Array size must be greater than zero.\");",
            "EXPECT_EQ(error, \"Nested initializer list is not supported.\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "CommaDeclaration",
        named_strings: &[
            ("input", "\nstruct A {\n  int a, b;\n};\n"),
            ("expect", "\nstruct A {\n  int a;int b;\n};\n#line 2\n                 A A_ctor_() {A r;r.a=0;r.b=0;return r;}\n#line 5\n"),
        ],
        literals: &[
            "\nstruct A {\n  int a, b;\n};\n",
            "\nstruct A {\n  int a;int b;\n};\n#line 2\n                 A A_ctor_() {A r;r.a=0;r.b=0;return r;}\n#line 5\n",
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
        suite: "shader_tool", name: "Include",
        named_strings: &[
            ("input", "\n#include \"a.hh\"\n#include \"b.glsl\"\n#if 0\n#  include \"c.hh\"\n#else\n#  include \"d.hh\"\n#endif\n#if !defined(GPU_SHADER)\n#  include \"e.hh\"\n#endif\n"),
            ("expect", "static void test(GPUSource &source, GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {\n  source.add_dependency(\"a.hh\");\n  source.add_dependency(\"b.glsl\");\n  source.add_dependency(\"d.hh\");\n  UNUSED_VARS(source, g_functions, g_formats);\n}\n"),
        ],
        literals: &[
            "\n#include \"a.hh\"\n#include \"b.glsl\"\n#if 0\n#  include \"c.hh\"\n#else\n#  include \"d.hh\"\n#endif\n#if !defined(GPU_SHADER)\n#  include \"e.hh\"\n#endif\n",
            "static void test(GPUSource &source, GPUFunctionDictionary *g_functions, GPUPrintFormatMap *g_formats) {\n  source.add_dependency(\"a.hh\");\n  source.add_dependency(\"b.glsl\");\n  source.add_dependency(\"d.hh\");\n  UNUSED_VARS(source, g_functions, g_formats);\n}\n",
            "test",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(expect, metadata.serialize(\"test\"));",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Union",
        named_strings: &[
            ("input", "\nstruct [[host_shared]] T {\n  union {\n    union_t<uint4> a;\n    union_t<int4> b;\n    union_t<float4> c;\n  };\n};\n"),
            ("expect", "\n#line 3\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 3\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 3\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n         T_union0 union0;\n#line 38\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nuint4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), uint4 value);\nint4 _b(const T this_);\nvoid _b_set_(_ref(T ,this_), int4 value);\nfloat4 _c(const T this_);\nvoid _c_set_(_ref(T ,this_), float4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 9\nuint4 _a(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union0.data0);\n  return val;\n}\n#line 15\nvoid _a_set_(_ref(T ,this_), uint4 value) {\n  this_.union0.data0 = uintBitsToFloat(value);\n}\n#line 19\nint4 _b(const T this_)       {\n  int4 val;\n  val = floatBitsToInt(this_.union0.data0);\n  return val;\n}\n#line 25\nvoid _b_set_(_ref(T ,this_), int4 value) {\n  this_.union0.data0 = intBitsToFloat(value);\n}\n#line 29\nfloat4 _c(const T this_)       {\n  float4 val;\n  val = this_.union0.data0;\n  return val;\n}\n#line 35\nvoid _c_set_(_ref(T ,this_), float4 value) {\n  this_.union0.data0 = value;\n}\n#line 39\n"),
            ("input", "\nstruct [[host_shared]] T {\n  float2 foo;\n  float2 bar;\n  union {\n    union_t<uint4> a;\n  };\n  union {\n    union_t<uint4> b;\n  };\n};\n"),
            ("expect", "\n#line 5\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 5\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 5\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 8\n\n#define T_union1_host_shared_ T_union1\n#define T_union1_host_shared_uniform_ T_union1\n#line 8\nstruct                 T_union1 {\n  float4 data0;\n\n};\n#line 8\n                                        T_union1 T_union1_ctor_() {T_union1 r;r.data0=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n  float2 foo;\n  float2 bar;\n         T_union0 union0;\n#line 8\n         T_union1 union1;\n#line 31\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nuint4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), uint4 value);\nuint4 _b(const T this_);\nvoid _b_set_(_ref(T ,this_), uint4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.foo=float2(0);r.bar=float2(0);r.union0=T_union0_ctor_();r.union1=T_union1_ctor_();return r;}\n#line 12\nuint4 _a(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union0.data0);\n  return val;\n}\n#line 18\nvoid _a_set_(_ref(T ,this_), uint4 value) {\n  this_.union0.data0 = uintBitsToFloat(value);\n}\n#line 22\nuint4 _b(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union1.data0);\n  return val;\n}\n#line 28\nvoid _b_set_(_ref(T ,this_), uint4 value) {\n  this_.union1.data0 = uintBitsToFloat(value);\n}\n#line 32\n"),
            ("input", "\nstruct [[host_shared]] B {\n  packed_float3 a;\n  float b;\n};\n\nstruct [[host_shared]] A {\n  struct B e;\n};\n\nstruct [[host_shared]] T {\n  union {\n    union_t<A> a;\n  };\n};\n"),
            ("expect", "\n\n#define B_host_shared_ B\n#define B_host_shared_uniform_ B\n#line 2\nstruct                 B {\n  packed_float3 a;\n  float b;\n};\n#line 2\n                                 B B_ctor_() {B r;r.a=packed_float3(0);r.b=0.0f;return r;}\n#line 8\n#define A_host_shared_ A\n#define A_host_shared_uniform_ A\n#line 7\nstruct                 A {\n         B e;\n};\n#line 7\n                                 A A_ctor_() {A r;r.e=B_ctor_();return r;}\n#line 12\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 12\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 12\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 11\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 11\nstruct                 T {\n         T_union0 union0;\n#line 27\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nA _a(const T this_);\nvoid _a_set_(_ref(T ,this_), A value);\n#endif\n#line 11\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 16\nA _a(const T this_)       {\n  A val;\n  val.e.a = this_.union0.data0.xyz;\n  val.e.b = this_.union0.data0.w;\n  return val;\n}\n#line 23\nvoid _a_set_(_ref(T ,this_), A value) {\n  this_.union0.data0.xyz = value.e.a;\n  this_.union0.data0.w = value.e.b;\n}\n#line 28\n"),
            ("input", "\nstruct [[host_shared]] T {\n  union {\n    union_t<float4x4> a;\n  };\n};\n"),
            ("expect", "\n#line 3\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 3\nstruct                 T_union0 {\n  float4 data0;\n  float4 data1;\n  float4 data2;\n  float4 data3;\n\n};\n#line 3\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);r.data1=float4(0);r.data2=float4(0);r.data3=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n         T_union0 union0;\n#line 22\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nfloat4x4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), float4x4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 7\nfloat4x4 _a(const T this_)       {\n  float4x4 val;\n  val[0] = this_.union0.data0;\n  val[1] = this_.union0.data1;\n  val[2] = this_.union0.data2;\n  val[3] = this_.union0.data3;\n  return val;\n}\n#line 16\nvoid _a_set_(_ref(T ,this_), float4x4 value) {\n  this_.union0.data0 = value[0];\n  this_.union0.data1 = value[1];\n  this_.union0.data2 = value[2];\n  this_.union0.data3 = value[3];\n}\n#line 23\n"),
            ("input", "\nstruct [[host_shared]] T {\n  union {\n    uint a;\n  };\n};\n"),
        ],
        literals: &[
            "\nstruct [[host_shared]] T {\n  union {\n    union_t<uint4> a;\n    union_t<int4> b;\n    union_t<float4> c;\n  };\n};\n",
            "\n#line 3\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 3\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 3\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n         T_union0 union0;\n#line 38\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nuint4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), uint4 value);\nint4 _b(const T this_);\nvoid _b_set_(_ref(T ,this_), int4 value);\nfloat4 _c(const T this_);\nvoid _c_set_(_ref(T ,this_), float4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 9\nuint4 _a(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union0.data0);\n  return val;\n}\n#line 15\nvoid _a_set_(_ref(T ,this_), uint4 value) {\n  this_.union0.data0 = uintBitsToFloat(value);\n}\n#line 19\nint4 _b(const T this_)       {\n  int4 val;\n  val = floatBitsToInt(this_.union0.data0);\n  return val;\n}\n#line 25\nvoid _b_set_(_ref(T ,this_), int4 value) {\n  this_.union0.data0 = intBitsToFloat(value);\n}\n#line 29\nfloat4 _c(const T this_)       {\n  float4 val;\n  val = this_.union0.data0;\n  return val;\n}\n#line 35\nvoid _c_set_(_ref(T ,this_), float4 value) {\n  this_.union0.data0 = value;\n}\n#line 39\n",
            "",
            "\nstruct [[host_shared]] T {\n  float2 foo;\n  float2 bar;\n  union {\n    union_t<uint4> a;\n  };\n  union {\n    union_t<uint4> b;\n  };\n};\n",
            "\n#line 5\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 5\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 5\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 8\n\n#define T_union1_host_shared_ T_union1\n#define T_union1_host_shared_uniform_ T_union1\n#line 8\nstruct                 T_union1 {\n  float4 data0;\n\n};\n#line 8\n                                        T_union1 T_union1_ctor_() {T_union1 r;r.data0=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n  float2 foo;\n  float2 bar;\n         T_union0 union0;\n#line 8\n         T_union1 union1;\n#line 31\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nuint4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), uint4 value);\nuint4 _b(const T this_);\nvoid _b_set_(_ref(T ,this_), uint4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.foo=float2(0);r.bar=float2(0);r.union0=T_union0_ctor_();r.union1=T_union1_ctor_();return r;}\n#line 12\nuint4 _a(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union0.data0);\n  return val;\n}\n#line 18\nvoid _a_set_(_ref(T ,this_), uint4 value) {\n  this_.union0.data0 = uintBitsToFloat(value);\n}\n#line 22\nuint4 _b(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union1.data0);\n  return val;\n}\n#line 28\nvoid _b_set_(_ref(T ,this_), uint4 value) {\n  this_.union1.data0 = uintBitsToFloat(value);\n}\n#line 32\n",
            "",
            "\nstruct [[host_shared]] B {\n  packed_float3 a;\n  float b;\n};\n\nstruct [[host_shared]] A {\n  struct B e;\n};\n\nstruct [[host_shared]] T {\n  union {\n    union_t<A> a;\n  };\n};\n",
            "\n\n#define B_host_shared_ B\n#define B_host_shared_uniform_ B\n#line 2\nstruct                 B {\n  packed_float3 a;\n  float b;\n};\n#line 2\n                                 B B_ctor_() {B r;r.a=packed_float3(0);r.b=0.0f;return r;}\n#line 8\n#define A_host_shared_ A\n#define A_host_shared_uniform_ A\n#line 7\nstruct                 A {\n         B e;\n};\n#line 7\n                                 A A_ctor_() {A r;r.e=B_ctor_();return r;}\n#line 12\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 12\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 12\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 11\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 11\nstruct                 T {\n         T_union0 union0;\n#line 27\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nA _a(const T this_);\nvoid _a_set_(_ref(T ,this_), A value);\n#endif\n#line 11\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 16\nA _a(const T this_)       {\n  A val;\n  val.e.a = this_.union0.data0.xyz;\n  val.e.b = this_.union0.data0.w;\n  return val;\n}\n#line 23\nvoid _a_set_(_ref(T ,this_), A value) {\n  this_.union0.data0.xyz = value.e.a;\n  this_.union0.data0.w = value.e.b;\n}\n#line 28\n",
            "",
            "\nstruct [[host_shared]] T {\n  union {\n    union_t<float4x4> a;\n  };\n};\n",
            "\n#line 3\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 3\nstruct                 T_union0 {\n  float4 data0;\n  float4 data1;\n  float4 data2;\n  float4 data3;\n\n};\n#line 3\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);r.data1=float4(0);r.data2=float4(0);r.data3=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n         T_union0 union0;\n#line 22\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nfloat4x4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), float4x4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 7\nfloat4x4 _a(const T this_)       {\n  float4x4 val;\n  val[0] = this_.union0.data0;\n  val[1] = this_.union0.data1;\n  val[2] = this_.union0.data2;\n  val[3] = this_.union0.data3;\n  return val;\n}\n#line 16\nvoid _a_set_(_ref(T ,this_), float4x4 value) {\n  this_.union0.data0 = value[0];\n  this_.union0.data1 = value[1];\n  this_.union0.data2 = value[2];\n  this_.union0.data3 = value[3];\n}\n#line 23\n",
            "",
            "\nstruct [[host_shared]] T {\n  union {\n    uint a;\n  };\n};\n",
            "All union members must have their type wrapped using the union_t<T> template.",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"All union members must have their type wrapped using the union_t<T> template.\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Unroll",
        named_strings: &[
            ("input", "\nfor (int i = 2; i < 4; i++) [[unroll]] { content += i; }"),
            ("expect", "\n\n{\n#line 2\n                                       { content += 2; }\n#line 2\n                                       { content += 3; }\n#line 2\n                                                       }"),
            ("input", "\nfor (int i = 2; i < 4; i++, y++) [[unroll]] { content += i; }"),
            ("expect", "\n    {int i = 2;\n#line 2\n                                            { content += i; }\n#line 2\n                       i++, y++;\n#line 2\n                                            { content += i; }\n#line 2\n                       i++, y++;\n#line 2\n                                                            }"),
            ("input", "\nfor (int i = 2; i < 4 && i < y; i++, y++) [[unroll]] { cont += i; }"),
            ("expect", "\n    {int i = 2;\n#line 2\n             if(i < 4 && i < y)\n#line 2\n                                                     { cont += i; }\n#line 2\n                                i++, y++;\n#line 2\n             if(i < 4 && i < y)\n#line 2\n                                                     { cont += i; }\n#line 2\n                                i++, y++;\n#line 2\n                                                                  }"),
            ("input", "\nfor (; i < j;) [[unroll_n(2)]] { content += i; }"),
            ("expect", "\n\n{\n#line 2\n    if(i < j)\n#line 2\n                               { content += i; }\n#line 2\n    if(i < j)\n#line 2\n                               { content += i; }\n#line 2\n                                               }"),
            ("input", "\nfor (; i < j;) [[unroll_n(2)]] { for (; j < k;) [[unroll_n(2)]] {} }"),
            ("expect", "\n\n{\n#line 2\n    if(i < j)\n#line 2\n                               {\n{\n#line 2\n                                     if(j < k)\n#line 2\n                                                                {}\n#line 2\n                                     if(j < k)\n#line 2\n                                                                {}\n#line 2\n                                                                 } }\n#line 2\n    if(i < j)\n#line 2\n                               {\n{\n#line 2\n                                     if(j < k)\n#line 2\n                                                                {}\n#line 2\n                                     if(j < k)\n#line 2\n                                                                {}\n#line 2\n                                                                 } }\n#line 2\n                                                                   }"),
            ("input", "for (; i < j;) [[unroll_n(2)]] { break; }"),
            ("input", "for (; i < j;) [[unroll_n(2)]] { continue; }"),
            ("input", "\nfor (; i < j;) [[unroll_n(2)]] { for (; j < k;) {break;continue;} }"),
            ("expect", "\n\n{\n#line 2\n    if(i < j)\n#line 2\n                               { for (; j < k;) {break;continue;} }\n#line 2\n    if(i < j)\n#line 2\n                               { for (; j < k;) {break;continue;} }\n#line 2\n                                                                  }"),
            ("input", "for (int i = 3; i > 2; i++) [[unroll]] {}"),
        ],
        literals: &[
            "\nfor (int i = 2; i < 4; i++) [[unroll]] { content += i; }",
            "\n\n{\n#line 2\n                                       { content += 2; }\n#line 2\n                                       { content += 3; }\n#line 2\n                                                       }",
            "",
            "\nfor (int i = 2; i < 4; i++, y++) [[unroll]] { content += i; }",
            "\n    {int i = 2;\n#line 2\n                                            { content += i; }\n#line 2\n                       i++, y++;\n#line 2\n                                            { content += i; }\n#line 2\n                       i++, y++;\n#line 2\n                                                            }",
            "",
            "\nfor (int i = 2; i < 4 && i < y; i++, y++) [[unroll]] { cont += i; }",
            "\n    {int i = 2;\n#line 2\n             if(i < 4 && i < y)\n#line 2\n                                                     { cont += i; }\n#line 2\n                                i++, y++;\n#line 2\n             if(i < 4 && i < y)\n#line 2\n                                                     { cont += i; }\n#line 2\n                                i++, y++;\n#line 2\n                                                                  }",
            "",
            "\nfor (; i < j;) [[unroll_n(2)]] { content += i; }",
            "\n\n{\n#line 2\n    if(i < j)\n#line 2\n                               { content += i; }\n#line 2\n    if(i < j)\n#line 2\n                               { content += i; }\n#line 2\n                                               }",
            "",
            "\nfor (; i < j;) [[unroll_n(2)]] { for (; j < k;) [[unroll_n(2)]] {} }",
            "\n\n{\n#line 2\n    if(i < j)\n#line 2\n                               {\n{\n#line 2\n                                     if(j < k)\n#line 2\n                                                                {}\n#line 2\n                                     if(j < k)\n#line 2\n                                                                {}\n#line 2\n                                                                 } }\n#line 2\n    if(i < j)\n#line 2\n                               {\n{\n#line 2\n                                     if(j < k)\n#line 2\n                                                                {}\n#line 2\n                                     if(j < k)\n#line 2\n                                                                {}\n#line 2\n                                                                 } }\n#line 2\n                                                                   }",
            "",
            "for (; i < j;) [[unroll_n(2)]] { break; }",
            "Unrolled loop cannot contain \"break\" statement.",
            "for (; i < j;) [[unroll_n(2)]] { continue; }",
            "Unrolled loop cannot contain \"continue\" statement.",
            "\nfor (; i < j;) [[unroll_n(2)]] { for (; j < k;) {break;continue;} }",
            "\n\n{\n#line 2\n    if(i < j)\n#line 2\n                               { for (; j < k;) {break;continue;} }\n#line 2\n    if(i < j)\n#line 2\n                               { for (; j < k;) {break;continue;} }\n#line 2\n                                                                  }",
            "",
            "for (int i = 3; i > 2; i++) [[unroll]] {}",
            "Unsupported condition in unrolled loop.",
        ],
        assertions: &[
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
            "EXPECT_EQ(error, \"Unrolled loop cannot contain \\\"break\\\" statement.\");",
            "EXPECT_EQ(error, \"Unrolled loop cannot contain \\\"continue\\\" statement.\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Unsupported condition in unrolled loop.\");",
        ],
        calls: &[
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Template",
        named_strings: &[
            ("input", "\ntemplate<typename T>\nvoid func() { T::fn(); }\ntemplate void func<A>();\n"),
            ("expect", "\n#line 3\nvoid funcTA() { A_fn(); }\n#line 5\n"),
            ("input", "\ntemplate<typename T>\nvoid func(T a) {a;}\ntemplate void func<float>(float a);\ntemplate<typename T>\nvoid foo(T &a) {a;}\ntemplate void foo<float>(float &a);\n\nvoid f(float a)\n{\n  func(a);\n  foo(a);\n}\n"),
            ("expect", "\n#line 3\nvoid func(float a) {a;}\n#line 6\nvoid foo(_ref(float ,a)) {a;}\n#line 9\nvoid f(float a)\n{\n  func(a);\n  foo(a);\n}\n"),
            ("input", "\ntemplate<typename T, int i>\nvoid func(T a) {\n  a;\n}\ntemplate void func<float, 1>(float a);\n"),
            ("expect", "\n#line 3\nvoid funcTfloatT1(float a) {\n  a;\n}\n#line 7\n"),
            ("input", "\ntemplate<int i, uint j, int k> E func() { return E(i + j + k); }\ntemplate E func<0x1, 2, -1>();\n"),
            ("expect", "\nE funcT0x1T2T_1() { return E(0x1 + 2 + -1); }\n#line 4\n"),
            ("input", "\ntemplate<enum E e, char i> E func() { return E(e + i); }\ntemplate E func<v, 2>();\n"),
            ("expect", "\nE funcTvT2() { return E(v + 2); }\n#line 4\n"),
            ("input", "\ntemplate<> void func<T, Q>(T a) {a}\n"),
            ("expect", "\n           void funcTTTQ(T a) {a}\n"),
            ("input", "\ntemplate<typename T, int i = 0> void func(T a) {a;}\n"),
            ("input", "\ntemplate void func(float a);\n"),
            ("input", "\ntemplate A<f> fn(A<f> a);\n"),
            ("input", "\ntemplate<> A fn(A a) {}\n"),
            ("input", "\ntemplate<> A<f> fn(A<f> a) {}\n"),
            ("input", "func<float, 1>(a);"),
            ("expect", "funcTfloatT1(a);"),
            ("input", "a.template func<float, 1>(a);"),
            ("expect", "_funcTfloatT1(a, a);"),
            ("input", "this->template func<float, 1>(a);"),
            ("expect", "_funcTfloatT1(this_, a);"),
            ("input", "A<B<1, 2>, C<1, D<T, -1>>> a;"),
            ("expect", "ATBT1T2TCT1TDTTT_1 a;"),
        ],
        literals: &[
            "\ntemplate<typename T>\nvoid func() { T::fn(); }\ntemplate void func<A>();\n",
            "\n#line 3\nvoid funcTA() { A_fn(); }\n#line 5\n",
            "",
            "\ntemplate<typename T>\nvoid func(T a) {a;}\ntemplate void func<float>(float a);\ntemplate<typename T>\nvoid foo(T &a) {a;}\ntemplate void foo<float>(float &a);\n\nvoid f(float a)\n{\n  func(a);\n  foo(a);\n}\n",
            "\n#line 3\nvoid func(float a) {a;}\n#line 6\nvoid foo(_ref(float ,a)) {a;}\n#line 9\nvoid f(float a)\n{\n  func(a);\n  foo(a);\n}\n",
            "",
            "\ntemplate<typename T, int i>\nvoid func(T a) {\n  a;\n}\ntemplate void func<float, 1>(float a);\n",
            "\n#line 3\nvoid funcTfloatT1(float a) {\n  a;\n}\n#line 7\n",
            "",
            "\ntemplate<int i, uint j, int k> E func() { return E(i + j + k); }\ntemplate E func<0x1, 2, -1>();\n",
            "\nE funcT0x1T2T_1() { return E(0x1 + 2 + -1); }\n#line 4\n",
            "",
            "\ntemplate<enum E e, char i> E func() { return E(e + i); }\ntemplate E func<v, 2>();\n",
            "\nE funcTvT2() { return E(v + 2); }\n#line 4\n",
            "",
            "\ntemplate<> void func<T, Q>(T a) {a}\n",
            "\n           void funcTTTQ(T a) {a}\n",
            "",
            "\ntemplate<typename T, int i = 0> void func(T a) {a;}\n",
            "Default arguments are not supported inside template declaration",
            "\ntemplate void func(float a);\n",
            "Template instantiation and specialization require explicit template arguments",
            "\ntemplate A<f> fn(A<f> a);\n",
            "Template instantiation and specialization require explicit template arguments",
            "\ntemplate<> A fn(A a) {}\n",
            "Template instantiation and specialization require explicit template arguments",
            "\ntemplate<> A<f> fn(A<f> a) {}\n",
            "Template instantiation and specialization require explicit template arguments",
            "func<float, 1>(a);",
            "funcTfloatT1(a);",
            "",
            "a.template func<float, 1>(a);",
            "_funcTfloatT1(a, a);",
            "",
            "this->template func<float, 1>(a);",
            "_funcTfloatT1(this_, a);",
            "",
            "A<B<1, 2>, C<1, D<T, -1>>> a;",
            "ATBT1T2TCT1TDTTT_1 a;",
            "",
        ],
        assertions: &[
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
            "EXPECT_EQ(error, \"Default arguments are not supported inside template declaration\");",
            "EXPECT_EQ(error, \"Template instantiation and specialization require explicit template arguments\");",
            "EXPECT_EQ(error, \"Template instantiation and specialization require explicit template arguments\");",
            "EXPECT_EQ(error, \"Template instantiation and specialization require explicit template arguments\");",
            "EXPECT_EQ(error, \"Template instantiation and specialization require explicit template arguments\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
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
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "TemplateStruct",
        named_strings: &[
            ("input", "\ntemplate<typename T>\nstruct A {\n  T a;\n  A method(T b) const\n  {\n    return A<T>{b};\n  }\n};\ntemplate struct A<float>;\n"),
            ("expect", "\n#line 3\nstruct ATfloat {\n  float a;\n#line 9\n};\n#line 12\n#ifndef GPU_METAL\nATfloat ATfloat_ctor_();\nATfloat _method(const ATfloat this_, float b);\n#endif\n#line 3\n                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n#line 5\n  ATfloat _method(const ATfloat this_, float b)\n  {\n    return _ctor(ATfloat) b _rotc() ;\n  }\n#line 11\n"),
            ("input", "\ntemplate<typename T>\nstruct A { T a; };\ntemplate struct A<float>;\n"),
            ("expect", "\n#line 3\nstruct ATfloat {                                                              float a; };\n#line 3\n                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n#line 5\n"),
            ("input", "\ntemplate<> struct A<float>{\n    float a;\n};\n"),
            ("expect", "\n           struct ATfloat{\n    float a;\n};\n#line 2\n                                 ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n#line 5\n"),
            ("input", "\nvoid func(A<float> a) {}\n"),
            ("expect", "\nvoid func(ATfloat a) {}\n"),
            ("input", "\nnamespace N {\n\ntemplate<typename B> struct A {\n  B i;\n  template<typename T> static void fn1(T a) {}\n  template<typename T> static T fn2() { return T(0); }\n  template<typename T> void fn3(T a) { i += int(fn4<T>()); }\n  template<typename T> T fn4() { fn3(0); return T(0); }\n};\n\ntemplate struct A<int>;\n\ntemplate void A<int>::fn1<int>(int);\ntemplate int A<int>::fn2<int>();\ntemplate void A<int>::fn3<int>(int);\ntemplate int A<int>::fn4<int>();\n\nvoid fn(A<int> a)\n{\n  A<int>::fn1(0);\n  A<int>::fn2<int>();\n  a.fn3(0);\n  a.fn4<int>();\n}\n\n}\n"),
            ("expect", "\n#line 4\nstruct N_ATint {\n  int i;\n#line 10\n};\n#line 14\n#ifndef GPU_METAL\nN_ATint N_ATint_ctor_();\nvoid N_ATint_fn1(int a);\nint N_ATint_fn2Tint();\nvoid _fn3(_ref(N_ATint ,this_), int a);\nint _fn4Tint(_ref(N_ATint ,this_));\n#endif\n#line 4\n                       N_ATint N_ATint_ctor_() {N_ATint r;r.i=0;return r;}\n#line 6\n       void N_ATint_fn1(int a) {}\n       int N_ATint_fn2Tint() { return int(0); }\nvoid _fn3(_ref(N_ATint ,this_), int a) { this_.i += int(_fn4Tint(this_)); }\nint _fn4Tint(_ref(N_ATint ,this_)) { _fn3(this_, 0); return int(0); }\n#line 19\nvoid N_fn(N_ATint a)\n{\n  N_ATint_fn1(0);\n  N_ATint_fn2Tint();\n  _fn3(a, 0);\n  _fn4Tint(a);\n}\n\n"),
        ],
        literals: &[
            "\ntemplate<typename T>\nstruct A {\n  T a;\n  A method(T b) const\n  {\n    return A<T>{b};\n  }\n};\ntemplate struct A<float>;\n",
            "\n#line 3\nstruct ATfloat {\n  float a;\n#line 9\n};\n#line 12\n#ifndef GPU_METAL\nATfloat ATfloat_ctor_();\nATfloat _method(const ATfloat this_, float b);\n#endif\n#line 3\n                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n#line 5\n  ATfloat _method(const ATfloat this_, float b)\n  {\n    return _ctor(ATfloat) b _rotc() ;\n  }\n#line 11\n",
            "",
            "\ntemplate<typename T>\nstruct A { T a; };\ntemplate struct A<float>;\n",
            "\n#line 3\nstruct ATfloat {                                                              float a; };\n#line 3\n                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n#line 5\n",
            "",
            "\ntemplate<> struct A<float>{\n    float a;\n};\n",
            "\n           struct ATfloat{\n    float a;\n};\n#line 2\n                                 ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n#line 5\n",
            "",
            "\nvoid func(A<float> a) {}\n",
            "\nvoid func(ATfloat a) {}\n",
            "",
            "\nnamespace N {\n\ntemplate<typename B> struct A {\n  B i;\n  template<typename T> static void fn1(T a) {}\n  template<typename T> static T fn2() { return T(0); }\n  template<typename T> void fn3(T a) { i += int(fn4<T>()); }\n  template<typename T> T fn4() { fn3(0); return T(0); }\n};\n\ntemplate struct A<int>;\n\ntemplate void A<int>::fn1<int>(int);\ntemplate int A<int>::fn2<int>();\ntemplate void A<int>::fn3<int>(int);\ntemplate int A<int>::fn4<int>();\n\nvoid fn(A<int> a)\n{\n  A<int>::fn1(0);\n  A<int>::fn2<int>();\n  a.fn3(0);\n  a.fn4<int>();\n}\n\n}\n",
            "\n#line 4\nstruct N_ATint {\n  int i;\n#line 10\n};\n#line 14\n#ifndef GPU_METAL\nN_ATint N_ATint_ctor_();\nvoid N_ATint_fn1(int a);\nint N_ATint_fn2Tint();\nvoid _fn3(_ref(N_ATint ,this_), int a);\nint _fn4Tint(_ref(N_ATint ,this_));\n#endif\n#line 4\n                       N_ATint N_ATint_ctor_() {N_ATint r;r.i=0;return r;}\n#line 6\n       void N_ATint_fn1(int a) {}\n       int N_ATint_fn2Tint() { return int(0); }\nvoid _fn3(_ref(N_ATint ,this_), int a) { this_.i += int(_fn4Tint(this_)); }\nint _fn4Tint(_ref(N_ATint ,this_)) { _fn3(this_, 0); return int(0); }\n#line 19\nvoid N_fn(N_ATint a)\n{\n  N_ATint_fn1(0);\n  N_ATint_fn2Tint();\n  _fn3(a, 0);\n  _fn4Tint(a);\n}\n\n",
            "",
        ],
        assertions: &[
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
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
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
        suite: "shader_tool", name: "DefaultArguments",
        named_strings: &[
            ("input", "\nint func(int a, int b = 0)\n{\n  return a + b;\n}\n"),
            ("expect", "\nint func(int a, int b    )\n{\n  return a + b;\n}\n#line 2\nint func(int a)\n{\n#line 2\n  return func(a, 0);\n}\n#line 6\n"),
            ("input", "\nint func(int a = 0, const int b = 0)\n{\n  return a + b;\n}\n"),
            ("expect", "\nint func(int a    , const int b    )\n{\n  return a + b;\n}\n#line 2\nint func(int a)\n{\n#line 2\n  return func(a, 0);\n}\n#line 2\nint func()\n{\n#line 2\n  return func(0);\n}\n#line 6\n"),
            ("input", "\nint2 func(int2 a = int2(0, 0)) {\n  return a;\n}\n"),
            ("expect", "\nint2 func(int2 a             ) {\n  return a;\n}\n#line 2\nint2 func()\n{\n#line 2\n  return func(int2(0, 0));\n}\n#line 5\n"),
            ("input", "\nvoid func(int a = 0) {\n  a;\n}\n"),
            ("expect", "\nvoid func(int a    ) {\n  a;\n}\n#line 2\nvoid func()\n{\n#line 2\n  func(0);\n}\n#line 5\n"),
        ],
        literals: &[
            "\nint func(int a, int b = 0)\n{\n  return a + b;\n}\n",
            "\nint func(int a, int b    )\n{\n  return a + b;\n}\n#line 2\nint func(int a)\n{\n#line 2\n  return func(a, 0);\n}\n#line 6\n",
            "",
            "\nint func(int a = 0, const int b = 0)\n{\n  return a + b;\n}\n",
            "\nint func(int a    , const int b    )\n{\n  return a + b;\n}\n#line 2\nint func(int a)\n{\n#line 2\n  return func(a, 0);\n}\n#line 2\nint func()\n{\n#line 2\n  return func(0);\n}\n#line 6\n",
            "",
            "\nint2 func(int2 a = int2(0, 0)) {\n  return a;\n}\n",
            "\nint2 func(int2 a             ) {\n  return a;\n}\n#line 2\nint2 func()\n{\n#line 2\n  return func(int2(0, 0));\n}\n#line 5\n",
            "",
            "\nvoid func(int a = 0) {\n  a;\n}\n",
            "\nvoid func(int a    ) {\n  a;\n}\n#line 2\nvoid func()\n{\n#line 2\n  func(0);\n}\n#line 5\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "SrtTemplateWrapper",
        named_strings: &[
            ("input", "\nstruct SRT {\n  [[resource_table]] srt_t<T> a;\n};\n"),
            ("expect", "\n#define access_SRT_a() T_ctor_()\n#ifdef CREATE_INFO_RES_PASS_SRT\nCREATE_INFO_RES_PASS_SRT\n#endif\n#ifdef CREATE_INFO_RES_BATCH_SRT\nCREATE_INFO_RES_BATCH_SRT\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_SRT\nCREATE_INFO_RES_GEOMETRY_SRT\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_SRT\nCREATE_INFO_RES_SHARED_VARS_SRT\n#endif\n#line 2\nstruct SRT {\n                           T  a;\n#line 12\n};\n\n#ifndef GPU_METAL\nSRT SRT_ctor_();\nSRT SRT_new_();\n#endif\n#line 2\n                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}\n#line 5\n       SRT SRT_new_()\n{\n  SRT result;\n  result.a = T_new_();\n  return result;\n#line 3\n}\n#line 5\n"),
            ("input", "\nstruct SRT {\n  [[resource_table]] T a;\n};\n"),
            ("input", "\nstruct SRT {\n  srt_t<T> a;\n};\n"),
            ("input", "\nstruct SRT {\n  [[resource_table]] srt_t<T> a[4];\n};\n"),
        ],
        literals: &[
            "\nstruct SRT {\n  [[resource_table]] srt_t<T> a;\n};\n",
            "\n#define access_SRT_a() T_ctor_()\n#ifdef CREATE_INFO_RES_PASS_SRT\nCREATE_INFO_RES_PASS_SRT\n#endif\n#ifdef CREATE_INFO_RES_BATCH_SRT\nCREATE_INFO_RES_BATCH_SRT\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_SRT\nCREATE_INFO_RES_GEOMETRY_SRT\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_SRT\nCREATE_INFO_RES_SHARED_VARS_SRT\n#endif\n#line 2\nstruct SRT {\n                           T  a;\n#line 12\n};\n\n#ifndef GPU_METAL\nSRT SRT_ctor_();\nSRT SRT_new_();\n#endif\n#line 2\n                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}\n#line 5\n       SRT SRT_new_()\n{\n  SRT result;\n  result.a = T_new_();\n  return result;\n#line 3\n}\n#line 5\n",
            "",
            "\nstruct SRT {\n  [[resource_table]] T a;\n};\n",
            "Members declared with the [[resource_table]] attribute must wrap their type ",
            "with the srt_t<T> template.",
            "\nstruct SRT {\n  srt_t<T> a;\n};\n",
            "The srt_t<T> template is only to be used with members declared with the ",
            "[[resource_table]] attribute.",
            "\nstruct SRT {\n  [[resource_table]] srt_t<T> a[4];\n};\n",
            "[[resource_table]] members cannot be arrays.",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Members declared with the [[resource_table]] attribute must wrap their type \" \"with the srt_t<T> template.\");",
            "EXPECT_EQ(error, \"The srt_t<T> template is only to be used with members declared with the \" \"[[resource_table]] attribute.\");",
            "EXPECT_EQ(error, \"[[resource_table]] members cannot be arrays.\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "SrtMethod",
        named_strings: &[
            ("input", "\nstruct SRT {\n  [[resource_table]] srt_t<T> a;\n\n  void method(int t) {\n    this->a;\n  }\n};\n"),
            ("expect", "\n#define access_SRT_a() T_ctor_()\n#ifdef CREATE_INFO_RES_PASS_SRT\nCREATE_INFO_RES_PASS_SRT\n#endif\n#ifdef CREATE_INFO_RES_BATCH_SRT\nCREATE_INFO_RES_BATCH_SRT\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_SRT\nCREATE_INFO_RES_GEOMETRY_SRT\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_SRT\nCREATE_INFO_RES_SHARED_VARS_SRT\n#endif\n#line 2\nstruct SRT {\n                           T  a;\n#line 16\n};\n\n#ifndef GPU_METAL\nSRT SRT_ctor_();\nvoid _method(SRT  this_, int t);\nSRT SRT_new_();\n#endif\n#line 2\n                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}\n#line 5\n\n#if defined(CREATE_INFO_SRT)\n#line 5\n  void _method(SRT  this_, int t) {\n    srt_access(SRT, a);\n  }\n#endif\n       SRT SRT_new_()\n{\n  SRT result;\n  result.a = T_new_();\n  return result;\n#line 7\n}\n#line 9\n"),
        ],
        literals: &[
            "\nstruct SRT {\n  [[resource_table]] srt_t<T> a;\n\n  void method(int t) {\n    this->a;\n  }\n};\n",
            "\n#define access_SRT_a() T_ctor_()\n#ifdef CREATE_INFO_RES_PASS_SRT\nCREATE_INFO_RES_PASS_SRT\n#endif\n#ifdef CREATE_INFO_RES_BATCH_SRT\nCREATE_INFO_RES_BATCH_SRT\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_SRT\nCREATE_INFO_RES_GEOMETRY_SRT\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_SRT\nCREATE_INFO_RES_SHARED_VARS_SRT\n#endif\n#line 2\nstruct SRT {\n                           T  a;\n#line 16\n};\n\n#ifndef GPU_METAL\nSRT SRT_ctor_();\nvoid _method(SRT  this_, int t);\nSRT SRT_new_();\n#endif\n#line 2\n                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}\n#line 5\n\n#if defined(CREATE_INFO_SRT)\n#line 5\n  void _method(SRT  this_, int t) {\n    srt_access(SRT, a);\n  }\n#endif\n       SRT SRT_new_()\n{\n  SRT result;\n  result.a = T_new_();\n  return result;\n#line 7\n}\n#line 9\n",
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
        suite: "shader_tool", name: "StaticBranch",
        named_strings: &[
            ("input", "\nstruct Resources {\n  [[compilation_constant]] const int use_color_band;\n\n  void fn() {\n    if (use_color_band) [[static_branch]] {\n      test;\n    }\n  }\n};\n\nvoid func([[resource_table]] Resources &srt)\n{\n  if (srt.use_color_band) [[static_branch]] {\n    test;\n  }\n\n  if (srt.use_color_band == 1) [[static_branch]] {\n    test;\n  } else {\n    test;\n  }\n\n  if (srt.use_color_band) [[static_branch]] {\n    test;\n  } else if (srt.use_color_band) [[static_branch]] {\n    test;\n  }\n\n  if (srt.use_color_band) [[static_branch]] {\n    test;\n  } else if (srt.use_color_band) [[static_branch]] {\n    test;\n  } else {\n    test;\n  }\n\n  if (srt.use_color_band) [[static_branch]] {\n    if (srt.use_color_band) [[static_branch]] {\n      test;\n    }\n  }\n}\n"),
            ("expect", "\n#define access_Resources_use_color_band() use_color_band\n#ifdef CREATE_INFO_RES_PASS_Resources\nCREATE_INFO_RES_PASS_Resources\n#endif\n#ifdef CREATE_INFO_RES_BATCH_Resources\nCREATE_INFO_RES_BATCH_Resources\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_Resources\nCREATE_INFO_RES_GEOMETRY_Resources\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_Resources\nCREATE_INFO_RES_SHARED_VARS_Resources\n#endif\n#line 2\nstruct Resources {\n#line 18\nint _pad;};\n#line 21\n#ifndef GPU_METAL\nResources Resources_ctor_();\nvoid _fn(Resources  this_);\nResources Resources_new_();\n#endif\n#line 2\n                         Resources Resources_ctor_() {Resources r;r._pad=0;return r;}\n#line 5\n\n#if defined(CREATE_INFO_Resources)\n#line 5\n  void _fn(Resources  this_) {\n\n#if SRT_CONSTANT_use_color_band\n#line 6\n                                                                 {\n      test;\n    }\n\n#endif\n#line 9\n  }\n#endif\n       Resources Resources_new_()\n{\n  Resources result;\n  result._pad = 0;\n  return result;\n#line 9\n}\n#line 12\n\n#if defined(CREATE_INFO_Resources)\n#line 12\nvoid func(Resources  srt)\n{\n\n#if SRT_CONSTANT_use_color_band\n#line 14\n                                                               {\n    test;\n  }\n#endif\n\n#if SRT_CONSTANT_use_color_band == 1\n#line 18\n                                                                    {\n    test;\n  }\n#else\n#line 20\n         {\n    test;\n  }\n#endif\n\n#if SRT_CONSTANT_use_color_band\n#line 24\n                                                               {\n    test;\n  }\n#elif SRT_CONSTANT_use_color_band\n#line 26\n                                                                      {\n    test;\n  }\n#endif\n\n#if SRT_CONSTANT_use_color_band\n#line 30\n                                                               {\n    test;\n  }\n#elif SRT_CONSTANT_use_color_band\n#line 32\n                                                                      {\n    test;\n  }\n#else\n#line 34\n         {\n    test;\n  }\n#endif\n\n#if SRT_CONSTANT_use_color_band\n#line 38\n                                                               {\n\n#if SRT_CONSTANT_use_color_band\n#line 39\n                                                                 {\n      test;\n    }\n\n#endif\n#line 42\n  }\n\n#endif\n#line 43\n}\n\n#endif\n#line 44\n"),
            ("input", "\nvoid func([[resource_table]] Resources &srt)\n{\n  if (srt.use_color_band) [[static_branch]] {\n    test;\n  } else if (srt.use_color_band) {\n    test;\n  }\n}\n"),
            ("input", "\nvoid func([[resource_table]] Resources &srt)\n{\n  if (use_color_band) [[static_branch]] {\n    test;\n  }\n}\n"),
            ("input", "\nvoid func([[resource_table]] Resources &srt)\n{\n  if (srt.use_color_band && srt.use_color_band) [[static_branch]] {\n    test;\n  }\n}\n"),
        ],
        literals: &[
            "\nstruct Resources {\n  [[compilation_constant]] const int use_color_band;\n\n  void fn() {\n    if (use_color_band) [[static_branch]] {\n      test;\n    }\n  }\n};\n\nvoid func([[resource_table]] Resources &srt)\n{\n  if (srt.use_color_band) [[static_branch]] {\n    test;\n  }\n\n  if (srt.use_color_band == 1) [[static_branch]] {\n    test;\n  } else {\n    test;\n  }\n\n  if (srt.use_color_band) [[static_branch]] {\n    test;\n  } else if (srt.use_color_band) [[static_branch]] {\n    test;\n  }\n\n  if (srt.use_color_band) [[static_branch]] {\n    test;\n  } else if (srt.use_color_band) [[static_branch]] {\n    test;\n  } else {\n    test;\n  }\n\n  if (srt.use_color_band) [[static_branch]] {\n    if (srt.use_color_band) [[static_branch]] {\n      test;\n    }\n  }\n}\n",
            "\n#define access_Resources_use_color_band() use_color_band\n#ifdef CREATE_INFO_RES_PASS_Resources\nCREATE_INFO_RES_PASS_Resources\n#endif\n#ifdef CREATE_INFO_RES_BATCH_Resources\nCREATE_INFO_RES_BATCH_Resources\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_Resources\nCREATE_INFO_RES_GEOMETRY_Resources\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_Resources\nCREATE_INFO_RES_SHARED_VARS_Resources\n#endif\n#line 2\nstruct Resources {\n#line 18\nint _pad;};\n#line 21\n#ifndef GPU_METAL\nResources Resources_ctor_();\nvoid _fn(Resources  this_);\nResources Resources_new_();\n#endif\n#line 2\n                         Resources Resources_ctor_() {Resources r;r._pad=0;return r;}\n#line 5\n\n#if defined(CREATE_INFO_Resources)\n#line 5\n  void _fn(Resources  this_) {\n\n#if SRT_CONSTANT_use_color_band\n#line 6\n                                                                 {\n      test;\n    }\n\n#endif\n#line 9\n  }\n#endif\n       Resources Resources_new_()\n{\n  Resources result;\n  result._pad = 0;\n  return result;\n#line 9\n}\n#line 12\n\n#if defined(CREATE_INFO_Resources)\n#line 12\nvoid func(Resources  srt)\n{\n\n#if SRT_CONSTANT_use_color_band\n#line 14\n                                                               {\n    test;\n  }\n#endif\n\n#if SRT_CONSTANT_use_color_band == 1\n#line 18\n                                                                    {\n    test;\n  }\n#else\n#line 20\n         {\n    test;\n  }\n#endif\n\n#if SRT_CONSTANT_use_color_band\n#line 24\n                                                               {\n    test;\n  }\n#elif SRT_CONSTANT_use_color_band\n#line 26\n                                                                      {\n    test;\n  }\n#endif\n\n#if SRT_CONSTANT_use_color_band\n#line 30\n                                                               {\n    test;\n  }\n#elif SRT_CONSTANT_use_color_band\n#line 32\n                                                                      {\n    test;\n  }\n#else\n#line 34\n         {\n    test;\n  }\n#endif\n\n#if SRT_CONSTANT_use_color_band\n#line 38\n                                                               {\n\n#if SRT_CONSTANT_use_color_band\n#line 39\n                                                                 {\n      test;\n    }\n\n#endif\n#line 42\n  }\n\n#endif\n#line 43\n}\n\n#endif\n#line 44\n",
            "",
            "\nvoid func([[resource_table]] Resources &srt)\n{\n  if (srt.use_color_band) [[static_branch]] {\n    test;\n  } else if (srt.use_color_band) {\n    test;\n  }\n}\n",
            "Expecting next if statement to also be a static branch.",
            "\nvoid func([[resource_table]] Resources &srt)\n{\n  if (use_color_band) [[static_branch]] {\n    test;\n  }\n}\n",
            "Expecting compilation or specialization constant. Make sure SRT arguments ",
            "have the [[resource_table]] attribute.",
            "\nvoid func([[resource_table]] Resources &srt)\n{\n  if (srt.use_color_band && srt.use_color_band) [[static_branch]] {\n    test;\n  }\n}\n",
            "Expecting single condition.",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Expecting next if statement to also be a static branch.\");",
            "EXPECT_EQ(error, \"Expecting compilation or specialization constant. Make sure SRT arguments \" \"have the [[resource_table]] attribute.\");",
            "EXPECT_EQ(error, \"Expecting single condition.\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Namespace",
        named_strings: &[
            ("input", "\nstruct C {};\nvoid fn(C b) {}\nnamespace B {\nstruct D {};\nvoid fn(D b) {}\nvoid fn2()\n{\n  fn(C{});\n}\n}\n"),
            ("input", "\nnamespace A {\nint func(int a) { return 0; }\nint func2(int a)\n{\n  int func = func();\n  return func;\n}\n}\n"),
            ("expect", "\n\nint A_func(int a) { return 0; }\nint A_func2(int a)\n{\n  int func = A_func();\n  return func;\n}\n\n"),
            ("input", "\nnamespace A {\nstruct S {};\nint func(int a)\n{\n  S s;\n  return B::func(int a);\n}\nint func2(int a)\n{\n  T s;\n  s.S;\n  s.func;\n  return func(int a);\n}\n}\n"),
            ("expect", "\n\nstruct A_S {                                                 int _pad;};\n#line 3\n                   A_S A_S_ctor_() {A_S r;r._pad=0;return r;}\nint A_func(int a)\n{\n  A_S s;\n  return B_func(int a);\n}\nint A_func2(int a)\n{\n  T s;\n  s.S;\n  s.func;\n  return A_func(int a);\n}\n\n"),
            ("input", "\nnamespace A::B {\nint func(int a)\n{\n  return a;\n}\nint func2(int a)\n{\n  return func(int a);\n}\n}\n"),
            ("expect", "\n\nint A_B_func(int a)\n{\n  return a;\n}\nint A_B_func2(int a)\n{\n  return A_B_func(int a);\n}\n\n"),
            ("input", "\nnamespace A {\nvoid a() {}\nnamespace B {\nvoid b() { a(); }\n}\nvoid f() { B::b(); }\n}\n"),
            ("expect", "\n\nvoid A_a() {}\n\nvoid A_B_b() { A_a(); }\n\nvoid A_f() { A_B_b(); }\n\n"),
            ("input", "\nnamespace A {\nint test(int a) {}\nint func(int a)\n{\n  using B::test;\n  return test(a);\n}\n}\n"),
            ("expect", "\n\nint A_test(int a) {}\nint A_func(int a)\n{\n\n  return B_test(a);\n}\n\n"),
            ("input", "\nint func(int a)\n{\n  using B = A::S;\n  B b;\n  using C = A::F;\n  C f = A::B();\n  f = B();\n  B d;\n}\n"),
            ("expect", "\nint func(int a)\n{\n\n  A_S b;\n\n  A_F f = A_B();\n  f = B();\n  A_S d;\n}\n"),
            ("input", "\nnamespace A::B {\nvoid func() {}\nstruct S {};\n}\nnamespace A::B {\nusing A::B::func;\nusing S = A::B::S;\nvoid test() {\n  S s;\n  func();\n}\n}\n"),
            ("expect", "\n\nvoid A_B_func() {}\nstruct A_B_S {                                                       int _pad;};\n#line 4\n                     A_B_S A_B_S_ctor_() {A_B_S r;r._pad=0;return r;}\n#line 9\nvoid A_B_test() {\n  A_B_S s;\n  A_B_func();\n}\n\n"),
            ("input", "\nusing B = A::T;\n"),
            ("input", "\nnamespace A {\nusing namespace B;\n}\n"),
            ("input", "\nnamespace A {\nusing B::func;\n}\n"),
            ("input", "\nnamespace A {\nusing C = B::func;\n}\n"),
            ("input", "\nnamespace NS {\ntemplate<typename T> T read(T a)\n{\n  return a;\n}\ntemplate float read<float>(float);\nfloat write(float a){ return a; }\n}\n"),
            ("expect", "\n#line 3\nfloat NS_read(float a)\n{\n  return a;\n}\n#line 8\nfloat NS_write(float a){ return a; }\n\n"),
            ("input", "\nnamespace NS {\nstruct S {\n  static S static_method(S s) {\n    return S(0);\n  }\n  S other_method(int s) {\n    this->some_method();\n    return S(0);\n  }\n};\n} // End of namespace\n"),
            ("expect", "\n\nstruct NS_S {\n#line 11\nint _pad;};\n#line 14\n#ifndef GPU_METAL\nNS_S NS_S_ctor_();\nNS_S NS_S_static_method(NS_S s);\nNS_S _other_method(_ref(NS_S ,this_), int s);\n#endif\n#line 3\n                    NS_S NS_S_ctor_() {NS_S r;r._pad=0;return r;}\n         NS_S NS_S_static_method(NS_S s) {\n    return NS_S(0);\n  }\n  NS_S _other_method(_ref(NS_S ,this_), int s) {\n    _some_method(this_);\n    return NS_S(0);\n  }\n#line 13\n"),
            ("input", "\nnamespace NS {\ntemplate<> Type a<Type>() {}\n}\n"),
            ("expect", "\n\n           Type NS_aTType() {}\n\n"),
            ("input", "\nnamespace NS {\nstruct B {\n  int i;\n  static int D() { return B::C().R(); }\n  static int E() { return C().R(); }\n  static B C() { return B(0); }\n  int R() { return R(); }\n};\nB fn() { return B::C(); }\n}\n"),
            ("expect", "\n\nstruct NS_B {\n  int i;\n#line 9\n};\n\n#ifndef GPU_METAL\nNS_B NS_B_ctor_();\nint NS_B_D();\nint NS_B_E();\nNS_B NS_B_C();\nint _R(_ref(NS_B ,this_));\n#endif\n#line 3\n                    NS_B NS_B_ctor_() {NS_B r;r.i=0;return r;}\n#line 5\n         int NS_B_D() { return _R(NS_B_C()); }\n         int NS_B_E() { return _R(NS_B_C()); }\n         NS_B NS_B_C() { return NS_B(0); }\n  int _R(_ref(NS_B ,this_)) { return _R(this_); }\n#line 10\nNS_B NS_fn() { return NS_B_C(); }\n\n"),
        ],
        literals: &[
            "\nstruct C {};\nvoid fn(C b) {}\nnamespace B {\nstruct D {};\nvoid fn(D b) {}\nvoid fn2()\n{\n  fn(C{});\n}\n}\n",
            "Call to function is ambiguous. Specify namespace to remove ambiguity.",
            "\nnamespace A {\nint func(int a) { return 0; }\nint func2(int a)\n{\n  int func = func();\n  return func;\n}\n}\n",
            "\n\nint A_func(int a) { return 0; }\nint A_func2(int a)\n{\n  int func = A_func();\n  return func;\n}\n\n",
            "",
            "\nnamespace A {\nstruct S {};\nint func(int a)\n{\n  S s;\n  return B::func(int a);\n}\nint func2(int a)\n{\n  T s;\n  s.S;\n  s.func;\n  return func(int a);\n}\n}\n",
            "\n\nstruct A_S {                                                 int _pad;};\n#line 3\n                   A_S A_S_ctor_() {A_S r;r._pad=0;return r;}\nint A_func(int a)\n{\n  A_S s;\n  return B_func(int a);\n}\nint A_func2(int a)\n{\n  T s;\n  s.S;\n  s.func;\n  return A_func(int a);\n}\n\n",
            "",
            "\nnamespace A::B {\nint func(int a)\n{\n  return a;\n}\nint func2(int a)\n{\n  return func(int a);\n}\n}\n",
            "\n\nint A_B_func(int a)\n{\n  return a;\n}\nint A_B_func2(int a)\n{\n  return A_B_func(int a);\n}\n\n",
            "",
            "\nnamespace A {\nvoid a() {}\nnamespace B {\nvoid b() { a(); }\n}\nvoid f() { B::b(); }\n}\n",
            "\n\nvoid A_a() {}\n\nvoid A_B_b() { A_a(); }\n\nvoid A_f() { A_B_b(); }\n\n",
            "",
            "\nnamespace A {\nint test(int a) {}\nint func(int a)\n{\n  using B::test;\n  return test(a);\n}\n}\n",
            "\n\nint A_test(int a) {}\nint A_func(int a)\n{\n\n  return B_test(a);\n}\n\n",
            "",
            "\nint func(int a)\n{\n  using B = A::S;\n  B b;\n  using C = A::F;\n  C f = A::B();\n  f = B();\n  B d;\n}\n",
            "\nint func(int a)\n{\n\n  A_S b;\n\n  A_F f = A_B();\n  f = B();\n  A_S d;\n}\n",
            "",
            "\nnamespace A::B {\nvoid func() {}\nstruct S {};\n}\nnamespace A::B {\nusing A::B::func;\nusing S = A::B::S;\nvoid test() {\n  S s;\n  func();\n}\n}\n",
            "\n\nvoid A_B_func() {}\nstruct A_B_S {                                                       int _pad;};\n#line 4\n                     A_B_S A_B_S_ctor_() {A_B_S r;r._pad=0;return r;}\n#line 9\nvoid A_B_test() {\n  A_B_S s;\n  A_B_func();\n}\n\n",
            "",
            "\nusing B = A::T;\n",
            "The `using` keyword is not allowed in global scope.",
            "\nnamespace A {\nusing namespace B;\n}\n",
            "Unsupported `using namespace`. ",
            "Add individual `using` directives for each needed symbol.",
            "\nnamespace A {\nusing B::func;\n}\n",
            "The `using` keyword is only allowed in namespace scope to make visible symbols ",
            "from the same namespace declared in another scope, potentially from another ",
            "file.",
            "\nnamespace A {\nusing C = B::func;\n}\n",
            "The `using` keyword is only allowed in namespace scope to make visible symbols ",
            "from the same namespace declared in another scope, potentially from another ",
            "file.",
            "\nnamespace NS {\ntemplate<typename T> T read(T a)\n{\n  return a;\n}\ntemplate float read<float>(float);\nfloat write(float a){ return a; }\n}\n",
            "\n#line 3\nfloat NS_read(float a)\n{\n  return a;\n}\n#line 8\nfloat NS_write(float a){ return a; }\n\n",
            "",
            "\nnamespace NS {\nstruct S {\n  static S static_method(S s) {\n    return S(0);\n  }\n  S other_method(int s) {\n    this->some_method();\n    return S(0);\n  }\n};\n} // End of namespace\n",
            "\n\nstruct NS_S {\n#line 11\nint _pad;};\n#line 14\n#ifndef GPU_METAL\nNS_S NS_S_ctor_();\nNS_S NS_S_static_method(NS_S s);\nNS_S _other_method(_ref(NS_S ,this_), int s);\n#endif\n#line 3\n                    NS_S NS_S_ctor_() {NS_S r;r._pad=0;return r;}\n         NS_S NS_S_static_method(NS_S s) {\n    return NS_S(0);\n  }\n  NS_S _other_method(_ref(NS_S ,this_), int s) {\n    _some_method(this_);\n    return NS_S(0);\n  }\n#line 13\n",
            "",
            "\nnamespace NS {\ntemplate<> Type a<Type>() {}\n}\n",
            "\n\n           Type NS_aTType() {}\n\n",
            "",
            "\nnamespace NS {\nstruct B {\n  int i;\n  static int D() { return B::C().R(); }\n  static int E() { return C().R(); }\n  static B C() { return B(0); }\n  int R() { return R(); }\n};\nB fn() { return B::C(); }\n}\n",
            "\n\nstruct NS_B {\n  int i;\n#line 9\n};\n\n#ifndef GPU_METAL\nNS_B NS_B_ctor_();\nint NS_B_D();\nint NS_B_E();\nNS_B NS_B_C();\nint _R(_ref(NS_B ,this_));\n#endif\n#line 3\n                    NS_B NS_B_ctor_() {NS_B r;r.i=0;return r;}\n#line 5\n         int NS_B_D() { return _R(NS_B_C()); }\n         int NS_B_E() { return _R(NS_B_C()); }\n         NS_B NS_B_C() { return NS_B(0); }\n  int _R(_ref(NS_B ,this_)) { return _R(this_); }\n#line 10\nNS_B NS_fn() { return NS_B_C(); }\n\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(error, \"Call to function is ambiguous. Specify namespace to remove ambiguity.\");",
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
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"The `using` keyword is not allowed in global scope.\");",
            "EXPECT_EQ(error, \"Unsupported `using namespace`. \" \"Add individual `using` directives for each needed symbol.\");",
            "EXPECT_EQ(error, \"The `using` keyword is only allowed in namespace scope to make visible symbols \" \"from the same namespace declared in another scope, potentially from another \" \"file.\");",
            "EXPECT_EQ(error, \"The `using` keyword is only allowed in namespace scope to make visible symbols \" \"from the same namespace declared in another scope, potentially from another \" \"file.\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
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
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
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
        suite: "shader_tool", name: "Enum",
        named_strings: &[
            ("input", "\nenum class enum_class : int {\n  VALUE = 0,\n};\n"),
            ("expect", "\n#line 3\nconstant static constexpr int enum_class_VALUE = 0;\n\n#define enum_class int\n#line 2\n\nenum_class enum_class_ctor_() { return enum_class(0); }\n#line 2\n\n"),
            ("input", "\nenum E : int { A, B = 2, C, D = 1, E };\n"),
            ("expect", "\nconstant static constexpr int A = 0;\n#line 2\nconstant static constexpr int B = 2;\n#line 2\nconstant static constexpr int C = B + 1;\n#line 2\nconstant static constexpr int D = 1;\n#line 2\nconstant static constexpr int E = D + 1;\n\n#define E int\n#line 2\n\nE E_ctor_() { return E(0); }\n#line 2\n\n"),
            ("input", "\nenum class enum_class : int {\n  VALUE = 0,\n};\n"),
            ("expect", "\n#line 3\nconstant static constexpr int enum_class_VALUE = 0;\n\n#define enum_class int\n#line 2\n\nenum_class enum_class_ctor_() { return enum_class(0); }\n#line 2\n\n"),
            ("input", "\nenum class enum_class {\n  VALUE = 0,\n};\n"),
        ],
        literals: &[
            "\nenum class enum_class : int {\n  VALUE = 0,\n};\n",
            "\n#line 3\nconstant static constexpr int enum_class_VALUE = 0;\n\n#define enum_class int\n#line 2\n\nenum_class enum_class_ctor_() { return enum_class(0); }\n#line 2\n\n",
            "",
            "\nenum E : int { A, B = 2, C, D = 1, E };\n",
            "\nconstant static constexpr int A = 0;\n#line 2\nconstant static constexpr int B = 2;\n#line 2\nconstant static constexpr int C = B + 1;\n#line 2\nconstant static constexpr int D = 1;\n#line 2\nconstant static constexpr int E = D + 1;\n\n#define E int\n#line 2\n\nE E_ctor_() { return E(0); }\n#line 2\n\n",
            "",
            "\nenum class enum_class : int {\n  VALUE = 0,\n};\n",
            "\n#line 3\nconstant static constexpr int enum_class_VALUE = 0;\n\n#define enum_class int\n#line 2\n\nenum_class enum_class_ctor_() { return enum_class(0); }\n#line 2\n\n",
            "",
            "\nenum class enum_class {\n  VALUE = 0,\n};\n",
            "enum declaration must explicitly use an underlying type",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"enum declaration must explicitly use an underlying type\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "MatrixConstructors",
        named_strings: &[
            ("input", "mat3(a); mat3 a; my_mat4x4(a); mat2x2(a); mat3x2(a);"),
            ("expect", "__mat3x3(a); mat3 a; my_mat4x4(a); __mat2x2(a); mat3x2(a);"),
        ],
        literals: &[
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
        suite: "shader_tool", name: "ResourceGuard",
        named_strings: &[
            ("input", "\nvoid my_func() {\n  interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n}\n"),
            ("expect", "\nvoid my_func() {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 3\n  interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n\n#endif\n#line 4\n}\n"),
            ("input", "\nuint my_func() {\n  uint i = 0;\n  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  return i;\n}\n"),
            ("expect", "\nuint my_func() {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 3\n  uint i = 0;\n  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  return i;\n\n#else\n#line 3\n  return uint(0);\n#endif\n#line 6\n}\n"),
            ("input", "\nuint my_func() {\n  uint i = 0;\n  {\n    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  }\n  return i;\n}\n"),
            ("expect", "\nuint my_func() {\n  uint i = 0;\n  {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 5\n    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n\n#endif\n#line 6\n  }\n  return i;\n}\n"),
            ("input", "\nuint my_func() {\n  uint i = 0;\n  {\n    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n    i += buffer_get(draw_resource_id, resource_id_buf)[0];\n  }\n  return i;\n}\n"),
            ("expect", "\nuint my_func() {\n  uint i = 0;\n  {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 5\n\n#if defined(CREATE_INFO_draw_resource_id)\n#line 5\n    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n    i += buffer_get(draw_resource_id, resource_id_buf)[0];\n\n#endif\n\n#endif\n#line 7\n  }\n  return i;\n}\n"),
            ("input", "\ntemplate<> uint my_func<uint>(uint i) {\n  return buffer_get(draw_resource_id, resource_id_buf)[i];\n}\n"),
            ("expect", "\n           uint my_funcTuint(uint i) {\n\n#if defined(CREATE_INFO_draw_resource_id)\n#line 3\n  return buffer_get(draw_resource_id, resource_id_buf)[i];\n\n#else\n#line 3\n  return uint(0);\n#endif\n#line 4\n}\n"),
        ],
        literals: &[
            "\nvoid my_func() {\n  interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n}\n",
            "\nvoid my_func() {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 3\n  interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n\n#endif\n#line 4\n}\n",
            "",
            "\nuint my_func() {\n  uint i = 0;\n  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  return i;\n}\n",
            "\nuint my_func() {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 3\n  uint i = 0;\n  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  return i;\n\n#else\n#line 3\n  return uint(0);\n#endif\n#line 6\n}\n",
            "",
            "\nuint my_func() {\n  uint i = 0;\n  {\n    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  }\n  return i;\n}\n",
            "\nuint my_func() {\n  uint i = 0;\n  {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 5\n    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n\n#endif\n#line 6\n  }\n  return i;\n}\n",
            "",
            "\nuint my_func() {\n  uint i = 0;\n  {\n    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n    i += buffer_get(draw_resource_id, resource_id_buf)[0];\n  }\n  return i;\n}\n",
            "\nuint my_func() {\n  uint i = 0;\n  {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 5\n\n#if defined(CREATE_INFO_draw_resource_id)\n#line 5\n    i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n    i += buffer_get(draw_resource_id, resource_id_buf)[0];\n\n#endif\n\n#endif\n#line 7\n  }\n  return i;\n}\n",
            "",
            "\ntemplate<> uint my_func<uint>(uint i) {\n  return buffer_get(draw_resource_id, resource_id_buf)[i];\n}\n",
            "\n           uint my_funcTuint(uint i) {\n\n#if defined(CREATE_INFO_draw_resource_id)\n#line 3\n  return buffer_get(draw_resource_id, resource_id_buf)[i];\n\n#else\n#line 3\n  return uint(0);\n#endif\n#line 4\n}\n",
            "",
        ],
        assertions: &[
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
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "EmptyStruct",
        named_strings: &[
            ("input", "\nclass S {};\nstruct T {};\nstruct U {\n  static void fn() {}\n};\n"),
            ("expect", "\nstruct S {                                           int _pad;};\n#line 2\n                 S S_ctor_() {S r;r._pad=0;return r;}\nstruct T {                                           int _pad;};\n#line 3\n                 T T_ctor_() {T r;r._pad=0;return r;}\nstruct U {\n\nint _pad;};\n\n#ifndef GPU_METAL\nU U_ctor_();\nvoid U_fn();\n#endif\n#line 4\n                 U U_ctor_() {U r;r._pad=0;return r;}\n         void U_fn() {}\n#line 7\n"),
        ],
        literals: &[
            "\nclass S {};\nstruct T {};\nstruct U {\n  static void fn() {}\n};\n",
            "\nstruct S {                                           int _pad;};\n#line 2\n                 S S_ctor_() {S r;r._pad=0;return r;}\nstruct T {                                           int _pad;};\n#line 3\n                 T T_ctor_() {T r;r._pad=0;return r;}\nstruct U {\n\nint _pad;};\n\n#ifndef GPU_METAL\nU U_ctor_();\nvoid U_fn();\n#endif\n#line 4\n                 U U_ctor_() {U r;r._pad=0;return r;}\n         void U_fn() {}\n#line 7\n",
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
        suite: "shader_tool", name: "StructuredBindings",
        named_strings: &[
            ("input", "\nstruct S {\n  int i;\n  float b;\n};\n\nS test()\n{\n  return S{};\n}\n\nvoid fn(S u, S &v)\n{\n  S t;\n  S &r = t;\n  {\n    int u;\n    int t;\n  }\n  auto [a, b] = S{};\n  auto [c, d] = test();\n  auto [e, f] = t;\n  auto [g, h] = u;\n  auto [i, j] = r;\n  auto [k, l] = v;\n}\n"),
            ("expect", "\nstruct S {\n  int i;\n  float b;\n};\n#line 2\n                 S S_ctor_() {S r;r.i=0;r.b=0.0f;return r;}\n#line 7\nS test()\n{\n  return S_ctor_();\n}\n\nvoid fn(S u, _ref(S ,v))\n{\n  S t;\n\n  {\n    int u;\n    int t;\n  }\n  S _u0= S_ctor_();int a=_u0.i;float b=_u0.b;\n  S _u1= test();int c=_u1.i;float d=_u1.b;\n  S _u2= t;int e=_u2.i;float f=_u2.b;\n  S _u3= u;int g=_u3.i;float h=_u3.b;\n  S _u4= t;int i=_u4.i;float j=_u4.b;\n  S _u5= v;int k=_u5.i;float l=_u5.b;\n}\n"),
        ],
        literals: &[
            "\nstruct S {\n  int i;\n  float b;\n};\n\nS test()\n{\n  return S{};\n}\n\nvoid fn(S u, S &v)\n{\n  S t;\n  S &r = t;\n  {\n    int u;\n    int t;\n  }\n  auto [a, b] = S{};\n  auto [c, d] = test();\n  auto [e, f] = t;\n  auto [g, h] = u;\n  auto [i, j] = r;\n  auto [k, l] = v;\n}\n",
            "\nstruct S {\n  int i;\n  float b;\n};\n#line 2\n                 S S_ctor_() {S r;r.i=0;r.b=0.0f;return r;}\n#line 7\nS test()\n{\n  return S_ctor_();\n}\n\nvoid fn(S u, _ref(S ,v))\n{\n  S t;\n\n  {\n    int u;\n    int t;\n  }\n  S _u0= S_ctor_();int a=_u0.i;float b=_u0.b;\n  S _u1= test();int c=_u1.i;float d=_u1.b;\n  S _u2= t;int e=_u2.i;float f=_u2.b;\n  S _u3= u;int g=_u3.i;float h=_u3.b;\n  S _u4= t;int i=_u4.i;float j=_u4.b;\n  S _u5= v;int k=_u5.i;float l=_u5.b;\n}\n",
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
        suite: "shader_tool", name: "StructMethods",
        named_strings: &[
            ("input", "\nclass S {\n private:\n  int member;\n  int this_member;\n\n public:\n  static S construct()\n  {\n    S a;\n    a.member = 0;\n    a.this_member = 0;\n    return a;\n  }\n\n  int another_member;\n\n  S function(int i)\n  {\n    this->member = i;\n    this_member++;\n    return *this;\n  }\n\n  int size() const\n  {\n    return this->member;\n  }\n};\n\nvoid main()\n{\n  S s = S::construct();\n  f.f();\n  f(0).f();\n  f().f();\n  l.o.t();\n  l.o(0).t();\n  l.o().t();\n  l[0].o();\n  l.o[0].t();\n  l.o().t[0];\n}\n"),
            ("expect", "\nstruct S {\n\n  int member;\n  int this_member;\n#line 16\n  int another_member;\n#line 29\n};\n#line 32\n#ifndef GPU_METAL\nS S_ctor_();\nS S_construct();\nS _function(_ref(S ,this_), int i);\nint _size(const S this_);\n#endif\n#line 2\n                 S S_ctor_() {S r;r.member=0;r.this_member=0;r.another_member=0;return r;}\n#line 8\n         S S_construct()\n  {\n    S a;\n    a.member = 0;\n    a.this_member = 0;\n    return a;\n  }\n#line 18\n  S _function(_ref(S ,this_), int i)\n  {\n    this_.member = i;\n    this_.this_member++;\n    return this_;\n  }\n#line 25\n  int _size(const S this_)\n  {\n    return this_.member;\n  }\n#line 31\nvoid main()\n{\n  S s = S_construct();\n  _f(f);\n  _f(f(0));\n  _f(f());\n  _t(l.o);\n  _t(_o(l, 0));\n  _t(_o(l));\n  _o(l[0]);\n  _t(l.o[0]);\n  _o(l).t[0];\n}\n"),
            ("input", "\nstruct A {\n  int a;\n  uint b;\n  float fn1() { return a; }\n  float fn2() { int fn2; return fn1(); }\n  static float fn3() { int a; return a; }\n};\n"),
            ("expect", "\nstruct A {\n  int a;\n  uint b;\n#line 8\n};\n\n#ifndef GPU_METAL\nA A_ctor_();\nfloat _fn1(_ref(A ,this_));\nfloat _fn2(_ref(A ,this_));\nfloat A_fn3();\n#endif\n#line 2\n                 A A_ctor_() {A r;r.a=0;r.b=0u;return r;}\n#line 5\n  float _fn1(_ref(A ,this_)) { return this_.a; }\n  float _fn2(_ref(A ,this_)) { int fn2; return _fn1(this_); }\n         float A_fn3() { int a; return a; }\n#line 9\n"),
            ("input", "\nstruct A {\n  int a;\n  float fn1(int a) { return a; }\n};\n"),
            ("input", "\nstruct A {\n  int a;\n  float fn1() { int a; return a; }\n};\n"),
            ("input", "\nclass S {\n  int xzwy() const\n  {\n  }\n};\n"),
            ("expect", "\n"),
        ],
        literals: &[
            "\nclass S {\n private:\n  int member;\n  int this_member;\n\n public:\n  static S construct()\n  {\n    S a;\n    a.member = 0;\n    a.this_member = 0;\n    return a;\n  }\n\n  int another_member;\n\n  S function(int i)\n  {\n    this->member = i;\n    this_member++;\n    return *this;\n  }\n\n  int size() const\n  {\n    return this->member;\n  }\n};\n\nvoid main()\n{\n  S s = S::construct();\n  f.f();\n  f(0).f();\n  f().f();\n  l.o.t();\n  l.o(0).t();\n  l.o().t();\n  l[0].o();\n  l.o[0].t();\n  l.o().t[0];\n}\n",
            "\nstruct S {\n\n  int member;\n  int this_member;\n#line 16\n  int another_member;\n#line 29\n};\n#line 32\n#ifndef GPU_METAL\nS S_ctor_();\nS S_construct();\nS _function(_ref(S ,this_), int i);\nint _size(const S this_);\n#endif\n#line 2\n                 S S_ctor_() {S r;r.member=0;r.this_member=0;r.another_member=0;return r;}\n#line 8\n         S S_construct()\n  {\n    S a;\n    a.member = 0;\n    a.this_member = 0;\n    return a;\n  }\n#line 18\n  S _function(_ref(S ,this_), int i)\n  {\n    this_.member = i;\n    this_.this_member++;\n    return this_;\n  }\n#line 25\n  int _size(const S this_)\n  {\n    return this_.member;\n  }\n#line 31\nvoid main()\n{\n  S s = S_construct();\n  _f(f);\n  _f(f(0));\n  _f(f());\n  _t(l.o);\n  _t(_o(l, 0));\n  _t(_o(l));\n  _o(l[0]);\n  _t(l.o[0]);\n  _o(l).t[0];\n}\n",
            "",
            "\nstruct A {\n  int a;\n  uint b;\n  float fn1() { return a; }\n  float fn2() { int fn2; return fn1(); }\n  static float fn3() { int a; return a; }\n};\n",
            "\nstruct A {\n  int a;\n  uint b;\n#line 8\n};\n\n#ifndef GPU_METAL\nA A_ctor_();\nfloat _fn1(_ref(A ,this_));\nfloat _fn2(_ref(A ,this_));\nfloat A_fn3();\n#endif\n#line 2\n                 A A_ctor_() {A r;r.a=0;r.b=0u;return r;}\n#line 5\n  float _fn1(_ref(A ,this_)) { return this_.a; }\n  float _fn2(_ref(A ,this_)) { int fn2; return _fn1(this_); }\n         float A_fn3() { int a; return a; }\n#line 9\n",
            "",
            "\nstruct A {\n  int a;\n  float fn1(int a) { return a; }\n};\n",
            "Class member shadowing.",
            "\nstruct A {\n  int a;\n  float fn1() { int a; return a; }\n};\n",
            "Class member shadowing.",
            "\nclass S {\n  int xzwy() const\n  {\n  }\n};\n",
            "\n",
            "Method name matching swizzles accessor are forbidden.",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Class member shadowing.\");",
            "EXPECT_EQ(error, \"Class member shadowing.\");",
            "EXPECT_EQ(error, \"Method name matching swizzles accessor are forbidden.\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "SrtMutations",
        named_strings: &[
            ("input", "\nfloat fn([[resource_table]] SRT &srt) {\n  return srt.member;\n}\n"),
            ("expect", "\n\n#if defined(CREATE_INFO_SRT)\n#line 2\nfloat fn(SRT  srt) {\n  return srt_access(SRT, member);\n}\n\n#endif\n#line 5\n"),
            ("input", "\nfloat fn([[resource_table]] SRT srt) {\n  return srt.member;\n}\n"),
            ("input", "\nfloat fn([[resource_table]] SRT &srt) {\n  [[resource_table]] OtherSRT &other_srt = srt.other_srt;\n  return other_srt.member;\n}\n"),
            ("expect", "\n\n#if defined(CREATE_INFO_SRT)\n#line 2\nfloat fn(SRT  srt) {\n\n  return srt_access(OtherSRT, member);\n}\n\n#endif\n#line 6\n"),
        ],
        literals: &[
            "\nfloat fn([[resource_table]] SRT &srt) {\n  return srt.member;\n}\n",
            "\n\n#if defined(CREATE_INFO_SRT)\n#line 2\nfloat fn(SRT  srt) {\n  return srt_access(SRT, member);\n}\n\n#endif\n#line 5\n",
            "",
            "\nfloat fn([[resource_table]] SRT srt) {\n  return srt.member;\n}\n",
            "Shader Resource Table arguments must be references.",
            "\nfloat fn([[resource_table]] SRT &srt) {\n  [[resource_table]] OtherSRT &other_srt = srt.other_srt;\n  return other_srt.member;\n}\n",
            "\n\n#if defined(CREATE_INFO_SRT)\n#line 2\nfloat fn(SRT  srt) {\n\n  return srt_access(OtherSRT, member);\n}\n\n#endif\n#line 6\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Shader Resource Table arguments must be references.\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "EntryPointResources",
        named_strings: &[
            ("input", "\nnamespace ns {\n\nstruct VertOut {\n  [[smooth]] float3 local_pos;\n};\n\nstruct FragOut {\n  [[frag_color(0)]] float3 color;\n  [[frag_color(1), index(1)]] uint test;\n};\n\ntemplate<typename T>\nstruct VertIn {\n  [[attribute(0)]] T pos;\n};\ntemplate struct VertIn<float>;\n\n[[vertex]] void vertex_function([[resource_table]] Resources &srt,\n                                [[in]] const VertIn<float> &v_in,\n                                [[out, condition(cond)]] VertOut &v_out,\n                                [[base_instance]] const int &base_instance,\n                                [[point_size]] float &point_size,\n                                [[clip_distance]] float (&clip_distance)[6],\n                                [[layer]] int &layer,\n                                [[viewport_index]] int &viewport_index,\n                                [[position]] float4 &out_position)\n{\n  base_instance;\n  point_size;\n  clip_distance;\n  layer;\n  viewport_index;\n  out_position;\n}\n\n[[fragment]] void fragment_function([[resource_table]] Resources &srt,\n                                    [[in, condition(cond)]] const VertOut &v_out,\n                                    [[out]] FragOut &frag_out,\n                                    [[frag_depth(greater)]] float depth,\n                                    [[frag_stencil_ref]] int stencil,\n                                    [[layer]] const int &layer,\n                                    [[viewport_index]] const int &viewport_index,\n                                    [[point_coord]] const float2 pt_co,\n                                    [[front_facing]] const bool facing,\n                                    [[frag_coord]] const float4 in_position)\n{\n  layer;\n  viewport_index;\n  depth;\n  stencil;\n  in_position;\n  pt_co;\n  facing;\n}\n\n[[compute]] void compute_function([[resource_table]] Resources &srt,\n                                  [[global_invocation_id]] const uint3 &global_invocation_id,\n                                  [[local_invocation_id]] const uint3 &local_invocation_id,\n                                  [[local_invocation_index]] const uint &local_invocation_index,\n                                  [[work_group_id]] const uint3 &workgroup_id,\n                                  [[num_work_groups]] const uint3 &num_work_groups)\n{\n  global_invocation_id;\n  local_invocation_id;\n  local_invocation_index;\n  workgroup_id;\n  num_work_groups;\n}\n\n}\n"),
            ("expect", "\n#line 4\nstruct ns_VertOut {\n             float3 local_pos;\n};\n#line 4\n                          ns_VertOut ns_VertOut_ctor_() {ns_VertOut r;r.local_pos=float3(0);return r;}\n#line 8\nstruct ns_FragOut {\n                    float3 color;\n                              uint test;\n};\n#line 8\n                          ns_FragOut ns_FragOut_ctor_() {ns_FragOut r;r.color=float3(0);r.test=0u;return r;}\n#line 14\nstruct ns_VertInTfloat {\n                   float pos;\n};\n#line 14\n                               ns_VertInTfloat ns_VertInTfloat_ctor_() {ns_VertInTfloat r;r.pos=0.0f;return r;}\n#line 20\n\n#if defined(CREATE_INFO_Resources)\n#line 20\n\n#if defined(ENTRY_POINT_ns_vertex_function)\n#line 20\n           void ns_vertex_function(\n#line 28\n                                                                 )\n{\n#if defined(GPU_VERTEX_SHADER)\n#line 29\n  Resources srt = Resources_ctor_();\n  gpu_BaseInstance;\n  gl_PointSize;\n  gl_ClipDistance;\n  gl_Layer;\n  gpu_ViewportIndex;\n  gl_Position;\n\n#endif\n#line 36\n}\n#endif\n#endif\n#line 38\n\n#if defined(CREATE_INFO_Resources)\n#line 38\n\n#if defined(ENTRY_POINT_ns_fragment_function)\n#line 38\n             void ns_fragment_function(\n#line 47\n                                                                           )\n{\n#if defined(GPU_FRAGMENT_SHADER)\n#line 48\n  Resources srt = Resources_ctor_();\n  gl_Layer;\n  gpu_ViewportIndex;\n  gl_FragDepth;\n  gl_FragStencilRefARB;\n  gl_FragCoord;\n  gl_PointCoord;\n  gl_FrontFacing;\n\n#endif\n#line 56\n}\n#endif\n#endif\n#line 58\n\n#if defined(CREATE_INFO_Resources)\n#line 58\n\n#if defined(ENTRY_POINT_ns_compute_function)\n#line 58\n            void ns_compute_function(\n#line 63\n                                                                                  )\n{\n#if defined(GPU_COMPUTE_SHADER)\n#line 64\n  Resources srt = Resources_ctor_();\n  gl_GlobalInvocationID;\n  gl_LocalInvocationID;\n  gl_LocalInvocationIndex;\n  gl_WorkGroupID;\n  gl_NumWorkGroups;\n\n#endif\n#line 70\n}\n#endif\n#endif\n"),
            ("expect_infos", "#pragma once\n\nGPU_SHADER_CREATE_INFO(ns_VertInTfloat)\nVERTEX_IN(0, float, pos)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_FragOut)\nFRAGMENT_OUT(0, float3, ns_FragOut_color)\nFRAGMENT_OUT_DUAL(1, uint, ns_FragOut_test, SRC_1)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_INTERFACE_INFO(ns_VertOut_t)\nSMOOTH(float3, ns_VertOut_local_pos)\nGPU_SHADER_INTERFACE_END()\n\nGPU_SHADER_CREATE_INFO(ns_vertex_function_infos_)\nADDITIONAL_INFO(Resources)\nADDITIONAL_INFO(ns_VertInTfloat)\nVERTEX_OUT(ns_VertOut_t)\n.builtins(BuiltinBits::INSTANCE_ID)\n.builtins(BuiltinBits::POINT_SIZE)\n.builtins(BuiltinBits::LAYER)\n.builtins(BuiltinBits::VIEWPORT_INDEX)\n.builtins(BuiltinBits::CLIP_DISTANCES)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_fragment_function_infos_)\nDEPTH_WRITE(DepthWrite::GREATER)\n.builtins(BuiltinBits::STENCIL_REF)\n.builtins(BuiltinBits::POINT_COORD)\n.builtins(BuiltinBits::FRONT_FACING)\n.builtins(BuiltinBits::FRAG_COORD)\nADDITIONAL_INFO(Resources)\nADDITIONAL_INFO(ns_FragOut)\n.builtins(BuiltinBits::LAYER)\n.builtins(BuiltinBits::VIEWPORT_INDEX)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_compute_function_infos_)\nADDITIONAL_INFO(Resources)\n.builtins(BuiltinBits::GLOBAL_INVOCATION_ID)\n.builtins(BuiltinBits::LOCAL_INVOCATION_ID)\n.builtins(BuiltinBits::LOCAL_INVOCATION_INDEX)\n.builtins(BuiltinBits::WORK_GROUP_ID)\n.builtins(BuiltinBits::NUM_WORK_GROUP)\nGPU_SHADER_CREATE_END()\n\n"),
        ],
        literals: &[
            "\nnamespace ns {\n\nstruct VertOut {\n  [[smooth]] float3 local_pos;\n};\n\nstruct FragOut {\n  [[frag_color(0)]] float3 color;\n  [[frag_color(1), index(1)]] uint test;\n};\n\ntemplate<typename T>\nstruct VertIn {\n  [[attribute(0)]] T pos;\n};\ntemplate struct VertIn<float>;\n\n[[vertex]] void vertex_function([[resource_table]] Resources &srt,\n                                [[in]] const VertIn<float> &v_in,\n                                [[out, condition(cond)]] VertOut &v_out,\n                                [[base_instance]] const int &base_instance,\n                                [[point_size]] float &point_size,\n                                [[clip_distance]] float (&clip_distance)[6],\n                                [[layer]] int &layer,\n                                [[viewport_index]] int &viewport_index,\n                                [[position]] float4 &out_position)\n{\n  base_instance;\n  point_size;\n  clip_distance;\n  layer;\n  viewport_index;\n  out_position;\n}\n\n[[fragment]] void fragment_function([[resource_table]] Resources &srt,\n                                    [[in, condition(cond)]] const VertOut &v_out,\n                                    [[out]] FragOut &frag_out,\n                                    [[frag_depth(greater)]] float depth,\n                                    [[frag_stencil_ref]] int stencil,\n                                    [[layer]] const int &layer,\n                                    [[viewport_index]] const int &viewport_index,\n                                    [[point_coord]] const float2 pt_co,\n                                    [[front_facing]] const bool facing,\n                                    [[frag_coord]] const float4 in_position)\n{\n  layer;\n  viewport_index;\n  depth;\n  stencil;\n  in_position;\n  pt_co;\n  facing;\n}\n\n[[compute]] void compute_function([[resource_table]] Resources &srt,\n                                  [[global_invocation_id]] const uint3 &global_invocation_id,\n                                  [[local_invocation_id]] const uint3 &local_invocation_id,\n                                  [[local_invocation_index]] const uint &local_invocation_index,\n                                  [[work_group_id]] const uint3 &workgroup_id,\n                                  [[num_work_groups]] const uint3 &num_work_groups)\n{\n  global_invocation_id;\n  local_invocation_id;\n  local_invocation_index;\n  workgroup_id;\n  num_work_groups;\n}\n\n}\n",
            "\n#line 4\nstruct ns_VertOut {\n             float3 local_pos;\n};\n#line 4\n                          ns_VertOut ns_VertOut_ctor_() {ns_VertOut r;r.local_pos=float3(0);return r;}\n#line 8\nstruct ns_FragOut {\n                    float3 color;\n                              uint test;\n};\n#line 8\n                          ns_FragOut ns_FragOut_ctor_() {ns_FragOut r;r.color=float3(0);r.test=0u;return r;}\n#line 14\nstruct ns_VertInTfloat {\n                   float pos;\n};\n#line 14\n                               ns_VertInTfloat ns_VertInTfloat_ctor_() {ns_VertInTfloat r;r.pos=0.0f;return r;}\n#line 20\n\n#if defined(CREATE_INFO_Resources)\n#line 20\n\n#if defined(ENTRY_POINT_ns_vertex_function)\n#line 20\n           void ns_vertex_function(\n#line 28\n                                                                 )\n{\n#if defined(GPU_VERTEX_SHADER)\n#line 29\n  Resources srt = Resources_ctor_();\n  gpu_BaseInstance;\n  gl_PointSize;\n  gl_ClipDistance;\n  gl_Layer;\n  gpu_ViewportIndex;\n  gl_Position;\n\n#endif\n#line 36\n}\n#endif\n#endif\n#line 38\n\n#if defined(CREATE_INFO_Resources)\n#line 38\n\n#if defined(ENTRY_POINT_ns_fragment_function)\n#line 38\n             void ns_fragment_function(\n#line 47\n                                                                           )\n{\n#if defined(GPU_FRAGMENT_SHADER)\n#line 48\n  Resources srt = Resources_ctor_();\n  gl_Layer;\n  gpu_ViewportIndex;\n  gl_FragDepth;\n  gl_FragStencilRefARB;\n  gl_FragCoord;\n  gl_PointCoord;\n  gl_FrontFacing;\n\n#endif\n#line 56\n}\n#endif\n#endif\n#line 58\n\n#if defined(CREATE_INFO_Resources)\n#line 58\n\n#if defined(ENTRY_POINT_ns_compute_function)\n#line 58\n            void ns_compute_function(\n#line 63\n                                                                                  )\n{\n#if defined(GPU_COMPUTE_SHADER)\n#line 64\n  Resources srt = Resources_ctor_();\n  gl_GlobalInvocationID;\n  gl_LocalInvocationID;\n  gl_LocalInvocationIndex;\n  gl_WorkGroupID;\n  gl_NumWorkGroups;\n\n#endif\n#line 70\n}\n#endif\n#endif\n",
            "#pragma once\n\nGPU_SHADER_CREATE_INFO(ns_VertInTfloat)\nVERTEX_IN(0, float, pos)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_FragOut)\nFRAGMENT_OUT(0, float3, ns_FragOut_color)\nFRAGMENT_OUT_DUAL(1, uint, ns_FragOut_test, SRC_1)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_INTERFACE_INFO(ns_VertOut_t)\nSMOOTH(float3, ns_VertOut_local_pos)\nGPU_SHADER_INTERFACE_END()\n\nGPU_SHADER_CREATE_INFO(ns_vertex_function_infos_)\nADDITIONAL_INFO(Resources)\nADDITIONAL_INFO(ns_VertInTfloat)\nVERTEX_OUT(ns_VertOut_t)\n.builtins(BuiltinBits::INSTANCE_ID)\n.builtins(BuiltinBits::POINT_SIZE)\n.builtins(BuiltinBits::LAYER)\n.builtins(BuiltinBits::VIEWPORT_INDEX)\n.builtins(BuiltinBits::CLIP_DISTANCES)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_fragment_function_infos_)\nDEPTH_WRITE(DepthWrite::GREATER)\n.builtins(BuiltinBits::STENCIL_REF)\n.builtins(BuiltinBits::POINT_COORD)\n.builtins(BuiltinBits::FRONT_FACING)\n.builtins(BuiltinBits::FRAG_COORD)\nADDITIONAL_INFO(Resources)\nADDITIONAL_INFO(ns_FragOut)\n.builtins(BuiltinBits::LAYER)\n.builtins(BuiltinBits::VIEWPORT_INDEX)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_compute_function_infos_)\nADDITIONAL_INFO(Resources)\n.builtins(BuiltinBits::GLOBAL_INVOCATION_ID)\n.builtins(BuiltinBits::LOCAL_INVOCATION_ID)\n.builtins(BuiltinBits::LOCAL_INVOCATION_INDEX)\n.builtins(BuiltinBits::WORK_GROUP_ID)\n.builtins(BuiltinBits::NUM_WORK_GROUP)\nGPU_SHADER_CREATE_END()\n\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(infos, expect_infos);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "PipelineDescription",
        named_strings: &[
            ("input", "\nnamespace ns {\n\nPipelineGraphic graphic_pipe(vertex_func, fragment_func, Type{.a = true, .b = 9, .c = 3u});\nPipelineCompute compute_pipe(compute_func, Type{.a = true, .b = 8, .c = 7u});\n\n}\n"),
            ("expect", "\n\n"),
            ("expect_infos", "#pragma once\n\nGPU_SHADER_CREATE_INFO(ns_graphic_pipe)\nGRAPHIC_SOURCE(\"test.bsl\")\nVERTEX_FUNCTION(\"vertex_func\")\nFRAGMENT_FUNCTION(\"fragment_func\")\nADDITIONAL_INFO(vertex_func_infos_)\nADDITIONAL_INFO(fragment_func_infos_)\nCOMPILATION_CONSTANT(bool, a, true)\nCOMPILATION_CONSTANT(int, b, 9)\nCOMPILATION_CONSTANT(uint, c, 3u)\nDO_STATIC_COMPILATION()\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_compute_pipe)\nCOMPUTE_SOURCE(\"test.bsl\")\nCOMPUTE_FUNCTION(\"compute_func\")\nADDITIONAL_INFO(compute_func_infos_)\nCOMPILATION_CONSTANT(bool, a, true)\nCOMPILATION_CONSTANT(int, b, 8)\nCOMPILATION_CONSTANT(uint, c, 7u)\nDO_STATIC_COMPILATION()\nGPU_SHADER_CREATE_END()\n\n"),
        ],
        literals: &[
            "\nnamespace ns {\n\nPipelineGraphic graphic_pipe(vertex_func, fragment_func, Type{.a = true, .b = 9, .c = 3u});\nPipelineCompute compute_pipe(compute_func, Type{.a = true, .b = 8, .c = 7u});\n\n}\n",
            "\n\n",
            "#pragma once\n\nGPU_SHADER_CREATE_INFO(ns_graphic_pipe)\nGRAPHIC_SOURCE(\"test.bsl\")\nVERTEX_FUNCTION(\"vertex_func\")\nFRAGMENT_FUNCTION(\"fragment_func\")\nADDITIONAL_INFO(vertex_func_infos_)\nADDITIONAL_INFO(fragment_func_infos_)\nCOMPILATION_CONSTANT(bool, a, true)\nCOMPILATION_CONSTANT(int, b, 9)\nCOMPILATION_CONSTANT(uint, c, 3u)\nDO_STATIC_COMPILATION()\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_compute_pipe)\nCOMPUTE_SOURCE(\"test.bsl\")\nCOMPUTE_FUNCTION(\"compute_func\")\nADDITIONAL_INFO(compute_func_infos_)\nCOMPILATION_CONSTANT(bool, a, true)\nCOMPILATION_CONSTANT(int, b, 8)\nCOMPILATION_CONSTANT(uint, c, 7u)\nDO_STATIC_COMPILATION()\nGPU_SHADER_CREATE_END()\n\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(infos, expect_infos);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "InitializerList",
        named_strings: &[
            ("input", "\nT fn1() { return T{1, 2}; }\nT fn2() { return T{1, 2, }; }\nT fn3() { return T{.a=1, .b=2}; }\nT fn4() { return T{.a=1, .b=2, }; }\nT fn5() { return {1, 2}; }\nT fn6() { return {1, 2, }; }\nT fn7() { return {.a=1, .b=2}; }\nT fn8() { return {.a=1, .b=2, }; }\nvoid fn() {\n  T t1=T{1, 2};\n  T t2=T{1, 2, };\n  T t3=T{.a=1, .b=2};\n  T t4=T{.a=1, .b=2, };\n  T t5={1, 2};\n  T t6={1, 2, };\n  T t7={.a=1, .b=2};\n  T t8={.a=1, .b=2, };\n  T t9=T{.a=1, .b=T{0, 2}.x};\n  T t10=T{1, T{0, 2}.x};\n}\n"),
            ("expect", "\nT fn1() { return _ctor(T) 1, 2 _rotc() ; }\nT fn2() { return _ctor(T) 1, 2   _rotc() ; }\nT fn3() { {T _tmp ;    _tmp.a=1;  _tmp.b=2;   return _tmp;}; }\nT fn4() { {T _tmp ;    _tmp.a=1;  _tmp.b=2  ;   return _tmp;}; }\nT fn5() { return _ctor(T) 1, 2 _rotc() ; }\nT fn6() { return _ctor(T) 1, 2   _rotc() ; }\nT fn7() { {T _tmp ;    _tmp.a=1;  _tmp.b=2;   return _tmp;}; }\nT fn8() { {T _tmp ;    _tmp.a=1;  _tmp.b=2  ;   return _tmp;}; }\nvoid fn() {\n  T t1=_ctor(T) 1, 2 _rotc() ;\n  T t2=_ctor(T) 1, 2   _rotc() ;\n  T t3;   t3.a=1;  t3.b=2;\n  T t4;   t4.a=1;  t4.b=2  ;\n  T t5=_ctor(T) 1, 2 _rotc() ;\n  T t6=_ctor(T) 1, 2   _rotc() ;\n  T t7;   t7.a=1;  t7.b=2;\n  T t8;   t8.a=1;  t8.b=2  ;\n  T t9;   t9.a=1;  t9.b=_ctor(T) 0, 2 _rotc() .x;\n  T t10=_ctor(T) 1, _ctor(T) 0, 2 _rotc() .x _rotc() ;\n}\n"),
            ("input", "\nvoid fn() {\n  T t9={1, T{.a=1, .b=2}.a};\n}\n"),
            ("input", "\nvoid fn() {\n  T t10={1, float4{0}};\n}\n"),
            ("input", "\nvoid fn() {\n  T t11={.a=1, .b=T{.a=1, .b=2}.a};\n}\n"),
            ("input", "\nvoid fn() {\n  T t12={.a=1, .b=float4{0}};\n}\n"),
        ],
        literals: &[
            "\nT fn1() { return T{1, 2}; }\nT fn2() { return T{1, 2, }; }\nT fn3() { return T{.a=1, .b=2}; }\nT fn4() { return T{.a=1, .b=2, }; }\nT fn5() { return {1, 2}; }\nT fn6() { return {1, 2, }; }\nT fn7() { return {.a=1, .b=2}; }\nT fn8() { return {.a=1, .b=2, }; }\nvoid fn() {\n  T t1=T{1, 2};\n  T t2=T{1, 2, };\n  T t3=T{.a=1, .b=2};\n  T t4=T{.a=1, .b=2, };\n  T t5={1, 2};\n  T t6={1, 2, };\n  T t7={.a=1, .b=2};\n  T t8={.a=1, .b=2, };\n  T t9=T{.a=1, .b=T{0, 2}.x};\n  T t10=T{1, T{0, 2}.x};\n}\n",
            "\nT fn1() { return _ctor(T) 1, 2 _rotc() ; }\nT fn2() { return _ctor(T) 1, 2   _rotc() ; }\nT fn3() { {T _tmp ;    _tmp.a=1;  _tmp.b=2;   return _tmp;}; }\nT fn4() { {T _tmp ;    _tmp.a=1;  _tmp.b=2  ;   return _tmp;}; }\nT fn5() { return _ctor(T) 1, 2 _rotc() ; }\nT fn6() { return _ctor(T) 1, 2   _rotc() ; }\nT fn7() { {T _tmp ;    _tmp.a=1;  _tmp.b=2;   return _tmp;}; }\nT fn8() { {T _tmp ;    _tmp.a=1;  _tmp.b=2  ;   return _tmp;}; }\nvoid fn() {\n  T t1=_ctor(T) 1, 2 _rotc() ;\n  T t2=_ctor(T) 1, 2   _rotc() ;\n  T t3;   t3.a=1;  t3.b=2;\n  T t4;   t4.a=1;  t4.b=2  ;\n  T t5=_ctor(T) 1, 2 _rotc() ;\n  T t6=_ctor(T) 1, 2   _rotc() ;\n  T t7;   t7.a=1;  t7.b=2;\n  T t8;   t8.a=1;  t8.b=2  ;\n  T t9;   t9.a=1;  t9.b=_ctor(T) 0, 2 _rotc() .x;\n  T t10=_ctor(T) 1, _ctor(T) 0, 2 _rotc() .x _rotc() ;\n}\n",
            "",
            "\nvoid fn() {\n  T t9={1, T{.a=1, .b=2}.a};\n}\n",
            "Designated initializers are only supported in assignments",
            "\nvoid fn() {\n  T t10={1, float4{0}};\n}\n",
            "Aggregate is error prone for built-in vector and matrix types, use constructors instead",
            "\nvoid fn() {\n  T t11={.a=1, .b=T{.a=1, .b=2}.a};\n}\n",
            "Nested initializer lists are not supported",
            "\nvoid fn() {\n  T t12={.a=1, .b=float4{0}};\n}\n",
            "Aggregate is error prone for built-in vector and matrix types, use constructors instead",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Designated initializers are only supported in assignments\");",
            "EXPECT_EQ( error, \"Aggregate is error prone for built-in vector and matrix types, use constructors instead\");",
            "EXPECT_EQ(error, \"Nested initializer lists are not supported\");",
            "EXPECT_EQ( error, \"Aggregate is error prone for built-in vector and matrix types, use constructors instead\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Parser",
        named_strings: &[
            ("input", "\n1;\n1.0;\n2e10;\n2e10f;\n2.e10f;\n2.0e-1f;\n2.0e-1;\n2.0e-1f;\n0xFF;\n0xFFu;\n0+8;\n"),
            ("expect", "\n1;1;1;1;1;1;1;1;1;1;1+1;"),
            ("input", "\n[[a(0,1,b), c, d(t)]]\n"),
            ("expect", "\n[[A(1,1,A),A,A(A)]]"),
            ("scopes", "GABbcmmmbbcm"),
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
        suite: "shader_tool", name: "ExpressionParser",
        named_strings: &[
        ],
        literals: &[
            "1+2+3",
            "1*2+3",
            "1+2*3",
            "10-3-2",
            "10-(3-2)",
            "20/5/2",
            "(1+2)*3",
            "((2+3)*4)",
            "-1+2",
            "~0",
            "!0",
            "!5",
            "1|2",
            "3&1",
            "1^3",
            "1 < 2",
            "2 <= 2",
            "3 > 5",
            "3 != 4",
            "3 == 3",
            "1 && 1",
            "1 && 0",
            "0 || 1",
            "0 || 0",
            "0 || 0 || 1",
            "0 || 1 && 0",
            "(0 || 1) && 0",
            "1 ? 2 : 3",
            "0 ? 2 : 3",
            "1 ? 0 ? 2 : 3 : 4",
            "0 ? 1 : 2 ? 3 : 4",
            "(1+2*3) == 7 && (4|1) == 5",
            "!((3<1) == 0)",
            "!0 && !0",
            "!1 && !0",
            "!!1 && !0",
            "1 ? 10 + 5 : 20",
            "0 ? 1 : 0 ? 2 : 3",
            "1 ? (0 ? 1 : 2) : 3",
            "10 + (1 ? 5 : 0) * 2",
            "! ~ -1",
            "-5 * -2",
            "1 == 1 | 2",
            "1 + 2 < 4",
            "1 | 2 && 0",
            "!((1 + 2 == 3) && (4 * 5 <= 20) || (0 ? 1 : 0))",
            "(10 - 2 * 3 == 4) ? 50 : 100 + !0",
        ],
        assertions: &[
            "EXPECT_EQ(test_expression(\"1+2+3\"), 6);",
            "EXPECT_EQ(test_expression(\"1*2+3\"), 5);",
            "EXPECT_EQ(test_expression(\"1+2*3\"), 7);",
            "EXPECT_EQ(test_expression(\"10-3-2\"), 5);",
            "EXPECT_EQ(test_expression(\"10-(3-2)\"), 9);",
            "EXPECT_EQ(test_expression(\"20/5/2\"), 2);",
            "EXPECT_EQ(test_expression(\"(1+2)*3\"), 9);",
            "EXPECT_EQ(test_expression(\"((2+3)*4)\"), 20);",
            "EXPECT_EQ(test_expression(\"-1+2\"), 1);",
            "EXPECT_EQ(test_expression(\"~0\"), ~0);",
            "EXPECT_EQ(test_expression(\"!0\"), 1);",
            "EXPECT_EQ(test_expression(\"!5\"), 0);",
            "EXPECT_EQ(test_expression(\"1|2\"), 3);",
            "EXPECT_EQ(test_expression(\"3&1\"), 1);",
            "EXPECT_EQ(test_expression(\"1^3\"), 2);",
            "EXPECT_EQ(test_expression(\"1 < 2\"), 1);",
            "EXPECT_EQ(test_expression(\"2 <= 2\"), 1);",
            "EXPECT_EQ(test_expression(\"3 > 5\"), 0);",
            "EXPECT_EQ(test_expression(\"3 != 4\"), 1);",
            "EXPECT_EQ(test_expression(\"3 == 3\"), 1);",
            "EXPECT_EQ(test_expression(\"1 && 1\"), 1);",
            "EXPECT_EQ(test_expression(\"1 && 0\"), 0);",
            "EXPECT_EQ(test_expression(\"0 || 1\"), 1);",
            "EXPECT_EQ(test_expression(\"0 || 0\"), 0);",
            "EXPECT_EQ(test_expression(\"0 || 0 || 1\"), 1);",
            "EXPECT_EQ(test_expression(\"0 || 1 && 0\"), 0);",
            "EXPECT_EQ(test_expression(\"(0 || 1) && 0\"), 0);",
            "EXPECT_EQ(test_expression(\"1 ? 2 : 3\"), 2);",
            "EXPECT_EQ(test_expression(\"0 ? 2 : 3\"), 3);",
            "EXPECT_EQ(test_expression(\"1 ? 0 ? 2 : 3 : 4\"), 3);",
            "EXPECT_EQ(test_expression(\"0 ? 1 : 2 ? 3 : 4\"), 3);",
            "EXPECT_EQ(test_expression(\"(1+2*3) == 7 && (4|1) == 5\"), 1);",
            "EXPECT_EQ(test_expression(\"!((3<1) == 0)\"), 0);",
            "EXPECT_EQ(test_expression(\"!0 && !0\"), 1);",
            "EXPECT_EQ(test_expression(\"!1 && !0\"), 0);",
            "EXPECT_EQ(test_expression(\"!!1 && !0\"), 1);",
            "EXPECT_EQ(test_expression(\"1 ? 10 + 5 : 20\"), 15);",
            "EXPECT_EQ(test_expression(\"0 ? 1 : 0 ? 2 : 3\"), 3);",
            "EXPECT_EQ(test_expression(\"1 ? (0 ? 1 : 2) : 3\"), 2);",
            "EXPECT_EQ(test_expression(\"10 + (1 ? 5 : 0) * 2\"), 20);",
            "EXPECT_EQ(test_expression(\"! ~ -1\"), 1);",
            "EXPECT_EQ(test_expression(\"-5 * -2\"), 10);",
            "EXPECT_EQ(test_expression(\"1 == 1 | 2\"), 3);",
            "EXPECT_EQ(test_expression(\"1 + 2 < 4\"), 1);",
            "EXPECT_EQ(test_expression(\"1 | 2 && 0\"), 0);",
            "EXPECT_EQ(test_expression(\"!((1 + 2 == 3) && (4 * 5 <= 20) || (0 ? 1 : 0))\"), 0);",
            "EXPECT_EQ(test_expression(\"(10 - 2 * 3 == 4) ? 50 : 100 + !0\"), 50);",
        ],
        calls: &[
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
        assert_eq!(case.assertions.len(), 5);
        assert_eq!(case.named_strings.len(), 5);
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
    fn include() {
        let case = case_named("Include").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn union() {
        let case = case_named("Union").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 9);
        assert_eq!(case.named_strings.len(), 9);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn unroll() {
        let case = case_named("Unroll").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 15);
        assert_eq!(case.named_strings.len(), 15);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn template() {
        let case = case_named("Template").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 25);
        assert_eq!(case.named_strings.len(), 25);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn template_struct() {
        let case = case_named("TemplateStruct").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 10);
        assert_eq!(case.named_strings.len(), 10);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn reference() {
        let case = case_named("Reference").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 12);
        assert_eq!(case.named_strings.len(), 12);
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
    fn default_arguments() {
        let case = case_named("DefaultArguments").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 8);
        assert_eq!(case.named_strings.len(), 8);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn srt_template_wrapper() {
        let case = case_named("SrtTemplateWrapper").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 5);
        assert_eq!(case.named_strings.len(), 5);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn srt_method() {
        let case = case_named("SrtMethod").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn static_branch() {
        let case = case_named("StaticBranch").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 5);
        assert_eq!(case.named_strings.len(), 5);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn namespace() {
        let case = case_named("Namespace").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 27);
        assert_eq!(case.named_strings.len(), 27);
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
    fn enum_case() {
        let case = case_named("Enum").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 7);
        assert_eq!(case.named_strings.len(), 7);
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
    fn resource_guard() {
        let case = case_named("ResourceGuard").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 10);
        assert_eq!(case.named_strings.len(), 10);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn empty_struct() {
        let case = case_named("EmptyStruct").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn structured_bindings() {
        let case = case_named("StructuredBindings").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 2);
        assert_eq!(case.named_strings.len(), 2);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn struct_methods() {
        let case = case_named("StructMethods").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 7);
        assert_eq!(case.named_strings.len(), 8);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn srt_mutations() {
        let case = case_named("SrtMutations").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 5);
        assert_eq!(case.named_strings.len(), 5);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn entry_point_resources() {
        let case = case_named("EntryPointResources").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 3);
        assert_eq!(case.named_strings.len(), 3);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn pipeline_description() {
        let case = case_named("PipelineDescription").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 3);
        assert_eq!(case.named_strings.len(), 3);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn initializer_list() {
        let case = case_named("InitializerList").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 6);
        assert_eq!(case.named_strings.len(), 6);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn parser() {
        let case = case_named("Parser").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 15);
        assert_eq!(case.named_strings.len(), 19);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn expression_parser() {
        let case = case_named("ExpressionParser").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 47);
        assert_eq!(case.named_strings.len(), 0);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }
}
