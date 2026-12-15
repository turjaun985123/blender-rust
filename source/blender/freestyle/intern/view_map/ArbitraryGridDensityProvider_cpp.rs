//! Rust port of `source/blender/freestyle/intern/view_map/ArbitraryGridDensityProvider.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/ArbitraryGridDensityProvider.cpp";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written-partial: OccluderSource as stand-in";
pub type Real=f64;
#[derive(Clone,Debug,Default)] pub struct OccluderSource{pub polygon_areas:Vec<Real>,pub proscenium:[Real;4]}
pub trait GridDensityProvider{fn cell_size(&self)->Real;fn cells_x(&self)->u32;fn cells_y(&self)->u32;fn origin(&self)->[Real;2];}
fn dims(proscenium:[Real;4],cell:Real)->(u32,u32){let w=(proscenium[1]-proscenium[0]).abs();let h=(proscenium[3]-proscenium[2]).abs();(((w/cell).ceil() as u32).max(1),((h/cell).ceil() as u32).max(1))}

#[derive(Clone,Debug)] pub struct ArbitraryGridDensityProvider{pub num_cells:u32,proscenium:[Real;4],cell:Real,cx:u32,cy:u32}
impl ArbitraryGridDensityProvider{pub fn new(source:&OccluderSource,proscenium:[Real;4],num_cells:u32)->Self{let mut s=Self{num_cells:num_cells.max(1),proscenium,cell:1.0,cx:1,cy:1};s.initialize(proscenium);let _=source;s}
 pub fn initialize(&mut self,proscenium:[Real;4]){self.proscenium=proscenium;let w=(proscenium[1]-proscenium[0]).abs().max(1e-9);let h=(proscenium[3]-proscenium[2]).abs().max(1e-9);
  self.cell=((w*h)/self.num_cells as Real).sqrt();let d=dims(proscenium,self.cell);self.cx=d.0;self.cy=d.1;}}
impl GridDensityProvider for ArbitraryGridDensityProvider{fn cell_size(&self)->Real{self.cell}fn cells_x(&self)->u32{self.cx}fn cells_y(&self)->u32{self.cy}fn origin(&self)->[Real;2]{[self.proscenium[0],self.proscenium[2]]}}
pub struct ArbitraryGridDensityProviderFactory{pub num_cells:u32}
impl ArbitraryGridDensityProviderFactory{pub fn new_provider(&self,source:&OccluderSource,proscenium:[Real;4])->Box<ArbitraryGridDensityProvider>{Box::new(ArbitraryGridDensityProvider::new(source,proscenium,self.num_cells))}}
#[cfg(test)] mod tests{use super::*;#[test] fn cells(){let p=ArbitraryGridDensityProvider::new(&OccluderSource::default(),[0.0,100.0,0.0,100.0],100);assert_eq!(p.cells_x(),10);}}
