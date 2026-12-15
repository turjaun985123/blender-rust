//! Rust mirror of `source/blender/gpu/metal/mtl_capabilities.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/mtl_capabilities.hh";
pub const ORIGINAL_LINES: u32 = 72;
pub const STATUS: &str = "written";

pub const GPU_IMAGE_SLOT_MAX:usize=8;
pub const MTL_MAX_IMAGE_SLOTS:usize=GPU_IMAGE_SLOT_MAX;
pub const MTL_MAX_SAMPLER_SLOTS:usize=64;
pub const MTL_MAX_TEXTURE_SLOTS:usize=MTL_MAX_SAMPLER_SLOTS+MTL_MAX_IMAGE_SLOTS;
pub const MTL_MAX_DEFAULT_SAMPLERS:usize=16;
pub const MTL_MAX_BUFFER_BINDINGS:usize=31;
pub const MTL_MAX_VERTEX_INPUT_ATTRIBUTES:usize=31;
pub const MTL_MAX_UNIFORMS_PER_BLOCK:usize=64;
pub const MTL_MAX_SET_BYTES_SIZE:usize=4096;
#[derive(Clone,Copy,PartialEq,Eq,Debug,Default)] pub enum AppleGpuType{
    #[default]Unknown=0,M1=1,M2=2,M3=3}
#[derive(Clone,Debug,PartialEq)] pub struct MtlCapabilities{
    pub max_color_render_targets:i32,pub buffer_alignment_for_textures:i32,pub minimum_buffer_offset_alignment:i32,
    pub supports_vertex_amplification:bool,pub supports_texture_swizzle:bool,pub supports_cubemaps:bool,
    pub supports_layered_rendering:bool,pub supports_memory_barriers:bool,pub supports_sampler_border_color:bool,
    pub supports_argument_buffers_tier2:bool,pub supports_texture_gather:bool,pub supports_texture_atomics:bool,
    pub supports_native_tile_inputs:bool,pub supports_ray_tracing:bool,
    pub supports_family_mac1:bool,pub supports_family_mac2:bool,pub supports_family_mac_catalyst1:bool,pub supports_family_mac_catalyst2:bool,
    pub gpu:AppleGpuType,pub num_performance_cores:i32,pub num_efficiency_cores:i32}
impl Default for MtlCapabilities{
    fn default()->Self{
        Self{
            max_color_render_targets:4,buffer_alignment_for_textures:256,minimum_buffer_offset_alignment:256,supports_vertex_amplification:false,supports_texture_swizzle:true,supports_cubemaps:true,supports_layered_rendering:true,supports_memory_barriers:false,supports_sampler_border_color:false,supports_argument_buffers_tier2:false,supports_texture_gather:false,supports_texture_atomics:false,supports_native_tile_inputs:false,supports_ray_tracing:false,supports_family_mac1:false,supports_family_mac2:false,supports_family_mac_catalyst1:false,supports_family_mac_catalyst2:false,gpu:AppleGpuType::Unknown,num_performance_cores:-1,num_efficiency_cores:-1}
    }
}
impl MtlCapabilities{
    pub fn is_apple_silicon(&self)->bool{
        self.gpu!=AppleGpuType::Unknown}
    pub fn total_cores(&self)->i32{
        (self.num_performance_cores.max(0)+self.num_efficiency_cores.max(0))}
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn defaults(){
        let c=MtlCapabilities::default();
        assert_eq!(c.max_color_render_targets,4);
        assert!(c.supports_texture_swizzle);
    }
}
