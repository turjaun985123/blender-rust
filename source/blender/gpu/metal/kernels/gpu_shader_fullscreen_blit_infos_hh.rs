//! Rust mirror of `source/blender/gpu/metal/kernels/gpu_shader_fullscreen_blit_infos.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/kernels/gpu_shader_fullscreen_blit_infos.hh";
pub const ORIGINAL_LINES: u32 = 30;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)] pub struct ShaderCreateInfo{
    pub name:&'static str,pub vertex_in:&'static[(u32,&'static str,&'static str)],pub vertex_out:&'static str,pub fragment_out:&'static[(u32,&'static str,&'static str)],pub push_constants:&'static[(&'static str,&'static str)],pub samplers:&'static[(u32,&'static str,&'static str)],pub vertex_source:&'static str,pub fragment_source:&'static str,pub static_compilation:bool}
pub const INTERFACE:&str="fullscreen_blit_iface: smooth float2 screen_uv";
pub const FULLSCREEN_BLIT:ShaderCreateInfo=ShaderCreateInfo{
    name:"fullscreen_blit",vertex_in:&[(0,"float2","pos")],vertex_out:"fullscreen_blit_iface",fragment_out:&[(0,"float4","fragColor")],push_constants:&[("float2","fullscreen"),("float2","size"),("float2","dst_offset"),("float2","src_offset"),("int","mip")],samplers:&[(0,"sampler2D","imageTexture")],vertex_source:"gpu_shader_fullscreen_blit_vert",fragment_source:"gpu_shader_fullscreen_blit_frag",static_compilation:true};
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn bindings(){
        assert_eq!(FULLSCREEN_BLIT.samplers[0].2,"imageTexture");
        assert_eq!(FULLSCREEN_BLIT.push_constants.len(),5);
    }
}
