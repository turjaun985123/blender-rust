// Rust mirror of upstream test file `source/blender/gpu/shader_tool/tests/struct_test.cc`.
//
// Self-contained Rust mirror; not module-wired. Written, not run
// (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/struct_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2186;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: every TEST case, named input/expect string, string literal and assertion statement preserved as data with #[cfg(test)] mirrors; SourceProcessor execution not wired in this self-contained file";

pub const TEST_CASE_COUNT: usize = 9;
pub const ASSERTION_COUNT: usize = 119;
pub const LOCAL_HELPERS: &[&str] = &[
    "process_test_buffer",
    "process_test_storage",
    "process_test_uniform",
];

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
        suite: "shader_tool", name: "Union",
        named_strings: &[
            ("input", "\nstruct A {\n  float2 a[2];\n};\n\nstruct B {\n  float2 b;\n};\n\nstruct C {\n  B b;\n  float2 c;\n  float2 d;\n};\n\nunion U {\n  A a;\n  B b;\n  C c;\n};\n\nC f(A a)\n{\n  U u;\n  u.a = a;\n  return u.c;\n}\n"),
            ("expect", "\nstruct A {\n  float2 a[2];\n};\n#line 2\nA A_ctor_() {A r;for(int a =0;a < 2;++a) {r.a[a]=float2(0);}return r;}\n#line 6\nstruct B {\n  float2 b;\n};\n#line 6\nB B_ctor_() {B r;r.b=float2(0);return r;}\n#line 10\nstruct C {\n  B b;\n  float2 c;\n  float2 d;\n};\n#line 10\nC C_ctor_() {C r;r.b=B_ctor_();r.c=float2(0);r.d=float2(0);return r;}\n#line 16\nstruct U {\n  float4 _0; float2 _1;\n\n};\n#line 16\nU U_ctor_() {U r;r._0=float4(0);r._1=float2(0);return r;}\n\nA _a(U this_) {\n  A r;\n  r.a[0] = this_._0.xy;\n  r.a[1] = this_._0.zw;\n  return r;\n}\nvoid _a_set_(_ref(U ,this_), A v) {\n  this_._0.xy = v.a[0];\n  this_._0.zw = v.a[1];\n}\nB _b(U this_) {\n  B r;\n  r.b = this_._0.xy;\n  return r;\n}\nvoid _b_set_(_ref(U ,this_), B v) {\n  this_._0.xy = v.b;\n}\nC _c(U this_) {\n  C r;\n  r.b.b = this_._0.xy;\n  r.c = this_._0.zw;\n  r.d = this_._1.xy;\n  return r;\n}\nvoid _c_set_(_ref(U ,this_), C v) {\n  this_._0.xy = v.b.b;\n  this_._0.zw = v.c;\n  this_._1.xy = v.d;\n}\n#line 22\nC f(A a)\n{\n  U u;\n  _a_set_(u, a);\n  return _c(u);\n}\n"),
            ("input", "\nunion U {\n  struct A {\n    float2 a[2][2];\n  };\n  A a;\n};\n"),
            ("input", "\nunion U {\n  struct A {\n    float2 a[SOME_CONST];\n  };\n  A a;\n};\n"),
            ("input", "\nunion U {\n  float2 a[2];\n};\n"),
            ("input", "\nstruct [[host_shared]] T {\n  union {\n    union_t<uint4> a;\n    union_t<int4> b;\n    union_t<float4> c;\n  };\n};\n"),
            ("expect", "\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 3\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 3\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n         T_union0 union0;\n#line 38\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nuint4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), uint4 value);\nint4 _b(const T this_);\nvoid _b_set_(_ref(T ,this_), int4 value);\nfloat4 _c(const T this_);\nvoid _c_set_(_ref(T ,this_), float4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 9\nuint4 _a(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union0.data0);\n  return val;\n}\n\nvoid _a_set_(_ref(T ,this_), uint4 value) {\n  this_.union0.data0 = uintBitsToFloat(value);\n}\n\nint4 _b(const T this_)       {\n  int4 val;\n  val = floatBitsToInt(this_.union0.data0);\n  return val;\n}\n\nvoid _b_set_(_ref(T ,this_), int4 value) {\n  this_.union0.data0 = intBitsToFloat(value);\n}\n\nfloat4 _c(const T this_)       {\n  float4 val;\n  val = this_.union0.data0;\n  return val;\n}\n\nvoid _c_set_(_ref(T ,this_), float4 value) {\n  this_.union0.data0 = value;\n}\n\n"),
            ("input", "\nunion {};\n"),
            ("input", "\nunion A {\n  uint4 a;\n  int4 b;\n  float4 c;\n};\n"),
            ("expect", "\nstruct A {\n  float4 _0;\n\n};\n#line 2\nA A_ctor_() {A r;r._0=float4(0);return r;}\n\nuint4 _a(A this_) {\n  return floatBitsToUint(this_._0);\n}\nvoid _a_set_(_ref(A ,this_), uint4 v) {\n  this_._0 = uintBitsToFloat(v);\n}\nint4 _b(A this_) {\n  return floatBitsToInt(this_._0);\n}\nvoid _b_set_(_ref(A ,this_), int4 v) {\n  this_._0 = intBitsToFloat(v);\n}\nfloat4 _c(A this_) {\n  return this_._0;\n}\nvoid _c_set_(_ref(A ,this_), float4 v) {\n  this_._0 = v;\n}\n#line 8\n"),
            ("input", "\nstruct A {\n  union {\n    uint4 a;\n    int4 b;\n  };\n};\n\nvoid f(A a) {\n  a.a;\n  a.b;\n}\n"),
            ("expect", "\n\n  struct A_a0 {\n    float4 _0;\n\n  };\n#line 3\nA_a0 A_a0_ctor_() {A_a0 r;r._0=float4(0);return r;}\n\nuint4 _a(A_a0 this_) {\n  return floatBitsToUint(this_._0);\n}\nvoid _a_set_(_ref(A_a0 ,this_), uint4 v) {\n  this_._0 = uintBitsToFloat(v);\n}\nint4 _b(A_a0 this_) {\n  return floatBitsToInt(this_._0);\n}\nvoid _b_set_(_ref(A_a0 ,this_), int4 v) {\n  this_._0 = intBitsToFloat(v);\n}\n#line 2\nstruct A {\n  A_a0 a0_;\n#line 7\n};\n#line 3\n  A A_ctor_() {A r;r.a0_=A_a0_ctor_();return r;}\n#line 9\nvoid f(A a) {\n  _a(a.a0_);\n  _b(a.a0_);\n}\n"),
            ("input", "\nstruct [[host_shared]] T {\n  float2 foo;\n  float2 bar;\n  union {\n    union_t<uint4> a;\n  };\n  union {\n    union_t<uint4> b;\n  };\n};\n"),
            ("expect", "\n#line 5\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 5\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 5\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n\n#define T_union1_host_shared_ T_union1\n#define T_union1_host_shared_uniform_ T_union1\n#line 8\nstruct                 T_union1 {\n  float4 data0;\n\n};\n#line 8\n                                        T_union1 T_union1_ctor_() {T_union1 r;r.data0=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n  float2 foo;\n  float2 bar;\n         T_union0 union0;\n\n         T_union1 union1;\n#line 31\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nuint4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), uint4 value);\nuint4 _b(const T this_);\nvoid _b_set_(_ref(T ,this_), uint4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.foo=float2(0);r.bar=float2(0);r.union0=T_union0_ctor_();r.union1=T_union1_ctor_();return r;}\n#line 12\nuint4 _a(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union0.data0);\n  return val;\n}\n\nvoid _a_set_(_ref(T ,this_), uint4 value) {\n  this_.union0.data0 = uintBitsToFloat(value);\n}\n\nuint4 _b(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union1.data0);\n  return val;\n}\n\nvoid _b_set_(_ref(T ,this_), uint4 value) {\n  this_.union1.data0 = uintBitsToFloat(value);\n}\n\n"),
            ("input", "\nstruct [[host_shared]] B {\n  packed_float3 a;\n  float b;\n};\n\nstruct [[host_shared]] A {\n  struct B e;\n};\n\nstruct [[host_shared]] T {\n  union {\n    union_t<A> a;\n  };\n};\n"),
            ("expect", "\n\n#define B_host_shared_ B\n#define B_host_shared_uniform_ B\n#line 2\nstruct                 B {\n  packed_float3 a;\n  float b;\n};\n#line 2\n                                 B B_ctor_() {B r;r.a=packed_float3(0);r.b=0.0f;return r;}\n#line 8\n#define A_host_shared_ A\n#define A_host_shared_uniform_ A\n#line 7\nstruct                 A {\n         B e;\n};\n#line 7\n                                 A A_ctor_() {A r;r.e=B_ctor_();return r;}\n#line 12\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 12\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 12\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 11\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 11\nstruct                 T {\n         T_union0 union0;\n#line 27\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nA _a(const T this_);\nvoid _a_set_(_ref(T ,this_), A value);\n#endif\n#line 11\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 16\nA _a(const T this_)       {\n  A val;\n  val.e.a = this_.union0.data0.xyz;\n  val.e.b = this_.union0.data0.w;\n  return val;\n}\n\nvoid _a_set_(_ref(T ,this_), A value) {\n  this_.union0.data0.xyz = value.e.a;\n  this_.union0.data0.w = value.e.b;\n}\n\n"),
            ("input", "\nstruct T {\n  int i;\n};\nstruct A {\n  union {\n    struct {\n      uint4 a;\n      int4 b;\n    };\n    uint4 c;\n  };\n  union {\n    T d;\n    uint4 e;\n  };\n};\n\nvoid f(A a) {\na.a;\na.b;\na.c;\na.d.i;\na.e;\n}\n"),
            ("expect", "\nstruct T {\n  int i;\n};\n#line 2\nT T_ctor_() {T r;r.i=0;return r;}\n#line 7\n    struct A_a0_a0 {\n      uint4 a;\n      int4 b;\n    };\n#line 7\nA_a0_a0 A_a0_a0_ctor_() {A_a0_a0 r;r.a=uint4(0);r.b=int4(0);return r;}\n#line 6\n  struct A_a0 {\n    float4 _0; float4 _1;\n#line 12\n  };\n#line 6\nA_a0 A_a0_ctor_() {A_a0 r;r._0=float4(0);r._1=float4(0);return r;}\n\nA_a0_a0 _a0_(A_a0 this_) {\n  A_a0_a0 r;\n  r.a = floatBitsToUint(this_._0);\n  r.b = floatBitsToInt(this_._1);\n  return r;\n}\nvoid _a0__set_(_ref(A_a0 ,this_), A_a0_a0 v) {\n  this_._0 = uintBitsToFloat(v.a);\n  this_._1 = intBitsToFloat(v.b);\n}\nuint4 _c(A_a0 this_) {\n  return floatBitsToUint(this_._0);\n}\nvoid _c_set_(_ref(A_a0 ,this_), uint4 v) {\n  this_._0 = uintBitsToFloat(v);\n}\n#line 13\n  struct A_a1 {\n    float4 _0;\n\n  };\n#line 13\nA_a1 A_a1_ctor_() {A_a1 r;r._0=float4(0);return r;}\n\nT _d(A_a1 this_) {\n  T r;\n  r.i = floatBitsToInt(this_._0.x);\n  return r;\n}\nvoid _d_set_(_ref(A_a1 ,this_), T v) {\n  this_._0.x = intBitsToFloat(v.i);\n}\nuint4 _e(A_a1 this_) {\n  return floatBitsToUint(this_._0);\n}\nvoid _e_set_(_ref(A_a1 ,this_), uint4 v) {\n  this_._0 = uintBitsToFloat(v);\n}\n#line 5\nstruct A {\n  A_a0 a0_;\n#line 13\n  A_a1 a1_;\n#line 17\n};\n#line 13\n  A A_ctor_() {A r;r.a0_=A_a0_ctor_();r.a1_=A_a1_ctor_();return r;}\n#line 19\nvoid f(A a) {\n_a0_(a.a0_).a;\n_a0_(a.a0_).b;\n_c(a.a0_);\n_d(a.a1_).i;\n_e(a.a1_);\n}\n"),
            ("input", "\nstruct [[host_shared]] T {\n  union {\n    union_t<float4x4> a;\n  };\n};\n"),
            ("expect", "\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 3\nstruct                 T_union0 {\n  float4 data0;\n  float4 data1;\n  float4 data2;\n  float4 data3;\n\n};\n#line 3\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);r.data1=float4(0);r.data2=float4(0);r.data3=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n         T_union0 union0;\n#line 22\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nfloat4x4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), float4x4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 7\nfloat4x4 _a(const T this_)       {\n  float4x4 val;\n  val[0] = this_.union0.data0;\n  val[1] = this_.union0.data1;\n  val[2] = this_.union0.data2;\n  val[3] = this_.union0.data3;\n  return val;\n}\n\nvoid _a_set_(_ref(T ,this_), float4x4 value) {\n  this_.union0.data0 = value[0];\n  this_.union0.data1 = value[1];\n  this_.union0.data2 = value[2];\n  this_.union0.data3 = value[3];\n}\n\n"),
            ("input", "\nstruct [[host_shared]] T {\n  union {\n    uint a;\n  };\n};\n"),
            ("input", "\nstruct U {\n  union { float4 a; int4 b; };\n  float4 c;\n};\nvoid f(){\n  U u = {.c = float4(1)};\n}\n"),
            ("expect", "\n\n  struct U_a0 { float4 _0;  };\n#line 3\nU_a0 U_a0_ctor_() {U_a0 r;r._0=float4(0);return r;}\n\nfloat4 _a(U_a0 this_) {\n  return this_._0;\n}\nvoid _a_set_(_ref(U_a0 ,this_), float4 v) {\n  this_._0 = v;\n}\nint4 _b(U_a0 this_) {\n  return floatBitsToInt(this_._0);\n}\nvoid _b_set_(_ref(U_a0 ,this_), int4 v) {\n  this_._0 = intBitsToFloat(v);\n}\n#line 2\nstruct U {\n  U_a0 a0_;\n  float4 c;\n};\n#line 3\n  U U_ctor_() {U r;r.a0_=U_a0_ctor_();r.c=float4(0);return r;}\n\nvoid f(){\n  U u = _ctor(U)U_a0_ctor_(),float4(1) _rotc();\n}\n"),
        ],
        literals: &[
            "\nstruct A {\n  float2 a[2];\n};\n\nstruct B {\n  float2 b;\n};\n\nstruct C {\n  B b;\n  float2 c;\n  float2 d;\n};\n\nunion U {\n  A a;\n  B b;\n  C c;\n};\n\nC f(A a)\n{\n  U u;\n  u.a = a;\n  return u.c;\n}\n",
            "\nstruct A {\n  float2 a[2];\n};\n#line 2\nA A_ctor_() {A r;for(int a =0;a < 2;++a) {r.a[a]=float2(0);}return r;}\n#line 6\nstruct B {\n  float2 b;\n};\n#line 6\nB B_ctor_() {B r;r.b=float2(0);return r;}\n#line 10\nstruct C {\n  B b;\n  float2 c;\n  float2 d;\n};\n#line 10\nC C_ctor_() {C r;r.b=B_ctor_();r.c=float2(0);r.d=float2(0);return r;}\n#line 16\nstruct U {\n  float4 _0; float2 _1;\n\n};\n#line 16\nU U_ctor_() {U r;r._0=float4(0);r._1=float2(0);return r;}\n\nA _a(U this_) {\n  A r;\n  r.a[0] = this_._0.xy;\n  r.a[1] = this_._0.zw;\n  return r;\n}\nvoid _a_set_(_ref(U ,this_), A v) {\n  this_._0.xy = v.a[0];\n  this_._0.zw = v.a[1];\n}\nB _b(U this_) {\n  B r;\n  r.b = this_._0.xy;\n  return r;\n}\nvoid _b_set_(_ref(U ,this_), B v) {\n  this_._0.xy = v.b;\n}\nC _c(U this_) {\n  C r;\n  r.b.b = this_._0.xy;\n  r.c = this_._0.zw;\n  r.d = this_._1.xy;\n  return r;\n}\nvoid _c_set_(_ref(U ,this_), C v) {\n  this_._0.xy = v.b.b;\n  this_._0.zw = v.c;\n  this_._1.xy = v.d;\n}\n#line 22\nC f(A a)\n{\n  U u;\n  _a_set_(u, a);\n  return _c(u);\n}\n",
            "",
            "\nunion U {\n  struct A {\n    float2 a[2][2];\n  };\n  A a;\n};\n",
            "Multi-dimensional arrays are not supported",
            "\nunion U {\n  struct A {\n    float2 a[SOME_CONST];\n  };\n  A a;\n};\n",
            "Array size is not a constant expression",
            "\nunion U {\n  float2 a[2];\n};\n",
            "Unsupported array at union base scope; wrap it inside a named struct",
            "\nstruct [[host_shared]] T {\n  union {\n    union_t<uint4> a;\n    union_t<int4> b;\n    union_t<float4> c;\n  };\n};\n",
            "\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 3\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 3\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n         T_union0 union0;\n#line 38\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nuint4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), uint4 value);\nint4 _b(const T this_);\nvoid _b_set_(_ref(T ,this_), int4 value);\nfloat4 _c(const T this_);\nvoid _c_set_(_ref(T ,this_), float4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 9\nuint4 _a(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union0.data0);\n  return val;\n}\n\nvoid _a_set_(_ref(T ,this_), uint4 value) {\n  this_.union0.data0 = uintBitsToFloat(value);\n}\n\nint4 _b(const T this_)       {\n  int4 val;\n  val = floatBitsToInt(this_.union0.data0);\n  return val;\n}\n\nvoid _b_set_(_ref(T ,this_), int4 value) {\n  this_.union0.data0 = intBitsToFloat(value);\n}\n\nfloat4 _c(const T this_)       {\n  float4 val;\n  val = this_.union0.data0;\n  return val;\n}\n\nvoid _c_set_(_ref(T ,this_), float4 value) {\n  this_.union0.data0 = value;\n}\n\n",
            "",
            "\nunion {};\n",
            "Anonymous unions at namespace or global scope are not supported",
            "\nunion A {\n  uint4 a;\n  int4 b;\n  float4 c;\n};\n",
            "\nstruct A {\n  float4 _0;\n\n};\n#line 2\nA A_ctor_() {A r;r._0=float4(0);return r;}\n\nuint4 _a(A this_) {\n  return floatBitsToUint(this_._0);\n}\nvoid _a_set_(_ref(A ,this_), uint4 v) {\n  this_._0 = uintBitsToFloat(v);\n}\nint4 _b(A this_) {\n  return floatBitsToInt(this_._0);\n}\nvoid _b_set_(_ref(A ,this_), int4 v) {\n  this_._0 = intBitsToFloat(v);\n}\nfloat4 _c(A this_) {\n  return this_._0;\n}\nvoid _c_set_(_ref(A ,this_), float4 v) {\n  this_._0 = v;\n}\n#line 8\n",
            "",
            "\nstruct A {\n  union {\n    uint4 a;\n    int4 b;\n  };\n};\n\nvoid f(A a) {\n  a.a;\n  a.b;\n}\n",
            "\n\n  struct A_a0 {\n    float4 _0;\n\n  };\n#line 3\nA_a0 A_a0_ctor_() {A_a0 r;r._0=float4(0);return r;}\n\nuint4 _a(A_a0 this_) {\n  return floatBitsToUint(this_._0);\n}\nvoid _a_set_(_ref(A_a0 ,this_), uint4 v) {\n  this_._0 = uintBitsToFloat(v);\n}\nint4 _b(A_a0 this_) {\n  return floatBitsToInt(this_._0);\n}\nvoid _b_set_(_ref(A_a0 ,this_), int4 v) {\n  this_._0 = intBitsToFloat(v);\n}\n#line 2\nstruct A {\n  A_a0 a0_;\n#line 7\n};\n#line 3\n  A A_ctor_() {A r;r.a0_=A_a0_ctor_();return r;}\n#line 9\nvoid f(A a) {\n  _a(a.a0_);\n  _b(a.a0_);\n}\n",
            "",
            "\nstruct [[host_shared]] T {\n  float2 foo;\n  float2 bar;\n  union {\n    union_t<uint4> a;\n  };\n  union {\n    union_t<uint4> b;\n  };\n};\n",
            "\n#line 5\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 5\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 5\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n\n#define T_union1_host_shared_ T_union1\n#define T_union1_host_shared_uniform_ T_union1\n#line 8\nstruct                 T_union1 {\n  float4 data0;\n\n};\n#line 8\n                                        T_union1 T_union1_ctor_() {T_union1 r;r.data0=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n  float2 foo;\n  float2 bar;\n         T_union0 union0;\n\n         T_union1 union1;\n#line 31\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nuint4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), uint4 value);\nuint4 _b(const T this_);\nvoid _b_set_(_ref(T ,this_), uint4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.foo=float2(0);r.bar=float2(0);r.union0=T_union0_ctor_();r.union1=T_union1_ctor_();return r;}\n#line 12\nuint4 _a(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union0.data0);\n  return val;\n}\n\nvoid _a_set_(_ref(T ,this_), uint4 value) {\n  this_.union0.data0 = uintBitsToFloat(value);\n}\n\nuint4 _b(const T this_)       {\n  uint4 val;\n  val = floatBitsToUint(this_.union1.data0);\n  return val;\n}\n\nvoid _b_set_(_ref(T ,this_), uint4 value) {\n  this_.union1.data0 = uintBitsToFloat(value);\n}\n\n",
            "",
            "\nstruct [[host_shared]] B {\n  packed_float3 a;\n  float b;\n};\n\nstruct [[host_shared]] A {\n  struct B e;\n};\n\nstruct [[host_shared]] T {\n  union {\n    union_t<A> a;\n  };\n};\n",
            "\n\n#define B_host_shared_ B\n#define B_host_shared_uniform_ B\n#line 2\nstruct                 B {\n  packed_float3 a;\n  float b;\n};\n#line 2\n                                 B B_ctor_() {B r;r.a=packed_float3(0);r.b=0.0f;return r;}\n#line 8\n#define A_host_shared_ A\n#define A_host_shared_uniform_ A\n#line 7\nstruct                 A {\n         B e;\n};\n#line 7\n                                 A A_ctor_() {A r;r.e=B_ctor_();return r;}\n#line 12\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 12\nstruct                 T_union0 {\n  float4 data0;\n\n};\n#line 12\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);return r;}\n#line 11\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 11\nstruct                 T {\n         T_union0 union0;\n#line 27\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nA _a(const T this_);\nvoid _a_set_(_ref(T ,this_), A value);\n#endif\n#line 11\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 16\nA _a(const T this_)       {\n  A val;\n  val.e.a = this_.union0.data0.xyz;\n  val.e.b = this_.union0.data0.w;\n  return val;\n}\n\nvoid _a_set_(_ref(T ,this_), A value) {\n  this_.union0.data0.xyz = value.e.a;\n  this_.union0.data0.w = value.e.b;\n}\n\n",
            "",
            "\nstruct T {\n  int i;\n};\nstruct A {\n  union {\n    struct {\n      uint4 a;\n      int4 b;\n    };\n    uint4 c;\n  };\n  union {\n    T d;\n    uint4 e;\n  };\n};\n\nvoid f(A a) {\na.a;\na.b;\na.c;\na.d.i;\na.e;\n}\n",
            "\nstruct T {\n  int i;\n};\n#line 2\nT T_ctor_() {T r;r.i=0;return r;}\n#line 7\n    struct A_a0_a0 {\n      uint4 a;\n      int4 b;\n    };\n#line 7\nA_a0_a0 A_a0_a0_ctor_() {A_a0_a0 r;r.a=uint4(0);r.b=int4(0);return r;}\n#line 6\n  struct A_a0 {\n    float4 _0; float4 _1;\n#line 12\n  };\n#line 6\nA_a0 A_a0_ctor_() {A_a0 r;r._0=float4(0);r._1=float4(0);return r;}\n\nA_a0_a0 _a0_(A_a0 this_) {\n  A_a0_a0 r;\n  r.a = floatBitsToUint(this_._0);\n  r.b = floatBitsToInt(this_._1);\n  return r;\n}\nvoid _a0__set_(_ref(A_a0 ,this_), A_a0_a0 v) {\n  this_._0 = uintBitsToFloat(v.a);\n  this_._1 = intBitsToFloat(v.b);\n}\nuint4 _c(A_a0 this_) {\n  return floatBitsToUint(this_._0);\n}\nvoid _c_set_(_ref(A_a0 ,this_), uint4 v) {\n  this_._0 = uintBitsToFloat(v);\n}\n#line 13\n  struct A_a1 {\n    float4 _0;\n\n  };\n#line 13\nA_a1 A_a1_ctor_() {A_a1 r;r._0=float4(0);return r;}\n\nT _d(A_a1 this_) {\n  T r;\n  r.i = floatBitsToInt(this_._0.x);\n  return r;\n}\nvoid _d_set_(_ref(A_a1 ,this_), T v) {\n  this_._0.x = intBitsToFloat(v.i);\n}\nuint4 _e(A_a1 this_) {\n  return floatBitsToUint(this_._0);\n}\nvoid _e_set_(_ref(A_a1 ,this_), uint4 v) {\n  this_._0 = uintBitsToFloat(v);\n}\n#line 5\nstruct A {\n  A_a0 a0_;\n#line 13\n  A_a1 a1_;\n#line 17\n};\n#line 13\n  A A_ctor_() {A r;r.a0_=A_a0_ctor_();r.a1_=A_a1_ctor_();return r;}\n#line 19\nvoid f(A a) {\n_a0_(a.a0_).a;\n_a0_(a.a0_).b;\n_c(a.a0_);\n_d(a.a1_).i;\n_e(a.a1_);\n}\n",
            "",
            "\nstruct [[host_shared]] T {\n  union {\n    union_t<float4x4> a;\n  };\n};\n",
            "\n\n#define T_union0_host_shared_ T_union0\n#define T_union0_host_shared_uniform_ T_union0\n#line 3\nstruct                 T_union0 {\n  float4 data0;\n  float4 data1;\n  float4 data2;\n  float4 data3;\n\n};\n#line 3\n                                        T_union0 T_union0_ctor_() {T_union0 r;r.data0=float4(0);r.data1=float4(0);r.data2=float4(0);r.data3=float4(0);return r;}\n#line 2\n\n#define T_host_shared_ T\n#define T_host_shared_uniform_ T\n#line 2\nstruct                 T {\n         T_union0 union0;\n#line 22\n};\n\n#ifndef GPU_METAL\nT T_ctor_();\nfloat4x4 _a(const T this_);\nvoid _a_set_(_ref(T ,this_), float4x4 value);\n#endif\n#line 2\n                                 T T_ctor_() {T r;r.union0=T_union0_ctor_();return r;}\n#line 7\nfloat4x4 _a(const T this_)       {\n  float4x4 val;\n  val[0] = this_.union0.data0;\n  val[1] = this_.union0.data1;\n  val[2] = this_.union0.data2;\n  val[3] = this_.union0.data3;\n  return val;\n}\n\nvoid _a_set_(_ref(T ,this_), float4x4 value) {\n  this_.union0.data0 = value[0];\n  this_.union0.data1 = value[1];\n  this_.union0.data2 = value[2];\n  this_.union0.data3 = value[3];\n}\n\n",
            "",
            "\nstruct [[host_shared]] T {\n  union {\n    uint a;\n  };\n};\n",
            "All union members must have their type wrapped using the union_t<T> template.",
            "\nstruct U {\n  union { float4 a; int4 b; };\n  float4 c;\n};\nvoid f(){\n  U u = {.c = float4(1)};\n}\n",
            "\n\n  struct U_a0 { float4 _0;  };\n#line 3\nU_a0 U_a0_ctor_() {U_a0 r;r._0=float4(0);return r;}\n\nfloat4 _a(U_a0 this_) {\n  return this_._0;\n}\nvoid _a_set_(_ref(U_a0 ,this_), float4 v) {\n  this_._0 = v;\n}\nint4 _b(U_a0 this_) {\n  return floatBitsToInt(this_._0);\n}\nvoid _b_set_(_ref(U_a0 ,this_), int4 v) {\n  this_._0 = intBitsToFloat(v);\n}\n#line 2\nstruct U {\n  U_a0 a0_;\n  float4 c;\n};\n#line 3\n  U U_ctor_() {U r;r.a0_=U_a0_ctor_();r.c=float4(0);return r;}\n\nvoid f(){\n  U u = _ctor(U)U_a0_ctor_(),float4(1) _rotc();\n}\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Multi-dimensional arrays are not supported\");",
            "EXPECT_EQ(error, \"Array size is not a constant expression\");",
            "EXPECT_EQ(error, \"Unsupported array at union base scope; wrap it inside a named struct\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Anonymous unions at namespace or global scope are not supported\");",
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
            "EXPECT_EQ(error, \"All union members must have their type wrapped using the union_t<T> template.\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input);",
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Enum",
        named_strings: &[
            ("input", "\nenum class enum_class : int {\n  VALUE = 0,\n};\n"),
            ("expect", "\n\nstatic constexpr int enum_class_VALUE = 0;\n\n#define enum_class int\n#line 2\n\nenum_class enum_class_ctor_() { return enum_class(0); }\n#line 2\n\n"),
            ("input", "\nenum E : int { A, B = 2, C, D = 1, E };\n"),
            ("expect", "\nstatic constexpr int A = 0;\n#line 2\nstatic constexpr int B = 2;\n#line 2\nstatic constexpr int C = B + 1;\n#line 2\nstatic constexpr int D = 1;\n#line 2\nstatic constexpr int E = D + 1;\n\n#define E int\n#line 2\n\nE E_ctor_() { return E(0); }\n#line 2\n\n"),
            ("input", "\nenum class enum_class : int {\n  VALUE = 0,\n};\n"),
            ("expect", "\n\nstatic constexpr int enum_class_VALUE = 0;\n\n#define enum_class int\n#line 2\n\nenum_class enum_class_ctor_() { return enum_class(0); }\n#line 2\n\n"),
            ("input", "\nenum class enum_class {\n  VALUE = 0,\n};\n"),
        ],
        literals: &[
            "\nenum class enum_class : int {\n  VALUE = 0,\n};\n",
            "\n\nstatic constexpr int enum_class_VALUE = 0;\n\n#define enum_class int\n#line 2\n\nenum_class enum_class_ctor_() { return enum_class(0); }\n#line 2\n\n",
            "",
            "\nenum E : int { A, B = 2, C, D = 1, E };\n",
            "\nstatic constexpr int A = 0;\n#line 2\nstatic constexpr int B = 2;\n#line 2\nstatic constexpr int C = B + 1;\n#line 2\nstatic constexpr int D = 1;\n#line 2\nstatic constexpr int E = D + 1;\n\n#define E int\n#line 2\n\nE E_ctor_() { return E(0); }\n#line 2\n\n",
            "",
            "\nenum class enum_class : int {\n  VALUE = 0,\n};\n",
            "\n\nstatic constexpr int enum_class_VALUE = 0;\n\n#define enum_class int\n#line 2\n\nenum_class enum_class_ctor_() { return enum_class(0); }\n#line 2\n\n",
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
        suite: "shader_tool", name: "EmptyStruct",
        named_strings: &[
            ("input", "\nclass S {};\nstruct T {};\nstruct U {\n  static void fn() {}\n};\n"),
            ("expect", "\nstruct S {                                           int _pad;};\n#line 2\n                 S S_ctor_() {S r;r._pad=0;return r;}\nstruct T {                                           int _pad;};\n#line 3\n                 T T_ctor_() {T r;r._pad=0;return r;}\nstruct U {\n\nint _pad;};\n\n#ifndef GPU_METAL\nU U_ctor_();\nvoid U_fn();\n#endif\n#line 4\n                 U U_ctor_() {U r;r._pad=0;return r;}\n         void U_fn() {}\n\n"),
            ("input", "\nclass S {};\nstruct T {};\nstruct U {\n  static void fn() {}\n};\n"),
            ("expect", "\nstruct S {int _pad;\n#line 2\n         };\n#line 2\nS S_ctor_() {S r;r._pad=0;return r;}\nstruct T {int _pad;\n#line 3\n          };\n#line 3\nT T_ctor_() {T r;r._pad=0;return r;}\nstruct U {\n  int _pad;\n};\n#line 4\nU U_ctor_() {U r;r._pad=0;return r;}\n\n#ifndef GPU_METAL\n       void U_fn();\n#endif\n#line 5\n         void U_fn() {\n#line 5\n                    }\n\n"),
            ("input", "\nenum : int { VALUE = 0 };\n"),
            ("expect", "\nstatic constexpr int VALUE  = 0;\n"),
        ],
        literals: &[
            "\nclass S {};\nstruct T {};\nstruct U {\n  static void fn() {}\n};\n",
            "\nstruct S {                                           int _pad;};\n#line 2\n                 S S_ctor_() {S r;r._pad=0;return r;}\nstruct T {                                           int _pad;};\n#line 3\n                 T T_ctor_() {T r;r._pad=0;return r;}\nstruct U {\n\nint _pad;};\n\n#ifndef GPU_METAL\nU U_ctor_();\nvoid U_fn();\n#endif\n#line 4\n                 U U_ctor_() {U r;r._pad=0;return r;}\n         void U_fn() {}\n\n",
            "",
            "\nclass S {};\nstruct T {};\nstruct U {\n  static void fn() {}\n};\n",
            "\nstruct S {int _pad;\n#line 2\n         };\n#line 2\nS S_ctor_() {S r;r._pad=0;return r;}\nstruct T {int _pad;\n#line 3\n          };\n#line 3\nT T_ctor_() {T r;r._pad=0;return r;}\nstruct U {\n  int _pad;\n};\n#line 4\nU U_ctor_() {U r;r._pad=0;return r;}\n\n#ifndef GPU_METAL\n       void U_fn();\n#endif\n#line 5\n         void U_fn() {\n#line 5\n                    }\n\n",
            "",
            "\nenum : int { VALUE = 0 };\n",
            "\nstatic constexpr int VALUE  = 0;\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "NestedStruct",
        named_strings: &[
            ("input", "\nstruct S {\n  int i;\n  struct {\n    int b;\n  };\n  struct C {\n    int b;\n  };\n  C c;\n};\n"),
            ("expect", "#line 4\n  struct S_a0 {\n    int b;\n  };\n#line 4\nS_a0 S_a0_ctor_() {S_a0 r;r.b=0;return r;}\n\n  struct S_C {\n    int b;\n  };\n#line 7\nS_C S_C_ctor_() {S_C r;r.b=0;return r;}\n#line 2\nstruct S {\n  int i;\n  S_a0 a0_;\n#line 10\n  S_C c;\n};\n#line 4\n  S S_ctor_() {S r;r.i=0;r.a0_=S_a0_ctor_();r.c=S_C_ctor_();return r;}\n#line 13\n"),
        ],
        literals: &[
            "\nstruct S {\n  int i;\n  struct {\n    int b;\n  };\n  struct C {\n    int b;\n  };\n  C c;\n};\n",
            "#line 4\n  struct S_a0 {\n    int b;\n  };\n#line 4\nS_a0 S_a0_ctor_() {S_a0 r;r.b=0;return r;}\n\n  struct S_C {\n    int b;\n  };\n#line 7\nS_C S_C_ctor_() {S_C r;r.b=0;return r;}\n#line 2\nstruct S {\n  int i;\n  S_a0 a0_;\n#line 10\n  S_C c;\n};\n#line 4\n  S S_ctor_() {S r;r.i=0;r.a0_=S_a0_ctor_();r.c=S_C_ctor_();return r;}\n#line 13\n",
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
        suite: "shader_tool", name: "StructuredBindings",
        named_strings: &[
            ("input", "\nstruct S {\n  int i;\n  float b;\n};\n\nS test()\n{\n  return S{};\n}\n\nvoid fn(S u, S &v)\n{\n  S t;\n  S &r = t;\n  {\n    int u;\n    int t;\n  }\n  auto [a, b] = S{};\n  auto [c, d] = test();\n  auto [e, f] = t;\n  auto [g, h] = u;\n  auto [i, j] = r;\n  auto [k, l] = v;\n}\n"),
            ("expect", "\nstruct S {\n  int i;\n  float b;\n};\n#line 2\n                 S S_ctor_() {S r;r.i=0;r.b=0.0f;return r;}\n#line 7\nS test()\n{\n  return S_ctor_();\n}\n\nvoid fn(S u, _ref(S ,v))\n{\n  S t;\n\n  {\n    int u;\n    int t;\n  }\n  S _u0= S_ctor_();int a=_u0.i;float b=_u0.b;\n  S _u1= test();int c=_u1.i;float d=_u1.b;\n  S _u2= t;int e=_u2.i;float f=_u2.b;\n  S _u3= u;int g=_u3.i;float h=_u3.b;\n  S _u4= t;int i=_u4.i;float j=_u4.b;\n  S _u5= v;int k=_u5.i;float l=_u5.b;\n}\n"),
            ("input", "\nstruct A {\n  int foo, bar;\n};\n\nvoid f()\n{\n  A c;\n  auto [a, b] = c;\n  a + b;\n}\n"),
            ("expect", "\nstruct A {\n  int foo, bar;\n};\n#line 2\nA A_ctor_() {A r;r.foo=0;r.bar=0;return r;}\n#line 6\nvoid f()\n{\n  A c;\n  A _4        = c;\n  _4.foo + _4.bar;\n}\n"),
        ],
        literals: &[
            "\nstruct S {\n  int i;\n  float b;\n};\n\nS test()\n{\n  return S{};\n}\n\nvoid fn(S u, S &v)\n{\n  S t;\n  S &r = t;\n  {\n    int u;\n    int t;\n  }\n  auto [a, b] = S{};\n  auto [c, d] = test();\n  auto [e, f] = t;\n  auto [g, h] = u;\n  auto [i, j] = r;\n  auto [k, l] = v;\n}\n",
            "\nstruct S {\n  int i;\n  float b;\n};\n#line 2\n                 S S_ctor_() {S r;r.i=0;r.b=0.0f;return r;}\n#line 7\nS test()\n{\n  return S_ctor_();\n}\n\nvoid fn(S u, _ref(S ,v))\n{\n  S t;\n\n  {\n    int u;\n    int t;\n  }\n  S _u0= S_ctor_();int a=_u0.i;float b=_u0.b;\n  S _u1= test();int c=_u1.i;float d=_u1.b;\n  S _u2= t;int e=_u2.i;float f=_u2.b;\n  S _u3= u;int g=_u3.i;float h=_u3.b;\n  S _u4= t;int i=_u4.i;float j=_u4.b;\n  S _u5= v;int k=_u5.i;float l=_u5.b;\n}\n",
            "",
            "\nstruct A {\n  int foo, bar;\n};\n\nvoid f()\n{\n  A c;\n  auto [a, b] = c;\n  a + b;\n}\n",
            "\nstruct A {\n  int foo, bar;\n};\n#line 2\nA A_ctor_() {A r;r.foo=0;r.bar=0;return r;}\n#line 6\nvoid f()\n{\n  A c;\n  A _4        = c;\n  _4.foo + _4.bar;\n}\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input);",
            "process_test_string(input, Language::BSL);",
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
            ("input", "\nstruct T{int a,b;};\nT fn1() { return T{1, 2}; }\nT fn2() { return T{1, 2, }; }\nT fn3() { return T{.a=1, .b=2}; }\nT fn4() { return T{.a=1, .b=2, }; }\nT fn5() { return {1, 2}; }\nT fn6() { return {1, 2, }; }\nT fn7() { return {.a=1, .b=2}; }\nT fn8() { return {.a=1, .b=2, }; }\nvoid fn() {\n  T t0={};\n  T t1=T{1, 2};\n  T t2=T{1, 2, };\n  T t3=T{.a=1, .b=2};\n  T t4=T{.a=1, .b=2, };\n  T t5={1, 2};\n  T t6={1, 2, };\n  T t7={.a=1, .b=2};\n  T t8={.a=1, .b=2, };\n  T t9=T{.a=1, .b=T{0, 2}.a};\n  T t10=T{1, T{0, 2}.a};\n}\n"),
            ("expect", "\nstruct T{\n#line 2\n         int a,b;\n#line 2\n                 };\n#line 2\nT T_ctor_() {T r;r.a=0;r.b=0;return r;}\nT fn1() { return _ctor(T)1, 2 _rotc();\n#line 3\n                          }\nT fn2() { return _ctor(T)1, 2   _rotc();\n#line 4\n                            }\nT fn3() { return _ctor(T)1, 2 _rotc();\n#line 5\n                                }\nT fn4() { return _ctor(T)1, 2   _rotc();\n#line 6\n                                  }\nT fn5() { return _ctor(T)1, 2 _rotc();\n#line 7\n                         }\nT fn6() { return _ctor(T)1, 2   _rotc();\n#line 8\n                           }\nT fn7() { return _ctor(T)1, 2 _rotc();\n#line 9\n                               }\nT fn8() { return _ctor(T)1, 2   _rotc();\n#line 10\n                                 }\nvoid fn() {\n  T t0=T_ctor_();\n  T t1=_ctor(T)1, 2 _rotc();\n  T t2=_ctor(T)1, 2   _rotc();\n  T t3=_ctor(T)1, 2 _rotc();\n  T t4=_ctor(T)1, 2   _rotc();\n  T t5=_ctor(T)1, 2 _rotc();\n  T t6=_ctor(T)1, 2   _rotc();\n  T t7=_ctor(T)1, 2 _rotc();\n  T t8=_ctor(T)1, 2   _rotc();\n  T t9=_ctor(T)1, _ctor(T)0, 2 _rotc().a _rotc();\n  T t10=_ctor(T)1, _ctor(T)0, 2 _rotc().a _rotc();\n}\n"),
            ("input", "\nstruct T{int a,b;};\nvoid fn() {\n  T t10=T{.a=1,.c=1,.b=1};\n}\n"),
            ("input", "\nstruct T{int a,b;};\nvoid fn() {\n  T t10=T{.b=1,.a=1};\n}\n"),
            ("input", "\nstruct A {\n  float3 a = float3(1);\n  float b = 2;\n  uint c = b;\n};\n\nvoid f()\n{\n  A a = {.c = 3};\n  A b = {float3(2), 1, 2};\n  A c = {};\n  A d;\n}\n"),
            ("expect", "\nstruct A {\n  float3 a            ;\n  float b    ;\n  uint c    ;\n};\n#line 2\nA A_ctor_() {A r;r.a=float3(1);r.b=2;r.c=r.b;return r;}\n#line 8\nvoid f()\n{\n  A a = _ctor(A)float3(1),2,3 _rotc();\n  A b = _ctor(A)float3(2), 1, 2 _rotc();\n  A c = A_ctor_();\n  A d=A_ctor_();\n}\n"),
            ("input", "\nstruct A {\n  float3 a = float3(1);\n  float b = 2;\n  uint c = b;\n};\n\nvoid f()\n{\n  A a = {.b = 3};\n}\n"),
            ("input", "\nstruct A {\n  float3 a = float3(1);\n  float b = 2;\n  uint c = b;\n};\n\nvoid f()\n{\n  A a = {float3(3)};\n}\n"),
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
            "\nstruct T{int a,b;};\nT fn1() { return T{1, 2}; }\nT fn2() { return T{1, 2, }; }\nT fn3() { return T{.a=1, .b=2}; }\nT fn4() { return T{.a=1, .b=2, }; }\nT fn5() { return {1, 2}; }\nT fn6() { return {1, 2, }; }\nT fn7() { return {.a=1, .b=2}; }\nT fn8() { return {.a=1, .b=2, }; }\nvoid fn() {\n  T t0={};\n  T t1=T{1, 2};\n  T t2=T{1, 2, };\n  T t3=T{.a=1, .b=2};\n  T t4=T{.a=1, .b=2, };\n  T t5={1, 2};\n  T t6={1, 2, };\n  T t7={.a=1, .b=2};\n  T t8={.a=1, .b=2, };\n  T t9=T{.a=1, .b=T{0, 2}.a};\n  T t10=T{1, T{0, 2}.a};\n}\n",
            "\nstruct T{\n#line 2\n         int a,b;\n#line 2\n                 };\n#line 2\nT T_ctor_() {T r;r.a=0;r.b=0;return r;}\nT fn1() { return _ctor(T)1, 2 _rotc();\n#line 3\n                          }\nT fn2() { return _ctor(T)1, 2   _rotc();\n#line 4\n                            }\nT fn3() { return _ctor(T)1, 2 _rotc();\n#line 5\n                                }\nT fn4() { return _ctor(T)1, 2   _rotc();\n#line 6\n                                  }\nT fn5() { return _ctor(T)1, 2 _rotc();\n#line 7\n                         }\nT fn6() { return _ctor(T)1, 2   _rotc();\n#line 8\n                           }\nT fn7() { return _ctor(T)1, 2 _rotc();\n#line 9\n                               }\nT fn8() { return _ctor(T)1, 2   _rotc();\n#line 10\n                                 }\nvoid fn() {\n  T t0=T_ctor_();\n  T t1=_ctor(T)1, 2 _rotc();\n  T t2=_ctor(T)1, 2   _rotc();\n  T t3=_ctor(T)1, 2 _rotc();\n  T t4=_ctor(T)1, 2   _rotc();\n  T t5=_ctor(T)1, 2 _rotc();\n  T t6=_ctor(T)1, 2   _rotc();\n  T t7=_ctor(T)1, 2 _rotc();\n  T t8=_ctor(T)1, 2   _rotc();\n  T t9=_ctor(T)1, _ctor(T)0, 2 _rotc().a _rotc();\n  T t10=_ctor(T)1, _ctor(T)0, 2 _rotc().a _rotc();\n}\n",
            "",
            "\nstruct T{int a,b;};\nvoid fn() {\n  T t10=T{.a=1,.c=1,.b=1};\n}\n",
            "Field designator 'c' does not refer to any field in type 'T'",
            "\nstruct T{int a,b;};\nvoid fn() {\n  T t10=T{.b=1,.a=1};\n}\n",
            "Field designator 'a' needs to be specified in declaration order",
            "\nstruct A {\n  float3 a = float3(1);\n  float b = 2;\n  uint c = b;\n};\n\nvoid f()\n{\n  A a = {.c = 3};\n  A b = {float3(2), 1, 2};\n  A c = {};\n  A d;\n}\n",
            "\nstruct A {\n  float3 a            ;\n  float b    ;\n  uint c    ;\n};\n#line 2\nA A_ctor_() {A r;r.a=float3(1);r.b=2;r.c=r.b;return r;}\n#line 8\nvoid f()\n{\n  A a = _ctor(A)float3(1),2,3 _rotc();\n  A b = _ctor(A)float3(2), 1, 2 _rotc();\n  A c = A_ctor_();\n  A d=A_ctor_();\n}\n",
            "",
            "\nstruct A {\n  float3 a = float3(1);\n  float b = 2;\n  uint c = b;\n};\n\nvoid f()\n{\n  A a = {.b = 3};\n}\n",
            "Initializer list cannot call methods or access members",
            "\nstruct A {\n  float3 a = float3(1);\n  float b = 2;\n  uint c = b;\n};\n\nvoid f()\n{\n  A a = {float3(3)};\n}\n",
            "Initializer list cannot call methods or access members",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Designated initializers are only supported in assignments\");",
            "EXPECT_EQ( error, \"Aggregate is error prone for built-in vector and matrix types, use constructors instead\");",
            "EXPECT_EQ(error, \"Nested initializer lists are not supported\");",
            "EXPECT_EQ( error, \"Aggregate is error prone for built-in vector and matrix types, use constructors instead\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Field designator 'c' does not refer to any field in type 'T'\");",
            "EXPECT_EQ(error, \"Field designator 'a' needs to be specified in declaration order\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Initializer list cannot call methods or access members\");",
            "EXPECT_EQ(error, \"Initializer list cannot call methods or access members\");",
        ],
        calls: &[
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
            "process_test_string(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "BitField",
        named_strings: &[
            ("input", "\nstruct A {\n  int a : 2;\n  int b : 15;\n  int c : 30;\n  int d : 1;\n  int e;\n  int f : 1;\n};\n\nvoid f(A t)\n{\n  t.a + 2;\n  t.b + 2;\n  t.c + 2;\n  t.d + 2;\n  t.e + 2;\n  t.f + 2;\n  t.a = 2;\n  t.b = 2;\n  t.c = 2;\n  t.d = 2;\n  t.e = 2;\n  t.f = 2;\n}\n"),
            ("expect", "\nstruct A {\n  int a    ;\n\n  int c     ;\n\n  int e;\n  int f    ;\n};\n#line 2\nA A_ctor_() {A r;r.a=0;r.c=0;r.e=0;r.f=0;return r;}\n#line 11\nvoid f(A t)\n{\n  bitfieldExtract(t.a, 0, 2) + 2;\n  bitfieldExtract(t.a, 2, 15) + 2;\n  bitfieldExtract(t.c, 0, 30) + 2;\n  bitfieldExtract(t.c, 30, 1) + 2;\n  t.e + 2;\n  bitfieldExtract(t.f, 0, 1) + 2;\n  bitfieldInsertAssign(t.a, 2, 0, 2) ;\n  bitfieldInsertAssign(t.a, 2, 2, 15) ;\n  bitfieldInsertAssign(t.c, 2, 0, 30) ;\n  bitfieldInsertAssign(t.c, 2, 30, 1) ;\n  t.e = 2;\n  bitfieldInsertAssign(t.f, 2, 0, 1) ;\n}\n"),
            ("input", "struct A { float a : 2; };"),
            ("input", "struct A { int a : -2; };"),
            ("input", "struct A { int a : 33+2; };"),
            ("input", "struct A { int a : 2 - 2; };"),
            ("input", "struct A { int a : 2, b : 2; };"),
            ("input", "\nstruct A {\n  int a : 2;\n};\n\nvoid f(A t)\n{\n  t.a += 1;\n  t.a *= 1;\n  t.a /= 1 + 2;\n  t.a -= 1 * 2;\n  t.a <<= 1;\n  t.a >>= 1;\n}\n"),
            ("expect", "\nstruct A {\n  int a    ;\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n#line 6\nvoid f(A t)\n{\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2) + (1), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2) * (1), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2) / (1 + 2), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2) - (1 * 2), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2)  <<  (1), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2)  >>  (1), 0, 2) ;\n}\n"),
            ("input", "\nstruct A {\n  int a : 2;\n};\n\nvoid f(A t)\n{\n  t.a++;\n}"),
            ("input", "\nstruct A {\n  int a : 2;\n  void f() { a += 1; }\n};\n"),
            ("input", "\nstruct A {\n  int a : 2;\n  void f() { a++; }\n};\n"),
        ],
        literals: &[
            "\nstruct A {\n  int a : 2;\n  int b : 15;\n  int c : 30;\n  int d : 1;\n  int e;\n  int f : 1;\n};\n\nvoid f(A t)\n{\n  t.a + 2;\n  t.b + 2;\n  t.c + 2;\n  t.d + 2;\n  t.e + 2;\n  t.f + 2;\n  t.a = 2;\n  t.b = 2;\n  t.c = 2;\n  t.d = 2;\n  t.e = 2;\n  t.f = 2;\n}\n",
            "\nstruct A {\n  int a    ;\n\n  int c     ;\n\n  int e;\n  int f    ;\n};\n#line 2\nA A_ctor_() {A r;r.a=0;r.c=0;r.e=0;r.f=0;return r;}\n#line 11\nvoid f(A t)\n{\n  bitfieldExtract(t.a, 0, 2) + 2;\n  bitfieldExtract(t.a, 2, 15) + 2;\n  bitfieldExtract(t.c, 0, 30) + 2;\n  bitfieldExtract(t.c, 30, 1) + 2;\n  t.e + 2;\n  bitfieldExtract(t.f, 0, 1) + 2;\n  bitfieldInsertAssign(t.a, 2, 0, 2) ;\n  bitfieldInsertAssign(t.a, 2, 2, 15) ;\n  bitfieldInsertAssign(t.c, 2, 0, 30) ;\n  bitfieldInsertAssign(t.c, 2, 30, 1) ;\n  t.e = 2;\n  bitfieldInsertAssign(t.f, 2, 0, 1) ;\n}\n",
            "",
            "struct A { float a : 2; };",
            "Bit-field has non-integral type 'float'",
            "struct A { int a : -2; };",
            "Width of bit-field (-2 bits) is negative",
            "struct A { int a : 33+2; };",
            "Width of bit-field (35 bits) exceeds the width of its type",
            "struct A { int a : 2 - 2; };",
            "Width of bit-field is zero",
            "struct A { int a : 2, b : 2; };",
            "Bitfields must have single declarator",
            "\nstruct A {\n  int a : 2;\n};\n\nvoid f(A t)\n{\n  t.a += 1;\n  t.a *= 1;\n  t.a /= 1 + 2;\n  t.a -= 1 * 2;\n  t.a <<= 1;\n  t.a >>= 1;\n}\n",
            "\nstruct A {\n  int a    ;\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n#line 6\nvoid f(A t)\n{\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2) + (1), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2) * (1), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2) / (1 + 2), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2) - (1 * 2), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2)  <<  (1), 0, 2) ;\n  bitfieldInsertAssign(t.a, bitfieldExtract(t.a, 0, 2)  >>  (1), 0, 2) ;\n}\n",
            "",
            "\nstruct A {\n  int a : 2;\n};\n\nvoid f(A t)\n{\n  t.a++;\n}",
            "Increment and decrement operators are not supported on bitfield",
            "\nstruct A {\n  int a : 2;\n  void f() { a += 1; }\n};\n",
            "bitfieldInsertAssign(this_.a, bitfieldExtract(this_.a, 0, 2) + (1), 0, 2)",
            "",
            "\nstruct A {\n  int a : 2;\n  void f() { a++; }\n};\n",
            "Increment and decrement operators are not supported on bitfield",
        ],
        assertions: &[
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Bit-field has non-integral type 'float'\");",
            "EXPECT_EQ(error, \"Width of bit-field (-2 bits) is negative\");",
            "EXPECT_EQ(error, \"Width of bit-field (35 bits) exceeds the width of its type\");",
            "EXPECT_EQ(error, \"Width of bit-field is zero\");",
            "EXPECT_EQ(error, \"Bitfields must have single declarator\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Increment and decrement operators are not supported on bitfield\");",
            "EXPECT_NE( output.find(\"bitfieldInsertAssign(this_.a, bitfieldExtract(this_.a, 0, 2) + (1), 0, 2)\"), string::npos);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Increment and decrement operators are not supported on bitfield\");",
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
        ],
    },
    TestCase {
        suite: "shader_tool", name: "StructBufferLinting",
        named_strings: &[
            ("input", "char d;"),
            ("input", "float3 d;"),
            ("input", "float3 d;"),
            ("input", "bool d;"),
            ("input", "float3x3 d;"),
            ("input", "\nfloat a;\nfloat2 b;"),
            ("input", "\nfloat a;\npacked_float3 b;"),
            ("input", "\nfloat a;\nfloat4 b;"),
            ("input", "\nfloat a;\nfloat4x4 b;"),
            ("input", "\nfloat a;\nfloat3x4 b;"),
            ("input", "\nfloat A;\nfloat V;\nfloat C;\nfloat D;\nfloat4 a;\npacked_float3 b;\nfloat c;\nfloat S;\nfloat R;\nfloat2 d;\nfloat e;\nfloat f;\nfloat2 g;"),
            ("input", "\n  float a;\n  float b[2];\n  float c;\n  "),
            ("input", "\n  float2 a;\n  float2 b[2];\n  float2 c;\n  "),
            ("input", "\n  float b[2];\n  float a;\n  float c;\n  float d;\n  "),
            ("input", "\n  float2 b[2];\n  float2 a;\n  float2 c;\n  "),
            ("input", "\n  float b[SOME_CONST];\n  "),
            ("input", "\n  float a;\n  "),
            ("input", "\n  float2 a;\n  "),
            ("input", "\n  packed_float3 a;\n  float2 b;\n  "),
            ("input", "\n  float2 a;\n  float b;\n  "),
            ("input", "\n  packed_float3 a;\n  "),
            ("input", "\n  float a;\n  float b;\n  float c;\n  "),
            ("input", "\nstruct T { uint a; };\nT a;\nT b[2];\n"),
            ("input", "\nstruct T { float2 a; };\nfloat a;\nT b;\n"),
        ],
        literals: &[
            "char d;",
            "Type 'char' is not allowed in storage buffer",
            "float3 d;",
            "Type 'float3' is not allowed in uniform and storage buffer; use 'packed_float3' instead",
            "float3 d;",
            "Type 'float3' is not allowed in storage buffer; use 'packed_float3' instead",
            "bool d;",
            "Type 'bool' is not allowed in storage buffer; use 'bool32_t' instead",
            "float3x3 d;",
            "Type 'float3x3' is not allowed in storage buffer; use 'float3x4' instead",
            "\nfloat a;\nfloat2 b;",
            "Implicit 4 bytes padding before 'b', add manual padding",
            "\nfloat a;\npacked_float3 b;",
            "Implicit 12 bytes padding before 'b', add manual padding",
            "\nfloat a;\nfloat4 b;",
            "Implicit 12 bytes padding before 'b', add manual padding",
            "\nfloat a;\nfloat4x4 b;",
            "Implicit 12 bytes padding before 'b', add manual padding",
            "\nfloat a;\nfloat3x4 b;",
            "Implicit 12 bytes padding before 'b', add manual padding",
            "\nfloat A;\nfloat V;\nfloat C;\nfloat D;\nfloat4 a;\npacked_float3 b;\nfloat c;\nfloat S;\nfloat R;\nfloat2 d;\nfloat e;\nfloat f;\nfloat2 g;",
            "",
            "\n  float a;\n  float b[2];\n  float c;\n  ",
            "Implicit padding of 12 bytes per array element, use a 16 bytes type or use a ",
            "storage buffer",
            "Implicit 12 bytes padding before 'b', add manual padding",
            "\n  float2 a;\n  float2 b[2];\n  float2 c;\n  ",
            "Implicit padding of 8 bytes per array element, use a 16 bytes type or use a ",
            "storage buffer",
            "Implicit 8 bytes padding before 'b', add manual padding",
            "\n  float b[2];\n  float a;\n  float c;\n  float d;\n  ",
            "Implicit padding of 12 bytes per array element, use a 16 bytes type or use a ",
            "storage buffer",
            "",
            "\n  float2 b[2];\n  float2 a;\n  float2 c;\n  ",
            "Implicit padding of 8 bytes per array element, use a 16 bytes type or use a ",
            "storage buffer",
            "",
            "\n  float b[SOME_CONST];\n  ",
            "Array size is not a constant expression",
            "\n  float a;\n  ",
            "Implicit 12 bytes padding at the end of 'S', add manual padding",
            "",
            "\n  float2 a;\n  ",
            "Implicit 8 bytes padding at the end of 'S', add manual padding",
            "",
            "\n  packed_float3 a;\n  float2 b;\n  ",
            "Implicit 4 bytes padding before 'b', add manual padding",
            "\n  float2 a;\n  float b;\n  ",
            "Implicit 4 bytes padding at the end of 'S', add manual padding",
            "\n  packed_float3 a;\n  ",
            "Implicit 4 bytes padding at the end of 'S', add manual padding",
            "\n  float a;\n  float b;\n  float c;\n  ",
            "Implicit 4 bytes padding at the end of 'S', add manual padding",
            "",
            "\nstruct T { uint a; };\nT a;\nT b[2];\n",
            "Implicit 12 bytes padding at the end of 'T', add manual padding",
            "Implicit 12 bytes padding before 'b', add manual padding",
            "\nstruct T { float2 a; };\nfloat a;\nT b;\n",
            "Implicit 8 bytes padding at the end of 'T', add manual padding",
            "Implicit 12 bytes padding before 'b', add manual padding",
        ],
        assertions: &[
            "EXPECT_EQ(error, \"Type 'char' is not allowed in storage buffer\");",
            "EXPECT_EQ( error, \"Type 'float3' is not allowed in uniform and storage buffer; use 'packed_float3' instead\");",
            "EXPECT_EQ(error, \"Type 'float3' is not allowed in storage buffer; use 'packed_float3' instead\");",
            "EXPECT_EQ(error, \"Type 'bool' is not allowed in storage buffer; use 'bool32_t' instead\");",
            "EXPECT_EQ(error, \"Type 'float3x3' is not allowed in storage buffer; use 'float3x4' instead\");",
            "EXPECT_EQ(error, \"Implicit 4 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit 12 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit 12 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit 12 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit 12 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Implicit padding of 12 bytes per array element, use a 16 bytes type or use a \" \"storage buffer\");",
            "EXPECT_EQ(error_ssbo, \"Implicit 12 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit padding of 8 bytes per array element, use a 16 bytes type or use a \" \"storage buffer\");",
            "EXPECT_EQ(error_ssbo, \"Implicit 8 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit padding of 12 bytes per array element, use a 16 bytes type or use a \" \"storage buffer\");",
            "EXPECT_EQ(error_ssbo, \"\");",
            "EXPECT_EQ(error, \"Implicit padding of 8 bytes per array element, use a 16 bytes type or use a \" \"storage buffer\");",
            "EXPECT_EQ(error_ssbo, \"\");",
            "EXPECT_EQ(error, \"Array size is not a constant expression\");",
            "EXPECT_EQ(error, \"Implicit 12 bytes padding at the end of 'S', add manual padding\");",
            "EXPECT_EQ(error_ssbo, \"\");",
            "EXPECT_EQ(error, \"Implicit 8 bytes padding at the end of 'S', add manual padding\");",
            "EXPECT_EQ(error_ssbo, \"\");",
            "EXPECT_EQ(error, \"Implicit 4 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit 4 bytes padding at the end of 'S', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit 4 bytes padding at the end of 'S', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit 4 bytes padding at the end of 'S', add manual padding\");",
            "EXPECT_EQ(error_ssbo, \"\");",
            "EXPECT_EQ(error, \"Implicit 12 bytes padding at the end of 'T', add manual padding\");",
            "EXPECT_EQ(error_ssbo, \"Implicit 12 bytes padding before 'b', add manual padding\");",
            "EXPECT_EQ(error, \"Implicit 8 bytes padding at the end of 'T', add manual padding\");",
            "EXPECT_EQ(error_ssbo, \"Implicit 12 bytes padding before 'b', add manual padding\");",
        ],
        calls: &[
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
            "process_test_uniform(input, Language::BSL);",
            "process_test_storage(input, Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "Inheritance",
        named_strings: &[
            ("input", "\nstruct A { int a; };\nstruct B : A {};\nstruct C : B {};\nvoid f(C c) {\n  c.a;\n}\n"),
            ("expect", "\nstruct A { int a; };\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\nstruct B {A _A;\n#line 3\n              };\n#line 3\nB B_ctor_() {B r;r._A=A_ctor_();return r;}\nstruct C {B _B;\n#line 4\n              };\n#line 4\nC C_ctor_() {C r;r._B=B_ctor_();return r;}\nvoid f(C c) {\n  c._B._A.a;\n}\n"),
            ("input", "\nstruct A {\n  int a;\n};\nstruct B : A {};\nstruct C : B {};\nstruct D : C {};\n\nvoid f(A a) {}\nvoid f(C c) {}\n\nvoid foo(D d)\n{\n  A a = d;\n  B b = d;\n  C c = d;\n  f(a);\n  f(b);\n  f(c);\n  f(d);\n}\n"),
            ("expect", "\nstruct A {\n  int a;\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n\nstruct B {A _A;\n#line 5\n              };\n#line 5\nB B_ctor_() {B r;r._A=A_ctor_();return r;}\nstruct C {B _B;\n#line 6\n              };\n#line 6\nC C_ctor_() {C r;r._B=B_ctor_();return r;}\nstruct D {C _C;\n#line 7\n              };\n#line 7\nD D_ctor_() {D r;r._C=C_ctor_();return r;}\n\nvoid f(A a) {\n#line 9\n             }\nvoid f(C c) {\n#line 10\n             }\n\nvoid foo(D d)\n{\n  A a = d._C._B._A;\n  B b = d._C._B;\n  C c = d._C;\n  f(a);\n  f(b._A);\n  f(c);\n  f(d._C);\n}\n"),
            ("input", "\nstruct A { int a; }; struct B { int b; }; struct C { int c; };\nstruct D : private A, public B, protected C {};\n"),
            ("expect", "\nstruct A { int a; };\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n#line 2\n                     struct B { int b; };\n#line 2\nB B_ctor_() {B r;r.b=0;return r;}         struct C { int c; };\n#line 2\nC C_ctor_() {C r;r.c=0;return r;}\nstruct D {A _A; B _B; C _C;                  };\n#line 3\nD D_ctor_() {D r;r._A=A_ctor_();r._B=B_ctor_();r._C=C_ctor_();return r;}\n"),
            ("input", "\nstruct A {\n  int a;\n  struct U {};\n  void m() {}\n  static void s() {}\n};\n\nstruct B : A {};\n\nA f(B b, bool t) {\n  b.a;\n  B::U bu;\n  b.m();\n  B::s();\n  A a;\n  a = b;\n  a = t ? b : b;\n  return b;\n}\n"),
            ("expect", "#line 4\n  struct A_U {int _pad;\n#line 4\n            };\n#line 4\nA_U A_U_ctor_() {A_U r;r._pad=0;return r;}\n#line 2\nstruct A {\n  int a;\n#line 7\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n\n#ifndef GPU_METAL\nvoid _m(_ref(A ,this_));\n       void A_s();\n#endif\n#line 5\n  void _m(_ref(A ,this_)) {\n#line 5\n            }\n         void A_s() {\n#line 6\n                   }\n\nstruct B {A _A;\n#line 9\n              };\n#line 9\nB B_ctor_() {B r;r._A=A_ctor_();return r;}\n\nA f(B b, bool t) {\n  b._A.a;\n  A_U bu;\n  _m(b._A);\n  A_s();\n  A a;\n  a = b._A;\n  a = (t ? b : b)._A;\n  return b._A;\n}\n"),
            ("input", "\nstruct A {\n  int a;\n  struct U {};\n  void m() {}\n  static void s() {}\n};\n\nstruct B : A {\n  int a;\n  struct U {};\n  void m() {}\n  static void s() {}\n};\n\nvoid f(A a, B b) {\n  a.a;\n  b.a;\n  A::U au;\n  B::U bu;\n  a.m();\n  b.m();\n  A::s();\n  B::s();\n}\n"),
            ("expect", "#line 4\n  struct A_U {int _pad;\n#line 4\n            };\n#line 4\nA_U A_U_ctor_() {A_U r;r._pad=0;return r;}\n#line 2\nstruct A {\n  int a;\n#line 7\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n\n#ifndef GPU_METAL\nvoid _m(_ref(A ,this_));\n       void A_s();\n#endif\n#line 5\n  void _m(_ref(A ,this_)) {\n#line 5\n            }\n         void A_s() {\n#line 6\n                   }\n#line 11\n  struct B_U {int _pad;\n#line 11\n            };\n#line 11\nB_U B_U_ctor_() {B_U r;r._pad=0;return r;}\n#line 9\nstruct B {\n  A _A;\n#line 10\n  int a;\n#line 14\n};\n#line 9\nB B_ctor_() {B r;r._A=A_ctor_();r.a=0;return r;}\n\n#ifndef GPU_METAL\nvoid _m(_ref(B ,this_));\n       void B_s();\n#endif\n#line 12\n  void _m(_ref(B ,this_)) {\n#line 12\n            }\n         void B_s() {\n#line 13\n                   }\n\nvoid f(A a, B b) {\n  a.a;\n  b.a;\n  A_U au;\n  B_U bu;\n  _m(a);\n  _m(b);\n  A_s();\n  B_s();\n}\n"),
            ("input", "\nstruct A {\n  int a;\n  struct U {\n    int b;\n  };\n};\n\nstruct B : A {\n  template<typename T> struct U {\n    T c;\n  };\n};\ntemplate struct B::U<float>;\n\nvoid f()\n{\n  A::U au;\n  B::U<float> bu;\n  au.b;\n  bu.c;\n}\n"),
            ("input", "\nstruct A {\n  int a;\n  struct U {};\n  template<typename T> struct U {};\n};\n"),
            ("input", "\nstruct A {\n  int a;\n  template<typename T> struct U {};\n  template<typename T> struct U {};\n};\n"),
            ("input", "\nstruct A {};\n\ntemplate<typename D> struct B {\n  static A samp(D d, float p)\n  {\n    return d.samp(p);\n  }\n};\n\nstruct D1 : private B<D1> {\n  A samp(float p)\n  {\n    return A{};\n  }\n};\n\nvoid f(D1 d)\n{\n  B<D1>::samp(d, 0.0f);\n  d.samp(0.0f);\n}\n"),
            ("expect", "\nstruct A {int _pad;\n#line 2\n          };\n#line 2\nA A_ctor_() {A r;r._pad=0;return r;}\n\n                     struct BTD1 {\n  int _pad;\n#line 9\n};\n#line 4\nBTD1 BTD1_ctor_() {BTD1 r;r._pad=0;return r;}\n#line 11\nstruct D1 {\n  int _pad;\n#line 16\n};\n#line 11\nD1 D1_ctor_() {D1 r;r._pad=0;return r;}\n\n#ifndef GPU_METAL\n       A BTD1_samp(D1 d, float p);\n#endif\n\n#ifndef GPU_METAL\nA _samp(D1 this_, float p);\n#endif\n#line 5\n         A BTD1_samp(D1 d, float p)\n  {\n    return _samp(d, p);\n  }\n#line 12\n  A _samp(D1 this_, float p)\n  {\n    return A_ctor_();\n  }\n\nvoid f(D1 d)\n{\n  BTD1_samp(d, 0.0f);\n  _samp(d, 0.0f);\n}\n"),
            ("input", "\nstruct A {\n  int a;\n};\nstruct B : A {};\nstruct C : A {};\nstruct D : B, C {};\n"),
            ("expect", "\nstruct A {\n  int a;\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n\nstruct B {A _A;\n#line 5\n              };\n#line 5\nB B_ctor_() {B r;r._A=A_ctor_();return r;}\nstruct C {A _A;\n#line 6\n              };\n#line 6\nC C_ctor_() {C r;r._A=A_ctor_();return r;}\nstruct D {B _B; C _C;\n#line 7\n                 };\n#line 7\nD D_ctor_() {D r;r._B=B_ctor_();r._C=C_ctor_();return r;}\n"),
        ],
        literals: &[
            "\nstruct A { int a; };\nstruct B : A {};\nstruct C : B {};\nvoid f(C c) {\n  c.a;\n}\n",
            "\nstruct A { int a; };\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\nstruct B {A _A;\n#line 3\n              };\n#line 3\nB B_ctor_() {B r;r._A=A_ctor_();return r;}\nstruct C {B _B;\n#line 4\n              };\n#line 4\nC C_ctor_() {C r;r._B=B_ctor_();return r;}\nvoid f(C c) {\n  c._B._A.a;\n}\n",
            "",
            "\nstruct A {\n  int a;\n};\nstruct B : A {};\nstruct C : B {};\nstruct D : C {};\n\nvoid f(A a) {}\nvoid f(C c) {}\n\nvoid foo(D d)\n{\n  A a = d;\n  B b = d;\n  C c = d;\n  f(a);\n  f(b);\n  f(c);\n  f(d);\n}\n",
            "\nstruct A {\n  int a;\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n\nstruct B {A _A;\n#line 5\n              };\n#line 5\nB B_ctor_() {B r;r._A=A_ctor_();return r;}\nstruct C {B _B;\n#line 6\n              };\n#line 6\nC C_ctor_() {C r;r._B=B_ctor_();return r;}\nstruct D {C _C;\n#line 7\n              };\n#line 7\nD D_ctor_() {D r;r._C=C_ctor_();return r;}\n\nvoid f(A a) {\n#line 9\n             }\nvoid f(C c) {\n#line 10\n             }\n\nvoid foo(D d)\n{\n  A a = d._C._B._A;\n  B b = d._C._B;\n  C c = d._C;\n  f(a);\n  f(b._A);\n  f(c);\n  f(d._C);\n}\n",
            "",
            "\nstruct A { int a; }; struct B { int b; }; struct C { int c; };\nstruct D : private A, public B, protected C {};\n",
            "\nstruct A { int a; };\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n#line 2\n                     struct B { int b; };\n#line 2\nB B_ctor_() {B r;r.b=0;return r;}         struct C { int c; };\n#line 2\nC C_ctor_() {C r;r.c=0;return r;}\nstruct D {A _A; B _B; C _C;                  };\n#line 3\nD D_ctor_() {D r;r._A=A_ctor_();r._B=B_ctor_();r._C=C_ctor_();return r;}\n",
            "",
            "\nstruct A {\n  int a;\n  struct U {};\n  void m() {}\n  static void s() {}\n};\n\nstruct B : A {};\n\nA f(B b, bool t) {\n  b.a;\n  B::U bu;\n  b.m();\n  B::s();\n  A a;\n  a = b;\n  a = t ? b : b;\n  return b;\n}\n",
            "#line 4\n  struct A_U {int _pad;\n#line 4\n            };\n#line 4\nA_U A_U_ctor_() {A_U r;r._pad=0;return r;}\n#line 2\nstruct A {\n  int a;\n#line 7\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n\n#ifndef GPU_METAL\nvoid _m(_ref(A ,this_));\n       void A_s();\n#endif\n#line 5\n  void _m(_ref(A ,this_)) {\n#line 5\n            }\n         void A_s() {\n#line 6\n                   }\n\nstruct B {A _A;\n#line 9\n              };\n#line 9\nB B_ctor_() {B r;r._A=A_ctor_();return r;}\n\nA f(B b, bool t) {\n  b._A.a;\n  A_U bu;\n  _m(b._A);\n  A_s();\n  A a;\n  a = b._A;\n  a = (t ? b : b)._A;\n  return b._A;\n}\n",
            "",
            "\nstruct A {\n  int a;\n  struct U {};\n  void m() {}\n  static void s() {}\n};\n\nstruct B : A {\n  int a;\n  struct U {};\n  void m() {}\n  static void s() {}\n};\n\nvoid f(A a, B b) {\n  a.a;\n  b.a;\n  A::U au;\n  B::U bu;\n  a.m();\n  b.m();\n  A::s();\n  B::s();\n}\n",
            "#line 4\n  struct A_U {int _pad;\n#line 4\n            };\n#line 4\nA_U A_U_ctor_() {A_U r;r._pad=0;return r;}\n#line 2\nstruct A {\n  int a;\n#line 7\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n\n#ifndef GPU_METAL\nvoid _m(_ref(A ,this_));\n       void A_s();\n#endif\n#line 5\n  void _m(_ref(A ,this_)) {\n#line 5\n            }\n         void A_s() {\n#line 6\n                   }\n#line 11\n  struct B_U {int _pad;\n#line 11\n            };\n#line 11\nB_U B_U_ctor_() {B_U r;r._pad=0;return r;}\n#line 9\nstruct B {\n  A _A;\n#line 10\n  int a;\n#line 14\n};\n#line 9\nB B_ctor_() {B r;r._A=A_ctor_();r.a=0;return r;}\n\n#ifndef GPU_METAL\nvoid _m(_ref(B ,this_));\n       void B_s();\n#endif\n#line 12\n  void _m(_ref(B ,this_)) {\n#line 12\n            }\n         void B_s() {\n#line 13\n                   }\n\nvoid f(A a, B b) {\n  a.a;\n  b.a;\n  A_U au;\n  B_U bu;\n  _m(a);\n  _m(b);\n  A_s();\n  B_s();\n}\n",
            "",
            "\nstruct A {\n  int a;\n  struct U {\n    int b;\n  };\n};\n\nstruct B : A {\n  template<typename T> struct U {\n    T c;\n  };\n};\ntemplate struct B::U<float>;\n\nvoid f()\n{\n  A::U au;\n  B::U<float> bu;\n  au.b;\n  bu.c;\n}\n",
            "",
            "\nstruct A {\n  int a;\n  struct U {};\n  template<typename T> struct U {};\n};\n",
            "Redefinition of 'U'",
            "\nstruct A {\n  int a;\n  template<typename T> struct U {};\n  template<typename T> struct U {};\n};\n",
            "Redefinition of 'U'",
            "\nstruct A {};\n\ntemplate<typename D> struct B {\n  static A samp(D d, float p)\n  {\n    return d.samp(p);\n  }\n};\n\nstruct D1 : private B<D1> {\n  A samp(float p)\n  {\n    return A{};\n  }\n};\n\nvoid f(D1 d)\n{\n  B<D1>::samp(d, 0.0f);\n  d.samp(0.0f);\n}\n",
            "\nstruct A {int _pad;\n#line 2\n          };\n#line 2\nA A_ctor_() {A r;r._pad=0;return r;}\n\n                     struct BTD1 {\n  int _pad;\n#line 9\n};\n#line 4\nBTD1 BTD1_ctor_() {BTD1 r;r._pad=0;return r;}\n#line 11\nstruct D1 {\n  int _pad;\n#line 16\n};\n#line 11\nD1 D1_ctor_() {D1 r;r._pad=0;return r;}\n\n#ifndef GPU_METAL\n       A BTD1_samp(D1 d, float p);\n#endif\n\n#ifndef GPU_METAL\nA _samp(D1 this_, float p);\n#endif\n#line 5\n         A BTD1_samp(D1 d, float p)\n  {\n    return _samp(d, p);\n  }\n#line 12\n  A _samp(D1 this_, float p)\n  {\n    return A_ctor_();\n  }\n\nvoid f(D1 d)\n{\n  BTD1_samp(d, 0.0f);\n  _samp(d, 0.0f);\n}\n",
            "",
            "\nstruct A {\n  int a;\n};\nstruct B : A {};\nstruct C : A {};\nstruct D : B, C {};\n",
            "\nstruct A {\n  int a;\n};\n#line 2\nA A_ctor_() {A r;r.a=0;return r;}\n\nstruct B {A _A;\n#line 5\n              };\n#line 5\nB B_ctor_() {B r;r._A=A_ctor_();return r;}\nstruct C {A _A;\n#line 6\n              };\n#line 6\nC C_ctor_() {C r;r._A=A_ctor_();return r;}\nstruct D {B _B; C _C;\n#line 7\n                 };\n#line 7\nD D_ctor_() {D r;r._B=B_ctor_();r._C=C_ctor_();return r;}\n",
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
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(error, \"Redefinition of 'U'\");",
            "EXPECT_EQ(error, \"Redefinition of 'U'\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_EQ(output, expect);",
            "EXPECT_EQ(error, \"\");",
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
    fn union() {
        let case = case_named("Union").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 23);
        assert_eq!(case.named_strings.len(), 23);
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
    fn empty_struct() {
        let case = case_named("EmptyStruct").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 6);
        assert_eq!(case.named_strings.len(), 6);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn nested_struct() {
        let case = case_named("NestedStruct").expect("preserved case");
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
        assert_eq!(case.assertions.len(), 4);
        assert_eq!(case.named_strings.len(), 4);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn initializer_list() {
        let case = case_named("InitializerList").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 14);
        assert_eq!(case.named_strings.len(), 14);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn bit_field() {
        let case = case_named("BitField").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 13);
        assert_eq!(case.named_strings.len(), 12);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn struct_buffer_linting() {
        let case = case_named("StructBufferLinting").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 33);
        assert_eq!(case.named_strings.len(), 24);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }

    #[test]
    fn inheritance() {
        let case = case_named("Inheritance").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 17);
        assert_eq!(case.named_strings.len(), 17);
        for (key, _) in case.named_strings {
            assert!(!key.is_empty());
        }
    }
}
