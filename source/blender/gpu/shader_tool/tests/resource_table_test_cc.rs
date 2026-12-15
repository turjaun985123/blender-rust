//! Rust mirror of upstream test file `source/blender/gpu/shader_tool/tests/resource_table_test.cc`.
//!
//! Self-contained Rust mirror; not module-wired. Written, not run
//! (write-only program: no build or test execution in this batch).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shader_tool/tests/resource_table_test.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 747;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: every TEST case, named input/expect string, string literal and assertion statement preserved as data with #[cfg(test)] mirrors; SourceProcessor execution not wired in this self-contained file";

pub const TEST_CASE_COUNT: usize = 8;
pub const ASSERTION_COUNT: usize = 36;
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
        suite: "shader_tool", name: "ResourceGuard",
        named_strings: &[
            ("input", "\nvoid my_func() {\n  interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n}\n"),
            ("expect", "\nvoid my_func() {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 3\n  interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n\n#endif\n#line 4\n}\n"),
            ("input", "\nuint my_func() {\n  uint i = 0;\n  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  return i;\n}\n"),
            ("expect", "\nuint my_func() {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 3\n  uint i = 0;\n  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  return i;\n\n#else\n#line 3\n  return uint(0);\n#endif\n\n}\n"),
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
            "\nuint my_func() {\n\n#if defined(CREATE_INFO_draw_resource_id_varying)\n#line 3\n  uint i = 0;\n  i += interface_get(draw_resource_id_varying, drw_ResourceID_iface).resource_id;\n  return i;\n\n#else\n#line 3\n  return uint(0);\n#endif\n\n}\n",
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
        suite: "shader_tool", name: "SrtMethod",
        named_strings: &[
            ("input", "\nstruct SRT {\n  [[resource_table]] srt_t<T> a;\n\n  void method(int t) {\n    this->a;\n  }\n};\n"),
            ("expect", "\n#define access_SRT_a() T_ctor_()\n#ifdef CREATE_INFO_RES_PASS_SRT\nCREATE_INFO_RES_PASS_SRT\n#endif\n#ifdef CREATE_INFO_RES_BATCH_SRT\nCREATE_INFO_RES_BATCH_SRT\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_SRT\nCREATE_INFO_RES_GEOMETRY_SRT\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_SRT\nCREATE_INFO_RES_SHARED_VARS_SRT\n#endif\n#line 2\nstruct SRT {\n                           T  a;\n#line 16\n};\n\n#ifndef GPU_METAL\nSRT SRT_ctor_();\nvoid _method(SRT  this_, int t);\nSRT SRT_new_();\n#endif\n#line 2\n                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}\n\n#if defined(CREATE_INFO_SRT)\n#line 5\n  void _method(SRT  this_, int t) {\n    srt_access(SRT, a);\n  }\n#endif\n       SRT SRT_new_()\n{\n  SRT result;\n  result.a = T_new_();\n  return result;\n#line 7\n}\n\n"),
        ],
        literals: &[
            "\nstruct SRT {\n  [[resource_table]] srt_t<T> a;\n\n  void method(int t) {\n    this->a;\n  }\n};\n",
            "\n#define access_SRT_a() T_ctor_()\n#ifdef CREATE_INFO_RES_PASS_SRT\nCREATE_INFO_RES_PASS_SRT\n#endif\n#ifdef CREATE_INFO_RES_BATCH_SRT\nCREATE_INFO_RES_BATCH_SRT\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_SRT\nCREATE_INFO_RES_GEOMETRY_SRT\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_SRT\nCREATE_INFO_RES_SHARED_VARS_SRT\n#endif\n#line 2\nstruct SRT {\n                           T  a;\n#line 16\n};\n\n#ifndef GPU_METAL\nSRT SRT_ctor_();\nvoid _method(SRT  this_, int t);\nSRT SRT_new_();\n#endif\n#line 2\n                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}\n\n#if defined(CREATE_INFO_SRT)\n#line 5\n  void _method(SRT  this_, int t) {\n    srt_access(SRT, a);\n  }\n#endif\n       SRT SRT_new_()\n{\n  SRT result;\n  result.a = T_new_();\n  return result;\n#line 7\n}\n\n",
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
        suite: "shader_tool", name: "SrtCompilationConstant",
        named_strings: &[
            ("input", "\nstruct A {\n  [[compilation_constant]] uint a;\n};\nstruct B {\n  [[resource_table]] A srt;\n  [[compilation_constant]] uint a;\n};\n"),
            ("input", "\nstruct V {\n  [[compilation_constant]] const bool v;\n};\nstruct SRT {\n  [[resource_table]] V vv;\n  enum E : int { A };\n\n  [[compilation_constant]] const E c;\n  [[push_constant]] [[condition(c == E::A)]] float test;\n  [[push_constant]] [[condition(c == A)]] float test2;\n};\n\n[[compute]]\nvoid entry([[resource_table]] [[condition(v)]] SRT &srt)\n{\n  if (srt.vv.v) [[static_branch]] {\n    if (srt.c == SRT::A) [[static_branch]] {\n      srt.test;\n    }\n    if (srt.c == SRT::E::A) [[static_branch]] {\n      srt.test2;\n    }\n  }\n}\n\nPipelineCompute test(entry, SRT{.c = SRT::A});\nPipelineCompute test_negative(entry, SRT{.c = -1});\n"),
        ],
        literals: &[
            "\nstruct A {\n  [[compilation_constant]] uint a;\n};\nstruct B {\n  [[resource_table]] A srt;\n  [[compilation_constant]] uint a;\n};\n",
            "Redefinition of compilation constant 'a'",
            "\nstruct V {\n  [[compilation_constant]] const bool v;\n};\nstruct SRT {\n  [[resource_table]] V vv;\n  enum E : int { A };\n\n  [[compilation_constant]] const E c;\n  [[push_constant]] [[condition(c == E::A)]] float test;\n  [[push_constant]] [[condition(c == A)]] float test2;\n};\n\n[[compute]]\nvoid entry([[resource_table]] [[condition(v)]] SRT &srt)\n{\n  if (srt.vv.v) [[static_branch]] {\n    if (srt.c == SRT::A) [[static_branch]] {\n      srt.test;\n    }\n    if (srt.c == SRT::E::A) [[static_branch]] {\n      srt.test2;\n    }\n  }\n}\n\nPipelineCompute test(entry, SRT{.c = SRT::A});\nPipelineCompute test_negative(entry, SRT{.c = -1});\n",
            "",
            "COMPILATION_CONSTANT(int, c, 0)",
            "COMPILATION_CONSTANT(int, c, -1)",
        ],
        assertions: &[
            "EXPECT_EQ(error, \"Redefinition of compilation constant 'a'\");",
            "EXPECT_EQ(error, \"\");",
            "EXPECT_NE(infos[infos.size() - 2].find(\"COMPILATION_CONSTANT(int, c, 0)\"), string::npos);",
            "EXPECT_NE(infos[infos.size() - 1].find(\"COMPILATION_CONSTANT(int, c, -1)\"), string::npos);",
        ],
        calls: &[
            "process_test_string(input, shader::Language::BSL);",
            "process_test_string(input, shader::Language::BSL);",
        ],
    },
    TestCase {
        suite: "shader_tool", name: "SrtTemplateWrapper",
        named_strings: &[
            ("input", "\nstruct SRT {\n  [[resource_table]] srt_t<T> a;\n};\n"),
            ("expect", "\n#define access_SRT_a() T_ctor_()\n#ifdef CREATE_INFO_RES_PASS_SRT\nCREATE_INFO_RES_PASS_SRT\n#endif\n#ifdef CREATE_INFO_RES_BATCH_SRT\nCREATE_INFO_RES_BATCH_SRT\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_SRT\nCREATE_INFO_RES_GEOMETRY_SRT\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_SRT\nCREATE_INFO_RES_SHARED_VARS_SRT\n#endif\n#line 2\nstruct SRT {\n                           T  a;\n#line 12\n};\n\n#ifndef GPU_METAL\nSRT SRT_ctor_();\nSRT SRT_new_();\n#endif\n#line 2\n                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}\n\n       SRT SRT_new_()\n{\n  SRT result;\n  result.a = T_new_();\n  return result;\n#line 3\n}\n\n"),
            ("input", "\nstruct SRT {\n  [[resource_table]] T a;\n};\n"),
            ("input", "\nstruct SRT {\n  srt_t<T> a;\n};\n"),
            ("input", "\nstruct SRT {\n  [[resource_table]] srt_t<T> a[4];\n};\n"),
        ],
        literals: &[
            "\nstruct SRT {\n  [[resource_table]] srt_t<T> a;\n};\n",
            "\n#define access_SRT_a() T_ctor_()\n#ifdef CREATE_INFO_RES_PASS_SRT\nCREATE_INFO_RES_PASS_SRT\n#endif\n#ifdef CREATE_INFO_RES_BATCH_SRT\nCREATE_INFO_RES_BATCH_SRT\n#endif\n#ifdef CREATE_INFO_RES_GEOMETRY_SRT\nCREATE_INFO_RES_GEOMETRY_SRT\n#endif\n#ifdef CREATE_INFO_RES_SHARED_VARS_SRT\nCREATE_INFO_RES_SHARED_VARS_SRT\n#endif\n#line 2\nstruct SRT {\n                           T  a;\n#line 12\n};\n\n#ifndef GPU_METAL\nSRT SRT_ctor_();\nSRT SRT_new_();\n#endif\n#line 2\n                   SRT SRT_ctor_() {SRT r;r.a=T_ctor_();return r;}\n\n       SRT SRT_new_()\n{\n  SRT result;\n  result.a = T_new_();\n  return result;\n#line 3\n}\n\n",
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
        suite: "shader_tool", name: "EntryPointResources",
        named_strings: &[
            ("input", "\nnamespace ns {\n\nstruct VertOut {\n  [[smooth]] float3 local_pos;\n};\n\nstruct FragOut {\n  [[frag_color(0)]] float3 color;\n  [[frag_color(1), index(1)]] uint test;\n};\n\ntemplate<typename T>\nstruct VertIn {\n  [[attribute(0)]] T pos;\n};\ntemplate struct VertIn<float>;\n\n[[vertex]] void vertex_function([[resource_table]] Resources &srt,\n                                [[in]] const VertIn<float> &v_in,\n                                [[out, condition(cond)]] VertOut &v_out,\n                                [[base_instance]] const int &base_instance,\n                                [[point_size]] float &point_size,\n                                [[clip_distance]] float (&clip_distance)[6],\n                                [[layer]] int &layer,\n                                [[viewport_index]] int &viewport_index,\n                                [[position]] float4 &out_position)\n{\n  base_instance;\n  point_size;\n  clip_distance;\n  layer;\n  viewport_index;\n  out_position;\n}\n\n[[fragment]] void fragment_function([[resource_table]] Resources &srt,\n                                    [[in, condition(cond)]] const VertOut &v_out,\n                                    [[out]] FragOut &frag_out,\n                                    [[frag_depth(greater)]] float depth,\n                                    [[frag_stencil_ref]] int stencil,\n                                    [[layer]] const int &layer,\n                                    [[viewport_index]] const int &viewport_index,\n                                    [[point_coord]] const float2 pt_co,\n                                    [[front_facing]] const bool facing,\n                                    [[frag_coord]] const float4 in_position)\n{\n  layer;\n  viewport_index;\n  depth;\n  stencil;\n  in_position;\n  pt_co;\n  facing;\n}\n\n[[compute]] void compute_function([[resource_table]] Resources &srt,\n                                  [[global_invocation_id]] const uint3 &global_invocation_id,\n                                  [[local_invocation_id]] const uint3 &local_invocation_id,\n                                  [[local_invocation_index]] const uint &local_invocation_index,\n                                  [[work_group_id]] const uint3 &workgroup_id,\n                                  [[num_work_groups]] const uint3 &num_work_groups)\n{\n  global_invocation_id;\n  local_invocation_id;\n  local_invocation_index;\n  workgroup_id;\n  num_work_groups;\n}\n\n}\n"),
            ("expect", "\n\nstruct ns_VertOut {\n             float3 local_pos;\n};\n#line 4\n                          ns_VertOut ns_VertOut_ctor_() {ns_VertOut r;r.local_pos=float3(0);return r;}\n#line 8\nstruct ns_FragOut {\n                    float3 color;\n                              uint test;\n};\n#line 8\n                          ns_FragOut ns_FragOut_ctor_() {ns_FragOut r;r.color=float3(0);r.test=0u;return r;}\n#line 14\nstruct ns_VertInTfloat {\n                   float pos;\n};\n#line 14\n                               ns_VertInTfloat ns_VertInTfloat_ctor_() {ns_VertInTfloat r;r.pos=0.0f;return r;}\n#line 20\n\n#if defined(CREATE_INFO_Resources)\n#line 20\n\n#if defined(ENTRY_POINT_ns_vertex_function)\n#line 20\n           void ns_vertex_function(\n#line 28\n                                                                 )\n{\n#if defined(GPU_VERTEX_SHADER)\n#line 29\n  Resources srt = Resources_ctor_();\n  gpu_BaseInstance;\n  gl_PointSize;\n  gl_ClipDistance;\n  gl_Layer;\n  gpu_ViewportIndex;\n  gl_Position;\n\n#endif\n#line 36\n}\n#endif\n#endif\n#line 38\n\n#if defined(CREATE_INFO_Resources)\n#line 38\n\n#if defined(ENTRY_POINT_ns_fragment_function)\n#line 38\n             void ns_fragment_function(\n#line 47\n                                                                           )\n{\n#if defined(GPU_FRAGMENT_SHADER)\n#line 48\n  Resources srt = Resources_ctor_();\n  gl_Layer;\n  gpu_ViewportIndex;\n  gl_FragDepth;\n  gl_FragStencilRefARB;\n  gl_FragCoord;\n  gl_PointCoord;\n  gl_FrontFacing;\n\n#endif\n#line 56\n}\n#endif\n#endif\n#line 58\n\n#if defined(CREATE_INFO_Resources)\n#line 58\n\n#if defined(ENTRY_POINT_ns_compute_function)\n#line 58\n            void ns_compute_function(\n#line 63\n                                                                                  )\n{\n#if defined(GPU_COMPUTE_SHADER)\n#line 64\n  Resources srt = Resources_ctor_();\n  gl_GlobalInvocationID;\n  gl_LocalInvocationID;\n  gl_LocalInvocationIndex;\n  gl_WorkGroupID;\n  gl_NumWorkGroups;\n\n#endif\n#line 70\n}\n#endif\n#endif\n"),
            ("expect_infos", "#pragma once\n\nGPU_SHADER_CREATE_INFO(ns_VertInTfloat)\n.vertex_in(0, Type::float_t, \"pos\")\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_FragOut)\nFRAGMENT_OUT(0, float3, ns_FragOut_color)\nFRAGMENT_OUT_DUAL(1, uint, ns_FragOut_test, SRC_1)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_INTERFACE_INFO(ns_VertOut_t)\nSMOOTH(float3, ns_VertOut_local_pos)\nGPU_SHADER_INTERFACE_END()\n\nGPU_SHADER_CREATE_INFO(ns_vertex_function_infos_)\n.additional_info_with_condition(\"Resources\")\nADDITIONAL_INFO(ns_VertInTfloat)\n.vertex_out(ns_VertOut_t, [](blender::Span<CompilationConstant> constants) { int cond = ShaderCreateInfo::find_constant(constants, \"cond\"); return cond;})\nBUILTINS(BuiltinBits::INSTANCE_ID)\nBUILTINS(BuiltinBits::POINT_SIZE)\n.builtins(BuiltinBits::LAYER)\n.builtins(BuiltinBits::VIEWPORT_INDEX)\n.builtins(BuiltinBits::CLIP_DISTANCES)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_fragment_function_infos_)\nDEPTH_WRITE(DepthWrite::GREATER)\nBUILTINS(BuiltinBits::STENCIL_REF)\nBUILTINS(BuiltinBits::POINT_COORD)\nBUILTINS(BuiltinBits::FRONT_FACING)\nBUILTINS(BuiltinBits::FRAG_COORD)\n.additional_info_with_condition(\"Resources\")\n.additional_info_with_condition(\"ns_FragOut\")\n.builtins(BuiltinBits::LAYER)\n.builtins(BuiltinBits::VIEWPORT_INDEX)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_compute_function_infos_)\n.additional_info_with_condition(\"Resources\")\nBUILTINS(BuiltinBits::GLOBAL_INVOCATION_ID)\nBUILTINS(BuiltinBits::LOCAL_INVOCATION_ID)\nBUILTINS(BuiltinBits::LOCAL_INVOCATION_INDEX)\nBUILTINS(BuiltinBits::WORK_GROUP_ID)\nBUILTINS(BuiltinBits::NUM_WORK_GROUP)\nGPU_SHADER_CREATE_END()\n\n"),
        ],
        literals: &[
            "\nnamespace ns {\n\nstruct VertOut {\n  [[smooth]] float3 local_pos;\n};\n\nstruct FragOut {\n  [[frag_color(0)]] float3 color;\n  [[frag_color(1), index(1)]] uint test;\n};\n\ntemplate<typename T>\nstruct VertIn {\n  [[attribute(0)]] T pos;\n};\ntemplate struct VertIn<float>;\n\n[[vertex]] void vertex_function([[resource_table]] Resources &srt,\n                                [[in]] const VertIn<float> &v_in,\n                                [[out, condition(cond)]] VertOut &v_out,\n                                [[base_instance]] const int &base_instance,\n                                [[point_size]] float &point_size,\n                                [[clip_distance]] float (&clip_distance)[6],\n                                [[layer]] int &layer,\n                                [[viewport_index]] int &viewport_index,\n                                [[position]] float4 &out_position)\n{\n  base_instance;\n  point_size;\n  clip_distance;\n  layer;\n  viewport_index;\n  out_position;\n}\n\n[[fragment]] void fragment_function([[resource_table]] Resources &srt,\n                                    [[in, condition(cond)]] const VertOut &v_out,\n                                    [[out]] FragOut &frag_out,\n                                    [[frag_depth(greater)]] float depth,\n                                    [[frag_stencil_ref]] int stencil,\n                                    [[layer]] const int &layer,\n                                    [[viewport_index]] const int &viewport_index,\n                                    [[point_coord]] const float2 pt_co,\n                                    [[front_facing]] const bool facing,\n                                    [[frag_coord]] const float4 in_position)\n{\n  layer;\n  viewport_index;\n  depth;\n  stencil;\n  in_position;\n  pt_co;\n  facing;\n}\n\n[[compute]] void compute_function([[resource_table]] Resources &srt,\n                                  [[global_invocation_id]] const uint3 &global_invocation_id,\n                                  [[local_invocation_id]] const uint3 &local_invocation_id,\n                                  [[local_invocation_index]] const uint &local_invocation_index,\n                                  [[work_group_id]] const uint3 &workgroup_id,\n                                  [[num_work_groups]] const uint3 &num_work_groups)\n{\n  global_invocation_id;\n  local_invocation_id;\n  local_invocation_index;\n  workgroup_id;\n  num_work_groups;\n}\n\n}\n",
            "\n\nstruct ns_VertOut {\n             float3 local_pos;\n};\n#line 4\n                          ns_VertOut ns_VertOut_ctor_() {ns_VertOut r;r.local_pos=float3(0);return r;}\n#line 8\nstruct ns_FragOut {\n                    float3 color;\n                              uint test;\n};\n#line 8\n                          ns_FragOut ns_FragOut_ctor_() {ns_FragOut r;r.color=float3(0);r.test=0u;return r;}\n#line 14\nstruct ns_VertInTfloat {\n                   float pos;\n};\n#line 14\n                               ns_VertInTfloat ns_VertInTfloat_ctor_() {ns_VertInTfloat r;r.pos=0.0f;return r;}\n#line 20\n\n#if defined(CREATE_INFO_Resources)\n#line 20\n\n#if defined(ENTRY_POINT_ns_vertex_function)\n#line 20\n           void ns_vertex_function(\n#line 28\n                                                                 )\n{\n#if defined(GPU_VERTEX_SHADER)\n#line 29\n  Resources srt = Resources_ctor_();\n  gpu_BaseInstance;\n  gl_PointSize;\n  gl_ClipDistance;\n  gl_Layer;\n  gpu_ViewportIndex;\n  gl_Position;\n\n#endif\n#line 36\n}\n#endif\n#endif\n#line 38\n\n#if defined(CREATE_INFO_Resources)\n#line 38\n\n#if defined(ENTRY_POINT_ns_fragment_function)\n#line 38\n             void ns_fragment_function(\n#line 47\n                                                                           )\n{\n#if defined(GPU_FRAGMENT_SHADER)\n#line 48\n  Resources srt = Resources_ctor_();\n  gl_Layer;\n  gpu_ViewportIndex;\n  gl_FragDepth;\n  gl_FragStencilRefARB;\n  gl_FragCoord;\n  gl_PointCoord;\n  gl_FrontFacing;\n\n#endif\n#line 56\n}\n#endif\n#endif\n#line 58\n\n#if defined(CREATE_INFO_Resources)\n#line 58\n\n#if defined(ENTRY_POINT_ns_compute_function)\n#line 58\n            void ns_compute_function(\n#line 63\n                                                                                  )\n{\n#if defined(GPU_COMPUTE_SHADER)\n#line 64\n  Resources srt = Resources_ctor_();\n  gl_GlobalInvocationID;\n  gl_LocalInvocationID;\n  gl_LocalInvocationIndex;\n  gl_WorkGroupID;\n  gl_NumWorkGroups;\n\n#endif\n#line 70\n}\n#endif\n#endif\n",
            "#pragma once\n\nGPU_SHADER_CREATE_INFO(ns_VertInTfloat)\n.vertex_in(0, Type::float_t, \"pos\")\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_FragOut)\nFRAGMENT_OUT(0, float3, ns_FragOut_color)\nFRAGMENT_OUT_DUAL(1, uint, ns_FragOut_test, SRC_1)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_INTERFACE_INFO(ns_VertOut_t)\nSMOOTH(float3, ns_VertOut_local_pos)\nGPU_SHADER_INTERFACE_END()\n\nGPU_SHADER_CREATE_INFO(ns_vertex_function_infos_)\n.additional_info_with_condition(\"Resources\")\nADDITIONAL_INFO(ns_VertInTfloat)\n.vertex_out(ns_VertOut_t, [](blender::Span<CompilationConstant> constants) { int cond = ShaderCreateInfo::find_constant(constants, \"cond\"); return cond;})\nBUILTINS(BuiltinBits::INSTANCE_ID)\nBUILTINS(BuiltinBits::POINT_SIZE)\n.builtins(BuiltinBits::LAYER)\n.builtins(BuiltinBits::VIEWPORT_INDEX)\n.builtins(BuiltinBits::CLIP_DISTANCES)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_fragment_function_infos_)\nDEPTH_WRITE(DepthWrite::GREATER)\nBUILTINS(BuiltinBits::STENCIL_REF)\nBUILTINS(BuiltinBits::POINT_COORD)\nBUILTINS(BuiltinBits::FRONT_FACING)\nBUILTINS(BuiltinBits::FRAG_COORD)\n.additional_info_with_condition(\"Resources\")\n.additional_info_with_condition(\"ns_FragOut\")\n.builtins(BuiltinBits::LAYER)\n.builtins(BuiltinBits::VIEWPORT_INDEX)\nGPU_SHADER_CREATE_END()\n\nGPU_SHADER_CREATE_INFO(ns_compute_function_infos_)\n.additional_info_with_condition(\"Resources\")\nBUILTINS(BuiltinBits::GLOBAL_INVOCATION_ID)\nBUILTINS(BuiltinBits::LOCAL_INVOCATION_ID)\nBUILTINS(BuiltinBits::LOCAL_INVOCATION_INDEX)\nBUILTINS(BuiltinBits::WORK_GROUP_ID)\nBUILTINS(BuiltinBits::NUM_WORK_GROUP)\nGPU_SHADER_CREATE_END()\n\n",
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
        suite: "shader_tool", name: "ConditionalLinting",
        named_strings: &[
            ("input", "\nvoid foo([[condition(false)]] float a) {}\n"),
            ("input", "\nstruct foo { [[condition(false)]] float a; };\n"),
            ("input", "\nstruct foo { [[condition(false)]] [[shared]] float a; };\n"),
            ("input", "\nstruct foo { [[condition(false)]] [[push_constant]] float a; };\n"),
        ],
        literals: &[
            "\nvoid foo([[condition(false)]] float a) {}\n",
            "Condition attribute is only allowed on resources declaration",
            "\nstruct foo { [[condition(false)]] float a; };\n",
            "Condition attribute is only allowed on resources declaration",
            "\nstruct foo { [[condition(false)]] [[shared]] float a; };\n",
            "Condition attribute is not compatible with resource type 'SHARED'",
            "\nstruct foo { [[condition(false)]] [[push_constant]] float a; };\n",
            "",
        ],
        assertions: &[
            "EXPECT_EQ(error, \"Condition attribute is only allowed on resources declaration\");",
            "EXPECT_EQ(error, \"Condition attribute is only allowed on resources declaration\");",
            "EXPECT_EQ(error, \"Condition attribute is not compatible with resource type 'SHARED'\");",
            "EXPECT_EQ(error, \"\");",
        ],
        calls: &[
            "process_test_string(input, shader::Language::BSL);",
            "process_test_string(input, shader::Language::BSL);",
            "process_test_string(input, shader::Language::BSL);",
            "process_test_string(input, shader::Language::BSL);",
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
    fn srt_compilation_constant() {
        let case = case_named("SrtCompilationConstant").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 4);
        assert_eq!(case.named_strings.len(), 2);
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
    fn conditional_linting() {
        let case = case_named("ConditionalLinting").expect("preserved case");
        assert_eq!(case.suite, "shader_tool");
        assert_eq!(case.assertions.len(), 4);
        assert_eq!(case.named_strings.len(), 4);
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
}
