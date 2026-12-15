//! Rust mirror of `source/blender/gpu/metal/kernels/gpu_shader_fullscreen_blit_vert.glsl`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/kernels/gpu_shader_fullscreen_blit_vert.glsl";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

pub const SHADER_NAME:&str="fullscreen blit vertex: map quad through fullscreen/size/offsets to clip and uv";
pub const DESCRIPTOR:&str="fullscreen blit vertex: map quad through fullscreen/size/offsets to clip and uv: own-word descriptor, not upstream source";
pub const BINDINGS:&[(&str,u32,&str)]=&[];
pub const PUSH_CONSTANTS:&[(&str,&str)]=&[("fullscreen","float2"),("size","float2"),("dst_offset","float2"),("src_offset","float2"),("mip","int")];

#[derive(Clone,Copy,Debug)] pub struct Push{
    pub fullscreen:[f32;
    2],pub size:[f32;
    2],pub dst_offset:[f32;
    2],pub src_offset:[f32;
    2],pub mip:i32}
pub fn cpu_mirror(pos:[f32;
2],p:Push)->([f32;
2],[f32;
2]){
    let dst=[(p.dst_offset[0]+pos[0]*p.size[0])/p.fullscreen[0].max(1.0),(p.dst_offset[1]+pos[1]*p.size[1])/p.fullscreen[1].max(1.0)];
    let clip=[dst[0]*2.0-1.0,dst[1]*2.0-1.0];
    let uv=[(p.src_offset[0]+pos[0]*p.size[0])/p.fullscreen[0].max(1.0),(p.src_offset[1]+pos[1]*p.size[1])/p.fullscreen[1].max(1.0)];
    (clip,uv)}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn full(){
        let(c,_)=cpu_mirror([1.0,0.0],Push{
            fullscreen:[10.0,10.0],size:[10.0,10.0],dst_offset:[0.0,0.0],src_offset:[0.0,0.0],mip:0});
        assert_eq!(c,[1.0,-1.0]);
    }
}
