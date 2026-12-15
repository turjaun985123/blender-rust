//! Rust mirror of upstream test file `source/blender/gpu/shader_tool/tests/templates_test.cc`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/templates_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 684;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: every TEST case, named input/expect string, string literal and assertion statement preserved as data with #[cfg(test)] mirrors; SourceProcessor execution not wired in this self-contained file";

pub const TEST_CASE_COUNT: usize = 2;
pub const ASSERTION_COUNT: usize = 59;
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
        suite: "shader_tool", name: "Template",
        named_strings: &[
            ("input", "\ntemplate<typename T>\nvoid func() { T::fn(); }\ntemplate void func<A>();\n"),
            ("expect", "\n\nvoid funcTA() { A_fn(); }\n\n"),
            ("input", "\ntemplate<typename T> void f(T a) {}\nstruct A {};\ntemplate void f<A>(A);\n"),
            ("input", "\ntemplate<int DIM> void mov(float r[DIM])\n{\n  float a[DIM][DIM];\n}\ntemplate void mov<5>(float[]);\n"),
            ("expect", "\n                  void movT5(float r[5])\n{\n  float a[5][5];\n}\n\n"),
            ("input", "\ntemplate<typename T>\nvoid func() { T a; }\ntemplate void func<float>();\n"),
            ("expect", "\n\nvoid funcTfloat() {\n#line 3\n              float a;\n#line 3\n                   }\n\n"),
            ("input", "\ntemplate<int U>\nint func() { return U; }\ntemplate void func<1 + 3>();\n"),
            ("expect", "\n\nint funcT4() {\n#line 3\n             return 4; }\n\n"),
            ("input", "\ntemplate<typename T> struct A {\n  void f(T t)\n  {\n    t.f();\n  }\n};\n\nstruct U {\n  void f() {}\n};\n\ntemplate struct A<U>;\n"),
            ("expect", "#line 9\nstruct U {\n  int _pad;\n};\n#line 9\nU U_ctor_() {U r;r._pad=0;return r;}\n\n#ifndef GPU_METAL\nvoid _f(U this_);\n#endif\n#line 10\n  void _f(U this_) {\n#line 10\n            }\n#line 2\n                     struct ATU {\n  int _pad;\n#line 7\n};\n#line 2\nATU ATU_ctor_() {ATU r;r._pad=0;return r;}\n\n#ifndef GPU_METAL\nvoid _f(ATU this_, U t);\n#endif\n#line 3\n  void _f(ATU this_, U t)\n  {\n    _f(t);\n  }\n#line 15\n"),
            ("input", "\ntemplate<typename T>\nvoid func(T a) {a;}\ntemplate void func<float>(float a);\ntemplate<typename T>\nvoid foo(T &a) {a;}\ntemplate void foo<float>(float &a);\n\nvoid f(float a)\n{\n  func(a);\n  foo(a);\n}\n"),
            ("expect", "\n\nvoid func(float a) {a;}\n\nvoid foo(_ref(float ,a)) {a;}\n\nvoid f(float a)\n{\n  func(a);\n  foo(a);\n}\n"),
            ("input", "\ntemplate<typename T> void foo(T a) { a; }\ntemplate void foo<float>(float a);\ntemplate void foo<int>(int a);\ntemplate<> void foo<uint>(uint a) {}\n\nvoid f(float a, int b, uint c)\n{\n  foo(a);\n  foo(b);\n  foo(c);\n  foo<float>(a);\n  foo<int>(b);\n  foo<uint>(c);\n}\n"),
            ("expect", "\n                     void fooTfloat(float a) {\n#line 2\n                                     a; }\n#line 2\n                     void fooTint(int a) {\n#line 2\n                                     a; }\n\n           void fooTuint(uint a) { }\n\nvoid f(float a, int b, uint c)\n{\n  fooTfloat(a);\n  fooTint(b);\n  fooTuint(c);\n  fooTfloat(a);\n  fooTint(b);\n  fooTuint(c);\n}\n"),
            ("input", "\ntemplate<typename T, int i>\nvoid func(T a) {\n  a;\n}\ntemplate void func<float, 1>(float a);\n"),
            ("expect", "\n\nvoid funcTfloatT1(float a) {\n  a;\n}\n\n"),
            ("input", "\nenum E : char { A, B };\ntemplate<int i, uint j, int k> int foo() { return int(i + j + k); }\ntemplate int foo<0xF + 2, 2, -1 - 2>();\ntemplate<enum E e, char i> E f() { return e; }\ntemplate E f<B, 2>();\n\nint bar()\n{\n  foo<0xF + 2, 2, -1 - 2>();\n  f<B, 1 + 1>();\n}\n"),
            ("expect", "\n\n#define E char\n#line 2\nstatic constexpr char A = 0;\n#line 2\nstatic constexpr char B  = 1;\n                               int fooT17T2T_3() {\n#line 3\n                                           return int(17 + 2 + -3);\n#line 3\n                                                                  }\n\n                           E fT1T2() {\n#line 5\n                                   return 1; }\n\nint bar()\n{\n  fooT17T2T_3();\n  fT1T2();\n}\n"),
            ("input", "\ntemplate<int i, uint j, int k> E func() { return E(i + j + k); }\ntemplate E func<0x1, 2, -1>();\n"),
            ("expect", "\nE funcT0x1T2T_1() { return E(0x1 + 2 + -1); }\n\n"),
            ("input", "\ntemplate<enum E e, char i> E func() { return E(e + i); }\ntemplate E func<v, 2>();\n"),
            ("expect", "\nE funcTvT2() { return E(v + 2); }\n\n"),
            ("input", "\ntemplate<> void func<T, Q>(T a) {a}\n"),
            ("expect", "\n           void funcTTTQ(T a) {a}\n"),
            ("input", "template<typename T, int i = 0> void func(T a) {a;}"),
            ("input", "template void func(float a);"),
            ("input", "template A<f> fn(A<f> a);"),
            ("input", "template<> A fn(A a) {}"),
            ("input", "template<> A<f> fn(A<f> a) {}"),
            ("input", "template<typename T, int i = 0> void func(T a) {a;}"),
            ("input", "template void func(float a);"),
            ("input", "template A<f> fn(A<f> a);"),
            ("input", "template<> A fn(A a) {}"),
            ("input", "template<> A<f> fn(A<f> a) {}"),
            ("input", "func<float, 1>(a);"),
            ("expect", "funcTfloatT1(a);"),
            ("input", "a.template func<float, 1>(a);"),
            ("expect", "_funcTfloatT1(a, a);"),
            ("input", "this->template func<float, 1>(a);"),
            ("expect", "_funcTfloatT1(this_, a);"),
            ("input", "A<B<1, 2>, C<1, D<T, -1>>> a;"),
            ("expect", "ATBT1T2TCT1TDTTT_1 a;"),
            ("input", "\nstruct T {};\ntemplate<int T, int U> struct B {};\ntemplate<int T, typename U> struct C {};\ntemplate<typename T, int U> struct D {};\ntemplate<typename T, typename U> struct A {};\n\ntemplate struct B<1, 2>;\ntemplate struct D<T, -1>;\ntemplate struct C<1, D<T, -1>>;\ntemplate struct A<B<1, 2>, C<1, D<T, -1>>>;\n\nA<B<1, 2>, C<1, D<T, -1>>> a;\n"),
            ("expect", "\nstruct T {int _pad;\n#line 2\n          };\n#line 2\nT T_ctor_() {T r;r._pad=0;return r;}\n                       struct BT1T2 {int _pad;\n#line 3\n                                 };\n#line 3\nBT1T2 BT1T2_ctor_() {BT1T2 r;r._pad=0;return r;}\n\n                            struct DTTT_1 {int _pad;\n#line 5\n                                      };\n#line 5\nDTTT_1 DTTT_1_ctor_() {DTTT_1 r;r._pad=0;return r;}\n#line 4\n                            struct CT1TDTTT_1 {int _pad;\n#line 4\n                                      };\n#line 4\nCT1TDTTT_1 CT1TDTTT_1_ctor_() {CT1TDTTT_1 r;r._pad=0;return r;}\n\n                                 struct ATBT1T2TCT1TDTTT_1 {int _pad;\n#line 6\n                                           };\n#line 6\nATBT1T2TCT1TDTTT_1 ATBT1T2TCT1TDTTT_1_ctor_() {ATBT1T2TCT1TDTTT_1 r;r._pad=0;return r;}\n#line 13\nATBT1T2TCT1TDTTT_1 a;\n"),
        ],
        literals: &[
            "\ntemplate<typename T>\nvoid func() { T::fn(); }\ntemplate void func<A>();\n",
            "\n\nvoid funcTA() { A_fn(); }\n\n",
            "",
            "\ntemplate<typename T> void f(T a) {}\nstruct A {};\ntemplate void f<A>(A);\n",
            "",
            "\ntemplate<int DIM> void mov(float r[DIM])\n{\n  float a[DIM][DIM];\n}\ntemplate void mov<5>(float[]);\n",
            "\n                  void movT5(float r[5])\n{\n  float a[5][5];\n}\n\n",
            "",
            "\ntemplate<typename T>\nvoid func() { T a; }\ntemplate void func<float>();\n",
            "\n\nvoid funcTfloat() {\n#line 3\n              float a;\n#line 3\n                   }\n\n",
            "",
            "\ntemplate<int U>\nint func() { return U; }\ntemplate void func<1 + 3>();\n",
            "\n\nint funcT4() {\n#line 3\n             return 4; }\n\n",
            "",
            "\ntemplate<typename T> struct A {\n  void f(T t)\n  {\n    t.f();\n  }\n};\n\nstruct U {\n  void f() {}\n};\n\ntemplate struct A<U>;\n",
            "#line 9\nstruct U {\n  int _pad;\n};\n#line 9\nU U_ctor_() {U r;r._pad=0;return r;}\n\n#ifndef GPU_METAL\nvoid _f(U this_);\n#endif\n#line 10\n  void _f(U this_) {\n#line 10\n            }\n#line 2\n                     struct ATU {\n  int _pad;\n#line 7\n};\n#line 2\nATU ATU_ctor_() {ATU r;r._pad=0;return r;}\n\n#ifndef GPU_METAL\nvoid _f(ATU this_, U t);\n#endif\n#line 3\n  void _f(ATU this_, U t)\n  {\n    _f(t);\n  }\n#line 15\n",
            "",
            "\ntemplate<typename T>\nvoid func(T a) {a;}\ntemplate void func<float>(float a);\ntemplate<typename T>\nvoid foo(T &a) {a;}\ntemplate void foo<float>(float &a);\n\nvoid f(float a)\n{\n  func(a);\n  foo(a);\n}\n",
            "\n\nvoid func(float a) {a;}\n\nvoid foo(_ref(float ,a)) {a;}\n\nvoid f(float a)\n{\n  func(a);\n  foo(a);\n}\n",
            "",
            "\ntemplate<typename T> void foo(T a) { a; }\ntemplate void foo<float>(float a);\ntemplate void foo<int>(int a);\ntemplate<> void foo<uint>(uint a) {}\n\nvoid f(float a, int b, uint c)\n{\n  foo(a);\n  foo(b);\n  foo(c);\n  foo<float>(a);\n  foo<int>(b);\n  foo<uint>(c);\n}\n",
            "\n                     void fooTfloat(float a) {\n#line 2\n                                     a; }\n#line 2\n                     void fooTint(int a) {\n#line 2\n                                     a; }\n\n           void fooTuint(uint a) { }\n\nvoid f(float a, int b, uint c)\n{\n  fooTfloat(a);\n  fooTint(b);\n  fooTuint(c);\n  fooTfloat(a);\n  fooTint(b);\n  fooTuint(c);\n}\n",
            "",
            "\ntemplate<typename T, int i>\nvoid func(T a) {\n  a;\n}\ntemplate void func<float, 1>(float a);\n",
            "\n\nvoid funcTfloatT1(float a) {\n  a;\n}\n\n",
            "",
            "\nenum E : char { A, B };\ntemplate<int i, uint j, int k> int foo() { return int(i + j + k); }\ntemplate int foo<0xF + 2, 2, -1 - 2>();\ntemplate<enum E e, char i> E f() { return e; }\ntemplate E f<B, 2>();\n\nint bar()\n{\n  foo<0xF + 2, 2, -1 - 2>();\n  f<B, 1 + 1>();\n}\n",
            "\n\n#define E char\n#line 2\nstatic constexpr char A = 0;\n#line 2\nstatic constexpr char B  = 1;\n                               int fooT17T2T_3() {\n#line 3\n                                           return int(17 + 2 + -3);\n#line 3\n                                                                  }\n\n                           E fT1T2() {\n#line 5\n                                   return 1; }\n\nint bar()\n{\n  fooT17T2T_3();\n  fT1T2();\n}\n",
            "",
            "\ntemplate<int i, uint j, int k> E func() { return E(i + j + k); }\ntemplate E func<0x1, 2, -1>();\n",
            "\nE funcT0x1T2T_1() { return E(0x1 + 2 + -1); }\n\n",
            "",
            "\ntemplate<enum E e, char i> E func() { return E(e + i); }\ntemplate E func<v, 2>();\n",
            "\nE funcTvT2() { return E(v + 2); }\n\n",
            "",
            "\ntemplate<> void func<T, Q>(T a) {a}\n",
            "\n           void funcTTTQ(T a) {a}\n",
            "",
            "template<typename T, int i = 0> void func(T a) {a;}",
            "Default arguments are not supported inside template declaration",
            "template void func(float a);",
            "Template instantiation and specialization require explicit template arguments",
            "template A<f> fn(A<f> a);",
            "Template instantiation and specialization require explicit template arguments",
            "template<> A fn(A a) {}",
            "Template instantiation and specialization require explicit template arguments",
            "template<> A<f> fn(A<f> a) {}",
            "Template instantiation and specialization require explicit template arguments",
            "template<typename T, int i = 0> void func(T a) {a;}",
            "Default arguments are not supported inside template declaration",
            "template void func(float a);",
            "Expected template arguments",
            "template A<f> fn(A<f> a);",
            "Expected template arguments",
            "template<> A fn(A a) {}",
            "Expected template arguments",
            "template<> A<f> fn(A<f> a) {}",
            "Expected template arguments",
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
            "\nstruct T {};\ntemplate<int T, int U> struct B {};\ntemplate<int T, typename U> struct C {};\ntemplate<typename T, int U> struct D {};\ntemplate<typename T, typename U> struct A {};\n\ntemplate struct B<1, 2>;\ntemplate struct D<T, -1>;\ntemplate struct C<1, D<T, -1>>;\ntemplate struct A<B<1, 2>, C<1, D<T, -1>>>;\n\nA<B<1, 2>, C<1, D<T, -1>>> a;\n",
            "\nstruct T {int _pad;\n#line 2\n          };\n#line 2\nT T_ctor_() {T r;r._pad=0;return r;}\n                       struct BT1T2 {int _pad;\n#line 3\n                                 };\n#line 3\nBT1T2 BT1T2_ctor_() {BT1T2 r;r._pad=0;return r;}\n\n                            struct DTTT_1 {int _pad;\n#line 5\n                                      };\n#line 5\nDTTT_1 DTTT_1_ctor_() {DTTT_1 r;r._pad=0;return r;}\n#line 4\n                            struct CT1TDTTT_1 {int _pad;\n#line 4\n                                      };\n#line 4\nCT1TDTTT_1 CT1TDTTT_1_ctor_() {CT1TDTTT_1 r;r._pad=0;return r;}\n\n                                 struct ATBT1T2TCT1TDTTT_1 {int _pad;\n#line 6\n                                           };\n#line 6\nATBT1T2TCT1TDTTT_1 ATBT1T2TCT1TDTTT_1_ctor_() {ATBT1T2TCT1TDTTT_1 r;r._pad=0;return r;}\n#line 13\nATBT1T2TCT1TDTTT_1 a;\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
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
            "EXPECT_EQ(error, \"Default arguments are not supported inside template declaration\");",
            "EXPECT_EQ(error, \"Expected template arguments\");",
            "EXPECT_EQ(error, \"Expected template arguments\");",
            "EXPECT_EQ(error, \"Expected template arguments\");",
            "EXPECT_EQ(error, \"Expected template arguments\");",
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
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_local(input);",
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "TemplateStruct",
        named_strings: &[
            ("input", "\ntemplate<typename T>\nstruct A {\n  T a;\n  A method(T b) const\n  {\n    return A<T>{b};\n  }\n};\ntemplate struct A<float>;\n"),
            ("expect", "\n\nstruct ATfloat {\n  float a;\n#line 9\n};\n\n#ifndef GPU_METAL\nATfloat ATfloat_ctor_();\nATfloat _method(const ATfloat this_, float b);\n#endif\n#line 3\n                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n\n  ATfloat _method(const ATfloat this_, float b)\n  {\n    return _ctor(ATfloat) b _rotc() ;\n  }\n\n"),
            ("input", "\ntemplate<typename T>\nstruct A { T a; };\ntemplate struct A<float>;\n"),
            ("expect", "\n\nstruct ATfloat {                                                              float a; };\n#line 3\n                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n\n"),
            ("input", "\ntemplate<> struct A<float>{\n    float a;\n};\n"),
            ("expect", "\n           struct ATfloat{\n    float a;\n};\n#line 2\n                                 ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n\n"),
            ("input", "\nvoid func(A<float> a) {}\n"),
            ("expect", "\nvoid func(ATfloat a) {}\n"),
            ("input", "\nnamespace N {\n\ntemplate<typename B> struct A {\n  B i;\n  template<typename T> static void fn1(T a) {}\n  template<typename T> static T fn2() { return T(0); }\n  template<typename T> void fn3(T a) { i += int(fn4<T>()); }\n  template<typename T> T fn4() { fn3(0); return T(0); }\n};\n\ntemplate struct A<int>;\n\ntemplate void A<int>::fn1<int>(int);\ntemplate int A<int>::fn2<int>();\ntemplate void A<int>::fn3<int>(int);\ntemplate int A<int>::fn4<int>();\n\nvoid fn(A<int> a)\n{\n  A<int>::fn1(0);\n  A<int>::fn2<int>();\n  a.fn3(0);\n  a.fn4<int>();\n}\n\n}\n"),
            ("expect", "\n\nstruct N_ATint {\n  int i;\n#line 10\n};\n#line 14\n#ifndef GPU_METAL\nN_ATint N_ATint_ctor_();\nvoid N_ATint_fn1(int a);\nint N_ATint_fn2Tint();\nvoid _fn3(_ref(N_ATint ,this_), int a);\nint _fn4Tint(_ref(N_ATint ,this_));\n#endif\n#line 4\n                       N_ATint N_ATint_ctor_() {N_ATint r;r.i=0;return r;}\n\n       void N_ATint_fn1(int a) {}\n       int N_ATint_fn2Tint() { return int(0); }\nvoid _fn3(_ref(N_ATint ,this_), int a) { this_.i += int(_fn4Tint(this_)); }\nint _fn4Tint(_ref(N_ATint ,this_)) { _fn3(this_, 0); return int(0); }\n#line 19\nvoid N_fn(N_ATint a)\n{\n  N_ATint_fn1(0);\n  N_ATint_fn2Tint();\n  _fn3(a, 0);\n  _fn4Tint(a);\n}\n\n"),
            ("input", "\ntemplate<typename T> struct A {\n  T a;\n  A method(T b) const\n  {\n    A<T> a;\n    A c;\n    a.a = b;\n    c.a = b;\n    return a;\n  }\n};\ntemplate struct A<float>;\n"),
            ("expect", "\n                     struct ATfloat {\n  float a;\n#line 12\n};\n#line 2\nATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n\n#ifndef GPU_METAL\nATfloat _method(ATfloat this_, float b);\n#endif\n#line 4\n  ATfloat _method(ATfloat this_, float b)\n  {\n    ATfloat a;\n    ATfloat c;\n    a.a = b;\n    c.a = b;\n    return a;\n  }\n#line 15\n"),
            ("input", "\ntemplate<int i> struct T {};\n\ntemplate<> struct T<0> {\n  int b[1];\n};\n\nint f(T<0> a)\n{\n  return a.b[1];\n}\n"),
            ("expect", "#line 4\n           struct TT0 {\n  int b[1];\n};\n#line 4\nTT0 TT0_ctor_() {TT0 r;for(int a =0;a < 1;++a) {r.b[a]=0;}return r;}\n#line 8\nint f(TT0 a)\n{\n  return a.b[1];\n}\n"),
        ],
        literals: &[
            "\ntemplate<typename T>\nstruct A {\n  T a;\n  A method(T b) const\n  {\n    return A<T>{b};\n  }\n};\ntemplate struct A<float>;\n",
            "\n\nstruct ATfloat {\n  float a;\n#line 9\n};\n\n#ifndef GPU_METAL\nATfloat ATfloat_ctor_();\nATfloat _method(const ATfloat this_, float b);\n#endif\n#line 3\n                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n\n  ATfloat _method(const ATfloat this_, float b)\n  {\n    return _ctor(ATfloat) b _rotc() ;\n  }\n\n",
            "",
            "\ntemplate<typename T>\nstruct A { T a; };\ntemplate struct A<float>;\n",
            "\n\nstruct ATfloat {                                                              float a; };\n#line 3\n                       ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n\n",
            "",
            "\ntemplate<> struct A<float>{\n    float a;\n};\n",
            "\n           struct ATfloat{\n    float a;\n};\n#line 2\n                                 ATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n\n",
            "",
            "\nvoid func(A<float> a) {}\n",
            "\nvoid func(ATfloat a) {}\n",
            "",
            "\nnamespace N {\n\ntemplate<typename B> struct A {\n  B i;\n  template<typename T> static void fn1(T a) {}\n  template<typename T> static T fn2() { return T(0); }\n  template<typename T> void fn3(T a) { i += int(fn4<T>()); }\n  template<typename T> T fn4() { fn3(0); return T(0); }\n};\n\ntemplate struct A<int>;\n\ntemplate void A<int>::fn1<int>(int);\ntemplate int A<int>::fn2<int>();\ntemplate void A<int>::fn3<int>(int);\ntemplate int A<int>::fn4<int>();\n\nvoid fn(A<int> a)\n{\n  A<int>::fn1(0);\n  A<int>::fn2<int>();\n  a.fn3(0);\n  a.fn4<int>();\n}\n\n}\n",
            "\n\nstruct N_ATint {\n  int i;\n#line 10\n};\n#line 14\n#ifndef GPU_METAL\nN_ATint N_ATint_ctor_();\nvoid N_ATint_fn1(int a);\nint N_ATint_fn2Tint();\nvoid _fn3(_ref(N_ATint ,this_), int a);\nint _fn4Tint(_ref(N_ATint ,this_));\n#endif\n#line 4\n                       N_ATint N_ATint_ctor_() {N_ATint r;r.i=0;return r;}\n\n       void N_ATint_fn1(int a) {}\n       int N_ATint_fn2Tint() { return int(0); }\nvoid _fn3(_ref(N_ATint ,this_), int a) { this_.i += int(_fn4Tint(this_)); }\nint _fn4Tint(_ref(N_ATint ,this_)) { _fn3(this_, 0); return int(0); }\n#line 19\nvoid N_fn(N_ATint a)\n{\n  N_ATint_fn1(0);\n  N_ATint_fn2Tint();\n  _fn3(a, 0);\n  _fn4Tint(a);\n}\n\n",
            "",
            "\ntemplate<typename T> struct A {\n  T a;\n  A method(T b) const\n  {\n    A<T> a;\n    A c;\n    a.a = b;\n    c.a = b;\n    return a;\n  }\n};\ntemplate struct A<float>;\n",
            "\n                     struct ATfloat {\n  float a;\n#line 12\n};\n#line 2\nATfloat ATfloat_ctor_() {ATfloat r;r.a=0.0f;return r;}\n\n#ifndef GPU_METAL\nATfloat _method(ATfloat this_, float b);\n#endif\n#line 4\n  ATfloat _method(ATfloat this_, float b)\n  {\n    ATfloat a;\n    ATfloat c;\n    a.a = b;\n    c.a = b;\n    return a;\n  }\n#line 15\n",
            "",
            "\ntemplate<int i> struct T {};\n\ntemplate<> struct T<0> {\n  int b[1];\n};\n\nint f(T<0> a)\n{\n  return a.b[1];\n}\n",
            "#line 4\n           struct TT0 {\n  int b[1];\n};\n#line 4\nTT0 TT0_ctor_() {TT0 r;for(int a =0;a < 1;++a) {r.b[a]=0;}return r;}\n#line 8\nint f(TT0 a)\n{\n  return a.b[1];\n}\n",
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
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input);",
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
    fn template() {
        let case = case_named("Template").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 45);
        assert_eq!(case.named_strings.len(), 45);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn template_struct() {
        let case = case_named("TemplateStruct").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 14);
        assert_eq!(case.named_strings.len(), 14);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }
}
