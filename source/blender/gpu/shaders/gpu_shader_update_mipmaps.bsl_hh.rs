//! Rust mirror of the Blender GPU shader source `source/blender/gpu/shaders/gpu_shader_update_mipmaps.bsl.hh`.
//!
//! The comment-stripped shader source is embedded verbatim as data,
//! alongside parsed stage/include/binding/function descriptors and a
//! CPU math mirror where the shader logic is tractable off-GPU.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/shaders/gpu_shader_update_mipmaps.bsl.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 777;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: texture sampling/GPU execution not mirrored on CPU";

/// Comment-stripped upstream shader source, embedded as data.
pub const SHADER_SOURCE: &str = r###"
#pragma once

#include "GPU_shader_shared.hh"

namespace builtin::mipmaps {

template<typename DstType, typename SrcType>
void convert(DstType & , const SrcType )
{
}

template<> void convert<float4, float>(float4 &dst_value, const float src_value)
{
  dst_value.x = src_value;
  dst_value.y = 0.0f;
  dst_value.z = 0.0f;
  dst_value.w = 0.0f;
}
template<> void convert<float, float4>(float &dst_value, const float4 src_value)
{
  dst_value = src_value.x;
}
template<> void convert<float4, float4>(float4 &dst_value, const float4 src_value)
{
  dst_value = src_value;
}

float srgb_to_linearrgb(float c)
{
  if (c < 0.04045f) {
    return (c < 0.0f) ? 0.0f : c * (1.0f / 12.92f);
  }

  return pow((c + 0.055f) * (1.0f / 1.055f), 2.4f);
}

float linearrgb_to_srgb(float c)
{
  if (c < 0.0031308f) {
    return (c < 0.0f) ? 0.0f : c * 12.92f;
  }

  return 1.055f * pow(c, 1.0f / 2.4f) - 0.055f;
}

#define LOCAL_SIZE_X 128
static constexpr int TILE_SIZE = MIPMAP_UPDATE_TILE_SIZE;
static constexpr int MAX_SHARED_SAMPLES = (TILE_SIZE + TILE_SIZE + 1);
static constexpr int INPUT_LEVEL = 0;

template<typename T> struct Shared {

  [[shared]] T intermediate_level[MAX_SHARED_SAMPLES][MAX_SHARED_SAMPLES];

  void store_sample(int2 dst_coord, T color)
  {
    intermediate_level[dst_coord.y][dst_coord.x] = color;
  }

  T load_sample(int2 src_coord)
  {
    return intermediate_level[src_coord.y][src_coord.x];
  }
};

struct SharedUnorm {

  [[shared]] float intermediate_level[MAX_SHARED_SAMPLES][MAX_SHARED_SAMPLES];

  void store_sample(int2 dst_coord, float color)
  {
    intermediate_level[dst_coord.y][dst_coord.x] = color;
  }

  float load_sample(int2 src_coord)
  {
    return intermediate_level[src_coord.y][src_coord.x];
  }
};

struct SharedSRGB {

  [[shared]] uint intermediate_level[MAX_SHARED_SAMPLES][MAX_SHARED_SAMPLES];

  void store_sample(int2 dst_coord, float4 color)
  {
    float4 srgba;
    srgba.r = linearrgb_to_srgb(color.r);
    srgba.g = linearrgb_to_srgb(color.g);
    srgba.b = linearrgb_to_srgb(color.b);
    srgba.a = color.a;
    uint srgb_packed = packUnorm4x8(srgba);
    intermediate_level[dst_coord.y][dst_coord.x] = srgb_packed;
  }

  float4 load_sample(int2 src_coord)
  {
    uint srgb_packed = intermediate_level[src_coord.y][src_coord.x];
    float4 srgba = unpackUnorm4x8(srgb_packed);
    float4 linear_color;
    linear_color.r = srgb_to_linearrgb(srgba.r);
    linear_color.g = srgb_to_linearrgb(srgba.g);
    linear_color.b = srgb_to_linearrgb(srgba.b);
    linear_color.a = srgba.a;
    return linear_color;
  }
};

int2 kernel_size_from_input_size(int2 input_size)
{
  return int2(input_size.x == 1 ? 1 : (2 | (input_size.x & 1)),
              input_size.y == 1 ? 1 : (2 | (input_size.y & 1)));
}

struct Constants {
  [[compilation_constant]] const bool is_srgb_texture;
  [[compilation_constant]] const bool is_layered;
};

template<enum TextureWriteFormat format, typename SharedStorage, typename InnerType>
struct Resources {
  [[resource_table]] Constants consts;
  [[push_constant]] const int num_levels;
  [[push_constant]] const int group_offset;
  [[push_constant]] const int partial_dst_level;

  [[push_constant]] const int margin_x;
  [[push_constant]] const int margin_y;
  [[push_constant]] const int dst_layer;
  [[storage(0, read)]] const MipmapChunkCoord (&chunk_list)[];
  [[image(0, read, format), condition(!is_layered)]] image2D mip_in;
  [[image(1, write, format), condition(!is_layered)]] image2D mip_out1;
  [[image(2, write, format), condition(!is_layered)]] image2D mip_out2;
  [[image(0, read, format), condition(is_layered)]] image2DArray mip_array_in;
  [[image(1, write, format), condition(is_layered)]] image2DArray mip_array_out1;
  [[image(2, write, format), condition(is_layered)]] image2DArray mip_array_out2;
  [[resource_table]] SharedStorage shared_storage;

  void store_sample(int2 dst_coord, int dst_level, InnerType color)
  {
    float4 color_out;
    convert<float4, InnerType>(color_out, color);
    if (consts.is_srgb_texture) [[static_branch]] {
      color_out.r = linearrgb_to_srgb(color_out.r);
      color_out.g = linearrgb_to_srgb(color_out.g);
      color_out.b = linearrgb_to_srgb(color_out.b);
    }
    if (!consts.is_layered) [[static_branch]] {
      if (dst_level == 1) {
        imageStore(mip_out1, dst_coord, color_out);
      }
      else if (dst_level == 2) {
        imageStore(mip_out2, dst_coord, color_out);
      }
    }
    if (consts.is_layered) [[static_branch]] {
      if (dst_level == 1) {
        imageStore(mip_array_out1, int3(dst_coord, dst_layer), color_out);
      }
      else if (dst_level == 2) {
        imageStore(mip_array_out2, int3(dst_coord, dst_layer), color_out);
      }
    }
  }

  void store_shared_sample(int2 dst_coord, InnerType color)
  {
    shared_storage.store_sample(dst_coord, color);
  }

  InnerType load_sample(int2 src_coord, bool load_from_shared)
  {
    InnerType color;
    if (load_from_shared) {
      color = shared_storage.load_sample(src_coord);
    }
    else {
      float4 loaded_color;
      if (!consts.is_layered) [[static_branch]] {
        loaded_color = imageLoad(mip_in, src_coord);
      }
      if (consts.is_layered) [[static_branch]] {
        loaded_color = imageLoad(mip_array_in, int3(src_coord, dst_layer));
      }
      if (consts.is_srgb_texture) [[static_branch]] {
        loaded_color.r = srgb_to_linearrgb(loaded_color.r);
        loaded_color.g = srgb_to_linearrgb(loaded_color.g);
        loaded_color.b = srgb_to_linearrgb(loaded_color.b);
      }
      convert<InnerType, float4>(color, loaded_color);
    }
    return color;
  }

  int2 level_size(int level)
  {
    int2 mip_in_size;
    if (!consts.is_layered) [[static_branch]] {
      mip_in_size = imageSize(mip_in);
    }
    if (consts.is_layered) [[static_branch]] {
      mip_in_size = imageSize(mip_array_in).xy;
    }
    int2 mip_size = max((mip_in_size >> level), int2(1));
    return mip_size;
  }

  InnerType pyramid_reduce_3(
      float a0, InnerType v0, float a1, InnerType v1, float a2, InnerType v2)
  {
    return a0 * v0 + a1 * v1 + a2 * v2;
  }

  InnerType pyramid_reduce_2(InnerType v0, InnerType v1)
  {
    return 0.5f * (v0 + v1);
  }

  template<bool load_from_shared>
  InnerType reduce_store_sample(int2 src_coord,
                                int ,
                                int2 kernel_size,
                                int2 dst_image_size,
                                int2 dst_coord,
                                int dst_level)
  {
    float num_dst_pixels = dst_image_size.y;
    float rcp = 1.0f / (2 * num_dst_pixels + 1);
    float w0 = rcp * (num_dst_pixels - dst_coord.y);
    float w1 = rcp * num_dst_pixels;
    float w2 = 1.0f - w0 - w1;

    InnerType v0, v1, v2, h0, h1, h2, out_pixel;

    switch (kernel_size.x) {
      case 3:
        switch (kernel_size.y) {
          case 3:
            v2 = load_sample(src_coord + int2(2, 2), load_from_shared);
            [[fallthrough]];
          case 2:
            v1 = load_sample(src_coord + int2(2, 1), load_from_shared);
            [[fallthrough]];
          case 1:
            v0 = load_sample(src_coord + int2(2, 0), load_from_shared);
            break;
        }
        switch (kernel_size.y) {
          case 3:
            h2 = pyramid_reduce_3(w0, v0, w1, v1, w2, v2);
            break;
          case 2:
            h2 = pyramid_reduce_2(v0, v1);
            break;
          case 1:
            h2 = v0;
            break;
        }
        [[fallthrough]];
      case 2:
        switch (kernel_size.y) {
          case 3:
            v2 = load_sample(src_coord + int2(1, 2), load_from_shared);
            [[fallthrough]];
          case 2:
            v1 = load_sample(src_coord + int2(1, 1), load_from_shared);
            [[fallthrough]];
          case 1:
            v0 = load_sample(src_coord + int2(1, 0), load_from_shared);
            break;
        }
        switch (kernel_size.y) {
          case 3:
            h1 = pyramid_reduce_3(w0, v0, w1, v1, w2, v2);
            break;
          case 2:
            h1 = pyramid_reduce_2(v0, v1);
            break;
          case 1:
            h1 = v0;
            break;
        }
        [[fallthrough]];
      case 1:
        switch (kernel_size.y) {
          case 3:
            v2 = load_sample(src_coord + int2(0, 2), load_from_shared);
            [[fallthrough]];
          case 2:
            v1 = load_sample(src_coord + int2(0, 1), load_from_shared);
            [[fallthrough]];
          case 1:
            v0 = load_sample(src_coord + int2(0, 0), load_from_shared);
            break;
        }
        switch (kernel_size.y) {
          case 3:
            h0 = pyramid_reduce_3(w0, v0, w1, v1, w2, v2);
            break;
          case 2:
            h0 = pyramid_reduce_2(v0, v1);
            break;
          case 1:
            h0 = v0;
            break;
        }
    }

    switch (kernel_size.x) {
      case 3:
        num_dst_pixels = dst_image_size.x;
        rcp = 1.0f / (2 * num_dst_pixels + 1);
        w0 = rcp * (num_dst_pixels - dst_coord.x);
        w1 = rcp * num_dst_pixels;
        w2 = 1.0f - w0 - w1;
        out_pixel = pyramid_reduce_3(w0, h0, w1, h1, w2, h2);
        break;
      case 2:
        out_pixel = pyramid_reduce_2(h0, h1);
        break;
      case 1:
        out_pixel = h0;
    }

    store_sample(dst_coord, dst_level, out_pixel);
    return out_pixel;
  }

  void intermediate_level_loop(int2 init_dst_coord,
                               int2 init_shared_coord,
                               int2 step,
                               int iterations,
                               bool use_bounds_check)
  {
    int2 dst_coord = init_dst_coord;
    int2 shared_coord = init_shared_coord;
    int src_level = INPUT_LEVEL;
    int dst_level = src_level + 1;
    int2 src_image_size = level_size(src_level);
    int2 dst_image_size = level_size(dst_level);
    int2 kernel_size = kernel_size_from_input_size(src_image_size);

    for (int i_ = 0; i_ < iterations; ++i_) {
      int2 src_coord = dst_coord * 2;

      if (use_bounds_check) {
        if (uint(dst_coord.x) >= uint(dst_image_size.x)) {
          continue;
        }
        if (uint(dst_coord.y) >= uint(dst_image_size.y)) {
          continue;
        }
      }

      InnerType result = reduce_store_sample<false>(
          src_coord, src_level, kernel_size, dst_image_size, dst_coord, dst_level);

      store_shared_sample(shared_coord, result);
      dst_coord += step;
      shared_coord += step;
    }
  }

  void fill_intermediate_tile(uint local_index, int2 dst_tile_coord, bool use_bounds_check)
  {
    int2 init_thread_offset;
    int2 step;
    int iterations;

    int2 dst_image_size = level_size(INPUT_LEVEL + 1);
    int2 future_kernel_size = kernel_size_from_input_size(dst_image_size);

    if (future_kernel_size.x == 3) {
      if (future_kernel_size.y == 3) {

        init_thread_offset = int2(local_index % 17u, local_index / 17u);
        step = int2(0, 7);
        iterations = local_index >= 7 * 17 ? 0 : local_index < 3 * 17 ? 3 : 2;
      }
      else {

        init_thread_offset = int2(local_index / 16u, local_index % 16u);
        step = int2(8, 0);
        iterations = local_index < 1 * 16 ? 3 : 2;
      }
    }
    else {
      if (future_kernel_size.y == 3) {

        init_thread_offset = int2(local_index % 16u, local_index / 16u);
        step = int2(0, 8);
        iterations = local_index < 1 * 16 ? 3 : 2;
      }
      else {

        init_thread_offset = int2(local_index % 16u, local_index / 16u);
        step = int2(0, 8);
        iterations = 2;
      }
    }

    intermediate_level_loop(dst_tile_coord + init_thread_offset,
                            init_thread_offset,
                            step,
                            iterations,
                            use_bounds_check);
  }

  void fill_last_tile(uint local_index, int2 dst_tile_coord, bool use_bounds_check)
  {

    if (local_index < 8 * 8) {
      int2 thread_offset = int2(local_index % 8u, local_index / 8u);
      int src_level = INPUT_LEVEL + 1;
      int dst_level = INPUT_LEVEL + 2;
      int2 src_image_size = level_size(src_level);
      int2 dst_image_size = level_size(dst_level);

      int2 src_shared_coord = thread_offset * 2;
      int2 kernel_size = kernel_size_from_input_size(src_image_size);
      int2 dst_coord = thread_offset + dst_tile_coord;

      bool within_bounds = true;
      if (use_bounds_check) {
        within_bounds = (uint(dst_coord.x) < uint(dst_image_size.x)) &&
                        (uint(dst_coord.y) < uint(dst_image_size.y));
      }
      if (within_bounds) {
        reduce_store_sample<true>(
            src_shared_coord, 0, kernel_size, dst_image_size, dst_coord, dst_level);
      }
    }
  }
};

template<enum TextureWriteFormat format, typename SharedStorage, typename InnerType>
[[local_size(LOCAL_SIZE_X)]] [[compute]]
void update_mipmaps([[global_invocation_id]] const uint3 global_id,
                    [[work_group_id]] const uint3 group_id,
                    [[local_invocation_id]] const uint3 local_index,
                    [[resource_table]] Resources<format, SharedStorage, InnerType> &srt)
{
  if (srt.num_levels == 1) {
    uint sample_index = global_id.x + uint(srt.group_offset) * uint(LOCAL_SIZE_X);
    int2 kernel_size = kernel_size_from_input_size(srt.level_size(INPUT_LEVEL));
    int2 dst_image_size = srt.level_size(INPUT_LEVEL + 1);
    int2 dst_coord = int2(int(sample_index) % dst_image_size.x,
                          int(sample_index) / dst_image_size.x);
    int2 src_coord = dst_coord * 2;

    if (dst_coord.y < dst_image_size.y) {
      srt.template reduce_store_sample<false>(
          src_coord, INPUT_LEVEL, kernel_size, dst_image_size, dst_coord, INPUT_LEVEL + 1);
    }
  }
  else {

    int level2 = INPUT_LEVEL + 2;
    int2 level2_size = srt.level_size(level2);
    int2 tile_count;
    tile_count.x = int(uint(level2_size.x + 7) / 8u);
    tile_count.y = int(uint(level2_size.y + 7) / 8u);

    int2 tile_index = int2(group_id.xy);

    if (srt.partial_dst_level >= 0) {

      int2 chunk = srt.chunk_list[group_id.z].coord;
      int2 margin = int2(srt.margin_x, srt.margin_y);
      int dst_level = srt.partial_dst_level;

      int2 chunk_min = ((chunk * MIPMAP_UPDATE_CHUNK_SIZE) >> dst_level) - margin;
      int2 chunk_max = (((chunk + 1) * MIPMAP_UPDATE_CHUNK_SIZE - 1) >> dst_level) + 1 + margin;
      chunk_min = max(chunk_min, int2(0));
      chunk_max = min(chunk_max, level2_size);

      tile_index += chunk_min / TILE_SIZE;

      if (tile_index.x * TILE_SIZE >= chunk_max.x || tile_index.y * TILE_SIZE >= chunk_max.y) {
        return;
      }
    }

    bool use_bounds_check = tile_index.x >= tile_count.x - 1 || tile_index.y >= tile_count.y - 1;

    if (use_bounds_check) {

      srt.fill_intermediate_tile(local_index.x, tile_index * 2 * int2(8, 8), true);
      barrier();

      srt.fill_last_tile(local_index.x, tile_index * int2(8, 8), true);
    }
    else {

      srt.fill_intermediate_tile(local_index.x, tile_index * 2 * int2(8, 8), false);
      barrier();
      srt.fill_last_tile(local_index.x, tile_index * int2(8, 8), false);
    }
  }
}

template struct Shared<float>;
template struct Shared<float4>;

template struct Resources<UNORM_8, SharedUnorm, float>;
template struct Resources<UNORM_8_8_8_8, SharedSRGB, float4>;
template struct Resources<SFLOAT_16, Shared<float>, float>;
template struct Resources<SFLOAT_16_16_16_16, Shared<float4>, float4>;
template struct Resources<SFLOAT_32, Shared<float>, float>;
template struct Resources<SFLOAT_32_32_32_32, Shared<float4>, float4>;

template float Resources<UNORM_8, SharedUnorm, float>::reduce_store_sample<true>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float Resources<UNORM_8, SharedUnorm, float>::reduce_store_sample<false>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float4 Resources<UNORM_8_8_8_8, SharedSRGB, float4>::reduce_store_sample<true>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float4 Resources<UNORM_8_8_8_8, SharedSRGB, float4>::reduce_store_sample<false>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float Resources<SFLOAT_16, Shared<float>, float>::reduce_store_sample<true>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float Resources<SFLOAT_16, Shared<float>, float>::reduce_store_sample<false>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float4 Resources<SFLOAT_16_16_16_16, Shared<float4>, float4>::reduce_store_sample<true>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float4 Resources<SFLOAT_16_16_16_16, Shared<float4>, float4>::reduce_store_sample<false>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float Resources<SFLOAT_32, Shared<float>, float>::reduce_store_sample<true>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float Resources<SFLOAT_32, Shared<float>, float>::reduce_store_sample<false>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float4 Resources<SFLOAT_32_32_32_32, Shared<float4>, float4>::reduce_store_sample<true>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);
template float4 Resources<SFLOAT_32_32_32_32, Shared<float4>, float4>::reduce_store_sample<false>(
    int2 src_coord,
    int src_level,
    int2 kernel_size,
    int2 dst_image_size,
    int2 dst_coord,
    int dst_level);

template void update_mipmaps<UNORM_8, SharedUnorm, float>(
    const uint3 global_id,
    const uint3 group_id,
    const uint3 local_index,
    Resources<UNORM_8, SharedUnorm, float> &srt);
template void update_mipmaps<UNORM_8_8_8_8, SharedSRGB, float4>(
    const uint3 global_id,
    const uint3 group_id,
    const uint3 local_index,
    Resources<UNORM_8_8_8_8, SharedSRGB, float4> &srt);
template void update_mipmaps<SFLOAT_16, Shared<float>, float>(
    const uint3 global_id,
    const uint3 group_id,
    const uint3 local_index,
    Resources<SFLOAT_16, Shared<float>, float> &srt);
template void update_mipmaps<SFLOAT_16_16_16_16, Shared<float4>, float4>(
    const uint3 global_id,
    const uint3 group_id,
    const uint3 local_index,
    Resources<SFLOAT_16_16_16_16, Shared<float4>, float4> &srt);
template void update_mipmaps<SFLOAT_32, Shared<float>, float>(
    const uint3 global_id,
    const uint3 group_id,
    const uint3 local_index,
    Resources<SFLOAT_32, Shared<float>, float> &srt);
template void update_mipmaps<SFLOAT_32_32_32_32, Shared<float4>, float4>(
    const uint3 global_id,
    const uint3 group_id,
    const uint3 local_index,
    Resources<SFLOAT_32_32_32_32, Shared<float4>, float4> &srt);

}

PipelineCompute gpu_shader_2D_update_mipmaps_unorm_8(
    builtin::mipmaps::update_mipmaps<UNORM_8, builtin::mipmaps::SharedUnorm, float>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = false});
PipelineCompute gpu_shader_2D_update_mipmaps_unorm_8_layered(
    builtin::mipmaps::update_mipmaps<UNORM_8, builtin::mipmaps::SharedUnorm, float>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = true});
PipelineCompute gpu_shader_2D_update_mipmaps_unorm_8_8_8_8(
    builtin::mipmaps::update_mipmaps<UNORM_8_8_8_8, builtin::mipmaps::SharedSRGB, float4>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = false});
PipelineCompute gpu_shader_2D_update_mipmaps_unorm_8_8_8_8_layered(
    builtin::mipmaps::update_mipmaps<UNORM_8_8_8_8, builtin::mipmaps::SharedSRGB, float4>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = true});
PipelineCompute gpu_shader_2D_update_mipmaps_sfloat_16(
    builtin::mipmaps::update_mipmaps<SFLOAT_16, builtin::mipmaps::Shared<float>, float>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = false});
PipelineCompute gpu_shader_2D_update_mipmaps_sfloat_16_layered(
    builtin::mipmaps::update_mipmaps<SFLOAT_16, builtin::mipmaps::Shared<float>, float>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = true});
PipelineCompute gpu_shader_2D_update_mipmaps_sfloat_16_16_16_16(
    builtin::mipmaps::update_mipmaps<SFLOAT_16_16_16_16, builtin::mipmaps::Shared<float4>, float4>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = false});
PipelineCompute gpu_shader_2D_update_mipmaps_sfloat_16_16_16_16_layered(
    builtin::mipmaps::update_mipmaps<SFLOAT_16_16_16_16, builtin::mipmaps::Shared<float4>, float4>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = true});
PipelineCompute gpu_shader_2D_update_mipmaps_sfloat_32(
    builtin::mipmaps::update_mipmaps<SFLOAT_32, builtin::mipmaps::Shared<float>, float>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = false});
PipelineCompute gpu_shader_2D_update_mipmaps_sfloat_32_layered(
    builtin::mipmaps::update_mipmaps<SFLOAT_32, builtin::mipmaps::Shared<float>, float>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = true});
PipelineCompute gpu_shader_2D_update_mipmaps_sfloat_32_32_32_32(
    builtin::mipmaps::update_mipmaps<SFLOAT_32_32_32_32, builtin::mipmaps::Shared<float4>, float4>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = false});
PipelineCompute gpu_shader_2D_update_mipmaps_sfloat_32_32_32_32_layered(
    builtin::mipmaps::update_mipmaps<SFLOAT_32_32_32_32, builtin::mipmaps::Shared<float4>, float4>,
    builtin::mipmaps::Constants{.is_srgb_texture = false, .is_layered = true});
PipelineCompute gpu_shader_2D_update_mipmaps_srgba_8_8_8_8(
    builtin::mipmaps::update_mipmaps<UNORM_8_8_8_8, builtin::mipmaps::SharedSRGB, float4>,
    builtin::mipmaps::Constants{.is_srgb_texture = true, .is_layered = false});
PipelineCompute gpu_shader_2D_update_mipmaps_srgba_8_8_8_8_layered(
    builtin::mipmaps::update_mipmaps<UNORM_8_8_8_8, builtin::mipmaps::SharedSRGB, float4>,
    builtin::mipmaps::Constants{.is_srgb_texture = true, .is_layered = true});
"###;

pub const INCLUDES: &[&str] = &[
    "GPU_shader_shared.hh",
];
pub const NAMESPACES: &[&str] = &[
    "builtin",
];
pub const STRUCTS: &[&str] = &[
    "Constants",
    "Resources",
    "Shared",
    "SharedSRGB",
    "SharedUnorm",
    "for",
];
pub const ENUMS: &[&str] = &[
    "TextureWriteFormat",
];
pub const ATTRIBUTES: &[&str] = &[
    "compilation_constant",
    "compute",
    "fallthrough",
    "global_invocation_id",
    "local_invocation_id",
    "push_constant",
    "resource_table",
    "shared",
    "static_branch",
    "work_group_id",
];
pub const STAGES: &[&str] = &[
    "compute",
];
pub const BINDINGS: &[&str] = &[
    "[[compilation_constant]] const bool is_layered;",
    "[[compilation_constant]] const bool is_srgb_texture;",
    "[[push_constant]] const int dst_layer;",
    "[[push_constant]] const int group_offset;",
    "[[push_constant]] const int margin_x;",
    "[[push_constant]] const int margin_y;",
    "[[push_constant]] const int num_levels;",
    "[[push_constant]] const int partial_dst_level;",
    "[[resource_table]] Constants consts;",
    "[[resource_table]] SharedStorage shared_storage;",
    "[[shared]] T intermediate_level[MAX_SHARED_SAMPLES][MAX_SHARED_SAMPLES];",
    "[[shared]] float intermediate_level[MAX_SHARED_SAMPLES][MAX_SHARED_SAMPLES];",
    "[[shared]] uint intermediate_level[MAX_SHARED_SAMPLES][MAX_SHARED_SAMPLES];",
];
pub const CREATE_INFO_LINES: &[&str] = &[];
pub const DEFINES: &[&str] = &[
    "#define LOCAL_SIZE_X 128",
];

/// One declared function in the embedded source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDesc {
    pub name: &'static str,
    pub return_type: &'static str,
    pub params: &'static str,
    pub attributes: &'static str,
}

pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "convert", return_type: "void", params: "DstType & , const SrcType", attributes: "" },
    FunctionDesc { name: "srgb_to_linearrgb", return_type: "float", params: "float c", attributes: "" },
    FunctionDesc { name: "linearrgb_to_srgb", return_type: "float", params: "float c", attributes: "" },
    FunctionDesc { name: "store_sample", return_type: "void", params: "int2 dst_coord, T color", attributes: "" },
    FunctionDesc { name: "load_sample", return_type: "T", params: "int2 src_coord", attributes: "" },
    FunctionDesc { name: "kernel_size_from_input_size", return_type: "int2", params: "int2 input_size", attributes: "" },
    FunctionDesc { name: "store_shared_sample", return_type: "void", params: "int2 dst_coord, InnerType color", attributes: "" },
    FunctionDesc { name: "level_size", return_type: "int2", params: "int level", attributes: "" },
    FunctionDesc { name: "pyramid_reduce_2", return_type: "InnerType", params: "InnerType v0, InnerType v1", attributes: "" },
    FunctionDesc { name: "fill_intermediate_tile", return_type: "void", params: "uint local_index, int2 dst_tile_coord, bool use_bounds_check", attributes: "" },
    FunctionDesc { name: "fill_last_tile", return_type: "void", params: "uint local_index, int2 dst_tile_coord, bool use_bounds_check", attributes: "" },
];

/// CPU mirror helpers shared by the shader math in this file.
pub fn clampf(x: f32, lo: f32, hi: f32) -> f32 { x.max(lo).min(hi) }
pub fn saturate(x: f32) -> f32 { clampf(x, 0.0, 1.0) }
pub fn mixf(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn stepf(edge: f32, x: f32) -> f32 { if x < edge { 0.0 } else { 1.0 } }
pub fn smoothstepf(e0: f32, e1: f32, x: f32) -> f32 {
    let t = saturate((x - e0) / (e1 - e0));
    t * t * (3.0 - 2.0 * t)
}
pub type Vec2 = [f32; 2];
pub type Vec3 = [f32; 3];
pub type Vec4 = [f32; 4];
pub fn dot3(a: Vec3, b: Vec3) -> f32 { a[0]*b[0] + a[1]*b[1] + a[2]*b[2] }
pub fn length3(a: Vec3) -> f32 { dot3(a, a).sqrt() }
pub fn normalize3(a: Vec3) -> Vec3 {
    let l = length3(a);
    if l == 0.0 { [0.0; 3] } else { [a[0]/l, a[1]/l, a[2]/l] }
}
pub fn cross3(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}
pub fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t)]
}
pub fn mix4(a: Vec4, b: Vec4, t: f32) -> Vec4 {
    [mixf(a[0],b[0],t), mixf(a[1],b[1],t), mixf(a[2],b[2],t), mixf(a[3],b[3],t)]
}
/// Look up a declared function descriptor by name.
pub fn function_named(name: &str) -> Option<&'static FunctionDesc> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
/// Whether the embedded source declares the given stage attribute.
pub fn has_stage(stage: &str) -> bool { STAGES.contains(&stage) }


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_source_present() {
        assert!(!SHADER_SOURCE.trim().is_empty());
        assert!(ORIGINAL_LINES > 0);
    }

    #[test]
    fn cpu_helpers_behave() {
        assert_eq!(clampf(2.0, 0.0, 1.0), 1.0);
        assert_eq!(mixf(0.0, 10.0, 0.25), 2.5);
        assert_eq!(stepf(0.5, 0.5), 1.0);
        assert!((smoothstepf(0.0, 1.0, 0.5) - 0.5).abs() < 1e-6);
        assert!((length3([3.0, 4.0, 0.0]) - 5.0).abs() < 1e-6);
        assert_eq!(cross3([1.0,0.0,0.0],[0.0,1.0,0.0]), [0.0,0.0,1.0]);
    }

    #[test]
    fn descriptors_consistent() {
        for f in FUNCTIONS {
            assert!(!f.name.is_empty());
            assert!(function_named(f.name).is_some());
        }
        for s in STAGES {
            assert!(has_stage(s));
        }
    }
}

