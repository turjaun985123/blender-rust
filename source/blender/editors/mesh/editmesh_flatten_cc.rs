//! Flatten operator: best-fit/normal/view plane projection.
//! Original: `source/blender/editors/mesh/editmesh_flatten.cc` (133 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/editmesh_flatten.cc";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial: BMesh selection/view-plane retrieval and RNA registration";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(
  self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn len(self)->f32{self.dot(self).sqrt()}
 pub fn normalized(self)->Self{let l=self.len();
  if l>1e-8{self.scale(1.0/l)}else{Self::default()}}}
/// Rodrigues rotation of point around axis through center.
pub fn rotate_around(p:Vec3,center:Vec3,axis:Vec3,angle:f32)->Vec3{
 let a=axis.normalized();let v=p.sub(center);
 let (s,c)=(angle.sin(),angle.cos());
 center.add(v.scale(c)).add(a.cross(v).scale(s))
  .add(a.scale(a.dot(v)*(1.0-c)))}
#[derive(Clone,Debug,Default)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,
 pub faces:Vec<Vec<usize>>,pub vert_select:Vec<bool>}

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FlattenMethod{BestFit,Normal,View}
pub const METHOD_ITEMS:&[(&str,&str,&str)]=&[
 ("BEST_FIT","Best Fit","Calculate a best fitting plane"),
 ("NORMAL","Normal","Derive plane by averaging face normals"),
 ("VIEW","View","Flatten on a plane perpendicular to the viewing angle")];
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct FlattenProps{pub factor:f32,pub method:FlattenMethod,
 pub lock:[bool;3]}
impl Default for FlattenProps{fn default()->Self{Self{factor:1.0,
 method:FlattenMethod::BestFit,lock:[false;3]}}}
#[derive(Clone,Copy,Debug)]
pub struct OperatorDef{pub idname:&'static str,pub name:&'static str,
 pub description:&'static str,pub props:&'static str}
pub const OPERATOR:OperatorDef=OperatorDef{idname:"MESH_OT_flatten",
 name:"Flatten",description:"Flatten vertices on a best-fitting plane",
 props:"factor=1 range 0..1; method enum; lock bool[3]"};
pub fn centroid(points:&[Vec3])->Vec3{
 if points.is_empty(){return Vec3::default();}
 points.iter().fold(Vec3::default(),|a,&p|a.add(p))
  .scale(1.0/points.len() as f32)}
/// Best-fit plane normal: smallest eigenvector of covariance via
/// power iteration on inverse-shifted matrix (stand-in solver).
pub fn best_fit_normal(points:&[Vec3])->Vec3{
 let c=centroid(points);
 let mut cov=[[0.0f32;3];3];
 for p in points{let d=p.sub(c);let v=[d.x,d.y,d.z];
  for i in 0..3{for j in 0..3{cov[i][j]+=v[i]*v[j];}}}
 // Power iteration for largest eigenvector, then deflate twice to
 // reach smallest; simpler: try axis seeds with inverse iteration
 // using shifted matrix (trace*I - cov) whose largest eigenvector
 // is cov's smallest.
 let trace=cov[0][0]+cov[1][1]+cov[2][2];
 let mut m=[[0.0f32;3];3];
 for i in 0..3{for j in 0..3{
  m[i][j]=(if i==j{trace}else{0.0})-cov[i][j];}}
 let mut v=Vec3::new(1.0,0.3,0.7).normalized();
 for _ in 0..64{
  let w=Vec3::new(
   m[0][0]*v.x+m[0][1]*v.y+m[0][2]*v.z,
   m[1][0]*v.x+m[1][1]*v.y+m[1][2]*v.z,
   m[2][0]*v.x+m[2][1]*v.y+m[2][2]*v.z);
  if w.len()<1e-12{break;}
  v=w.normalized();}
 v}
pub fn average_normal(normals:&[Vec3])->Vec3{
 normals.iter().fold(Vec3::default(),|a,&n|a.add(n)).normalized()}
/// Exec: project selected points onto plane through centroid with
/// normal by method; factor blends; locks pin axes.
pub fn flatten(points:&[Vec3],props:&FlattenProps,
 face_normals:&[Vec3],view_dir:Vec3)->Vec<Vec3>{
 if points.is_empty(){return vec![];}
 let center=centroid(points);
 let normal=match props.method{
  FlattenMethod::BestFit=>best_fit_normal(points),
  FlattenMethod::Normal=>average_normal(face_normals),
  FlattenMethod::View=>view_dir.normalized(),
 };
 if normal.len()<1e-8{return points.to_vec();}
 points.iter().map(|&p|{
  let dist=p.sub(center).dot(normal);
  let target=p.sub(normal.scale(dist));
  let mut result=p.add(target.sub(p).scale(props.factor.clamp(0.0,1.0)));
  if props.lock[0]{result.x=p.x;}
  if props.lock[1]{result.y=p.y;}
  if props.lock[2]{result.z=p.z;}
  result}).collect()}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn flatten_z_plane(){
  let pts=vec![Vec3::new(0.,0.,1.),Vec3::new(1.,0.,-1.),
               Vec3::new(1.,1.,1.),Vec3::new(0.,1.,-1.)];
  let out=flatten(&pts,&FlattenProps::default(),&[],Vec3::default());
  for p in &out{assert!(p.z.abs()<1e-4);}}
 #[test]fn view_method_and_factor(){
  let pts=vec![Vec3::new(0.,0.,2.),Vec3::new(1.,0.,0.)];
  let out=flatten(&pts,&FlattenProps{method:FlattenMethod::View,
   factor:0.5,..Default::default()},&[],Vec3::new(0.,0.,1.));
  assert!((out[0].z-1.5).abs()<1e-6);}
}
