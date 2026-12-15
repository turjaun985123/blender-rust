//! OptiX launch parameters and data-array accessors over stand-ins.
//!
//! Own-word Rust mirror of `intern/cycles/kernel/device/optix/globals.h`;
//! kernel/device logic over stand-ins, constants checked against the original.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/device/optix/globals.h";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";
/// Placeholder globals: in the kernel this is an unused pointer threaded everywhere.
#[derive(Clone,Copy,Debug,Default)]pub struct KernelGlobalsGpu{pub unused:[i32;1]}
pub type KernelGlobals<'a>=&'a KernelGlobalsGpu;
#[derive(Clone,Debug,Default)]
pub struct KernelParamsOptix<T>{
  pub path_index_array:Vec<i32>,pub render_buffer:Vec<f32>,
  pub shader_eval_cache_miss:Vec<u32>,pub shader_eval_offset:i32,
  pub num_tiles:i32,pub max_tile_work_size:i32,
  pub data:T,pub data_arrays:Vec<(&'static str,Vec<f32>)>,
  pub has_integrator_state:bool,pub has_osl_colorsystem:bool}
impl<T> KernelParamsOptix<T>{
  pub fn kernel_data(&self)->&T{&self.data}
  pub fn kernel_data_array(&self,name:&str)->Option<&[f32]>{
    self.data_arrays.iter().find(|(n,_)|*n==name).map(|(_,v)|v.as_slice())}
  pub fn kernel_data_fetch(&self,name:&str,index:usize)->Option<f32>{
    self.kernel_data_array(name).and_then(|a|a.get(index).copied())}
  pub fn tile_work(&self)->i64{self.num_tiles as i64*self.max_tile_work_size as i64}}
pub const PARAMS_IN_CONSTANT_MEMORY:bool=true;
pub const SHADER_DESCRIPTOR:&str="optix launch params in constant memory: path indices, render buffer, shader-eval cache, tile counts, kernel data plus named data arrays, integrator state, optional OSL colorsystem";
#[cfg(test)]mod tests{use super::*;
#[test]fn fetch(){let mut p=KernelParamsOptix{data:42,num_tiles:4,max_tile_work_size:8,..Default::default()};
p.data_arrays.push(("tri_verts",vec![1.0,2.0]));assert_eq!(p.kernel_data_fetch("tri_verts",1),Some(2.0));
assert_eq!(p.kernel_data_fetch("missing",0),None);assert_eq!(p.tile_work(),32);}}
