//! Rust mirror of `source/blender/gpu/metal/kernels/depth_2d_update_int24_frag.glsl`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/kernels/depth_2d_update_int24_frag.glsl";
pub const ORIGINAL_LINES: u32 = 15;
pub const STATUS: &str = "written";

pub const SHADER_NAME:&str="depth_2d_update_int24 fragment: unpack 24-bit integer depth to normalized float";
pub const DESCRIPTOR:&str="depth_2d_update_int24 fragment: unpack 24-bit integer depth to normalized float: own-word descriptor, not upstream source";
pub const BINDINGS:&[(&str,u32,&str)]=&[("source_data",0,"isampler2D")];
pub const PUSH_CONSTANTS:&[(&str,&str)]=&[];

pub fn cpu_mirror(raw:u32)->f32{
    (raw&0x00ff_ffff)as f32/16_777_215.0}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn max(){
        assert!((cpu_mirror(0xffffff)-1.0).abs()<1e-6);
    }
}
