//! Rust equivalent of upstream Blender file `source/blender/gpu/vulkan/vk_shader_compiler.hh`.
//!
//! Self-contained conversion: Vulkan/GPU types are local stand-ins and
//! device operations are modelled as state transitions and records, so
//! this module has no dependency on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/vulkan/vk_shader_compiler.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 39;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: shaderc compilation itself is in the _cc equivalent; this header models the interface";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ShaderKind{Vertex,Fragment,Compute,Geometry,
  TessControl,TessEvaluation,RayGen,AnyHit,ClosestHit,Miss,Intersection,Callable,Task,Mesh}
impl ShaderKind{
  pub fn shaderc_value(&self)->i32{match self{ShaderKind::Vertex=>0,ShaderKind::Fragment=>1,
    ShaderKind::Compute=>2,ShaderKind::Geometry=>3,ShaderKind::TessControl=>4,
    ShaderKind::TessEvaluation=>5,ShaderKind::RayGen=>14,ShaderKind::AnyHit=>15,
    ShaderKind::ClosestHit=>16,ShaderKind::Miss=>17,ShaderKind::Intersection=>18,
    ShaderKind::Callable=>19,ShaderKind::Task=>20,ShaderKind::Mesh=>21}}
  pub fn stage_name(&self)->&'static str{match self{ShaderKind::Vertex=>"vertex",
    ShaderKind::Fragment=>"fragment",ShaderKind::Compute=>"compute",ShaderKind::Geometry=>"geometry",
    ShaderKind::TessControl=>"tess_control",ShaderKind::TessEvaluation=>"tess_evaluation",
    ShaderKind::RayGen=>"raygen",ShaderKind::AnyHit=>"anyhit",ShaderKind::ClosestHit=>"closesthit",
    ShaderKind::Miss=>"miss",ShaderKind::Intersection=>"intersection",ShaderKind::Callable=>"callable",
    ShaderKind::Task=>"task",ShaderKind::Mesh=>"mesh"}} }
#[derive(Clone,Debug,Default)] pub struct CompileRequest{pub shader_name:String,
  pub kind:Option<ShaderKind>,pub combined_sources:String,pub use_ray_query:bool}
#[derive(Clone,Debug,Default)] pub struct CompileOutcome{pub success:bool,pub spirv:Vec<u32>,
  pub log:String,pub from_cache:bool}
pub struct VkShaderCompiler;
impl VkShaderCompiler{
  pub fn full_name(shader_name:&str,kind:ShaderKind)->String{
    format!("{}_{}",shader_name,kind.stage_name())}
  pub fn cache_file_name(sources_hash:&str)->String{format!("{}.spv",sources_hash)}
  pub fn sidecar_file_name(sources_hash:&str)->String{format!("{}.spv.meta",sources_hash)} }
#[cfg(test)] mod tests{use super::*;
 #[test] fn names(){assert_eq!(VkShaderCompiler::full_name("draw",ShaderKind::Vertex),"draw_vertex");
  assert_eq!(VkShaderCompiler::cache_file_name("abc"),"abc.spv");
  assert_eq!(ShaderKind::Compute.shaderc_value(),2);}}
