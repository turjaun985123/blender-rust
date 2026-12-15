//! Rust mirror of `source/blender/gpu/metal/kernels/depth_2d_update_float_frag.glsl`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/kernels/depth_2d_update_float_frag.glsl";
pub const ORIGINAL_LINES: u32 = 12;
pub const STATUS: &str = "written";

pub const SHADER_NAME:&str="depth_2d_update_float fragment: sample float depth, write as fragment depth/color";
pub const DESCRIPTOR:&str="depth_2d_update_float fragment: sample float depth, write as fragment depth/color: own-word descriptor, not upstream source";
pub const BINDINGS:&[(&str,u32,&str)]=&[("source_data",0,"sampler2D")];
pub const PUSH_CONSTANTS:&[(&str,&str)]=&[];

pub fn cpu_mirror(source_depth:f32)->f32{
    source_depth.clamp(0.0,1.0)}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn clamp(){
        assert_eq!(cpu_mirror(2.0),1.0);
    }
}
