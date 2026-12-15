//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Pow23GridDensityProvider.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Pow23GridDensityProvider.cpp";
pub const ORIGINAL_LINES: u32 = 106;
pub const STATUS: &str = "written";

pub type Proscenium=[f64;4];
#[derive(Clone,Copy,Debug,Default)]
pub struct GridDensity{pub cells_x:u32,pub cells_y:u32,pub cell_size:f32,pub cell_origin:[f32;2]}
pub const SAFETY_ZONE:f64=0.1;
/// cellArea = W*H / numFaces^(2/3); cellSize = sqrt(cellArea);
/// cells cover proscenium plus 10% safety zone, origin centred.
pub fn initialize(p:&Proscenium,num_faces:u32)->GridDensity{
 let w=p[1]-p[0];let h=p[3]-p[2];
 let cell_area=w*h/(num_faces.max(1)as f64).powf(2.0/3.0);
 let cell_size=cell_area.sqrt();
 let mut cells_x=(w/cell_size).ceil()as u32;
 let mut cells_y=(h/cell_size).ceil()as u32;
 if (cells_x as f64)*cell_size<w*(1.0+SAFETY_ZONE){cells_x=(w*(1.0+SAFETY_ZONE)/cell_size).ceil()as u32;}
 if (cells_y as f64)*cell_size<h*(1.0+SAFETY_ZONE){cells_y=(h*(1.0+SAFETY_ZONE)/cell_size).ceil()as u32;}
 GridDensity{cells_x,cells_y,cell_size:cell_size as f32,
  cell_origin:[(((p[0]+p[1])/2.0)-(cells_x as f64/2.0)*cell_size)as f32,
               (((p[2]+p[3])/2.0)-(cells_y as f64/2.0)*cell_size)as f32]}}
#[derive(Clone,Copy,Debug)]
pub struct Pow23Provider{pub density:GridDensity,pub num_faces:u32}
impl Pow23Provider{
 pub fn from_proscenium(p:&Proscenium,num_faces:u32)->Self{Self{density:initialize(p,num_faces),num_faces}}
 pub fn from_bbox(min:[f64;3],max:[f64;3],num_faces:u32)->Self{
  Self::from_proscenium(&[min[0],max[0],min[1],max[1]],num_faces)}}
#[derive(Clone,Copy,Debug)]pub struct Pow23Factory{pub num_faces:u32}
impl Pow23Factory{pub fn new(num_faces:u32)->Self{Self{num_faces}}
 pub fn new_provider(&self,p:&Proscenium)->Pow23Provider{Pow23Provider::from_proscenium(p,self.num_faces)}}
#[cfg(test)]mod tests{use super::*;
 #[test]fn pow23_sizing(){let d=initialize(&[0.0,8.0,0.0,8.0],64);
  // 64^(2/3)=16, cellArea=4, cellSize=2; safety zone forces 5x5 cells.
  assert_eq!(d.cell_size,2.0);assert_eq!((d.cells_x,d.cells_y),(5,5));assert_eq!(d.cell_origin,[-1.0,-1.0]);}}
