//! Rust port of `source/blender/freestyle/intern/view_map/AverageAreaGridDensityProvider.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/AverageAreaGridDensityProvider.cpp";
pub const ORIGINAL_LINES: u32 = 129;
pub const STATUS: &str = "written-partial: OccluderSource as area stand-in";
pub type Real=f64;
#[derive(Clone,Debug,Default)] pub struct OccluderSource{pub polygon_areas:Vec<Real>,pub proscenium:[Real;4]}
pub trait GridDensityProvider{fn cell_size(&self)->Real;fn cells_x(&self)->u32;fn cells_y(&self)->u32;fn origin(&self)->[Real;2];}
fn dims(proscenium:[Real;4],cell:Real)->(u32,u32){let w=(proscenium[1]-proscenium[0]).abs();let h=(proscenium[3]-proscenium[2]).abs();(((w/cell).ceil() as u32).max(1),((h/cell).ceil() as u32).max(1))}

#[derive(Clone,Debug)] pub struct AverageAreaGridDensityProvider{pub size_factor:Real,proscenium:[Real;4],cell:Real,cx:u32,cy:u32}
impl AverageAreaGridDensityProvider{pub fn new(source:&OccluderSource,proscenium:[Real;4],size_factor:Real)->Self{let mut s=Self{size_factor,proscenium,cell:1.0,cx:1,cy:1};s.initialize(source,proscenium,size_factor);s}
 pub fn initialize(&mut self,source:&OccluderSource,proscenium:[Real;4],size_factor:Real){self.proscenium=proscenium;self.size_factor=size_factor;
  let avg=if source.polygon_areas.is_empty(){1.0}else{source.polygon_areas.iter().sum::<Real>()/source.polygon_areas.len() as Real};
  self.cell=(avg.max(1e-12).sqrt()*size_factor).max(1e-9);let d=dims(proscenium,self.cell);self.cx=d.0;self.cy=d.1;}}
impl GridDensityProvider for AverageAreaGridDensityProvider{fn cell_size(&self)->Real{self.cell}fn cells_x(&self)->u32{self.cx}fn cells_y(&self)->u32{self.cy}fn origin(&self)->[Real;2]{[self.proscenium[0],self.proscenium[2]]}}
pub struct AverageAreaGridDensityProviderFactory{pub size_factor:Real}
impl AverageAreaGridDensityProviderFactory{pub fn new_provider(&self,source:&OccluderSource,proscenium:[Real;4])->Box<AverageAreaGridDensityProvider>{Box::new(AverageAreaGridDensityProvider::new(source,proscenium,self.size_factor))}}
#[cfg(test)] mod tests{use super::*;#[test] fn avg(){let src=OccluderSource{polygon_areas:vec![100.0,100.0],proscenium:[0.0;4]};let p=AverageAreaGridDensityProvider::new(&src,[0.0,100.0,0.0,100.0],1.0);assert_eq!(p.cell_size(),10.0);}}
