//! Rust port of Bullet LinearMath `btConvexHull.h` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btConvexHull.h";
pub const ORIGINAL_LINES: u32 = 233;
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
pub enum HullFlag{Triangles=1,ReverseOrder=2,AllowInternalPoints=4}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HullError{Ok,Fail}
#[derive(Clone,Debug)]
pub struct HullDesc{
 pub flags:u32,pub vertex_count:usize,pub vertices:Vec<Vec3>,
 pub vertex_stride:usize,pub normal_eps:f64,pub max_vertices:usize,pub max_faces:usize}
impl Default for HullDesc{
 fn default()->Self{Self{flags:HullFlag::Triangles as u32,vertex_count:0,vertices:vec![],
  vertex_stride:12,normal_eps:0.001,max_vertices:4096,max_faces:4096}}}
impl HullDesc{
 pub fn new(vertices:Vec<Vec3>)->Self{let n=vertices.len();
  Self{vertex_count:n,vertices,..Self::default()}}
 pub fn has_flag(&self,f:HullFlag)->bool{self.flags&(f as u32)!=0}
 pub fn validate(&self)->Result<(),HullError>{
  if self.vertex_count<4||self.vertex_count!=self.vertices.len(){return Err(HullError::Fail);}
  if self.vertices.iter().any(|p|!p.x.is_finite()||!p.y.is_finite()||!p.z.is_finite()){
   return Err(HullError::Fail);}
  Ok(())}
}
#[derive(Clone,Debug,Default)]
pub struct HullResult{
 pub vertices:Vec<Vec3>,pub indices:Vec<u32>,pub face_count:usize,pub error:HullError}
impl Default for HullError{fn default()->Self{Self::Ok}}
impl HullResult{
 pub fn release(&mut self){self.vertices.clear();self.indices.clear();self.face_count=0;}
 pub fn is_ok(&self)->bool{self.error==HullError::Ok&&self.face_count>0}
}
#[derive(Clone,Copy,Debug,Default)]
pub struct BtPlane{pub normal:Vec3,pub d:f64}
impl BtPlane{
 pub fn new(normal:Vec3,d:f64)->Self{Self{normal:normal.normalized(),d}}
 pub fn from_points(a:Vec3,b:Vec3,c:Vec3)->Self{
  let n=b.sub(a).cross(c.sub(a)).normalized();Self{normal:n,d:-n.dot(a)}}
 pub fn distance(&self,p:Vec3)->f64{self.normal.dot(p)+self.d}
 pub fn project(&self,p:Vec3)->Vec3{p.sub(self.normal.scale(self.distance(p)))}
 pub fn flipped(&self)->Self{Self{normal:self.normal.scale(-1.0),d:-self.d}}
}
/// HullLibrary facade: validates desc, builds triangulated result by
/// brute-force face test (see btConvexHull_cpp for incremental version).
pub struct HullLibrary;
impl HullLibrary{
 pub fn create_convex_hull(desc:&HullDesc)->HullResult{
  let mut out=HullResult::default();
  if desc.validate().is_err(){out.error=HullError::Fail;return out;}
  let pts=&desc.vertices;let n=pts.len();
  let cen=pts.iter().fold(Vec3::default(),|a,&p|a.add(p)).scale(1.0/n as f64);
  let mut used=vec![false;n];let mut tris:Vec<[usize;3]>=Vec::new();
  for i in 0..n{for j in i+1..n{for k in j+1..n{
   let pl=BtPlane::from_points(pts[i],pts[j],pts[k]);
   if pl.normal.length2()<0.5{continue;}
   let mut pos=false;let mut neg=false;
   for m in 0..n{if m==i||m==j||m==k{continue;}
     let s=pl.distance(pts[m]);if s>desc.normal_eps{pos=true;}else if s<-desc.normal_eps{neg=true;}}
   if pos&&neg{continue;}
   let f=if pl.distance(cen)>0.0{[i,k,j]}else{[i,j,k]};
   let mut key=f;key.sort();
   if tris.iter().any(|g|{let mut t=*g;t.sort();t==key}){continue;}
   for &v in &f{used[v]=true;}tris.push(f);
  }}}
  if tris.is_empty()||tris.len()>desc.max_faces{out.error=HullError::Fail;return out;}
  let mut remap=vec![0u32;n];
  for i in 0..n{if used[i]{remap[i]=out.vertices.len() as u32;out.vertices.push(pts[i]);}}
  if out.vertices.len()>desc.max_vertices{out.error=HullError::Fail;out.release();return out;}
  for f in &tris{for &v in f{out.indices.push(remap[v]);}}
  if desc.has_flag(HullFlag::ReverseOrder){
   for t in out.indices.chunks_exact_mut(3){t.swap(1,2);}}
  out.face_count=tris.len();out
 }
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn tetra_result(){
  let d=HullDesc::new(vec![Vec3::default(),Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)]);
  let r=HullLibrary::create_convex_hull(&d);
  assert!(r.is_ok());assert_eq!(r.face_count,4);assert_eq!(r.indices.len(),12);}
 #[test]fn bad_desc(){let d=HullDesc::new(vec![Vec3::default()]);
  assert_eq!(HullLibrary::create_convex_hull(&d).error,HullError::Fail);}}
