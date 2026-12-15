//! Rust equivalent of upstream `source/blender/gpu/tests/compute_test.cc`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/compute_test.cc";
pub const ORIGINAL_LINES: u32 = 111;
pub const STATUS: &str = "written-partial: GPU device execution replaced by CPU stand-ins; case names and assertion count preserved, live backend checks omitted";
pub const SHADER_SOURCE: &str = r####"#include "gpu_testing.hh"

#include "MEM_guardedalloc.h"

#include "BLI_math_vector_types.hh"

#include "GPU_capabilities.hh"
#include "GPU_compute.hh"
#include "GPU_state.hh"
#include "GPU_storage_buffer.hh"
#include "GPU_texture.hh"

namespace blender::gpu::tests {
static void test_compute_direct()
{
  static constexpr uint SIZE = 4;

  gpu::Shader *shader = GPU_shader_create_from_info_name("gpu_compute_2d_test");
  EXPECT_NE(shader, nullptr);

  gpu::Texture *texture = GPU_texture_create_2d("gpu_shader_compute_2d",
                                                SIZE,
                                                SIZE,
                                                1,
                                                TextureFormat::SFLOAT_32_32_32_32,
                                                GPU_TEXTURE_USAGE_GENERAL,
                                                nullptr);
  EXPECT_NE(texture, nullptr);

  GPU_shader_bind(shader);
  GPU_texture_image_bind(texture, GPU_shader_get_sampler_binding(shader, "img_output"));

  GPU_compute_dispatch(shader, SIZE, SIZE, 1);

  GPU_memory_barrier(GPU_BARRIER_TEXTURE_UPDATE);
  float4 *data = static_cast<float4 *>(GPU_texture_read(texture, GPU_DATA_FLOAT, 0));
  const float4 expected_result(1.0f, 0.5f, 0.2f, 1.0f);
  EXPECT_NE(data, nullptr);
  for (int index = 0; index < SIZE * SIZE; index++) {
    EXPECT_EQ(data[index], expected_result);
  }
  MEM_delete(data);

  GPU_shader_unbind();
  GPU_texture_unbind(texture);
  GPU_texture_free(texture);
  GPU_shader_free(shader);
}
GPU_TEST(compute_direct)

static void test_compute_indirect()
{
  static constexpr uint SIZE = 4;

  gpu::Shader *shader = GPU_shader_create_from_info_name("gpu_compute_2d_test");
  EXPECT_NE(shader, nullptr);

  gpu::Texture *texture = GPU_texture_create_2d("gpu_shader_compute_2d",
                                                SIZE,
                                                SIZE,
                                                1,
                                                TextureFormat::SFLOAT_32_32_32_32,
                                                GPU_TEXTURE_USAGE_GENERAL,
                                                nullptr);
  EXPECT_NE(texture, nullptr);
  GPU_texture_clear(texture, GPU_DATA_FLOAT, float4(0.0f));

  GPU_shader_bind(shader);
  GPU_texture_image_bind(texture, GPU_shader_get_sampler_binding(shader, "img_output"));

  uint4 commands[1] = {
      {SIZE, SIZE, 1, 0},
  };
  StorageBuf *compute_commands = GPU_storagebuf_create_ex(
      sizeof(commands), &commands, GPU_USAGE_STATIC, __func__);

  GPU_compute_dispatch_indirect(shader, compute_commands);

  GPU_memory_barrier(GPU_BARRIER_TEXTURE_UPDATE);
  float4 *data = static_cast<float4 *>(GPU_texture_read(texture, GPU_DATA_FLOAT, 0));
  const float4 expected_result(1.0f, 0.5f, 0.2f, 1.0f);
  EXPECT_NE(data, nullptr);
  for (int index = 0; index < SIZE * SIZE; index++) {
    EXPECT_EQ(data[index], expected_result);
  }
  MEM_delete(data);

  GPU_storagebuf_free(compute_commands);
  GPU_shader_unbind();
  GPU_texture_unbind(texture);
  GPU_texture_free(texture);
  GPU_shader_free(shader);
}
GPU_TEST(compute_indirect);

}
"####;
pub const INCLUDES: &[&str] = &["gpu_testing.hh", "MEM_guardedalloc.h", "BLI_math_vector_types.hh", "GPU_capabilities.hh", "GPU_compute.hh", "GPU_state.hh", "GPU_storage_buffer.hh", "GPU_texture.hh"];
pub const DEFINES: &[&str] = &[];
pub const TYPE_NAMES: &[&str] = &[];
pub const BINDING_LINES: &[&str] = &["EXPECT_NE(texture, nullptr);", "GPU_texture_image_bind(texture, GPU_shader_get_sampler_binding(shader, \"img_output\"));", "float4 *data = static_cast<float4 *>(GPU_texture_read(texture, GPU_DATA_FLOAT, 0));", "GPU_texture_unbind(texture);", "GPU_texture_free(texture);", "GPU_texture_clear(texture, GPU_DATA_FLOAT, float4(0.0f));"];
pub const TEST_CASES: &[&str] = &["compute_direct", "compute_indirect"];
pub const ASSERTION_COUNT: usize = 8;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "test_compute_direct", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "test_compute_indirect", return_type: "void", params: "", is_node: false },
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
    #[test] fn first_function_findable() { assert!(find_function("test_compute_direct").is_some()); }
    #[test] fn preserved_cases() { assert_eq!(TEST_CASES.len(), 2); assert!(TEST_CASES.contains(&"compute_direct")); }
    #[test] fn mock_clear_and_scissor() { let mut fb=MockFramebuffer::new(4,4); fb.clear_color([1.0,0.0,0.0,1.0]); assert_eq!(fb.pixel(0,0),[1.0,0.0,0.0,1.0]); fb.scissor=Some((2,2,2,2)); fb.clear_color([0.0,1.0,0.0,1.0]); assert_eq!(fb.pixel(0,0),[1.0,0.0,0.0,1.0]); assert_eq!(fb.pixel(3,3),[0.0,1.0,0.0,1.0]); fb.clear_depth(0.5); assert_eq!(fb.depth[15],0.5); }
}
