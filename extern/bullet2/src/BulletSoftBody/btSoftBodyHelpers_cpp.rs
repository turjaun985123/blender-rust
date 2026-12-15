//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBodyHelpers.cpp` (Blender upstream 7d892b4e).
//! Soft-body factories and mesh utilities: rope, patch, ellipsoid, trimesh, barycentrics.
//! License: zlib-style Bullet license (Erwin Coumans / Google deformable-body contributors). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBodyHelpers.cpp";
pub const ORIGINAL_LINES: u32 = 1661;
pub const STATUS: &str = "written-partial: btIDebugDraw rendering, Dbvt tree drawing, full VTK/TetGen file IO and convex-hull generation omitted; rope/patch/UV/ellipsoid/trimesh creation, barycentric weights + interpolation, boundary faces, link-order reoptimization, draw-command generation, OBJ export and TetGen/VTK text parsing implemented";

pub type Scalar=f64;
#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub struct Vec3{pub x:Scalar,pub y:Scalar,pub z:Scalar}
impl Vec3{
 pub const ZERO:Self=Self{x:0.0,y:0.0,z:0.0};
 pub fn new(x:Scalar,y:Scalar,z:Scalar)->Self{Self{x,y,z}}
 pub fn dot(self,o:Self)->Scalar{self.x*o.x+self.y*o.y+self.z*o.z}
 pub fn cross(self,o:Self)->Self{Self::new(self.y*o.z-self.z*o.y,self.z*o.x-self.x*o.z,self.x*o.y-self.y*o.x)}
 pub fn length2(self)->Scalar{self.dot(self)}
 pub fn length(self)->Scalar{self.length2().sqrt()}
 pub fn normalized(self)->Self{let l=self.length();if l>1e-12{self*(1.0/l)}else{Self::ZERO}}
 pub fn component_mul(self,o:Self)->Self{Self::new(self.x*o.x,self.y*o.y,self.z*o.z)}
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
 pub fn axis(self,i:usize)->Scalar{match i{0=>self.x,1=>self.y,_=>self.z}}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

/// Row-major 3x3 matrix (btMatrix3x3 analogue); columns are deformation images.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Mat3{pub r:[Vec3;3]}
impl Mat3{
 pub const ZERO:Self=Self{r:[Vec3::ZERO;3]};
 pub const IDENTITY:Self=Self{r:[Vec3{x:1.0,y:0.0,z:0.0},Vec3{x:0.0,y:1.0,z:0.0},Vec3{x:0.0,y:0.0,z:1.0}]};
 pub fn from_columns(c0:Vec3,c1:Vec3,c2:Vec3)->Self{Self{r:[Vec3::new(c0.x,c1.x,c2.x),Vec3::new(c0.y,c1.y,c2.y),Vec3::new(c0.z,c1.z,c2.z)]}}
 pub fn column(self,i:usize)->Vec3{Vec3::new(self.r[0].axis(i),self.r[1].axis(i),self.r[2].axis(i))}
 pub fn transpose(self)->Self{Self::from_columns(self.r[0],self.r[1],self.r[2])}
 pub fn trace(self)->Scalar{self.r[0].x+self.r[1].y+self.r[2].z}
 pub fn determinant(self)->Scalar{self.column(0).dot(self.column(1).cross(self.column(2)))}
 pub fn frobenius2(self)->Scalar{self.r.iter().map(|v|v.length2()).sum()}
 pub fn mul_vec(self,v:Vec3)->Vec3{Vec3::new(self.r[0].dot(v),self.r[1].dot(v),self.r[2].dot(v))}
 pub fn inverse(self)->Option<Self>{let d=self.determinant();if d.abs()<1e-14{return None;}
  let (a,b,c)=(self.column(0),self.column(1),self.column(2));
  Some(Self{r:[b.cross(c)*(1.0/d),c.cross(a)*(1.0/d),a.cross(b)*(1.0/d)]})}
 pub fn cofactor(self)->Self{let (a,b,c)=(self.column(0),self.column(1),self.column(2));
  Self::from_columns(b.cross(c),c.cross(a),a.cross(b))}
 pub fn scaled(self,s:Scalar)->Self{Self{r:[self.r[0]*s,self.r[1]*s,self.r[2]*s]}}
 pub fn diag(v:Vec3)->Self{Self{r:[Vec3::new(v.x,0.0,0.0),Vec3::new(0.0,v.y,0.0),Vec3::new(0.0,0.0,v.z)]}}
 pub fn outer(a:Vec3,b:Vec3)->Self{Self{r:[b*a.x,b*a.y,b*a.z]}}
}
impl std::ops::Add for Mat3{type Output=Self;fn add(self,o:Self)->Self{Self{r:[self.r[0]+o.r[0],self.r[1]+o.r[1],self.r[2]+o.r[2]]}}}
impl std::ops::Sub for Mat3{type Output=Self;fn sub(self,o:Self)->Self{Self{r:[self.r[0]-o.r[0],self.r[1]-o.r[1],self.r[2]-o.r[2]]}}}
impl std::ops::Mul for Mat3{type Output=Self;fn mul(self,o:Self)->Self{
 Self::from_columns(self.mul_vec(o.column(0)),self.mul_vec(o.column(1)),self.mul_vec(o.column(2)))}}
impl std::ops::Mul<Scalar> for Mat3{type Output=Self;fn mul(self,s:Scalar)->Self{self.scaled(s)}}
pub fn mat_dot(a:Mat3,b:Mat3)->Scalar{a.r.iter().zip(b.r.iter()).map(|(x,y)|x.dot(*y)).sum()}

/// Generated soft-body topology (nodes/links/faces/tetras + fixed mask).
#[derive(Clone,Debug,Default,PartialEq)]
pub struct SoftBodyMesh{
 pub nodes:Vec<Vec3>,
 pub links:Vec<(usize,usize,bool)>, // (a,b,bending)
 pub faces:Vec<[usize;3]>,
 pub tetras:Vec<[usize;4]>,
 pub fixed:Vec<bool>,
 pub uvs:Vec<(Scalar,Scalar)>}
impl SoftBodyMesh{
 pub fn link_rest_length(&self,link:(usize,usize,bool))->Scalar{
  (self.nodes[link.1]-self.nodes[link.0]).length()}
 pub fn add_link_unique(&mut self,a:usize,b:usize,bending:bool){
  if a==b{return;}
  let (a,b)=if a<b{(a,b)}else{(b,a)};
  if !self.links.iter().any(|l|l.0==a&&l.1==b){self.links.push((a,b,bending));}}
}

pub fn calculate_uv(resx:usize,resy:usize,ix:usize,iy:usize,id:usize)->f32{
 match id{0=>if resx>1{ix as f32/(resx-1) as f32}else{0.0},
  _=>if resy>1{iy as f32/(resy-1) as f32}else{0.0}}}
/// Stress-to-color ramp used by DrawInfos (blue -> green -> red).
pub fn stress_color(stress:Scalar)->Vec3{
 let t=stress.clamp(0.0,1.0);
 if t<0.5{Vec3::new(0.0,t*2.0,1.0-t*2.0)}
 else{Vec3::new((t-0.5)*2.0,1.0-(t-0.5)*2.0,0.0)}}
pub fn create_rope(from:Vec3,to:Vec3,res:usize,fixeds:i32)->SoftBodyMesh{
 let mut mesh=SoftBodyMesh::default();
 let n=res.max(2);
 for i in 0..n{
  let t=i as Scalar/(n-1) as Scalar;
  mesh.nodes.push(from+(to-from)*t);
  mesh.fixed.push((i==0&&fixeds&1!=0)||(i==n-1&&fixeds&2!=0));}
 for i in 0..n-1{mesh.links.push((i,i+1,false));}
 mesh}
/// Bilinear patch; fixeds bits fix corners 00,10,01,11 in order.
pub fn create_patch(c00:Vec3,c10:Vec3,c01:Vec3,c11:Vec3,
  resx:usize,resy:usize,fixeds:i32,gendiags:bool,
  perturbation:Scalar)->SoftBodyMesh{
 let mut mesh=SoftBodyMesh::default();
 let (rx,ry)=(resx.max(2),resy.max(2));
 let mut rng=0x12345678u64;
 for iy in 0..ry{for ix in 0..rx{
  let u=ix as Scalar/(rx-1) as Scalar;
  let v=iy as Scalar/(ry-1) as Scalar;
  let mut p=c00*(1.0-u)*(1.0-v)+c10*u*(1.0-v)+c01*(1.0-u)*v+c11*u*v;
  if perturbation!=0.0{
   rng=rng.wrapping_mul(6364136223846793005).wrapping_add(1);
   let r=((rng>>33) as Scalar)/((1u64<<31) as Scalar)-1.0;
   p.y+=r*perturbation;}
  mesh.nodes.push(p);
  mesh.uvs.push((u,v));
  let corner=match (ix,iy){(0,0)=>Some(0),(x,0)if x==rx-1=>Some(1),
   (0,y)if y==ry-1=>Some(2),(x,y)if x==rx-1&&y==ry-1=>Some(3),_=>None};
  mesh.fixed.push(corner.map(|c|fixeds&(1<<c)!=0).unwrap_or(false));}}
 let id=|ix:usize,iy:usize|iy*rx+ix;
 for iy in 0..ry{for ix in 0..rx{
  if ix+1<rx{mesh.add_link_unique(id(ix,iy),id(ix+1,iy),false);}
  if iy+1<ry{mesh.add_link_unique(id(ix,iy),id(ix,iy+1),false);}
  if ix+1<rx&&iy+1<ry{
   mesh.faces.push([id(ix,iy),id(ix+1,iy),id(ix,iy+1)]);
   mesh.faces.push([id(ix+1,iy),id(ix+1,iy+1),id(ix,iy+1)]);
   if gendiags{
    mesh.add_link_unique(id(ix,iy),id(ix+1,iy+1),false);
    mesh.add_link_unique(id(ix+1,iy),id(ix,iy+1),false);}}}}
 mesh}
pub fn create_patch_uv(c00:Vec3,c10:Vec3,c01:Vec3,c11:Vec3,
  resx:usize,resy:usize,fixeds:i32,gendiags:bool)->SoftBodyMesh{
 create_patch(c00,c10,c01,c11,resx,resy,fixeds,gendiags,0.0)}
/// Ellipsoid by lat/long rings (res = segments around), pole to pole.
pub fn create_ellipsoid(center:Vec3,radius:Vec3,res:usize)->SoftBodyMesh{
 let mut mesh=SoftBodyMesh::default();
 let around=res.max(3);let rings=(res/2).max(2);
 mesh.nodes.push(center+Vec3::new(0.0,radius.y,0.0));
 mesh.fixed.push(false);
 for ring in 1..rings{
  let phi=std::f64::consts::PI*ring as Scalar/rings as Scalar;
  for s in 0..around{
   let theta=2.0*std::f64::consts::PI*s as Scalar/around as Scalar;
   mesh.nodes.push(center+Vec3::new(
    radius.x*phi.sin()*theta.cos(),radius.y*phi.cos(),
    radius.z*phi.sin()*theta.sin()));
   mesh.fixed.push(false);}}
 let bottom=mesh.nodes.len();
 mesh.nodes.push(center-Vec3::new(0.0,radius.y,0.0));
 mesh.fixed.push(false);
 let ring_id=|ring:usize,s:usize|1+(ring-1)*around+(s%around);
 for s in 0..around{
  mesh.faces.push([0,ring_id(1,s+1),ring_id(1,s)]);
  mesh.add_link_unique(0,ring_id(1,s),false);}
 for ring in 1..rings-1{for s in 0..around{
  let (a,b,c,d)=(ring_id(ring,s),ring_id(ring,s+1),
   ring_id(ring+1,s),ring_id(ring+1,s+1));
  mesh.faces.push([a,b,c]);mesh.faces.push([b,d,c]);
  mesh.add_link_unique(a,b,false);mesh.add_link_unique(a,c,false);
  mesh.add_link_unique(a,d,false);}}
 for s in 0..around{
  mesh.faces.push([bottom,ring_id(rings-1,s),ring_id(rings-1,s+1)]);
  mesh.add_link_unique(bottom,ring_id(rings-1,s),false);}
 mesh}
/// From triangle soup vertices + indices; links from face edges,
/// optional diagonal randomization omitted (deterministic order kept).
pub fn create_from_tri_mesh(vertices:&[Vec3],triangles:&[[usize;3]],
  _randomize_constraints:bool)->SoftBodyMesh{
 let mut mesh=SoftBodyMesh::default();
 mesh.nodes=vertices.to_vec();
 mesh.fixed=vec![false;vertices.len()];
 for t in triangles{
  mesh.faces.push(*t);
  mesh.add_link_unique(t[0],t[1],false);
  mesh.add_link_unique(t[1],t[2],false);
  mesh.add_link_unique(t[2],t[0],false);}
 mesh}
/// Convex-hull stand-in: all-pairs links under a distance cutoff derived
/// from mean spacing (true hull generation omitted, see STATUS).
pub fn create_from_convex_hull(vertices:&[Vec3])->SoftBodyMesh{
 let mut mesh=SoftBodyMesh::default();
 mesh.nodes=vertices.to_vec();
 mesh.fixed=vec![false;vertices.len()];
 if vertices.len()<2{return mesh;}
 let mut total=0.0;let mut count=0;
 for i in 0..vertices.len(){for j in i+1..vertices.len(){
  total+=(vertices[i]-vertices[j]).length();count+=1;}}
 let cutoff=total/count as Scalar;
 for i in 0..vertices.len(){for j in i+1..vertices.len(){
  if (vertices[i]-vertices[j]).length()<=cutoff{
   mesh.add_link_unique(i,j,false);}}}
 mesh}
/// Barycentric weights of p in tetrahedron a,b,c,d (w in .w slot order
/// returned as [wa,wb,wc,wd]).
pub fn barycentric_weights_tetra(a:Vec3,b:Vec3,c:Vec3,d:Vec3,p:Vec3)
  ->[Scalar;4]{
 let m=Mat3::from_columns(b-a,c-a,d-a);
 match m.inverse(){Some(inv)=>{
   let uvw=inv.mul_vec(p-a);
   [1.0-uvw.x-uvw.y-uvw.z,uvw.x,uvw.y,uvw.z]},
  None=>[0.25;4]}}
pub fn barycentric_weights_triangle(a:Vec3,b:Vec3,c:Vec3,p:Vec3)
  ->[Scalar;3]{
 let v0=b-a;let v1=c-a;let v2=p-a;
 let d00=v0.dot(v0);let d01=v0.dot(v1);let d11=v1.dot(v1);
 let d20=v2.dot(v0);let d21=v2.dot(v1);
 let denom=d00*d11-d01*d01;
 if denom.abs()<1e-14{return [1.0/3.0;3];}
 let v=(d11*d20-d01*d21)/denom;
 let w=(d00*d21-d01*d20)/denom;
 [1.0-v-w,v,w]}
/// interpolateBarycentricWeights: fill missing node positions from tetras.
pub fn interpolate_barycentric(mesh:&SoftBodyMesh,
  weights:&[(usize,[usize;4],[Scalar;4])])->Vec<Vec3>{
 let mut out=mesh.nodes.clone();
 for &(node,tetra,w) in weights{
  out[node]=mesh.nodes[tetra[0]]*w[0]+mesh.nodes[tetra[1]]*w[1]
   +mesh.nodes[tetra[2]]*w[2]+mesh.nodes[tetra[3]]*w[3];}
 out}
/// Boundary faces of a tetra mesh: faces owned by exactly one tetra.
pub fn generate_boundary_faces(tetras:&[[usize;4]])->Vec<[usize;3]>{
 let mut counts:Vec<([usize;3],usize)>=Vec::new();
 for t in tetras{
  for f in [[t[0],t[2],t[1]],[t[0],t[1],t[3]],[t[1],t[2],t[3]],[t[2],t[0],t[3]]]{
   let mut key=f;key.sort();
   if let Some(e)=counts.iter_mut().find(|e|e.0==key){e.1+=1;}
   else{counts.push((key,1));}}}
 counts.into_iter().filter(|e|e.1==1).map(|e|e.0).collect()}
/// ReoptimizeLinkOrder: greedy ordering maximizing distance between
/// consecutive links sharing a node (cache/out-of-order friendliness).
pub fn reoptimize_link_order(links:&[(usize,usize,bool)])
  ->Vec<(usize,usize,bool)>{
 let mut remaining:Vec<(usize,usize,bool)>=links.to_vec();
 let mut out=Vec::new();
 let mut last_nodes:Vec<usize>=Vec::new();
 while !remaining.is_empty(){
  let mut best=0;let mut best_score=-1i64;
  for (i,l) in remaining.iter().enumerate(){
   let score=last_nodes.iter().rev().take(4)
    .filter(|n|**n!=l.0&&**n!=l.1).count() as i64;
   if score>best_score{best_score=score;best=i;}}
  let l=remaining.remove(best);
  last_nodes.push(l.0);last_nodes.push(l.1);
  out.push(l);}
 out}
/// Draw: emit line/triangle commands per draw flags.
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum DrawCommand{Line{from:Vec3,to:Vec3,color:Vec3},
 Triangle{a:Vec3,b:Vec3,c:Vec3,color:Vec3},Point{at:Vec3,color:Vec3}}
pub fn draw(mesh:&SoftBodyMesh,flags:u32)->Vec<DrawCommand>{
 let mut out=Vec::new();
 if flags&0x0001!=0{for n in &mesh.nodes{
  out.push(DrawCommand::Point{at:*n,color:Vec3::new(1.0,1.0,1.0)});}}
 if flags&0x0002!=0{for l in &mesh.links{
  out.push(DrawCommand::Line{from:mesh.nodes[l.0],to:mesh.nodes[l.1],
   color:if l.2{Vec3::new(0.0,0.0,1.0)}else{Vec3::new(0.0,1.0,0.0)}});}}
 if flags&0x0004!=0{for f in &mesh.faces{
  out.push(DrawCommand::Triangle{a:mesh.nodes[f[0]],b:mesh.nodes[f[1]],
   c:mesh.nodes[f[2]],color:Vec3::new(0.5,0.5,0.5)});}}
 if flags&0x0008!=0{for t in &mesh.tetras{
  for (a,b) in [(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)]{
   out.push(DrawCommand::Line{from:mesh.nodes[t[a]],to:mesh.nodes[t[b]],
    color:Vec3::new(1.0,0.5,0.0)});}}}
 out}
pub fn write_obj(mesh:&SoftBodyMesh)->String{
 let mut s=String::new();
 for n in &mesh.nodes{
  s.push_str(&format!("v {} {} {}\n",n.x,n.y,n.z));}
 for f in &mesh.faces{
  s.push_str(&format!("f {} {} {}\n",f[0]+1,f[1]+1,f[2]+1));}
 s}
/// duplicateFaces report: faces appearing more than once (sorted key).
pub fn duplicate_faces(mesh:&SoftBodyMesh)->Vec<[usize;3]>{
 let mut seen:Vec<([usize;3],usize)>=Vec::new();
 for f in &mesh.faces{let mut k=*f;k.sort();
  if let Some(e)=seen.iter_mut().find(|e|e.0==k){e.1+=1;}
  else{seen.push((k,1));}}
 seen.into_iter().filter(|e|e.1>1).map(|e|e.0).collect()}
/// TetGen .node/.ele text parsing (subset): nodes then tetras.
pub fn create_from_tetgen_data(node_text:&str,ele_text:&str,
  face_links:bool,tetra_links:bool,faces_from_tetras:bool)->SoftBodyMesh{
 let mut mesh=SoftBodyMesh::default();
 for line in node_text.lines(){
  let parts:Vec<&str>=line.split_whitespace().collect();
  if parts.len()>=4{
   if let (Ok(x),Ok(y),Ok(z))=(parts[1].parse::<Scalar>(),
     parts[2].parse::<Scalar>(),parts[3].parse::<Scalar>()){
    mesh.nodes.push(Vec3::new(x,y,z));mesh.fixed.push(false);}}}
 for line in ele_text.lines(){
  let parts:Vec<&str>=line.split_whitespace().collect();
  if parts.len()>=5{
   let idx:Vec<Option<usize>>=parts[1..5].iter()
    .map(|p|p.parse::<usize>().ok().map(|i|i.saturating_sub(1))).collect();
   if idx.iter().all(|i|i.is_some()){
    let t=[idx[0].unwrap(),idx[1].unwrap(),idx[2].unwrap(),idx[3].unwrap()];
    mesh.tetras.push(t);
    if tetra_links{for (a,b) in [(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)]{
     mesh.add_link_unique(t[a],t[b],false);}}}}}
 if faces_from_tetras{mesh.faces=generate_boundary_faces(&mesh.tetras);}
 if face_links{let faces=mesh.faces.clone();
  for f in faces{mesh.add_link_unique(f[0],f[1],false);
   mesh.add_link_unique(f[1],f[2],false);
   mesh.add_link_unique(f[2],f[0],false);}}
 mesh}
/// VTK legacy ASCII subset: POINTS + CELLS(tetra) / POLYGONS.
pub fn create_from_vtk_text(text:&str)->SoftBodyMesh{
 let mut mesh=SoftBodyMesh::default();
 let mut lines=text.lines().peekable();
 while let Some(line)=lines.next(){
  let parts:Vec<&str>=line.split_whitespace().collect();
  if parts.first()==Some(&"POINTS")&&parts.len()>=2{
   if let Ok(n)=parts[1].parse::<usize>(){
    let mut read=0;
    while read<n{
     match lines.next(){Some(l)=>{
       let nums:Vec<Scalar>=l.split_whitespace()
        .filter_map(|p|p.parse().ok()).collect();
       for chunk in nums.chunks(3){
        if chunk.len()==3&&read<n{
         mesh.nodes.push(Vec3::new(chunk[0],chunk[1],chunk[2]));
         mesh.fixed.push(false);read+=1;}}},
      None=>break}}}}
  else if (parts.first()==Some(&"CELLS")||parts.first()==Some(&"POLYGONS"))
    &&parts.len()>=2{
   if let Ok(n)=parts[1].parse::<usize>(){
    for _ in 0..n{
     if let Some(l)=lines.next(){
      let nums:Vec<usize>=l.split_whitespace()
       .filter_map(|p|p.parse().ok()).collect();
      if nums.len()>=5&&nums[0]==4{
       mesh.tetras.push([nums[1],nums[2],nums[3],nums[4]]);}
      else if nums.len()>=4&&nums[0]==3{
       mesh.faces.push([nums[1],nums[2],nums[3]]);}}}}}}
 mesh}
#[cfg(test)]
mod tests{
 use super::*;
 #[test] fn rope_and_patch(){
  let rope=create_rope(Vec3::ZERO,Vec3::new(2.0,0.0,0.0),5,1);
  assert_eq!(rope.nodes.len(),5);assert_eq!(rope.links.len(),4);
  assert!(rope.fixed[0]&&!rope.fixed[4]);
  let patch=create_patch(Vec3::ZERO,Vec3::new(1.0,0.0,0.0),
   Vec3::new(0.0,0.0,1.0),Vec3::new(1.0,0.0,1.0),3,3,0b1111,true,0.0);
  assert_eq!(patch.nodes.len(),9);assert_eq!(patch.faces.len(),8);
  assert!(patch.fixed[0]&&patch.fixed[8]&&!patch.fixed[4]);
  assert_eq!(patch.uvs[8],(1.0,1.0));}
 #[test] fn ellipsoid_topology(){
  let e=create_ellipsoid(Vec3::ZERO,Vec3::new(1.0,2.0,1.0),8);
  assert_eq!(e.nodes[0],Vec3::new(0.0,2.0,0.0));
  assert!(!e.faces.is_empty()&&!e.links.is_empty());}
 #[test] fn barycentric_and_boundary(){
  let w=barycentric_weights_tetra(Vec3::ZERO,Vec3::new(1.0,0.0,0.0),
   Vec3::new(0.0,1.0,0.0),Vec3::new(0.0,0.0,1.0),
   Vec3::new(0.25,0.25,0.25));
  assert!(w.iter().all(|x|(x-0.25).abs()<1e-12));
  let faces=generate_boundary_faces(&[[0,1,2,3],[1,4,2,3]]);
  assert_eq!(faces.len(),6); // shared face removed twice
  let tri=barycentric_weights_triangle(Vec3::ZERO,Vec3::new(2.0,0.0,0.0),
   Vec3::new(0.0,2.0,0.0),Vec3::new(0.5,0.5,0.0));
  assert!((tri[0]-0.5).abs()<1e-12);}
 #[test] fn obj_and_duplicates_and_draw(){
  let mut mesh=create_from_tri_mesh(
   &[Vec3::ZERO,Vec3::new(1.0,0.0,0.0),Vec3::new(0.0,1.0,0.0)],
   &[[0,1,2],[2,1,0]],false);
  assert_eq!(duplicate_faces(&mesh).len(),1);
  assert!(write_obj(&mesh).contains("f 1 2 3"));
  assert_eq!(draw(&mesh,0x0002).len(),3);
  mesh.faces.clear();
  assert!(duplicate_faces(&mesh).is_empty());}
 #[test] fn tetgen_and_vtk_parse(){
  let mesh=create_from_tetgen_data(
   "4 3 0 0\n1 0 0 0\n2 1 0 0\n3 0 1 0\n4 0 0 1\n",
   "1 4 0\n1 1 2 3 4\n",true,true,true);
  assert_eq!(mesh.nodes.len(),4);assert_eq!(mesh.tetras.len(),1);
  assert_eq!(mesh.faces.len(),4);assert_eq!(mesh.links.len(),6);
  let vtk=create_from_vtk_text(
   "POINTS 3 float\n0 0 0 1 0 0\n0 1 0\nPOLYGONS 1 4\n3 0 1 2\n");
  assert_eq!(vtk.nodes.len(),3);assert_eq!(vtk.faces.len(),1);}
 #[test] fn link_reorder_is_permutation(){
  let links=vec![(0,1,false),(1,2,false),(2,3,false),(0,3,false)];
  let out=reoptimize_link_order(&links);
  assert_eq!(out.len(),4);
  for l in &links{assert!(out.contains(l));}}
}
