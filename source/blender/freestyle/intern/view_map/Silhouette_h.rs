//! Rust equivalent of upstream Blender file `source/blender/freestyle/intern/view_map/Silhouette.h` (Freestyle view map).
//! Self-contained, index-based stand-in types; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/view_map/Silhouette.h";
pub const ORIGINAL_LINES: u32 = 1931;
pub const STATUS: &str = "written-partial: pointer graph (SVertex/FEdge/SShape/ViewVertex) as index arenas; local density/depth image sampling omitted";

pub type Vec2=[f64;2]; pub type Vec3=[f64;3];
pub fn sub3(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn add3(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn scale3(a:Vec3,s:f64)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn dot3(a:Vec3,b:Vec3)->f64{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn norm3(a:Vec3)->f64{dot3(a,a).sqrt()}
pub fn normalize3(a:Vec3)->Vec3{let n=norm3(a); if n==0.0{a}else{scale3(a,1.0/n)}}
pub fn cross3(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn dist2(a:Vec2,b:Vec2)->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)).sqrt()}

#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)]pub struct Id{pub first:i64,pub second:i64}
#[derive(Clone,Debug,Default)]
pub struct SVertex{pub id:Id,pub point3d:Vec3,pub point2d:Vec3,pub shape:Option<usize>,
 pub view_vertex:Option<usize>,pub normals:Vec<Vec3>,pub fedges:Vec<usize>,
 pub curvature_fredo:f64,pub direction_fredo:Vec2,pub userdata:Option<usize>}
impl SVertex{
 pub fn new(p3:Vec3,id:Id)->Self{Self{id,point3d:p3,..Default::default()}}
 pub fn duplicate(&self)->Self{self.clone()}
 pub fn x(&self)->f64{self.point3d[0]}pub fn y(&self)->f64{self.point3d[1]}pub fn z(&self)->f64{self.point3d[2]}
 pub fn projected_x(&self)->f64{self.point2d[0]}pub fn projected_y(&self)->f64{self.point2d[1]}pub fn projected_z(&self)->f64{self.point2d[2]}
 pub fn add_normal(&mut self,n:Vec3){if !self.normals.contains(&n){self.normals.push(n);}}
 pub fn normal(&self)->Vec3{let mut s=[0.0;3];for n in &self.normals{s=add3(s,*n);}normalize3(s)}
 pub fn add_fedge(&mut self,e:usize){if !self.fedges.contains(&e){self.fedges.push(e);}}
 pub fn remove_fedge(&mut self,e:usize){self.fedges.retain(|x|*x!=e);}
 pub fn replace_fedge(&mut self,old:usize,new:usize){for x in &mut self.fedges{if *x==old{*x=new;}}}
 pub fn fedge(&self)->Option<usize>{self.fedges.first().copied()}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]pub enum EdgeKind{Sharp,Smooth}
#[derive(Clone,Debug)]
pub struct FEdge{pub a:usize,pub b:usize,pub id:Id,pub nature:u32,pub next:Option<usize>,pub previous:Option<usize>,
 pub view_edge:Option<usize>,pub occluders:Vec<Vec<Vec3>>,pub a_face:Vec<Vec3>,
 pub occludee_intersection:Vec3,pub occludee_empty:bool,pub smooth:bool,pub in_image:bool,pub temporary:bool,
 pub kind:EdgeKind,pub normal_a:Vec3,pub normal_b:Vec3,pub a_material:u32,pub b_material:u32,
 pub a_face_mark:bool,pub b_face_mark:bool,pub has_visibility_point:bool,
 pub visibility_a:Vec3,pub visibility_b:Vec3,pub face:Option<usize>,pub time_stamp:u32}
impl Default for FEdge{fn default()->Self{Self{a:0,b:0,id:Id::default(),nature:0,next:None,previous:None,
 view_edge:None,occluders:Vec::new(),a_face:Vec::new(),occludee_intersection:[0.0;3],occludee_empty:true,
 smooth:false,in_image:false,temporary:false,kind:EdgeKind::Sharp,normal_a:[0.0;3],normal_b:[0.0;3],
 a_material:0,b_material:0,a_face_mark:false,b_face_mark:false,has_visibility_point:false,
 visibility_a:[0.0;3],visibility_b:[0.0;3],face:None,time_stamp:0}}}
impl FEdge{
 pub fn new(a:usize,b:usize)->Self{Self{a,b,..Default::default()}}
 pub fn sharp(a:usize,b:usize)->Self{Self::new(a,b)}
 pub fn smooth_edge(a:usize,b:usize)->Self{let mut e=Self::new(a,b);e.kind=EdgeKind::Smooth;e.smooth=true;e}
 pub fn duplicate(&self)->Self{self.clone()}
 pub fn vertex(&self,i:usize)->usize{if i==0{self.a}else{self.b}}
 pub fn invisibility(&self)->i32{self.occluders.len()as i32}
 pub fn qi(&self)->i32{self.invisibility()}
 pub fn occluders_empty(&self)->bool{self.occluders.is_empty()}
 pub fn occluders_size(&self)->i32{self.occluders.len()as i32}
 pub fn add_occluder(&mut self,p:Vec<Vec3>){self.occluders.push(p);}
 pub fn center3d(&self,vs:&[SVertex])->Vec3{scale3(add3(vs[self.a].point3d,vs[self.b].point3d),0.5)}
 pub fn center2d(&self,vs:&[SVertex])->Vec3{scale3(add3(vs[self.a].point2d,vs[self.b].point2d),0.5)}
 pub fn length2d(&self,vs:&[SVertex])->f64{let a=vs[self.a].point2d;let b=vs[self.b].point2d;dist2([a[0],a[1]],[b[0],b[1]])}
 pub fn orientation2d(&self,vs:&[SVertex])->Vec3{normalize3(sub3(vs[self.b].point2d,vs[self.a].point2d))}
 pub fn orientation3d(&self,vs:&[SVertex])->Vec3{normalize3(sub3(vs[self.b].point3d,vs[self.a].point3d))}
 pub fn z_discontinuity(&self,vs:&[SVertex])->f64{(vs[self.a].point2d[2]-vs[self.b].point2d[2]).abs()}
 pub fn common_vertex(e1:&FEdge,e2:&FEdge)->Option<usize>{
  for x in[e1.a,e1.b]{if x==e2.a||x==e2.b{return Some(x);}}None}
 pub fn min2d(&self,vs:&[SVertex])->usize{if vs[self.a].point2d[0]<=vs[self.b].point2d[0]{self.a}else{self.b}}
 pub fn max2d(&self,vs:&[SVertex])->usize{if vs[self.a].point2d[0]>=vs[self.b].point2d[0]{self.a}else{self.b}}}
/// Iterator over the two vertices of an FEdge (SVertexIterator).
#[derive(Clone,Copy,Debug)]
pub struct SVertexIterator{pub edge:(usize,usize),pub pos:Option<usize>}
impl SVertexIterator{
 pub fn begin(edge:(usize,usize))->Self{Self{edge,pos:Some(0)}}
 pub fn end(edge:(usize,usize))->Self{Self{edge,pos:None}}
 pub fn is_begin(&self)->bool{self.pos==Some(0)}pub fn is_end(&self)->bool{self.pos.is_none()}
 pub fn current(&self)->Option<usize>{self.pos.map(|i|if i==0{self.edge.0}else{self.edge.1})}
 pub fn increment(&mut self)->i32{match self.pos{Some(0)=>{self.pos=Some(1);0}Some(_)=>{self.pos=None;0}None=>-1}}
 pub fn decrement(&mut self)->i32{match self.pos{Some(0)=>-1,Some(_)=>{self.pos=Some(0);0}None=>{self.pos=Some(1);0}}}
 pub fn t(&self)->f32{match self.pos{Some(0)=>0.0,Some(_)=>1.0,None=>1.0}}
 pub fn u(&self)->f32{self.t()}}
#[derive(Clone,Debug,Default)]
pub struct SShape{pub id:Id,pub name:String,pub library_path:String,pub importance:f32,
 pub vertices:Vec<SVertex>,pub edges:Vec<FEdge>,pub chains:Vec<usize>,
 pub materials:Vec<u32>,pub view_shape:Option<usize>,pub bbox_min:Vec3,pub bbox_max:Vec3}
impl SShape{
 pub fn add_edge(&mut self,e:FEdge)->usize{let i=self.edges.len();
  if e.a<self.vertices.len(){self.vertices[e.a].add_fedge(i);}
  if e.b<self.vertices.len(){self.vertices[e.b].add_fedge(i);}
  self.edges.push(e);i}
 pub fn add_chain(&mut self,head:usize){self.chains.push(head);}
 pub fn create_svertex(&mut self,p3:Vec3,p2:Vec3,id:Id)->usize{
  let mut v=SVertex::new(p3,id);v.point2d=p2;self.vertices.push(v);self.vertices.len()-1}
 pub fn compute_bbox(&mut self){
  if self.vertices.is_empty(){return;}
  let mut lo=self.vertices[0].point3d;let mut hi=lo;
  for v in &self.vertices{for i in 0..3{lo[i]=lo[i].min(v.point3d[i]);hi[i]=hi[i].max(v.point3d[i]);}}
  self.bbox_min=lo;self.bbox_max=hi;}
 /// Split edge at parameters (sorted, in (0,1)); returns new edge indices.
 /// Interpolates 3D/2D points; new Id second component increments.
 pub fn split_edge(&mut self,edge:usize,params:&[f64])->Vec<usize>{
  let orig=self.edges[edge].clone();
  let mut ts:Vec<f64>=params.iter().cloned().filter(|t|*t>0.0&&*t<1.0).collect();
  ts.sort_by(|a,b|a.partial_cmp(b).unwrap());
  let mut points=vec![orig.a];
  for t in &ts{
   let a=&self.vertices[orig.a];let b=&self.vertices[orig.b];
   let p3=add3(a.point3d,scale3(sub3(b.point3d,a.point3d),*t));
   let p2=add3(a.point2d,scale3(sub3(b.point2d,a.point2d),*t));
   points.push(self.create_svertex(p3,p2,self.vertices[orig.b].id));}
  points.push(orig.b);
  let mut new_edges=Vec::new();
  for w in points.windows(2){
   let mut e=orig.clone();e.a=w[0];e.b=w[1];e.id.second=orig.id.second+1;
   new_edges.push(self.add_edge(e));}
  new_edges}
 pub fn split_edge_in2(&mut self,edge:usize,new_vertex:usize)->usize{
  let orig=self.edges[edge].clone();
  self.edges[edge].b=new_vertex;
  let mut e=orig;e.a=new_vertex;e.id.second+=1;self.add_edge(e)}
 pub fn remove_edge(&mut self,edge:usize){
  let(a,b)=(self.edges[edge].a,self.edges[edge].b);
  if a<self.vertices.len(){self.vertices[a].remove_fedge(edge);}
  if b<self.vertices.len(){self.vertices[b].remove_fedge(edge);}
  self.chains.retain(|c|*c!=edge);}
}
#[cfg(test)]mod tests{use super::*;
 #[test]fn split_and_common(){let mut s=SShape::default();
  let a=s.create_svertex([0.0,0.0,0.0],[0.0,0.0,0.0],Id::default());
  let b=s.create_svertex([2.0,0.0,0.0],[2.0,0.0,0.0],Id::default());
  let e=s.add_edge(FEdge::new(a,b));
  let parts=s.split_edge(e,&[0.5]);assert_eq!(parts.len(),2);
  assert_eq!(s.vertices[s.edges[parts[0]].b].point3d,[1.0,0.0,0.0]);
  assert_eq!(FEdge::common_vertex(&s.edges[parts[0]],&s.edges[parts[1]]),Some(s.edges[parts[0]].b));}}
