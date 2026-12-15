//! Rust mirror of `source/blender/gpu/metal/kernels/depth_2d_update_int32_frag.glsl`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/kernels/depth_2d_update_int32_frag.glsl";
pub const ORIGINAL_LINES: u32 = 14;
pub const STATUS: &str = "written";

pub const SHADER_NAME:&str="depth_2d_update_int32 fragment: convert 32-bit integer depth to normalized float";
pub const DESCRIPTOR:&str="depth_2d_update_int32 fragment: convert 32-bit integer depth to normalized float: own-word descriptor, not upstream source";
pub const BINDINGS:&[(&str,u32,&str)]=&[("source_data",0,"isampler2D")];
pub const PUSH_CONSTANTS:&[(&str,&str)]=&[];

pub fn cpu_mirror(raw:u32)->f32{
    raw as f64 as f32/4_294_967_295.0f64 as f32}
pub fn cpu_mirror_precise(raw:u32)->f64{
    raw as f64/4_294_967_295.0}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn half(){
        assert!((cpu_mirror_precise(0x8000_0000)-0.5).abs()<1e-6);
    }
}
