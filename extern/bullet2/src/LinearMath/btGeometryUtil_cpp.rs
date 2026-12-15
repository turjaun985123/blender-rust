//! Rust port of Bullet LinearMath `btGeometryUtil.cpp` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btGeometryUtil.cpp";
pub const ORIGINAL_LINES: u32 = 174;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:f32,pub y:f32,pub z:f32}
impl Vec3{
 pub fn new(x:f32,y:f32,z:f32)->Self{Self{x,y,z}}
 pub fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}
 pub fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}
 pub fn scale(self,s:f32)->Self{Self::new(self.x*s,self.y*s,self.z*s)}
 pub fn dot(self,o:Self)->f32{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->f32{self.dot(self)}
 pub fn length(self)->f32{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>0.0{self.scale(1.0/l)}else{Self::default()}}
}

/// Plane equation packed as (normal.xyz, d) in a Vec4-like array:
/// normal is unit, points satisfy dot(n,p)+d <= margin inside.
pub type PlaneEq=[f32;4];
pub fn plane_from_points(a:Vec3,b:Vec3,c:Vec3)->PlaneEq{
 let n=b.sub(a).cross(c.sub(a)).normalized();[n.x,n.y,n.z,-n.dot(a)]}
pub fn plane_distance(eq:&PlaneEq,p:Vec3)->f32{eq[0]*p.x+eq[1]*p.y+eq[2]*p.z+eq[3]}
pub struct BtGeometryUtil;
impl BtGeometryUtil{
 /// One plane equation per hull face (brute-force face discovery).
 pub fn get_plane_equations_from_vertices(vertices:&[Vec3])->Vec<PlaneEq>{
  let n=vertices.len();if n<4{return vec![];}
  let cen=vertices.iter().fold(Vec3::default(),|a,&p|a.add(p)).scale(1.0/n as f32);
  let mut out:Vec<PlaneEq>=Vec::new();
  for i in 0..n{for j in i+1..n{for k in j+1..n{
   let mut eq=plane_from_points(vertices[i],vertices[j],vertices[k]);
   if eq[0]==0.0&&eq[1]==0.0&&eq[2]==0.0{continue;}
   if plane_distance(&eq,cen)>0.0{eq=[-eq[0],-eq[1],-eq[2],-eq[3]];}
   let mut pos=false;
   for m in 0..n{if plane_distance(&eq,vertices[m])>1e-6{pos=true;break;}}
   if pos{continue;}
   if !out.iter().any(|e| (0..4).all(|t|(e[t]-eq[t]).abs()<1e-5)){out.push(eq);}
  }}}
  out
 }
 /// Vertices are triple-plane intersections lying inside all planes.
 pub fn get_vertices_from_plane_equations(planes:&[PlaneEq])->Vec<Vec3>{
  let mut out:Vec<Vec3>=Vec::new();let n=planes.len();
  for i in 0..n{for j in i+1..n{for k in j+1..n{
   let (a,b,c)=(&planes[i],&planes[j],&planes[k]);
   let n1=Vec3::new(a[0],a[1],a[2]);let n2=Vec3::new(b[0],b[1],b[2]);let n3=Vec3::new(c[0],c[1],c[2]);
   let det=n1.dot(n2.cross(n3));if det.abs()<1e-9{continue;}
   // p = (-d1 (n2 x n3) - d2 (n3 x n1) - d3 (n1 x n2)) / det
   let p=n2.cross(n3).scale(-a[3]).add(n3.cross(n1).scale(-b[3]))
        .add(n1.cross(n2).scale(-c[3])).scale(1.0/det);
   if Self::is_point_inside_planes(planes,p,1e-4)
     && !out.iter().any(|q|q.sub(p).length2()<1e-10){out.push(p);}
  }}}
  out
 }
 pub fn is_inside(vertices:&[Vec3],plane_normal:Vec3,margin:f32)->bool{
  // all vertices on the negative side of a plane through origin-ish:
  // original tests dot(v,normal) < margin for the supporting sense
  vertices.iter().all(|v|v.dot(plane_normal)<margin)}
 pub fn is_point_inside_planes(planes:&[PlaneEq],point:Vec3,margin:f32)->bool{
  planes.iter().all(|eq|plane_distance(eq,point)<=margin)}
 pub fn are_vertices_behind_plane(plane_normal:Vec3,vertices:&[Vec3],margin:f32)->bool{
  vertices.iter().all(|v|v.dot(plane_normal)<=margin)}
}

#[cfg(test)]
mod tests{use super::*;
 fn cube()->Vec<Vec3>{let mut v=vec![];
  for x in[-1.0f32,1.0]{for y in[-1.0f32,1.0]{for z in[-1.0f32,1.0]{v.push(Vec3::new(x,y,z));}}}v}
 #[test]fn cube_planes_round_trip(){
  let planes=BtGeometryUtil::get_plane_equations_from_vertices(&cube());
  assert_eq!(planes.len(),6,"{:?}",planes);
  let verts=BtGeometryUtil::get_vertices_from_plane_equations(&planes);
  assert_eq!(verts.len(),8);
  assert!(BtGeometryUtil::is_point_inside_planes(&planes,Vec3::default(),0.0));
  assert!(!BtGeometryUtil::is_point_inside_planes(&planes,Vec3::new(2.0,0.0,0.0),0.0));}}
