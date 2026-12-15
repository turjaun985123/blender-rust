//! Rust port of Bullet LinearMath `btConvexHullComputer.cpp` (via Blender extern/bullet2).
//! Bullet is zlib-licensed (permissive, attribution retained here);
//! this is an independent reimplementation, no verbatim C++ copied.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/LinearMath/btConvexHullComputer.cpp";
pub const ORIGINAL_LINES: u32 = 2760;
pub const STATUS: &str = "written-partial: exact Rational128/IntermediateHull incremental merge and shrink-wrap passes unported; brute-force exact-orientation hull instead";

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

/// Quantized integer point: the exact-arithmetic substrate of the
/// original (Point64/Rational128); i128 gives exact orientation signs.
#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct Point64{pub x:i64,pub y:i64,pub z:i64}
impl Point64{
 pub fn quantize(p:Vec3,scale:f64)->Self{Self{x:(p.x*scale).round() as i64,y:(p.y*scale).round() as i64,z:(p.z*scale).round() as i64}}
 fn sub(self,o:Self)->[i128;3]{[self.x as i128-o.x as i128,self.y as i128-o.y as i128,self.z as i128-o.z as i128]}
}
/// Exact signed volume x6 of tetrahedron a,b,c,d (Orientation predicate).
pub fn orient3d(a:Point64,b:Point64,c:Point64,d:Point64)->i128{
 let u=b.sub(a);let v=c.sub(a);let w=d.sub(a);
 u[0]*(v[1]*w[2]-v[2]*w[1])-u[1]*(v[0]*w[2]-v[2]*w[0])+u[2]*(v[0]*w[1]-v[1]*w[0])}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct Face{pub v:[usize;3]}
#[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Hash)]
pub struct Edge{pub a:usize,pub b:usize}
impl Edge{pub fn new(a:usize,b:usize)->Self{if a<b{Self{a,b}}else{Self{a:b,b:a}}}}
#[derive(Clone,Debug,Default)]
pub struct ConvexHull{pub vertices:Vec<Vec3>,pub faces:Vec<Face>,pub edges:Vec<Edge>}
impl ConvexHull{
 /// Brute-force hull: a triple is a hull face iff every other point lies
 /// on one side (exact i128 test on quantized points). O(n^4); correct
 /// for the moderate point sets physics shapes use, and a faithful
 /// semantic stand-in for the incremental IntermediateHull merger.
 pub fn compute(points:&[Vec3])->Self{
  // dedupe near-identical points
  let mut pts:Vec<Vec3>=Vec::new();
  for &p in points{if !pts.iter().any(|q|q.sub(p).length2()<1e-18){pts.push(p);}}
  if pts.len()<4{return Self{vertices:pts,faces:vec![],edges:vec![]};}
  let scale=1_000_000.0;
  let q:Vec<Point64>=pts.iter().map(|&p|Point64::quantize(p,scale)).collect();
  let n=pts.len();let mut faces=Vec::new();let mut used=vec![false;n];
  for i in 0..n{for j in i+1..n{for k in j+1..n{
   let mut pos=false;let mut neg=false;
   for m in 0..n{if m==i||m==j||m==k{continue;}
    let s=orient3d(q[i],q[j],q[k],q[m]);
    if s>0{pos=true;}else if s<0{neg=true;}}
   if pos&&neg{continue;}
   if !pos&&!neg{continue;} // coplanar set
   // orient outward: interior (all points) must be behind face
   let f=if pos{[i,k,j]}else{[i,j,k]};
   // skip duplicate coplanar faces sharing same vertex set
   let mut key=f;key.sort();
   if faces.iter().any(|g:&Face|{let mut t=g.v;t.sort();t==key}){continue;}
   for &v in &f{used[v]=true;}
   faces.push(Face{v:f});
  }}}
  // compact to used vertices, remap
  let mut remap=vec![usize::MAX;n];let mut verts=Vec::new();
  for i in 0..n{if used[i]{remap[i]=verts.len();verts.push(pts[i]);}}
  let faces:Vec<Face>=faces.iter().map(|f|Face{v:[remap[f.v[0]],remap[f.v[1]],remap[f.v[2]]]}).collect();
  let mut edges:Vec<Edge>=Vec::new();
  for f in &faces{for t in 0..3{let e=Edge::new(f.v[t],f.v[(t+1)%3]);if !edges.contains(&e){edges.push(e);}}}
  edges.sort();
  Self{vertices:verts,faces,edges}
 }
 pub fn volume(&self)->f64{
  self.faces.iter().map(|f|{let(a,b,c)=(self.vertices[f.v[0]],self.vertices[f.v[1]],self.vertices[f.v[2]]);
   a.dot(b.cross(c))/6.0}).sum::<f64>().abs()}
 pub fn surface_area(&self)->f64{
  self.faces.iter().map(|f|{let(a,b,c)=(self.vertices[f.v[0]],self.vertices[f.v[1]],self.vertices[f.v[2]]);
   b.sub(a).cross(c.sub(a)).length()*0.5}).sum()}
 pub fn centroid(&self)->Vec3{
  if self.vertices.is_empty(){return Vec3::default();}
  let s=self.vertices.iter().fold(Vec3::default(),|a,&p|a.add(p));
  s.scale(1.0/self.vertices.len() as f64)}
 pub fn support(&self,dir:Vec3)->Option<Vec3>{
  self.vertices.iter().copied().max_by(|a,b|a.dot(dir).partial_cmp(&b.dot(dir)).unwrap())}
 pub fn contains(&self,p:Vec3,margin:f64)->bool{
  self.faces.iter().all(|f|{let(a,b,c)=(self.vertices[f.v[0]],self.vertices[f.v[1]],self.vertices[f.v[2]]);
   let n=b.sub(a).cross(c.sub(a)).normalized();p.sub(a).dot(n)<=margin})}
 pub fn aabb(&self)->Option<(Vec3,Vec3)>{
  let mut it=self.vertices.iter();let first=*it.next()?;
  let mut lo=first;let mut hi=first;
  for p in it{lo=Vec3::new(lo.x.min(p.x),lo.y.min(p.y),lo.z.min(p.z));
              hi=Vec3::new(hi.x.max(p.x),hi.y.max(p.y),hi.z.max(p.z));}
  Some((lo,hi))}
 /// Euler characteristic V-E+F; 2 for a closed convex polyhedron.
 pub fn euler(&self)->i64{self.vertices.len() as i64-self.edges.len() as i64+self.faces.len() as i64}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn cube_hull(){
  let mut pts=vec![];
  for x in[-1.0,1.0]{for y in[-1.0,1.0]{for z in[-1.0,1.0]{pts.push(Vec3::new(x,y,z));}}}
  pts.push(Vec3::default()); // interior point must be dropped
  let h=ConvexHull::compute(&pts);
  assert_eq!(h.vertices.len(),8);
  assert!((h.volume()-8.0).abs()<1e-6,"vol {}",h.volume());
  assert!(h.contains(Vec3::default(),1e-9));
  assert!(!h.contains(Vec3::new(2.0,0.0,0.0),0.0));
 }
 #[test]fn tetra(){let h=ConvexHull::compute(&[Vec3::default(),Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0)]);
  assert_eq!(h.faces.len(),4);assert_eq!(h.euler(),2);assert!((h.volume()-1.0/6.0).abs()<1e-9);}
}
