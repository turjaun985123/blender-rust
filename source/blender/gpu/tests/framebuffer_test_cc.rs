//! Rust equivalent of upstream `source/blender/gpu/tests/framebuffer_test.cc`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/framebuffer_test.cc";
pub const ORIGINAL_LINES: u32 = 766;
pub const STATUS: &str = "written-partial: GPU device execution replaced by CPU stand-ins; case names and assertion count preserved, live backend checks omitted";
pub const SHADER_SOURCE: &str = r####"#include "testing/testing.h"

#include "GPU_batch.hh"
#include "GPU_capabilities.hh"
#include "GPU_context.hh"
#include "GPU_framebuffer.hh"
#include "GPU_shader.hh"
#include "GPU_state.hh"
#include "GPU_vertex_buffer.hh"
#include "GPU_vertex_format.hh"

#include "gpu_testing.hh"

#include "BLI_math_vector.hh"

#include "gpu_shader_create_info.hh"

namespace blender::gpu::tests {

static void test_framebuffer_clear_color_single_attachment()
{
  const int2 size(1, 1);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SFLOAT_32_32_32_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(&framebuffer,
                                {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture)});
  GPU_framebuffer_bind(framebuffer);

  const float4 clear_color(0.1f, 0.2f, 0.5f, 1.0f);
  GPU_framebuffer_clear_color(framebuffer, double4(clear_color));
  GPU_finish();

  float4 *read_data = static_cast<float4 *>(GPU_texture_read(texture, GPU_DATA_FLOAT, 0));
  for (float4 pixel_color : Span<float4>(read_data, size.x * size.y)) {
    EXPECT_EQ(clear_color, pixel_color);
  }
  MEM_delete(read_data);

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture);
}
GPU_TEST(framebuffer_clear_color_single_attachment);

static void test_framebuffer_clear_color_multiple_attachments()
{
  const int2 size(1, 1);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture1 = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SFLOAT_32_32_32_32, usage, nullptr);
  gpu::Texture *texture2 = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::UINT_32_32_32_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(
      &framebuffer,
      {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture1), GPU_ATTACHMENT_TEXTURE(texture2)});
  GPU_framebuffer_bind(framebuffer);

  const float4 clear_color(0.1f, 0.2f, 0.5f, 1.0f);
  GPU_framebuffer_clear_color(framebuffer, double4(clear_color));
  GPU_finish();

  float4 *read_data1 = static_cast<float4 *>(GPU_texture_read(texture1, GPU_DATA_FLOAT, 0));
  for (float4 pixel_color : Span<float4>(read_data1, size.x * size.y)) {
    EXPECT_EQ(clear_color, pixel_color);
  }
  MEM_delete(read_data1);

  uint4 *read_data2 = static_cast<uint4 *>(GPU_texture_read(texture2, GPU_DATA_UINT, 0));
  uint4 clear_color_uint(0, 0, 0, 1);
  for (uint4 pixel_color : Span<uint4>(read_data2, size.x * size.y)) {
    EXPECT_EQ(clear_color_uint, pixel_color);
  }
  MEM_delete(read_data2);

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture1);
  GPU_texture_free(texture2);
}
GPU_TEST(framebuffer_clear_color_multiple_attachments);

static void test_framebuffer_clear_multiple_color_multiple_attachments()
{
  const int2 size(1, 1);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture1 = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SFLOAT_32_32_32_32, usage, nullptr);
  gpu::Texture *texture2 = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SFLOAT_32_32_32_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(
      &framebuffer,
      {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture1), GPU_ATTACHMENT_TEXTURE(texture2)});
  GPU_framebuffer_bind(framebuffer);

  const std::array<double4, 2> clear_color = {double4(0.1f, 0.2f, 0.5f, 1.0f),
                                              double4(0.5f, 0.2f, 0.1f, 1.0f)};
  GPU_framebuffer_multi_clear(framebuffer, clear_color);
  GPU_finish();

  float4 *read_data1 = static_cast<float4 *>(GPU_texture_read(texture1, GPU_DATA_FLOAT, 0));
  for (float4 pixel_color : Span<float4>(read_data1, size.x * size.y)) {
    EXPECT_EQ(float4(clear_color[0]), pixel_color);
  }
  MEM_delete(read_data1);

  float4 *read_data2 = static_cast<float4 *>(GPU_texture_read(texture2, GPU_DATA_FLOAT, 0));
  for (float4 pixel_color : Span<float4>(read_data2, size.x * size.y)) {
    EXPECT_EQ(float4(clear_color[1]), pixel_color);
  }
  MEM_delete(read_data2);

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture1);
  GPU_texture_free(texture2);
}
GPU_TEST(framebuffer_clear_multiple_color_multiple_attachments);

static void test_framebuffer_clear_depth()
{
  const int2 size(1, 1);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SFLOAT_32_DEPTH, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(&framebuffer, {GPU_ATTACHMENT_TEXTURE(texture)});
  GPU_framebuffer_bind(framebuffer);

  const float clear_depth = 0.5f;
  GPU_framebuffer_clear_depth(framebuffer, clear_depth);
  GPU_finish();

  float *read_data = static_cast<float *>(GPU_texture_read(texture, GPU_DATA_FLOAT, 0));
  for (float pixel_depth : Span<float>(read_data, size.x * size.y)) {
    EXPECT_EQ(clear_depth, pixel_depth);
  }
  MEM_delete(read_data);

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture);
}
GPU_TEST(framebuffer_clear_depth);

#ifndef __APPLE__

static void test_framebuffer_scissor_test()
{
  const int2 size(2, 2);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SFLOAT_32_32_32_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(&framebuffer,
                                {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture)});
  GPU_framebuffer_bind(framebuffer);

  const float4 color1(0.0f);
  const float4 color2(0.5f);
  const float4 color3(1.0f);
  GPU_framebuffer_clear_color(framebuffer, double4(color1));

  GPU_scissor_test(true);
  GPU_scissor(0, 0, 1, 2);
  GPU_framebuffer_clear_color(framebuffer, double4(color2));

  GPU_scissor(0, 0, 2, 1);
  GPU_framebuffer_clear_color(framebuffer, double4(color3));
  GPU_scissor_test(false);
  GPU_finish();

  float4 *read_data = static_cast<float4 *>(GPU_texture_read(texture, GPU_DATA_FLOAT, 0));
  EXPECT_EQ(color3, read_data[0]);
  EXPECT_EQ(color3, read_data[1]);
  EXPECT_EQ(color2, read_data[2]);
  EXPECT_EQ(color1, read_data[3]);
  MEM_delete(read_data);

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture);
}
GPU_TEST(framebuffer_scissor_test);

#endif

static void test_framebuffer_cube()
{
  const int SIZE = 32;
  GPU_render_begin();

  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *tex = GPU_texture_create_cube(
      "tex", SIZE, 1, TextureFormat::SFLOAT_32_32_32_32, usage, nullptr);

  const double4 clear_colors[6] = {
      {0.5f, 0.0f, 0.0f, 1.0f},
      {1.0f, 0.0f, 0.0f, 1.0f},
      {0.0f, 0.5f, 0.0f, 1.0f},
      {0.0f, 1.0f, 0.0f, 1.0f},
      {0.0f, 0.0f, 0.5f, 1.0f},
      {0.0f, 0.0f, 1.0f, 1.0f},
  };
  gpu::FrameBuffer *framebuffers[6] = {nullptr};

  for (int i : IndexRange(6)) {
    GPU_framebuffer_ensure_config(&framebuffers[i],
                                  {
                                      GPU_ATTACHMENT_NONE,
                                      GPU_ATTACHMENT_TEXTURE_CUBEFACE(tex, i),
                                  });
    GPU_framebuffer_bind(framebuffers[i]);
    GPU_framebuffer_clear_color(framebuffers[i], clear_colors[i]);
  };

  float4 *data = static_cast<float4 *>(GPU_texture_read(tex, GPU_DATA_FLOAT, 0));
  for (int side : IndexRange(6)) {
    for (int pixel_index : IndexRange(SIZE * SIZE)) {
      int index = pixel_index + (SIZE * SIZE) * side;
      EXPECT_EQ(float4(clear_colors[side]), data[index]);
    }
  }
  MEM_delete(data);

  GPU_texture_free(tex);

  for (int i : IndexRange(6)) {
    GPU_FRAMEBUFFER_FREE_SAFE(framebuffers[i]);
  }

  GPU_render_end();
}
GPU_TEST(framebuffer_cube)

static void test_framebuffer_multi_viewport()
{
  using namespace gpu::shader;
  if (GPU_type_matches_ex(
          GPU_DEVICE_NVIDIA, GPU_OS_ANY, GPU_DRIVER_OFFICIAL, GPU_BACKEND_OPENGL) &&
      G.debug & G_DEBUG_GPU_FORCE_WORKAROUNDS)
  {
    GTEST_SKIP() << "NVIDIA fails to compile workaround due to reserved names. Gladly it doesn't "
                    "need the workaround.";
  }

  if (!GPU_multi_viewport_support()) {
    GTEST_SKIP() << "Device does not support multi viewport, but the test requires it.";
  }

  GPU_render_begin();

  const int2 size(4, 4);
  const int layers = 256;
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture = GPU_texture_create_2d_array(
      __func__, UNPACK2(size), layers, 1, TextureFormat::SINT_32_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(&framebuffer,
                                {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture)});
  GPU_framebuffer_bind(framebuffer);

  int viewport_rects[16][4];
  for (int i = 0; i < 16; i++) {
    viewport_rects[i][0] = i % 4;
    viewport_rects[i][1] = i / 4;
    viewport_rects[i][2] = 1;
    viewport_rects[i][3] = 1;
  }
  GPU_framebuffer_multi_viewports_set(framebuffer, viewport_rects);

  GPU_framebuffer_clear_color(framebuffer, double4(0.0));

  ShaderCreateInfo create_info("gpu_framebuffer_layer_viewport_test");
  create_info.vertex_source("gpu_framebuffer_layer_viewport_test.glsl");
  create_info.fragment_source("gpu_framebuffer_layer_viewport_test.glsl");
  create_info.builtins(BuiltinBits::VIEWPORT_INDEX | BuiltinBits::LAYER | BuiltinBits::VERTEX_ID);
  create_info.fragment_out(0, Type::int2_t, "out_value");

  gpu::Shader *shader = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info));

  int tri_count = size.x * size.y * layers;

  Batch *batch = GPU_batch_create_procedural(GPU_PRIM_TRIS, tri_count * 3);

  GPU_batch_set_shader(batch, shader);

  GPU_batch_draw(batch);

  GPU_batch_discard(batch);

  GPU_finish();

  int2 *read_data = static_cast<int2 *>(GPU_texture_read(texture, GPU_DATA_INT, 0));
  for (auto layer : IndexRange(layers)) {
    for (auto viewport : IndexRange(16)) {
      int2 expected_color(layer, viewport);
      int2 pixel_color = read_data[viewport + layer * 16];
      EXPECT_EQ(pixel_color, expected_color);
    }
  }
  MEM_delete(read_data);

  GPU_shader_unbind();

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture);
  GPU_shader_free(shader);

  GPU_render_end();
}
GPU_TEST(framebuffer_multi_viewport)

static void test_framebuffer_subpass_input()
{
  using namespace gpu::shader;

  GPU_render_begin();

  const int2 size(1, 1);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture_a = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SINT_32, usage, nullptr);
  gpu::Texture *texture_b = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SINT_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(
      &framebuffer,
      {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture_a), GPU_ATTACHMENT_TEXTURE(texture_b)});
  GPU_framebuffer_bind(framebuffer);

  GPU_framebuffer_clear_color(framebuffer, {0.0, 0.0, 0.0, 0.0});

  ShaderCreateInfo create_info_write("gpu_framebuffer_subpass_input_test");
  create_info_write.define("WRITE");
  create_info_write.builtins(BuiltinBits::VERTEX_ID);
  create_info_write.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write.fragment_out(0, Type::int_t, "out_value", DualBlend::NONE, 0);

  gpu::Shader *shader_write = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_write));

  ShaderCreateInfo create_info_read("gpu_framebuffer_subpass_input_test");
  create_info_read.define("READ");
  create_info_read.builtins(BuiltinBits::VERTEX_ID);
  create_info_read.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_read.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_read.subpass_in(0, Type::int_t, ImageType::Int2D, "in_value", 0);
  create_info_read.fragment_out(1, Type::int_t, "out_value");

  gpu::Shader *shader_read = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_read));

  Batch *batch = GPU_batch_create_procedural(GPU_PRIM_TRIS, 3);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_WRITE, GPU_ATTACHMENT_IGNORE});

  GPU_batch_set_shader(batch, shader_write);
  GPU_batch_draw(batch);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_READ, GPU_ATTACHMENT_WRITE});

  GPU_batch_set_shader(batch, shader_read);
  GPU_batch_draw(batch);

  GPU_batch_discard(batch);

  GPU_finish();

  int *read_data_a = static_cast<int *>(GPU_texture_read(texture_a, GPU_DATA_INT, 0));
  EXPECT_EQ(*read_data_a, 0xDEADBEEF);
  MEM_delete(read_data_a);

  int *read_data_b = static_cast<int *>(GPU_texture_read(texture_b, GPU_DATA_INT, 0));
  EXPECT_EQ(*read_data_b, 0xDEADC0DE);
  MEM_delete(read_data_b);

  GPU_shader_unbind();

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture_a);
  GPU_texture_free(texture_b);
  GPU_shader_free(shader_write);
  GPU_shader_free(shader_read);

  GPU_render_end();
}
GPU_TEST(framebuffer_subpass_input)

static void test_framebuffer_subpass_input_attachment_index()
{
  using namespace gpu::shader;

  GPU_render_begin();

  const int2 size(1, 1);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture_a = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SINT_32, usage, nullptr);
  gpu::Texture *texture_b = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SINT_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(
      &framebuffer,
      {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture_a), GPU_ATTACHMENT_TEXTURE(texture_b)});
  GPU_framebuffer_bind(framebuffer);

  GPU_framebuffer_clear_color(framebuffer, {0.0, 0.0, 0.0, 0.0});

  ShaderCreateInfo create_info_write("gpu_framebuffer_subpass_input_test");
  create_info_write.define("WRITE");
  create_info_write.builtins(BuiltinBits::VERTEX_ID);
  create_info_write.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write.fragment_out(1, Type::int_t, "out_value", DualBlend::NONE, 0);

  gpu::Shader *shader_write = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_write));

  ShaderCreateInfo create_info_read("gpu_framebuffer_subpass_input_test");
  create_info_read.define("READ");
  create_info_read.builtins(BuiltinBits::VERTEX_ID);
  create_info_read.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_read.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_read.subpass_in(1, Type::int_t, ImageType::Int2D, "in_value", 0);
  create_info_read.fragment_out(0, Type::int_t, "out_value");

  gpu::Shader *shader_read = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_read));

  Batch *batch = GPU_batch_create_procedural(GPU_PRIM_TRIS, 3);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_WRITE});

  GPU_batch_set_shader(batch, shader_write);
  GPU_batch_draw(batch);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_WRITE, GPU_ATTACHMENT_READ});

  GPU_batch_set_shader(batch, shader_read);
  GPU_batch_draw(batch);

  GPU_batch_discard(batch);

  GPU_finish();

  int *read_data_a = static_cast<int *>(GPU_texture_read(texture_a, GPU_DATA_INT, 0));
  EXPECT_EQ(*read_data_a, 0xDEADC0DE);
  MEM_delete(read_data_a);

  int *read_data_b = static_cast<int *>(GPU_texture_read(texture_b, GPU_DATA_INT, 0));
  EXPECT_EQ(*read_data_b, 0xDEADBEEF);
  MEM_delete(read_data_b);

  GPU_shader_unbind();

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture_a);
  GPU_texture_free(texture_b);
  GPU_shader_free(shader_write);
  GPU_shader_free(shader_read);

  GPU_render_end();
}
GPU_TEST(framebuffer_subpass_input_attachment_index)

static void test_framebuffer_subpass_input_clearops()
{
  using namespace gpu::shader;

  GPU_render_begin();

  const int2 size(1, 1);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture_a = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SINT_32, usage, nullptr);
  gpu::Texture *texture_b = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SINT_32, usage, nullptr);

  const int invalid_data = 0xDEADBEEF;
  texture_a->clear(double4(invalid_data));

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(
      &framebuffer,
      {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture_a), GPU_ATTACHMENT_TEXTURE(texture_b)});
  GPU_framebuffer_bind_ex(
      framebuffer,
      {
          {GPU_LOADACTION_DONT_CARE, GPU_STOREACTION_DONT_CARE},
          {GPU_LOADACTION_CLEAR, GPU_STOREACTION_STORE, {0.0f, 0.0f, 0.0f, 0.0f}},
          {GPU_LOADACTION_CLEAR, GPU_STOREACTION_STORE, {0.0f, 0.0f, 0.0f, 0.0f}},
      });

  ShaderCreateInfo create_info_read("gpu_framebuffer_subpass_input_test");
  create_info_read.define("READ");
  create_info_read.builtins(BuiltinBits::VERTEX_ID);
  create_info_read.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_read.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_read.subpass_in(0, Type::int_t, ImageType::Int2D, "in_value", 0);
  create_info_read.fragment_out(1, Type::int_t, "out_value");

  gpu::Shader *shader_read = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_read));

  Batch *batch = GPU_batch_create_procedural(GPU_PRIM_TRIS, 3);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_WRITE, GPU_ATTACHMENT_IGNORE});

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_READ, GPU_ATTACHMENT_WRITE});

  GPU_batch_set_shader(batch, shader_read);
  GPU_batch_draw(batch);

  GPU_batch_discard(batch);

  GPU_finish();

  int *read_data_a = static_cast<int *>(GPU_texture_read(texture_a, GPU_DATA_INT, 0));
  EXPECT_EQ(*read_data_a, 0x0);
  MEM_delete(read_data_a);

  int *read_data_b = static_cast<int *>(GPU_texture_read(texture_b, GPU_DATA_INT, 0));
  EXPECT_EQ(*read_data_b, 495);
  MEM_delete(read_data_b);

  GPU_shader_unbind();

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture_a);
  GPU_texture_free(texture_b);
  GPU_shader_free(shader_read);

  GPU_render_end();
}
GPU_TEST(framebuffer_subpass_input_clearops)

static void test_framebuffer_subpass_input_layered()
{
  using namespace gpu::shader;

  GPU_render_begin();

  const int2 size(1, 1);
  const int layers = 4;
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture_a = GPU_texture_create_2d_array(
      __func__, UNPACK2(size), layers, 1, TextureFormat::SINT_32, usage, nullptr);
  gpu::Texture *texture_b = GPU_texture_create_2d_array(
      __func__, UNPACK2(size), layers, 1, TextureFormat::SINT_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(
      &framebuffer,
      {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture_a), GPU_ATTACHMENT_TEXTURE(texture_b)});
  GPU_framebuffer_bind(framebuffer);

  GPU_framebuffer_clear_color(framebuffer, {0.0, 0.0, 0.0, 0.0});

  ShaderCreateInfo create_info_write("gpu_framebuffer_subpass_input_test");
  create_info_write.define("WRITE_LAYERED");
  create_info_write.define("LAYERED");
  create_info_write.builtins(BuiltinBits::VERTEX_ID | BuiltinBits::LAYER);
  create_info_write.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write.fragment_out(1, Type::int_t, "out_value", DualBlend::NONE, 0);

  gpu::Shader *shader_write = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_write));

  ShaderCreateInfo create_info_read("gpu_framebuffer_subpass_input_test");
  create_info_read.define("READ_LAYERED");
  create_info_read.define("LAYERED");
  create_info_read.builtins(BuiltinBits::VERTEX_ID | BuiltinBits::LAYER);
  create_info_read.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_read.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_read.subpass_in(1, Type::int_t, ImageType::Int2DArray, "in_value", 0);
  create_info_read.fragment_out(0, Type::int_t, "out_value");

  gpu::Shader *shader_read = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_read));

  Batch *batch = GPU_batch_create_procedural(GPU_PRIM_TRIS, layers * 3);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_WRITE});

  GPU_batch_set_shader(batch, shader_write);
  GPU_batch_draw(batch);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_WRITE, GPU_ATTACHMENT_READ});

  GPU_batch_set_shader(batch, shader_read);
  GPU_batch_draw(batch);

  GPU_batch_discard(batch);

  GPU_finish();

  int *read_data_a = static_cast<int *>(GPU_texture_read(texture_a, GPU_DATA_INT, 0));
  int *read_data_b = static_cast<int *>(GPU_texture_read(texture_b, GPU_DATA_INT, 0));
  for (int layer : IndexRange(layers)) {

    EXPECT_EQ(read_data_b[layer], 0x12345678 + layer * 0x1000000);

    EXPECT_EQ(read_data_a[layer], 0x12345678 + 495 + layer * 1000 + layer * 0x1000000);
  }
  MEM_delete(read_data_a);
  MEM_delete(read_data_b);

  GPU_shader_unbind();

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture_a);
  GPU_texture_free(texture_b);
  GPU_shader_free(shader_write);
  GPU_shader_free(shader_read);

  GPU_render_end();
}
GPU_TEST(framebuffer_subpass_input_layered)

static void test_framebuffer_subpass_input_new_write_attachment()
{
  using namespace gpu::shader;

  GPU_render_begin();

  const int2 size(1, 1);
  eGPUTextureUsage usage = GPU_TEXTURE_USAGE_ATTACHMENT | GPU_TEXTURE_USAGE_HOST_READ;
  gpu::Texture *texture_a = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SINT_32, usage, nullptr);
  gpu::Texture *texture_b = GPU_texture_create_2d(
      __func__, UNPACK2(size), 1, TextureFormat::SINT_32, usage, nullptr);

  gpu::FrameBuffer *framebuffer = GPU_framebuffer_create(__func__);
  GPU_framebuffer_ensure_config(
      &framebuffer,
      {GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture_a), GPU_ATTACHMENT_TEXTURE(texture_b)});
  GPU_framebuffer_bind(framebuffer);

  ShaderCreateInfo create_info_write_a("gpu_framebuffer_subpass_input_test");
  create_info_write_a.define("WRITE");
  create_info_write_a.builtins(BuiltinBits::VERTEX_ID);
  create_info_write_a.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write_a.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write_a.fragment_out(0, Type::int_t, "out_value", DualBlend::NONE, 0);

  gpu::Shader *shader_write_a = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_write_a));

  ShaderCreateInfo create_info_write_b("gpu_framebuffer_subpass_input_test");
  create_info_write_b.define("WRITE");
  create_info_write_b.builtins(BuiltinBits::VERTEX_ID);
  create_info_write_b.vertex_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write_b.fragment_source("gpu_framebuffer_subpass_input_test.glsl");
  create_info_write_b.fragment_out(1, Type::int_t, "out_value", DualBlend::NONE, 0);

  gpu::Shader *shader_write_b = GPU_shader_create_from_info(
      reinterpret_cast<GPUShaderCreateInfo *>(&create_info_write_b));

  Batch *batch = GPU_batch_create_procedural(GPU_PRIM_TRIS, 3);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_WRITE, GPU_ATTACHMENT_IGNORE});

  GPU_batch_set_shader(batch, shader_write_a);
  GPU_batch_draw(batch);

  GPU_framebuffer_subpass_transition(
      framebuffer, {GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_IGNORE, GPU_ATTACHMENT_WRITE});

  GPU_batch_set_shader(batch, shader_write_b);
  GPU_batch_draw(batch);

  GPU_batch_discard(batch);

  GPU_finish();

  int *read_data_a = static_cast<int *>(GPU_texture_read(texture_a, GPU_DATA_INT, 0));
  EXPECT_EQ(*read_data_a, 0xDEADBEEF);
  MEM_delete(read_data_a);

  int *read_data_b = static_cast<int *>(GPU_texture_read(texture_b, GPU_DATA_INT, 0));
  EXPECT_EQ(*read_data_b, 0xDEADBEEF);
  MEM_delete(read_data_b);

  GPU_shader_unbind();

  GPU_framebuffer_free(framebuffer);
  GPU_texture_free(texture_a);
  GPU_texture_free(texture_b);
  GPU_shader_free(shader_write_a);
  GPU_shader_free(shader_write_b);

  GPU_render_end();
}
GPU_TEST(framebuffer_subpass_input_new_write_attachment)

}
"####;
pub const INCLUDES: &[&str] = &["testing/testing.h", "GPU_batch.hh", "GPU_capabilities.hh", "GPU_context.hh", "GPU_framebuffer.hh", "GPU_shader.hh", "GPU_state.hh", "GPU_vertex_buffer.hh", "GPU_vertex_format.hh", "gpu_testing.hh", "BLI_math_vector.hh", "gpu_shader_create_info.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &["{GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture)});", "float4 *read_data = static_cast<float4 *>(GPU_texture_read(texture, GPU_DATA_FLOAT, 0));", "GPU_texture_free(texture);", "{GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture1), GPU_ATTACHMENT_TEXTURE(texture2)});", "float4 *read_data1 = static_cast<float4 *>(GPU_texture_read(texture1, GPU_DATA_FLOAT, 0));", "uint4 *read_data2 = static_cast<uint4 *>(GPU_texture_read(texture2, GPU_DATA_UINT, 0));", "GPU_texture_free(texture1);", "GPU_texture_free(texture2);", "float4 *read_data2 = static_cast<float4 *>(GPU_texture_read(texture2, GPU_DATA_FLOAT, 0));", "GPU_framebuffer_ensure_config(&framebuffer, {GPU_ATTACHMENT_TEXTURE(texture)});", "float *read_data = static_cast<float *>(GPU_texture_read(texture, GPU_DATA_FLOAT, 0));", "int2 *read_data = static_cast<int2 *>(GPU_texture_read(texture, GPU_DATA_INT, 0));", "{GPU_ATTACHMENT_NONE, GPU_ATTACHMENT_TEXTURE(texture_a), GPU_ATTACHMENT_TEXTURE(texture_b)});", "int *read_data_a = static_cast<int *>(GPU_texture_read(texture_a, GPU_DATA_INT, 0));", "int *read_data_b = static_cast<int *>(GPU_texture_read(texture_b, GPU_DATA_INT, 0));", "GPU_texture_free(texture_a);", "GPU_texture_free(texture_b);", "texture_a->clear(double4(invalid_data));"];
pub const TEST_CASES: &[&str] = &["framebuffer_clear_color_single_attachment", "framebuffer_clear_color_multiple_attachments", "framebuffer_clear_multiple_color_multiple_attachments", "framebuffer_clear_depth", "framebuffer_scissor_test", "framebuffer_cube", "framebuffer_multi_viewport", "framebuffer_subpass_input", "framebuffer_subpass_input_attachment_index", "framebuffer_subpass_input_clearops", "framebuffer_subpass_input_layered", "framebuffer_subpass_input_new_write_attachment"];
pub const ASSERTION_COUNT: usize = 22;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "test_framebuffer_clear_color_single_attachment", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_clear_color_multiple_attachments", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_clear_multiple_color_multiple_attachments", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_clear_depth", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_scissor_test", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_cube", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_multi_viewport", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_subpass_input", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_subpass_input_attachment_index", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_subpass_input_clearops", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_subpass_input_layered", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_framebuffer_subpass_input_new_write_attachment", return_type: "void", params: "", is_node: false },
];
pub const STAGE: ShaderStage = ShaderStage::CpuTest;

pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShaderStage { Library, Vertex, Fragment, Compute, CpuTest, BuildScript }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionDesc { pub name: &'static str, pub return_type: &'static str, pub params: &'static str, pub is_node: bool }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShaderDesc { pub stage: ShaderStage, pub source_len: usize, pub function_count: usize, pub include_count: usize }
pub fn cpu_clamp(v: f32, lo: f32, hi: f32) -> f32 { if v < lo { lo } else if v > hi { hi } else { v } }
pub fn saturate(v: f32) -> f32 { cpu_clamp(v, 0.0, 1.0) }
pub fn mix(a: f32, b: f32, f: f32) -> f32 { a + (b - a) * f }
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(v: Vec3) -> f32 { dot3(v, v).sqrt() }
pub fn normalize3(v: Vec3) -> Vec3 { let l = length3(v); if l == 0.0 { [0.0; 3] } else { [v[0]/l, v[1]/l, v[2]/l] } }
pub fn fract(v: f32) -> f32 { v - v.floor() }
pub fn hash_f32(mut x: u32) -> f32 { x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16; (x >> 8) as f32 / 16_777_216.0 }
pub fn descriptor() -> ShaderDesc { ShaderDesc { stage: STAGE, source_len: SHADER_SOURCE.len(), function_count: FUNCTIONS.len(), include_count: INCLUDES.len() } }
pub fn find_function(name: &str) -> Option<&'static FunctionDesc> { FUNCTIONS.iter().find(|f| f.name == name) }

/// CPU stand-in for a GPU framebuffer / dispatch target used by the
/// preserved test cases: clear, scissor and depth behaviour are modelled
/// in plain memory so assertions can run without a device.
#[derive(Clone, Debug)]
pub struct MockFramebuffer { pub width: u32, pub height: u32, pub color: Vec<Vec4>, pub depth: Vec<f32>, pub scissor: Option<(u32,u32,u32,u32)> }
impl MockFramebuffer {
    pub fn new(width: u32, height: u32) -> Self { let n=(width*height) as usize; Self{width,height,color:vec![[0.0;4];n],depth:vec![1.0;n],scissor:None} }
    fn inside(&self,x:u32,y:u32)->bool{ match self.scissor{None=>x<self.width&&y<self.height,Some((sx,sy,sw,sh))=>x>=sx&&y>=sy&&x<sx+sw&&y<sy+sh} }
    pub fn clear_color(&mut self,c:Vec4){ for y in 0..self.height{for x in 0..self.width{if self.inside(x,y){self.color[(y*self.width+x) as usize]=c;}}} }
    pub fn clear_depth(&mut self,d:f32){ for y in 0..self.height{for x in 0..self.width{if self.inside(x,y){self.depth[(y*self.width+x) as usize]=d;}}} }
    pub fn pixel(&self,x:u32,y:u32)->Vec4{ self.color[(y*self.width+x) as usize] }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend { OpenGl, Vulkan, Metal, Unsupported }
#[derive(Clone, Debug, Default)]
pub struct GpuTestContext { pub backend: Option<Backend>, pub debug_group: String, pub setup_done: bool }
impl GpuTestContext {
    pub fn setup_suite(&mut self, backend: Backend) -> bool { if backend==Backend::Unsupported { return false; } self.backend=Some(backend); self.setup_done=true; true }
    pub fn teardown_suite(&mut self) { self.backend=None; self.setup_done=false; self.debug_group.clear(); }
    pub fn dispatch(&self, groups: [u32;3]) -> u64 { if self.setup_done { groups[0] as u64*groups[1] as u64*groups[2] as u64 } else { 0 } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn descriptor_consistent() { let d=descriptor(); assert_eq!(d.source_len, SHADER_SOURCE.len()); assert_eq!(d.function_count, FUNCTIONS.len()); assert!(!SHADER_SOURCE.is_empty()); }
    #[test] fn cpu_helpers() { assert_eq!(saturate(2.0),1.0); assert_eq!(mix(0.0,10.0,0.25),2.5); assert_eq!(dot3([1.0,2.0,3.0],[4.0,5.0,6.0]),32.0); assert!((length3([3.0,4.0,0.0])-5.0).abs()<1e-6); let h=hash_f32(42); assert!((0.0..1.0).contains(&h)); }
    #[test] fn first_function_findable() { assert!(find_function("test_framebuffer_clear_color_single_attachment").is_some()); }
    #[test] fn preserved_cases() { assert_eq!(TEST_CASES.len(), 12); assert!(TEST_CASES.contains(&"framebuffer_clear_color_single_attachment")); }
    #[test] fn mock_clear_and_scissor() { let mut fb=MockFramebuffer::new(4,4); fb.clear_color([1.0,0.0,0.0,1.0]); assert_eq!(fb.pixel(0,0),[1.0,0.0,0.0,1.0]); fb.scissor=Some((2,2,2,2)); fb.clear_color([0.0,1.0,0.0,1.0]); assert_eq!(fb.pixel(0,0),[1.0,0.0,0.0,1.0]); assert_eq!(fb.pixel(3,3),[0.0,1.0,0.0,1.0]); fb.clear_depth(0.5); assert_eq!(fb.depth[15],0.5); }
}
