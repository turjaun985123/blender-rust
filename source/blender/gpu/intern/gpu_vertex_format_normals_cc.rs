//! Rust mirror of `source/blender/gpu/intern/gpu_vertex_format_normals.cc`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_vertex_format_normals.cc";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written";

pub const PARALLEL_CHUNK:usize=2048;
pub fn normalize(v:[f32;
3])->[f32;
3]{
    let l=(v[0]*v[0]+v[1]*v[1]+v[2]*v[2]).sqrt();
    if l==0.0{
        [0.0,0.0,1.0]}
    else{
        [v[0]/l,v[1]/l,v[2]/l]}
}
/// Packed 10/10/10/2 signed-normalized normal.
#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub struct Int1010102Norm(pub u32);
pub fn convert_normal_1010102(v:[f32;
3])->Int1010102Norm{
    let n=normalize(v);
    let enc=|x:f32|->u32{
        (((x.clamp(-1.0,1.0)*511.0).round() as i32)&0x3ff)as u32};
    Int1010102Norm(enc(n[0])|(enc(n[1])<<10)|(enc(n[2])<<20))}
pub fn decode_normal_1010102(p:Int1010102Norm)->[f32;
3]{
    let dec=|bits:u32|{
        let v=((bits<<22)as i32)>>22;
        v as f32/511.0};
    normalize([dec(p.0&0x3ff),dec((p.0>>10)&0x3ff),dec((p.0>>20)&0x3ff)])}
pub fn convert_normal_short4(v:[f32;
3])->[i16;
4]{
    let n=normalize(v);
    let e=|x:f32|(x.clamp(-1.0,1.0)*32767.0).round()as i16;
    [e(n[0]),e(n[1]),e(n[2]),0]}
pub fn convert_normals_1010102(src:&[[f32;
3]],dst:&mut[Int1010102Norm]){
    for chunk_start in (0..src.len().min(dst.len())).step_by(PARALLEL_CHUNK){
        let end=(chunk_start+PARALLEL_CHUNK).min(src.len().min(dst.len()));
        for i in chunk_start..end{
            dst[i]=convert_normal_1010102(src[i]);
        }
    }
}
pub fn convert_normals_short4(src:&[[f32;
3]],dst:&mut[[i16;
4]]){
    for chunk_start in (0..src.len().min(dst.len())).step_by(PARALLEL_CHUNK){
        let end=(chunk_start+PARALLEL_CHUNK).min(src.len().min(dst.len()));
        for i in chunk_start..end{
            dst[i]=convert_normal_short4(src[i]);
        }
    }
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn roundtrip(){
        let d=decode_normal_1010102(convert_normal_1010102([0.0,0.0,2.0]));
        assert!((d[2]-1.0).abs()<0.01);
    }
    #[test]fn short4_w_zero(){
        assert_eq!(convert_normal_short4([1.0,0.0,0.0]),[32767,0,0,0]);
    }
}
