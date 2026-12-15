//! Rust mirror of `source/blender/gpu/metal/kernels/depth_2d_update_vert.glsl`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/metal/kernels/depth_2d_update_vert.glsl";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written";

pub const SHADER_NAME:&str="depth_2d_update vertex: place quad by extent/offset/size, pass texcoord, select mip";
pub const DESCRIPTOR:&str="depth_2d_update vertex: place quad by extent/offset/size, pass texcoord, select mip: own-word descriptor, not upstream source";
pub const BINDINGS:&[(&str,u32,&str)]=&[];
pub const PUSH_CONSTANTS:&[(&str,&str)]=&[("extent","float2"),("offset","float2"),("size","float2"),("mip","int")];

#[derive(Clone,Copy,Debug)] pub struct Push{
    pub extent:[f32;
    2],pub offset:[f32;
    2],pub size:[f32;
    2],pub mip:i32}
pub fn cpu_mirror(pos:[f32;
2],p:Push)->([f32;
2],[f32;
2]){
    let uv=[(p.offset[0]+pos[0]*p.size[0])/p.extent[0].max(1.0),(p.offset[1]+pos[1]*p.size[1])/p.extent[1].max(1.0)];
    let clip=[pos[0]*2.0-1.0,pos[1]*2.0-1.0];
    (clip,uv)}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn uv(){
        let(_,uv)=cpu_mirror([1.0,1.0],Push{
            extent:[100.0,100.0],offset:[0.0,0.0],size:[50.0,50.0],mip:0});
        assert_eq!(uv,[0.5,0.5]);
    }
}
