//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/SphericalGrid.cpp` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/SphericalGrid.cpp";
pub const ORIGINAL_LINES: u32 = 235;
pub const STATUS: &str = "written-partial: ray/polygon occlusion test simplified to depth-ordered candidate scan";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

pub const EPSILON:f64=1.0e-06;
#[derive(Clone,Debug,Default)]
pub struct Polygon{pub vertices:Vec<Vec3>,pub normal:Vec3,pub shape:Option<usize>}
impl Polygon{pub fn bbox(&self)->(Vec3,Vec3){let mut lo=[f64::INFINITY;3];let mut hi=[f64::NEG_INFINITY;3];
 for v in &self.vertices{for i in 0..3{lo[i]=lo[i].min(v[i]);hi[i]=hi[i].max(v[i]);}}(lo,hi)}}
#[derive(Clone,Debug)]
pub struct OccluderData{pub poly:Polygon,pub shallowest:f64,pub deepest:f64}
impl OccluderData{pub fn new(poly:Polygon)->Self{
 let d:Vec<f64>=poly.vertices.iter().map(|v|norm3(*v)).collect();
 Self{shallowest:d.iter().cloned().fold(f64::INFINITY,f64::min),
      deepest:d.iter().cloned().fold(f64::NEG_INFINITY,f64::max),poly}}}
#[derive(Clone,Debug,Default)]pub struct Cell{pub boundary:[f64;4],pub occluders:Vec<usize>}
impl Cell{pub fn set_dimensions(&mut self,x:f64,y:f64,sx:f64,sy:f64){
 self.boundary=[x-EPSILON,x+sx+EPSILON,y-EPSILON,y+sy+EPSILON];}}
#[derive(Clone,Debug)]
pub struct SphericalGrid{pub cells:Vec<Cell>,pub occluders:Vec<OccluderData>,
 pub cells_x:u32,pub cells_y:u32,pub cell_size:f32,pub cell_origin:[f32;2],
 pub viewpoint:Vec3,pub enable_qi:bool,pub orthographic:bool}
impl SphericalGrid{
 pub fn new(cells_x:u32,cells_y:u32,cell_size:f32,origin:[f32;2],viewpoint:Vec3,enable_qi:bool)->Self{
  let mut cells=Vec::new();
  for y in 0..cells_y{for x in 0..cells_x{let mut c=Cell::default();
   c.set_dimensions(origin[0]as f64+x as f64*cell_size as f64,origin[1]as f64+y as f64*cell_size as f64,
    cell_size as f64,cell_size as f64);cells.push(c);}}
  Self{cells,occluders:Vec::new(),cells_x,cells_y,cell_size,cell_origin:origin,viewpoint,enable_qi,orthographic:false}}
 pub fn cell_coordinates(&self,point:Vec3)->(u32,u32){
  let x=((point[0]-self.cell_origin[0]as f64).max(0.0)/self.cell_size as f64).floor()as u32;
  let y=((point[1]-self.cell_origin[1]as f64).max(0.0)/self.cell_size as f64).floor()as u32;
  (x.min(self.cells_x.saturating_sub(1)),y.min(self.cells_y.saturating_sub(1)))}
 pub fn insert_occluder(&mut self,data:OccluderData)->bool{
  let idx=self.occluders.len();let(lo,hi)=data.poly.bbox();self.occluders.push(data);
  let mut inserted=false;
  for cell in &mut self.cells{
   if hi[0]>=cell.boundary[0]&&lo[0]<=cell.boundary[1]&&hi[1]>=cell.boundary[2]&&lo[1]<=cell.boundary[3]{
    cell.occluders.push(idx);inserted=true;}}
  inserted}
 pub fn distribute_polygons(&mut self,polys:Vec<Polygon>){
  for p in polys{self.insert_occluder(OccluderData::new(p));}
  self.reorganize_cells();}
 pub fn reorganize_cells(&mut self){
  let occ=&self.occluders;
  for cell in &mut self.cells{cell.occluders.sort_by(|a,b|
   occ[*a].shallowest.partial_cmp(&occ[*b].shallowest).unwrap_or(std::cmp::Ordering::Equal));}}
 pub fn orthographic_projection(&self)->bool{self.orthographic}
}
/// Iterator over occluders in target cell, split before/after target depth.
#[derive(Clone,Debug)]
pub struct GridIterator{pub candidates:Vec<usize>,pub pos:usize,pub target_depth:f64,
 pub found_occludee:bool,pub occludee_depth:f64,pub epsilon:f64}
impl GridIterator{
 pub fn new(grid:&SphericalGrid,target:Vec3)->Self{
  let(x,y)=grid.cell_coordinates(target);
  let cell=&grid.cells[(y*grid.cells_x+x)as usize];
  Self{candidates:cell.occluders.clone(),pos:0,target_depth:norm3(target),
   found_occludee:false,occludee_depth:0.0,epsilon:EPSILON}}
 pub fn init_before_target(&mut self){self.pos=0;}
 pub fn init_after_target(&mut self,grid:&SphericalGrid){
  self.pos=self.candidates.iter().position(|i|grid.occluders[*i].deepest>self.target_depth)
   .unwrap_or(self.candidates.len());}
 pub fn valid_before_target(&self,grid:&SphericalGrid)->bool{
  self.candidates.get(self.pos).map_or(false,|i|grid.occluders[*i].shallowest<self.target_depth-self.epsilon)}
 pub fn valid_after_target(&self,grid:&SphericalGrid)->bool{
  self.candidates.get(self.pos).map_or(false,|i|grid.occluders[*i].deepest>self.target_depth+self.epsilon)}
 pub fn next_occluder(&mut self){self.pos+=1;}
 pub fn next_occludee(&mut self){self.pos+=1;}
 pub fn current(&self)->Option<usize>{self.candidates.get(self.pos).copied()}
 pub fn report_depth(&mut self,origin:Vec3,u:Vec3,t:f64){
  let depth=norm3(add3(origin,scale3(u,t)));
  if depth>self.target_depth{self.mark_current_occludee_candidate(depth);}}
 pub fn mark_current_occludee_candidate(&mut self,depth:f64){
  if !self.found_occludee||depth<self.occludee_depth{self.found_occludee=true;self.occludee_depth=depth;}}
 pub fn test_occluder(&self,grid:&SphericalGrid,want_occludee:bool)->bool{
  match self.current(){None=>false,Some(i)=>{
   let o=&grid.occluders[i];
   if want_occludee{o.deepest>self.target_depth}else{o.shallowest<self.target_depth}}}}}
pub fn spherical_projection(m:Vec3)->Vec3{
 let sign=if m[2].is_sign_negative(){-1.0}else{1.0};
 [(sign*m[0]).atan2(m[2].abs()),(sign*m[1]).atan2(m[2].abs()),norm3(m)]}
#[cfg(test)]mod tests{use super::*;
 #[test]fn grid_insert_and_iterate(){
  let mut g=SphericalGrid::new(2,2,1.0,[0.0,0.0],[0.0;3],true);
  g.distribute_polygons(vec![Polygon{vertices:vec![[0.1,0.1,1.0],[0.2,0.2,1.0]],..Default::default()}]);
  assert_eq!(g.cell_coordinates([0.5,1.5,0.0]),(0,1));
  let it=GridIterator::new(&g,[0.1,0.1,2.0]);assert_eq!(it.current(),Some(0));
  assert!(it.valid_before_target(&g));}}
