//! Rust port of `extern/mantaflow/preprocessed/vortexsheet.cpp` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/vortexsheet.cpp";
pub const ORIGINAL_LINES: u32 = 116;
pub const STATUS: &str = "written";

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

#[derive(Clone,Copy,Debug,Default)]
pub struct VortexSheetInfo{pub vorticity:Vec3,pub vorticity_smoothed:Vec3,pub circulation:Vec3,
 pub smoke_amount:f32,pub smoke_particles:f32}
#[derive(Clone,Copy,Debug,Default)] pub struct TurbulenceInfo{pub k:f32,pub epsilon:f32}
#[derive(Clone,Debug,Default)]
pub struct VortexSheetMesh{
 pub name:String,pub nodes:Vec<Vec3>,pub tris:Vec<[usize;3]>,
 pub sheet:Vec<VortexSheetInfo>,pub tex1:Vec<Vec3>,pub tex2:Vec<Vec3>,
 pub turb:Vec<TurbulenceInfo>,pub tex_offset:Vec3,
}
impl VortexSheetMesh{
 pub fn new()->Self{Self{tex_offset:Vec3::ZERO,..Default::default()}} // channels registered in ctor upstream
 pub fn clone_mesh(&self)->Self{let mut c=self.clone();c.name=self.name.clone();c}
 pub fn add_node(&mut self,p:Vec3)->usize{self.nodes.push(p);self.tex1.push(p);
  self.tex2.push(p);self.turb.push(TurbulenceInfo::default());self.nodes.len()-1}
 pub fn add_tri(&mut self,t:[usize;3]){self.tris.push(t);
  self.sheet.push(VortexSheetInfo{smoke_amount:1.0,..Default::default()});}
 fn edge(&self,tri:usize,e:usize)->Vec3{let t=self.tris[tri];
  self.nodes[t[(e+1)%3]]-self.nodes[t[e%3]]}
 pub fn face_area(&self,tri:usize)->f32{self.edge(tri,0).cross(self.edge(tri,1)).norm()*0.5}
 pub fn calc_vorticity(&mut self){
  for tri in 0..self.tris.len(){
   let e0=self.edge(tri,0);let e1=self.edge(tri,1);let _e2=self.edge(tri,2);
   let area=self.face_area(tri).max(1e-12);
   let normal=e0.cross(e1).normalized();
   let info=&mut self.sheet[tri];
   // vorticity strength from circulation per unit area, along face normal
   let mag=info.circulation.dot(normal)/area;
   info.vorticity=normal*mag;
   info.vorticity_smoothed=info.vorticity_smoothed*0.5+info.vorticity*0.5;}}
 pub fn calc_circulation(&mut self){
  for tri in 0..self.tris.len(){
   let e0=self.edge(tri,0);let e1=self.edge(tri,1);let _e2=self.edge(tri,2);
   let area=self.face_area(tri);
   let normal=e0.cross(e1).normalized();
   let info=&mut self.sheet[tri];
   info.circulation=normal*(info.vorticity.dot(normal)*area);}}
 pub fn reset_tex1(&mut self){
  for i in 0..self.nodes.len(){self.tex1[i]=self.nodes[i]+self.tex_offset;}}
 pub fn reset_tex2(&mut self){
  for i in 0..self.nodes.len(){self.tex2[i]=self.nodes[i]+self.tex_offset;}}
 pub fn reinit_tex_coords(&mut self){self.reset_tex1();self.reset_tex2();}
 /// Smooth vorticity over edge-adjacent triangles (one Jacobi pass).
 pub fn smooth_vorticity(&mut self){
  let old:Vec<Vec3>=self.sheet.iter().map(|s|s.vorticity).collect();
  for tri in 0..self.tris.len(){
   let mut sum=old[tri];let mut cnt=1.0f32;
   for (j,t) in self.tris.iter().enumerate(){
    if j!=tri&&t.iter().filter(|n|self.tris[tri].contains(n)).count()>=2{sum=sum+old[j];cnt+=1.0;}}
   self.sheet[tri].vorticity_smoothed=sum/cnt;}}
}
#[cfg(test)] mod tests{use super::*;
 fn tri_mesh()->VortexSheetMesh{let mut m=VortexSheetMesh::new();
  m.add_node(Vec3::ZERO);m.add_node(Vec3::new(2.0,0.0,0.0));m.add_node(Vec3::new(0.0,2.0,0.0));
  m.add_tri([0,1,2]);m}
 #[test] fn circulation_roundtrip(){let mut m=tri_mesh();
  m.sheet[0].vorticity=Vec3::new(0.0,0.0,3.0);m.calc_circulation();
  assert!((m.sheet[0].circulation.z-6.0).abs()<1e-5); // area 2
  m.sheet[0].vorticity=Vec3::ZERO;m.calc_vorticity();
  assert!((m.sheet[0].vorticity.z-3.0).abs()<1e-5);}
 #[test] fn tex_reset(){let mut m=tri_mesh();m.tex_offset=Vec3::splat(1.0);m.reinit_tex_coords();
  assert_eq!(m.tex1[0],Vec3::splat(1.0));assert_eq!(m.tex2[1],Vec3::new(3.0,1.0,1.0));}
}
