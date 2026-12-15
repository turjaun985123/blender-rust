//! Rust port of `extern/mantaflow/preprocessed/vortexsheet.h` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/vortexsheet.h";
pub const ORIGINAL_LINES: u32 = 252;
pub const STATUS: &str = "written-partial: PbClass/Python wrappers and Mesh base/channel registration unported";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn splat(v:f32)->Self{Self::new(v,v,v)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn norm2(self)->f32{self.dot(self)}
 pub fn norm(self)->f32{self.norm2().sqrt()}
 pub fn normalized(self)->Self{let n=self.norm();if n>0.0{self*(1.0/n)}else{Self::ZERO}}
 pub fn is_finite(self)->bool{self.x.is_finite()&&self.y.is_finite()&&self.z.is_finite()}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<f32> for Vec3{type Output=Self;fn mul(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<f32> for Vec3{type Output=Self;fn div(self,s:f32)->Self{self*(1.0/s)}}

#[derive(Clone,Copy,Debug)]
pub struct VortexSheetInfo{pub vorticity:Vec3,pub vorticity_smoothed:Vec3,pub circulation:Vec3,
 pub smoke_amount:f32,pub smoke_particles:f32}
impl Default for VortexSheetInfo{
 fn default()->Self{Self{vorticity:Vec3::ZERO,vorticity_smoothed:Vec3::ZERO,circulation:Vec3::ZERO,
  smoke_amount:1.0,smoke_particles:0.0}}}
#[derive(Clone,Debug,Default)] pub struct VorticityChannel{pub data:Vec<VortexSheetInfo>}
impl VorticityChannel{pub fn clone_channel(&self)->Self{self.clone()}}
#[derive(Clone,Debug,Default)] pub struct TexCoord3Channel{pub data:Vec<Vec3>}
impl TexCoord3Channel{
 pub fn clone_channel(&self)->Self{self.clone()}
 pub fn add_interpol(&mut self,a:usize,b:usize,alpha:f32){
  let v=self.data[a]*(1.0-alpha)+self.data[b]*alpha;self.data.push(v);}
 pub fn merge_with(&mut self,node:usize,delnode:usize,_alpha:f32){
  self.data[node]=(self.data[node]+self.data[delnode])*0.5;}
}
#[derive(Clone,Copy,Debug,Default)] pub struct TurbulenceInfo{pub k:f32,pub epsilon:f32}
impl TurbulenceInfo{
 pub fn interpolated(a:Self,b:Self,alpha:f32)->Self{
  Self{k:(1.0-alpha)*a.k+alpha*b.k,epsilon:(1.0-alpha)*a.epsilon+alpha*b.epsilon}}
}
#[derive(Clone,Debug,Default)] pub struct TurbulenceChannel{pub data:Vec<TurbulenceInfo>}
impl TurbulenceChannel{
 pub fn clone_channel(&self)->Self{self.clone()}
 pub fn add_interpol(&mut self,a:usize,b:usize,alpha:f32){
  let v=TurbulenceInfo::interpolated(self.data[a],self.data[b],alpha);self.data.push(v);}
 pub fn merge_with(&mut self,node:usize,delnode:usize,_alpha:f32){
  self.data[node]=TurbulenceInfo::interpolated(self.data[node],self.data[delnode],0.5);}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum MeshType{TypeVortexSheet}
#[derive(Clone,Debug,Default)]
pub struct VortexSheetMesh{
 pub name:String,pub nodes:Vec<Vec3>,pub tris:Vec<[usize;3]>,
 pub vorticity:VorticityChannel,pub tex1:TexCoord3Channel,pub tex2:TexCoord3Channel,
 pub turb:TurbulenceChannel,pub tex_offset:Vec3,
}
impl VortexSheetMesh{
 pub fn new()->Self{Self::default()}
 pub fn mesh_type(&self)->MeshType{MeshType::TypeVortexSheet}
 pub fn clone_mesh(&self)->Self{self.clone()}
 pub fn sheet(&mut self,i:usize)->&mut VortexSheetInfo{&mut self.vorticity.data[i]}
 pub fn tex1_mut(&mut self,i:usize)->&mut Vec3{&mut self.tex1.data[i]}
 pub fn tex2_mut(&mut self,i:usize)->&mut Vec3{&mut self.tex2.data[i]}
 pub fn turb_mut(&mut self,i:usize)->&mut TurbulenceInfo{&mut self.turb.data[i]}
 pub fn set_reference_tex_offset(&mut self,ref_:Vec3){self.tex_offset=ref_;}
 pub fn add_node(&mut self,p:Vec3)->usize{self.nodes.push(p);
  self.tex1.data.push(p);self.tex2.data.push(p);self.turb.data.push(TurbulenceInfo::default());
  self.nodes.len()-1}
 pub fn add_tri(&mut self,t:[usize;3]){self.tris.push(t);self.vorticity.data.push(VortexSheetInfo::default());}
 pub fn edge(&self,tri:usize,e:usize)->Vec3{
  let t=self.tris[tri];self.nodes[t[(e+1)%3]]-self.nodes[t[e%3]]}
 pub fn face_area(&self,tri:usize)->f32{self.edge(tri,0).cross(self.edge(tri,1)).norm()*0.5}
 pub fn face_normal(&self,tri:usize)->Vec3{self.edge(tri,0).cross(self.edge(tri,1)).normalized()}
 pub fn reset_tex1(&mut self){for (t,n) in self.tex1.data.iter_mut().zip(&self.nodes){*t=*n+self.tex_offset;}}
 pub fn reset_tex2(&mut self){for (t,n) in self.tex2.data.iter_mut().zip(&self.nodes){*t=*n+self.tex_offset;}}
 pub fn reinit_tex_coords(&mut self){self.reset_tex1();self.reset_tex2();}
 pub fn calc_circulation(&mut self){
  for tri in 0..self.tris.len(){
   let area=self.face_area(tri);let n=self.face_normal(tri);
   let info=&mut self.vorticity.data[tri];
   info.circulation=n*(info.vorticity.dot(n)*area);}}
 pub fn calc_vorticity(&mut self){
  for tri in 0..self.tris.len(){
   let area=self.face_area(tri).max(1e-12);let n=self.face_normal(tri);
   let info=&mut self.vorticity.data[tri];
   let mag=info.circulation.dot(n)/area;
   info.vorticity=n*mag;info.vorticity_smoothed=info.vorticity;}}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn channels_interpolate(){let mut c=TexCoord3Channel{data:vec![Vec3::ZERO,Vec3::splat(2.0)]};
  c.add_interpol(0,1,0.5);assert_eq!(c.data[2],Vec3::splat(1.0));
  let mut t=TurbulenceChannel{data:vec![TurbulenceInfo{k:0.0,epsilon:2.0},TurbulenceInfo{k:2.0,epsilon:4.0}]};
  t.merge_with(0,1,0.9);assert_eq!(t.data[0].k,1.0);}
 #[test] fn sheet_area(){let mut m=VortexSheetMesh::new();
  m.add_node(Vec3::ZERO);m.add_node(Vec3::new(1.0,0.0,0.0));m.add_node(Vec3::new(0.0,1.0,0.0));
  m.add_tri([0,1,2]);assert!((m.face_area(0)-0.5).abs()<1e-6);
  m.sheet(0).vorticity=Vec3::new(0.0,0.0,4.0);m.calc_circulation();
  assert!((m.vorticity.data[0].circulation.z-2.0).abs()<1e-6);}
}
