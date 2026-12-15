//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/HeuristicGridDensityProviderFactory.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/HeuristicGridDensityProviderFactory.cpp";
pub const ORIGINAL_LINES: u32 = 66;
pub const STATUS: &str = "written-partial: AverageArea provider (other batch) represented by its cell-size formula input";

pub type Proscenium=[f64;4];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum ProviderKind{AverageArea,Pow23}
/// Upstream builds both providers and keeps the one with smaller cell size
/// (Pow23 only when average-area cell size is strictly greater).
pub fn choose(avg_cell_size:f32,pow23_cell_size:f32)->ProviderKind{
 if avg_cell_size>pow23_cell_size{ProviderKind::Pow23}else{ProviderKind::AverageArea}}
pub fn pow23_cell_size(p:&Proscenium,num_faces:u32)->f32{
 let w=p[1]-p[0];let h=p[3]-p[2];
 ((w*h)/(num_faces.max(1)as f64).powf(2.0/3.0)).sqrt()as f32}
pub fn average_area_cell_size(avg_area:f64,size_factor:f64)->f32{(avg_area.max(0.0)).sqrt()as f32*size_factor as f32}
#[derive(Clone,Copy,Debug)]
pub struct HeuristicFactory{pub size_factor:f64,pub num_faces:u32}
impl HeuristicFactory{
 pub fn new(size_factor:f64,num_faces:u32)->Self{Self{size_factor,num_faces}}
 pub fn new_provider(&self,p:&Proscenium,avg_area:f64)->(ProviderKind,f32){
  let avg=average_area_cell_size(avg_area,self.size_factor);
  let p23=pow23_cell_size(p,self.num_faces);
  match choose(avg,p23){ProviderKind::AverageArea=>(ProviderKind::AverageArea,avg),
   ProviderKind::Pow23=>(ProviderKind::Pow23,p23)}}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn picks_smaller(){assert_eq!(choose(2.0,1.0),ProviderKind::Pow23);
  assert_eq!(choose(1.0,1.0),ProviderKind::AverageArea);}}
