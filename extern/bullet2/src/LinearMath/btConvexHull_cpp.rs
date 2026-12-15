//! Rust port of Bullet LinearMath `btConvexHull.cpp` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btConvexHull.cpp";
pub const ORIGINAL_LINES: u32 = 1120;
pub const STATUS: &str = "written-partial: StanHull PHullResult/int4 allocator internals and coplanar-face merging unported; incremental extrude hull implemented";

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

#[derive(Clone,Copy,Debug,Default)]
pub struct Plane{pub normal:Vec3,pub d:f64}
impl Plane{
 pub fn from_points(a:Vec3,b:Vec3,c:Vec3)->Self{
  let n=b.sub(a).cross(c.sub(a)).normalized();Self{normal:n,d:-n.dot(a)}}
 pub fn distance(&self,p:Vec3)->f64{self.normal.dot(p)+self.d}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct HullTriangle{pub v:[usize;3],pub neighbors:[i32;3],pub id:usize}
#[derive(Clone,Debug,Default)]
pub struct ConvexH{pub vertices:Vec<Vec3>,pub triangles:Vec<HullTriangle>}
impl ConvexH{
 pub fn volume(&self)->f64{self.triangles.iter().map(|t|{
   let(a,b,c)=(self.vertices[t.v[0]],self.vertices[t.v[1]],self.vertices[t.v[2]]);
   a.dot(b.cross(c))/6.0}).sum::<f64>().abs()}
 pub fn plane_of(&self,t:&HullTriangle)->Plane{
  Plane::from_points(self.vertices[t.v[0]],self.vertices[t.v[1]],self.vertices[t.v[2]])}
 /// Extrude: remove faces visible from `p`, stitch horizon to p.
 /// Returns false if p is inside (no visible face).
 pub fn extrude(&mut self,p:Vec3)->bool{
  let visible:Vec<bool>=self.triangles.iter().map(|t|self.plane_of(t).distance(p)>1e-12).collect();
  if !visible.iter().any(|&v|v){return false;}
  // horizon edges: directed edges of visible faces whose reverse is absent among visible
  let mut horizon:Vec<(usize,usize)>=Vec::new();
  for (i,t) in self.triangles.iter().enumerate(){if !visible[i]{continue;}
   for k in 0..3{let e=(t.v[k],t.v[(k+1)%3]);
    let shared=self.triangles.iter().enumerate().any(|(j,u)|visible[j]&&j!=i
      &&(0..3).any(|m|u.v[m]==e.1&&u.v[(m+1)%3]==e.0));
    if !shared{horizon.push(e);}}}
  let pi=self.vertices.len();self.vertices.push(p);
  let mut kept:Vec<HullTriangle>=self.triangles.iter().zip(&visible)
    .filter(|(_,v)|!**v).map(|(t,_)|*t).collect();
  let base=kept.len();
  for (idx,&(a,b)) in horizon.iter().enumerate(){
   kept.push(HullTriangle{v:[b,a,pi],neighbors:[-1;3],id:base+idx});}
  self.triangles=kept;self.relink();true
 }
 fn relink(&mut self){
  for i in 0..self.triangles.len(){for k in 0..3{
   let(a,b)=(self.triangles[i].v[k],self.triangles[i].v[(k+1)%3]);
   self.triangles[i].neighbors[k]=-1;
   for j in 0..self.triangles.len(){if i!=j&&(0..3).any(|m|
     self.triangles[j].v[m]==b&&self.triangles[j].v[(m+1)%3]==a){
     self.triangles[i].neighbors[k]=j as i32;break;}}}}
 }
}
/// Incremental hull: seed tetrahedron from extreme points, extrude rest.
pub fn create_convex_hull(points:&[Vec3])->Option<ConvexH>{
 let mut pts:Vec<Vec3>=Vec::new();
 for &p in points{if !pts.iter().any(|q|q.sub(p).length2()<1e-18){pts.push(p);}}
 if pts.len()<4{return None;}
 // seed: farthest pair, farthest from line, farthest from plane
 let mut seed=[0usize;4];
 let mut best=0.0;
 for i in 0..pts.len(){for j in i+1..pts.len(){
   let d=pts[i].sub(pts[j]).length2();if d>best{best=d;seed[0]=i;seed[1]=j;}}}
 let axis=pts[seed[1]].sub(pts[seed[0]]).normalized();
 best=0.0;
 for i in 0..pts.len(){let d=pts[i].sub(pts[seed[0]]).cross(axis).length2();
   if d>best{best=d;seed[2]=i;}}
 if best<1e-20{return None;}
 let pl=Plane::from_points(pts[seed[0]],pts[seed[1]],pts[seed[2]]);
 best=0.0;
 for i in 0..pts.len(){let d=pl.distance(pts[i]).abs();
   if d>best{best=d;seed[3]=i;}}
 if best<1e-12{return None;}
 let mut s:Vec<usize>=seed.to_vec();
 // orient seed so volume positive
 let vol=pts[s[0]].sub(pts[s[3]]).dot(pts[s[1]].sub(pts[s[3]]).cross(pts[s[2]].sub(pts[s[3]])));
 if vol<0.0{s.swap(1,2);}
 let faces=[[s[0],s[2],s[1]],[s[0],s[1],s[3]],[s[1],s[2],s[3]],[s[2],s[0],s[3]]];
 // remap seed vertices to 0..4 in hull-local array, keep originals list
 let mut hull=ConvexH{vertices:s.iter().map(|&i|pts[i]).collect(),
   triangles:faces.iter().enumerate().map(|(id,&v)|{
     let m=|x:usize|s.iter().position(|&y|y==x).unwrap();
     HullTriangle{v:[m(v[0]),m(v[1]),m(v[2])],neighbors:[-1;3],id}}).collect()};
 hull.relink();
 for (i,&p) in pts.iter().enumerate(){if !s.contains(&i){hull.extrude(p);}}
 // drop unused vertices
 let mut used=vec![false;hull.vertices.len()];
 for t in &hull.triangles{for &v in &t.v{used[v]=true;}}
 let mut remap=vec![usize::MAX;hull.vertices.len()];let mut verts=Vec::new();
 for i in 0..hull.vertices.len(){if used[i]{remap[i]=verts.len();verts.push(hull.vertices[i]);}}
 for t in &mut hull.triangles{for v in &mut t.v{*v=remap[*v];}}
 hull.vertices=verts;hull.relink();
 Some(hull)
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn cube(){let mut pts=vec![];
  for x in[-1.0,1.0]{for y in[-1.0,1.0]{for z in[-1.0,1.0]{pts.push(Vec3::new(x,y,z));}}}
  let h=create_convex_hull(&pts).unwrap();
  assert_eq!(h.vertices.len(),8);
  assert!((h.volume()-8.0).abs()<1e-6,"{}",h.volume());}
 #[test]fn degenerate(){assert!(create_convex_hull(&[Vec3::default(),Vec3::new(1.0,0.0,0.0)]).is_none());}}
