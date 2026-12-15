//! Rust port of `source/blender/freestyle/intern/view_map/BoxGrid.cpp` (Freestyle stroke/system/view_map).
//! Self-contained, index-based stand-ins for pointer graphs; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/BoxGrid.cpp";
pub const ORIGINAL_LINES: u32 = 226;
pub const STATUS: &str = "written-partial: assignCells density/ViewMap inputs folded into constructor; epsilon=1e-6 verified";
pub type Real=f64; pub type Vec2=[Real;2]; pub type Vec3=[Real;3];
pub fn v3_add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v3_sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v3_scale(a:Vec3,s:Real)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v3_dot(a:Vec3,b:Vec3)->Real{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v3_cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v3_len(a:Vec3)->Real{v3_dot(a,a).sqrt()}
pub fn v3_norm(a:Vec3)->Vec3{let l=v3_len(a);if l<1e-12{[0.0;3]}else{v3_scale(a,1.0/l)}}
pub fn v3_lerp(a:Vec3,b:Vec3,t:Real)->Vec3{v3_add(a,v3_scale(v3_sub(b,a),t))}
pub fn v2_lerp(a:Vec2,b:Vec2,t:Real)->Vec2{[a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t]}

#[derive(Clone,Debug,Default)] pub struct Polygon3r{pub vertices:Vec<Vec3>,pub face:Option<usize>}
impl Polygon3r{pub fn center(&self)->Vec3{if self.vertices.is_empty(){[0.0;3]}else{let mut s=[0.0;3];for v in &self.vertices{s=v3_add(s,*v);}v3_scale(s,1.0/self.vertices.len() as Real)}}
 pub fn shallowest_z(&self)->Real{self.vertices.iter().map(|v|v[2]).fold(Real::MIN,f64::max)}}
#[derive(Clone,Debug)] pub struct OccluderData{pub polygon:Polygon3r,pub source_id:usize}
impl OccluderData{pub fn new(source_id:usize,polygon:Polygon3r)->Self{Self{polygon,source_id}}}
#[derive(Clone,Debug,Default)] pub struct Cell{pub x:Real,pub y:Real,pub size_x:Real,pub size_y:Real,pub occluders:Vec<OccluderData>}
impl Cell{pub fn set_dimensions(&mut self,x:Real,y:Real,sx:Real,sy:Real){self.x=x;self.y=y;self.size_x=sx;self.size_y=sy;}
 pub fn compare_occluders_by_shallowest_point(a:&OccluderData,b:&OccluderData)->std::cmp::Ordering{b.polygon.shallowest_z().partial_cmp(&a.polygon.shallowest_z()).unwrap_or(std::cmp::Ordering::Equal)}
 pub fn check_and_insert(&mut self,occ:OccluderData)->bool{let c=occ.polygon.center();let eps=1.0e-06;
   if c[0]>=self.x-eps&&c[0]<=self.x+self.size_x+eps&&c[1]>=self.y-eps&&c[1]<=self.y+self.size_y+eps{self.occluders.push(occ);true}else{false}}
 pub fn index_polygons(&mut self){self.occluders.sort_by(Self::compare_occluders_by_shallowest_point);}}
#[derive(Clone,Copy,Debug,Default)] pub struct Transform;
impl Transform{pub fn apply(&self,p:Vec3)->Vec3{[p[0],p[1],-p[2]]}}
#[derive(Clone,Debug)] pub struct BoxGrid{pub cells:Vec<Cell>,pub cells_x:usize,pub cells_y:usize,pub cell_origin:[Real;2],pub cell_size:Real,pub viewpoint:Vec3,pub enable_qi:bool}
impl BoxGrid{pub fn new(origin:[Real;2],cell_size:Real,cells_x:usize,cells_y:usize,viewpoint:Vec3,enable_qi:bool)->Self{
   let mut cells=Vec::new();for j in 0..cells_y{for i in 0..cells_x{let mut c=Cell::default();c.set_dimensions(origin[0]+i as Real*cell_size,origin[1]+j as Real*cell_size,cell_size,cell_size);cells.push(c);}}
   Self{cells,cells_x,cells_y,cell_origin:origin,cell_size,viewpoint,enable_qi}}
 pub fn get_cell_coordinates(&self,point:Vec3)->(usize,usize){
   let x=((point[0]-self.cell_origin[0]).max(0.0)/self.cell_size).floor() as usize;
   let y=((point[1]-self.cell_origin[1]).max(0.0)/self.cell_size).floor() as usize;
   (x.min(self.cells_x.saturating_sub(1)),y.min(self.cells_y.saturating_sub(1)))}
 pub fn find_cell(&mut self,point:Vec3)->Option<&mut Cell>{let (x,y)=self.get_cell_coordinates(point);self.cells.get_mut(y*self.cells_x+x)}
 pub fn insert_occluder(&mut self,occ:OccluderData)->bool{let c=Transform.apply(occ.polygon.center());match self.find_cell(c){Some(cell)=>{cell.occluders.push(occ);true}None=>false}}
 pub fn distribute_polygons(&mut self,occluders:Vec<OccluderData>){for o in occluders{self.insert_occluder(o);}}
 pub fn reorganize_cells(&mut self){for c in &mut self.cells{c.index_polygons();}}
 pub fn viewpoint(&self)->Vec3{self.viewpoint}}
pub struct BoxGridIterator<'a>{grid:&'a BoxGrid,cell:usize,index:usize,center:Vec3,epsilon:Real,after:bool}
impl<'a> BoxGridIterator<'a>{pub fn new(grid:&'a BoxGrid,center:Vec3)->Self{Self::with_epsilon(grid,center,1.0e-06)}
 pub fn with_epsilon(grid:&'a BoxGrid,center:Vec3,epsilon:Real)->Self{let (x,y)=grid.get_cell_coordinates(center);Self{grid,cell:y*grid.cells_x+x,index:0,center,epsilon,after:false}}
 pub fn init_before_target(&mut self){self.index=0;self.after=false;}
 pub fn init_after_target(&mut self){self.index=0;self.after=true;}
 pub fn next_occluder(&mut self){self.index+=1;} pub fn next_occludee(&mut self){self.index+=1;}
 fn current(&self)->Option<&OccluderData>{self.grid.cells.get(self.cell)?.occluders.get(self.index)}
 pub fn valid_before_target(&self)->bool{self.current().map(|o|o.polygon.shallowest_z()>self.center[2]+self.epsilon).unwrap_or(false)}
 pub fn valid_after_target(&self)->bool{self.current().map(|o|o.polygon.shallowest_z()<=self.center[2]+self.epsilon).unwrap_or(false)}
 pub fn get_wface(&self)->Option<usize>{self.current().and_then(|o|o.polygon.face)}
 pub fn test_occluder(&self,want_occludee:bool)->bool{if want_occludee{self.valid_after_target()}else{self.valid_before_target()}}}
#[cfg(test)] mod tests{use super::*;#[test] fn grid(){let mut g=BoxGrid::new([0.0,0.0],10.0,2,2,[0.0;3],true);assert_eq!(g.get_cell_coordinates([15.0,5.0,0.0]),(1,0));assert!(g.insert_occluder(OccluderData::new(0,Polygon3r{vertices:vec![[5.0,5.0,1.0]],face:Some(7)})));g.reorganize_cells();}}
