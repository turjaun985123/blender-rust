//! Rust mirror of `source/blender/gpu/metal/kernels/depth_2d_update_infos.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/kernels/depth_2d_update_infos.hh";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

#[derive(Clone,Debug,PartialEq)] pub struct ShaderCreateInfo{
    pub name:&'static str,pub vertex_in:&'static[(u32,&'static str,&'static str)],pub vertex_out:&'static str,pub fragment_out:&'static[(u32,&'static str,&'static str)],pub push_constants:&'static[(&'static str,&'static str)],pub samplers:&'static[(u32,&'static str,&'static str)],pub vertex_source:&'static str,pub fragment_source:Option<&'static str>,pub metal_only:bool,pub static_compilation:bool,pub depth_write_any:bool}
pub const INTERFACE:&str="depth_2d_update_iface: smooth float2 texCoord_interp";
pub const BASE:ShaderCreateInfo=ShaderCreateInfo{
    name:"depth_2d_update_info_base",vertex_in:&[(0,"float2","pos")],vertex_out:"depth_2d_update_iface",fragment_out:&[(0,"float4","fragColor")],push_constants:&[("float2","extent"),("float2","offset"),("float2","size"),("int","mip")],samplers:&[],vertex_source:"depth_2d_update_vert",fragment_source:None,metal_only:false,static_compilation:false,depth_write_any:true};
pub const FLOAT:ShaderCreateInfo=ShaderCreateInfo{
    name:"depth_2d_update_float",fragment_source:Some("depth_2d_update_float_frag"),samplers:&[(0,"sampler2D","source_data")],metal_only:true,static_compilation:true,..BASE};
pub const INT24:ShaderCreateInfo=ShaderCreateInfo{
    name:"depth_2d_update_int24",fragment_source:Some("depth_2d_update_int24_frag"),samplers:&[(0,"isampler2D","source_data")],metal_only:true,static_compilation:true,..BASE};
pub const INT32:ShaderCreateInfo=ShaderCreateInfo{
    name:"depth_2d_update_int32",fragment_source:Some("depth_2d_update_int32_frag"),samplers:&[(0,"isampler2D","source_data")],metal_only:true,static_compilation:true,..BASE};
pub const ALL:&[ShaderCreateInfo]=&[BASE,FLOAT,INT24,INT32];
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn variants_metal_only(){
        assert!(ALL[1..].iter().all(|s|s.metal_only&&s.depth_write_any));
    }
}
