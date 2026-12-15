//! Rust mirror of `source/blender/gpu/intern/gpu_vertex_format_private.hh`.
//! Backend logic over stand-in handles; native calls are recorded as Action enums.
//! Original wording/code not copied; behaviour re-expressed in Rust.

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_vertex_format_private.hh";
pub const ORIGINAL_LINES: u32 = 29;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,PartialEq,Eq,Debug)] pub enum FetchMode{
    Float,Int,IntToFloatUnit}
pub fn padding(offset:u32,alignment:u32)->u32{
    if alignment==0{
        0}
    else{
        (alignment-offset%alignment)%alignment}
}
pub fn vertex_buffer_size(stride:u32,vertex_len:u32)->u32{
    stride*vertex_len}
pub fn is_fetch_normalized(fetch:FetchMode)->bool{
    fetch==FetchMode::IntToFloatUnit}
pub fn is_fetch_float(fetch:FetchMode)->bool{
    matches!(fetch,FetchMode::Float|FetchMode::IntToFloatUnit)}
#[derive(Clone,Debug,Default)] pub struct GpuVertFormat{
    pub stride:u32,pub attr_offsets:Vec<u32>,pub attr_sizes:Vec<u32>,pub attr_alignments:Vec<u32>}
pub fn vertex_format_pack(format:&mut GpuVertFormat){
    let mut order:Vec<usize>=(0..format.attr_sizes.len()).collect();
    order.sort_by_key(|&i|std::cmp::Reverse(format.attr_alignments.get(i).copied().unwrap_or(1)));
    let mut offset=0u32;
    let mut placed=vec![0u32;
    format.attr_sizes.len()];
    for i in order{
        let a=format.attr_alignments.get(i).copied().unwrap_or(1);
        offset+=padding(offset,a);
        placed[i]=offset;
        offset+=format.attr_sizes[i];
    }
    format.attr_offsets=placed;
    format.stride=offset+padding(offset,4);
}
#[cfg(test)] mod tests{
    use super::*;
    #[test]fn pack(){
        let mut f=GpuVertFormat{
            stride:0,attr_offsets:vec![],attr_sizes:vec![4,12],attr_alignments:vec![1,4]};
        vertex_format_pack(&mut f);
        assert_eq!(f.stride,16);
    }
}
