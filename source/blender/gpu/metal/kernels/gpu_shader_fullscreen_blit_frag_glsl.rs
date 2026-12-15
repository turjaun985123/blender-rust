//! Rust mirror of `source/blender/gpu/metal/kernels/gpu_shader_fullscreen_blit_frag.glsl`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/kernels/gpu_shader_fullscreen_blit_frag.glsl";
pub const ORIGINAL_LINES: u32 = 13;
pub const STATUS: &str = "written";

pub const SHADER_NAME:&str="fullscreen blit fragment: sample image texture at interpolated uv";
pub const DESCRIPTOR:&str="fullscreen blit fragment: sample image texture at interpolated uv: own-word descriptor, not upstream source";
pub const BINDINGS:&[(&str,u32,&str)]=&[("imageTexture",0,"sampler2D")];
pub const PUSH_CONSTANTS:&[(&str,&str)]=&[("mip","int")];

pub fn cpu_mirror(texel:[f32;
4])->[f32;
4]{
    texel}
pub fn sample_nearest(img:&[[f32;
4]],w:usize,h:usize,uv:[f32;
2])->[f32;
4]{
    let x=((uv[0].clamp(0.0,0.999)*w as f32)as usize).min(w-1);
    let y=((uv[1].clamp(0.0,0.999)*h as f32)as usize).min(h-1);
    img[y*w+x]}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn sample(){
        assert_eq!(sample_nearest(&[[1.0,0.0,0.0,1.0]],1,1,[0.5,0.5])[0],1.0);
    }
}
