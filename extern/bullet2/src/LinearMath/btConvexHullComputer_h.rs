//! Rust port of Bullet LinearMath `btConvexHullComputer.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btConvexHullComputer.h";
pub const ORIGINAL_LINES: u32 = 102;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f64,pub y:f64,pub z:f64}
impl Vec3{
 pub fn new(x:f64,y:f64,z:f64)->Self{Self{x,y,z}}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn scale(self,s:f64)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f64{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->f64{self.dot(self)}
 pub fn length(self)->f64{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>0.0{self.scale(1.0/l)}else{Self::default()}}
}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct HullFace{pub vertices:[usize;3],pub neighbors:[i32;3]}
/// btConvexHullComputer: owns computed vertices/edges/faces.
#[derive(Clone,Debug,Default)]
pub struct BtConvexHullComputer{
 pub vertices:Vec<Vec3>,pub edges:Vec<(usize,usize)>,pub faces:Vec<HullFace>}
impl BtConvexHullComputer{
 pub fn new()->Self{Self::default()}
 pub fn reset(&mut self){self.vertices.clear();self.edges.clear();self.faces.clear();}
 /// Compute hull of `points` (same brute-force face test as the .cpp port).
 pub fn compute(&mut self,points:&[Vec3],_shrink:f64,_shrink_clamp:f64)->bool{
  self.reset();
  let mut pts:Vec<Vec3>=Vec::new();
  for &p in points{if !pts.iter().any(|q|q.sub(p).length2()<1e-18){pts.push(p);}}
  if pts.len()<4{self.vertices=pts;return false;}
  let n=pts.len();let cen=pts.iter().fold(Vec3::default(),|a,&p|a.add(p)).scale(1.0/n as f64);
  let mut faces:Vec<[usize;3]>=Vec::new();let mut used=vec![false;n];
  for i in 0..n{for j in i+1..n{for k in j+1..n{
   let (a,b,c)=(pts[i],pts[j],pts[k]);
   let nrm=b.sub(a).cross(c.sub(a));if nrm.length2()<1e-20{continue;}
   let d=nrm.dot(a);
   let mut pos=false;let mut neg=false;
   for m in 0..n{if m==i||m==j||m==k{continue;}
     let s=nrm.dot(pts[m])-d;if s>1e-12{pos=true;}else if s<-1e-12{neg=true;}}
   if pos&&neg{continue;}
   let f=if nrm.dot(cen)-d>0.0{[i,k,j]}else{[i,j,k]};
   let mut key=f;key.sort();
   if faces.iter().any(|g|{let mut t=*g;t.sort();t==key}){continue;}
   for &v in &f{used[v]=true;}faces.push(f);
  }}}
  let mut remap=vec![usize::MAX;n];
  for i in 0..n{if used[i]{remap[i]=self.vertices.len();self.vertices.push(pts[i]);}}
  for f in faces{
   let v=[remap[f[0]],remap[f[1]],remap[f[2]]];
   self.faces.push(HullFace{vertices:v,neighbors:[-1;3]});
   for t in 0..3{let e=(v[t].min(v[(t+1)%3]),v[t].max(v[(t+1)%3]));
     if !self.edges.contains(&e){self.edges.push(e);}}}
  // neighbor links: face sharing the opposite edge
  for i in 0..self.faces.len(){for t in 0..3{
   let(a,b)=(self.faces[i].vertices[t],self.faces[i].vertices[(t+1)%3]);
   for j in 0..self.faces.len(){if i!=j&&self.faces[j].vertices.contains(&a)&&self.faces[j].vertices.contains(&b){
     self.faces[i].neighbors[t]=j as i32;}}}}
  !self.faces.is_empty()
 }
 pub fn num_vertices(&self)->usize{self.vertices.len()}
 pub fn num_faces(&self)->usize{self.faces.len()}
 pub fn num_edges(&self)->usize{self.edges.len()}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn octahedron(){let pts=[Vec3::new(1.0,0.0,0.0),Vec3::new(-1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),
   Vec3::new(0.0,-1.0,0.0),Vec3::new(0.0,0.0,1.0),Vec3::new(0.0,0.0,-1.0)];
  let mut c=BtConvexHullComputer::new();assert!(c.compute(&pts,0.0,0.0));
  assert_eq!(c.num_vertices(),6);assert_eq!(c.num_faces(),8);assert_eq!(c.num_edges(),12);}}
