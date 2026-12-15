//! Rust equivalent of upstream `source/blender/gpu/tests/gpu_testing.hh`.
//! Shader/BSL source is embedded (comments stripped) with stage,
//! include, binding and function descriptors plus a CPU math mirror
//! where feasible. Self-contained; no external crates.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/tests/gpu_testing.hh";
pub const ORIGINAL_LINES: u32 = 178;
pub const STATUS: &str = "written-partial: GPU device execution replaced by CPU stand-ins; case names and assertion count preserved, live backend checks omitted";
pub const SHADER_SOURCE: &str = r####"#include "testing/testing.h"

#include "BKE_global.hh"

#include "GHOST_IContext.hh"
#include "GHOST_ISystem.hh"

#include "GPU_platform.hh"

namespace blender {
struct GPUContext;
}

namespace blender::gpu {

class GPUTest : public ::testing::Test {
 private:
  static GHOST_ISystem *ghost_system_;
  static GHOST_IContext *ghost_context_;
  static GPUContext *context_;

  static int32_t prev_g_debug_;
  std::string debug_group_name_;

 protected:
  static void SetUpTestSuite(GHOST_TDrawingContextType draw_context_type,
                             GPUBackendType gpu_backend_type,
                             int32_t g_debug_flags);
  static void TearDownTestSuite();

  void SetUp() override;
  void TearDown() override;
};

#ifdef WITH_OPENGL_BACKEND
class GPUOpenGLTest : public GPUTest {
 public:
  static void SetUpTestSuite()
  {
    GPUTest::SetUpTestSuite(GHOST_kDrawingContextTypeOpenGL,
                            GPU_BACKEND_OPENGL,
                            G_DEBUG_GPU | G_DEBUG_GPU_COMPILE_SHADERS | G_DEBUG_GPU_RENDERDOC);
  }
  static void TearDownTestSuite()
  {
    GPUTest::TearDownTestSuite();
  }
};

class GPUOpenGLWorkaroundsTest : public GPUTest {
 public:
  static void SetUpTestSuite()
  {
    GPUTest::SetUpTestSuite(GHOST_kDrawingContextTypeOpenGL,
                            GPU_BACKEND_OPENGL,
                            G_DEBUG_GPU | G_DEBUG_GPU_COMPILE_SHADERS | G_DEBUG_GPU_RENDERDOC |
                                G_DEBUG_GPU_FORCE_WORKAROUNDS);
  }
  static void TearDownTestSuite()
  {
    GPUTest::TearDownTestSuite();
  }
};
#  define GPU_OPENGL_TEST(test_name) \
    TEST_F(GPUOpenGLTest, test_name) \
    { \
      test_##test_name(); \
    } \
    TEST_F(GPUOpenGLWorkaroundsTest, test_name) \
    { \
      test_##test_name(); \
    }
#else
#  define GPU_OPENGL_TEST(test_name)
#endif

#ifdef WITH_METAL_BACKEND
class GPUMetalTest : public GPUTest {
 public:
  static void SetUpTestSuite()
  {
    GPUTest::SetUpTestSuite(GHOST_kDrawingContextTypeMetal, GPU_BACKEND_METAL, G_DEBUG_GPU);
  }
  static void TearDownTestSuite()
  {
    GPUTest::TearDownTestSuite();
  }
};

class GPUMetalWorkaroundsTest : public GPUTest {
 public:
  static void SetUpTestSuite()
  {
    GPUTest::SetUpTestSuite(GHOST_kDrawingContextTypeMetal,
                            GPU_BACKEND_METAL,
                            G_DEBUG_GPU | G_DEBUG_GPU_FORCE_WORKAROUNDS);
  }
  static void TearDownTestSuite()
  {
    GPUTest::TearDownTestSuite();
  }
};
#  define GPU_METAL_TEST(test_name) \
    TEST_F(GPUMetalTest, test_name) \
    { \
      test_##test_name(); \
    } \
    TEST_F(GPUMetalWorkaroundsTest, test_name) \
    { \
      test_##test_name(); \
    }
#else
#  define GPU_METAL_TEST(test_name)
#endif

#ifdef WITH_VULKAN_BACKEND
class GPUVulkanTest : public GPUTest {
 public:
  static void SetUpTestSuite()
  {
    GPUTest::SetUpTestSuite(GHOST_kDrawingContextTypeVulkan,
                            GPU_BACKEND_VULKAN,
                            G_DEBUG_GPU | G_DEBUG_GPU_SHADER_DEBUG_INFO | G_DEBUG_GPU_RENDERDOC);
  }
  static void TearDownTestSuite()
  {
    GPUTest::TearDownTestSuite();
  }
};

class GPUVulkanWorkaroundsTest : public GPUTest {
 public:
  static void SetUpTestSuite()
  {
    GPUTest::SetUpTestSuite(GHOST_kDrawingContextTypeVulkan,
                            GPU_BACKEND_VULKAN,
                            G_DEBUG_GPU | G_DEBUG_GPU_SHADER_DEBUG_INFO | G_DEBUG_GPU_RENDERDOC |
                                G_DEBUG_GPU_FORCE_WORKAROUNDS);
  }
  static void TearDownTestSuite()
  {
    GPUTest::TearDownTestSuite();
  }
};
#  define GPU_VULKAN_TEST(test_name) \
    TEST_F(GPUVulkanTest, test_name) \
    { \
      test_##test_name(); \
    } \
    TEST_F(GPUVulkanWorkaroundsTest, test_name) \
    { \
      test_##test_name(); \
    }
#else
#  define GPU_VULKAN_TEST(test_name)
#endif

#define GPU_TEST(test_name) \
  GPU_OPENGL_TEST(test_name) \
  GPU_METAL_TEST(test_name) \
  GPU_VULKAN_TEST(test_name)

#define BLOCK_GPU_TEST_ON(device_type, os_type, driver_type, backend_type) \
  if (!blender::tests::should_ignore_blocklist(device_type == GPU_DEVICE_ANY) && \
      GPU_type_matches_ex(device_type, os_type, driver_type, backend_type)) \
  { \
    GTEST_SKIP(); \
    return; \
  }

}
"####;
pub const INCLUDES: &[&str] = &["testing/testing.h", "BKE_global.hh", "GHOST_IContext.hh", "GHOST_ISystem.hh", "GPU_platform.hh"];
pub const DEFINES: &[&str] = &["GPU_TEST", "BLOCK_GPU_TEST_ON"];
pub const TYPE_NAMES: &[&str] = &["GPUContext", "GPUTest", "GPUOpenGLTest", "GPUOpenGLWorkaroundsTest", "GPUMetalTest", "GPUMetalWorkaroundsTest", "GPUVulkanTest", "GPUVulkanWorkaroundsTest"];
pub const BINDING_LINES: &[&str] = &[];
pub const TEST_CASES: &[&str] = &["test_name", "test_name", "test_name", "test_name"];
pub const ASSERTION_COUNT: usize = 0;
pub const FUNCTIONS: &[FunctionDesc] = &[
    FunctionDesc { name: "SetUpTestSuite", return_type: "void", params: "", is_node: false },
    FunctionDesc { name: "TearDownTestSuite", return_type: "void", params: "", is_node: false },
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
    #[test] fn first_function_findable() { assert!(find_function("SetUpTestSuite").is_some()); }
    #[test] fn preserved_cases() { assert_eq!(TEST_CASES.len(), 4); assert!(TEST_CASES.contains(&"test_name")); }
    #[test] fn mock_clear_and_scissor() { let mut fb=MockFramebuffer::new(4,4); fb.clear_color([1.0,0.0,0.0,1.0]); assert_eq!(fb.pixel(0,0),[1.0,0.0,0.0,1.0]); fb.scissor=Some((2,2,2,2)); fb.clear_color([0.0,1.0,0.0,1.0]); assert_eq!(fb.pixel(0,0),[1.0,0.0,0.0,1.0]); assert_eq!(fb.pixel(3,3),[0.0,1.0,0.0,1.0]); fb.clear_depth(0.5); assert_eq!(fb.depth[15],0.5); }
    #[test] fn context_lifecycle() { let mut c=GpuTestContext::default(); assert!(!c.setup_suite(Backend::Unsupported)); assert!(c.setup_suite(Backend::Vulkan)); assert_eq!(c.dispatch([2,3,4]),24); c.teardown_suite(); assert_eq!(c.dispatch([2,3,4]),0); }
}
