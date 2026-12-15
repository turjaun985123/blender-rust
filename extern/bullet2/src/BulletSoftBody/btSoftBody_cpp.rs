//! Rust port of `extern/bullet2/src/BulletSoftBody/btSoftBody.cpp` (Blender upstream 7d892b4e).
//! License: zlib-style Bullet license (Erwin Coumans). Independent safe-Rust reimplementation;
//! original C/C++ is not copied verbatim. See STATUS for omissions.
pub const ORIGINAL_PATH: &str = "extern/bullet2/src/BulletSoftBody/btSoftBody.cpp";
pub const ORIGINAL_LINES: u32 = 4724;
pub const STATUS: &str = "written-partial: cluster generation/solving, joints, anchor solving, aero lift/drag detail, Dbvt trees, contact impulse matrices and serialization omitted; node/link/face/tetra construction, mass, forces, integration, constraint projection, normals, volume, transform and ray cast implemented";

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
 pub fn component_min(self,o:Self)->Self{Self::new(self.x.min(o.x),self.y.min(o.y),self.z.min(o.z))}
 pub fn component_max(self,o:Self)->Self{Self::new(self.x.max(o.x),self.y.max(o.y),self.z.max(o.z))}
}
impl std::ops::Add for Vec3{type Output=Self;fn add(self,o:Self)->Self{Self::new(self.x+o.x,self.y+o.y,self.z+o.z)}}
impl std::ops::Sub for Vec3{type Output=Self;fn sub(self,o:Self)->Self{Self::new(self.x-o.x,self.y-o.y,self.z-o.z)}}
impl std::ops::Mul<Scalar> for Vec3{type Output=Self;fn mul(self,s:Scalar)->Self{Self::new(self.x*s,self.y*s,self.z*s)}}
impl std::ops::Div<Scalar> for Vec3{type Output=Self;fn div(self,s:Scalar)->Self{self*(1.0/s)}}
impl std::ops::Neg for Vec3{type Output=Self;fn neg(self)->Self{self*(-1.0)}}
impl std::ops::AddAssign for Vec3{fn add_assign(&mut self,o:Self){*self=*self+o;}}
impl std::ops::SubAssign for Vec3{fn sub_assign(&mut self,o:Self){*self=*self-o;}}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Material{pub k_lst:f64,pub k_ast:f64,pub k_vst:f64}
impl Default for Material{fn default()->Self{Self{k_lst:1.0,k_ast:1.0,k_vst:1.0}}}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Node{pub x:Vec3,pub q:Vec3,pub v:Vec3,pub f:Vec3,pub n:Vec3,
 pub inv_mass:f64,pub area:f64,pub attached:bool}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Link{pub a:usize,pub b:usize,pub rest:f64,pub bending:bool,pub material:usize}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Face{pub n:[usize;3],pub normal:Vec3,pub rest_area:f64,pub material:usize}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Tetra{pub n:[usize;4],pub rest_volume:f64,pub material:usize}
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Anchor{pub node:usize,pub body:u64,pub local:Vec3,pub influence:f64}
#[derive(Clone,Debug)]
pub struct SoftBody{
 pub nodes:Vec<Node>,pub links:Vec<Link>,pub faces:Vec<Face>,pub tetras:Vec<Tetra>,
 pub materials:Vec<Material>,pub anchors:Vec<Anchor>,pub notes:Vec<String>,
 pub gravity:Vec3,pub damping:f64,pub friction:f64,pub pressure:f64,
 pub bounds_min:Vec3,pub bounds_max:Vec3,pub collision_margin:f64,
 pub disabled_collision_objects:Vec<u64>,pub solver_id:Option<u64>,
 pub rest_volume:f64,pub rest_center:Vec3}
impl Default for SoftBody{fn default()->Self{Self::new()}}
impl SoftBody{
 pub fn new()->Self{Self{nodes:Vec::new(),links:Vec::new(),faces:Vec::new(),tetras:Vec::new(),
  materials:vec![Material::default()],anchors:Vec::new(),notes:Vec::new(),
  gravity:Vec3::new(0.0,-10.0,0.0),damping:0.0,friction:0.0,pressure:0.0,
  bounds_min:Vec3::ZERO,bounds_max:Vec3::ZERO,collision_margin:0.0,
  disabled_collision_objects:Vec::new(),solver_id:None,rest_volume:0.0,rest_center:Vec3::ZERO}}
 pub fn append_material(&mut self)->usize{self.materials.push(Material::default());
  self.materials.len()-1}
 pub fn append_note(&mut self,text:&str){self.notes.push(text.to_owned());}
 pub fn append_node(&mut self,x:Vec3,mass:f64)->usize{
  let inv=if mass>0.0{1.0/mass}else{0.0};
  self.nodes.push(Node{x,q:x,v:Vec3::ZERO,f:Vec3::ZERO,n:Vec3::ZERO,inv_mass:inv,
   area:0.0,attached:false});self.update_bounds();self.nodes.len()-1}
 pub fn check_link(&self,a:usize,b:usize)->bool{
  self.links.iter().any(|l|(l.a==a&&l.b==b)||(l.a==b&&l.b==a))}
 pub fn append_link(&mut self,a:usize,b:usize,material:usize)->Option<usize>{
  if a>=self.nodes.len()||b>=self.nodes.len()||a==b{return None;}
  let rest=(self.nodes[a].x-self.nodes[b].x).length();
  self.links.push(Link{a,b,rest,bending:false,material});Some(self.links.len()-1)}
 pub fn check_face(&self,n:[usize;3])->bool{self.faces.iter().any(|f|{
  let mut x=f.n;let mut y=n;x.sort_unstable();y.sort_unstable();x==y})}
 pub fn append_face(&mut self,n:[usize;3],material:usize)->Option<usize>{
  if n.iter().any(|&i|i>=self.nodes.len()){return None;}
  let (a,b,c)=(self.nodes[n[0]].x,self.nodes[n[1]].x,self.nodes[n[2]].x);
  let area=(b-a).cross(c-a).length()*0.5;
  self.faces.push(Face{n,normal:(b-a).cross(c-a).normalized(),rest_area:area,material});
  Some(self.faces.len()-1)}
 pub fn append_tetra(&mut self,n:[usize;4],material:usize)->Option<usize>{
  if n.iter().any(|&i|i>=self.nodes.len()){return None;}
  let v=self.tetra_volume(n);self.tetras.push(Tetra{n,rest_volume:v,material});
  Some(self.tetras.len()-1)}
 fn tetra_volume(&self,n:[usize;4])->f64{let a=self.nodes[n[0]].x;
  (self.nodes[n[1]].x-a).dot((self.nodes[n[2]].x-a).cross(self.nodes[n[3]].x-a))/6.0}
 pub fn append_anchor(&mut self,node:usize,body:u64,local:Vec3,influence:f64)->bool{
  if node>=self.nodes.len(){return false;}
  self.anchors.push(Anchor{node,body,local,influence:influence.clamp(0.0,1.0)});true}
 pub fn remove_anchor(&mut self,node:usize){self.anchors.retain(|a|a.node!=node);}
 pub fn set_mass(&mut self,node:usize,mass:f64){if let Some(n)=self.nodes.get_mut(node){
  n.inv_mass=if mass>0.0{1.0/mass}else{0.0};}}
 pub fn get_mass(&self,node:usize)->f64{self.nodes.get(node)
  .map(|n|if n.inv_mass>0.0{1.0/n.inv_mass}else{0.0}).unwrap_or(0.0)}
 pub fn total_mass(&self)->f64{(0..self.nodes.len()).map(|i|self.get_mass(i)).sum()}
 pub fn set_total_mass(&mut self,total:f64,from_faces:bool){
  if self.nodes.is_empty()||total<=0.0{return;}
  if from_faces{self.update_node_areas();}
  let weights:Vec<f64>=self.nodes.iter().map(|n|
   if from_faces&&n.area>0.0{n.area}else{1.0}).collect();
  let sum:f64=weights.iter().sum();
  for (n,w) in self.nodes.iter_mut().zip(weights){
   let m=total*w/sum;n.inv_mass=if m>0.0{1.0/m}else{0.0};}}
 pub fn volume(&self)->f64{
  if !self.tetras.is_empty(){return self.tetras.iter().map(|t|self.tetra_volume(t.n)).sum();}
  // Divergence theorem over closed face mesh.
  self.faces.iter().map(|f|{let a=self.nodes[f.n[0]].x;
   a.dot(self.nodes[f.n[1]].x.cross(self.nodes[f.n[2]].x))/6.0}).sum()}
 pub fn center_of_mass(&self)->Vec3{let mut m=0.0;let mut c=Vec3::ZERO;
  for i in 0..self.nodes.len(){let mi=self.get_mass(i);m+=mi;c+=self.nodes[i].x*mi;}
  if m>0.0{c/m}else if self.nodes.is_empty(){Vec3::ZERO}
  else{self.nodes.iter().fold(Vec3::ZERO,|s,n|s+n.x)/self.nodes.len() as f64}}
 pub fn linear_velocity(&self)->Vec3{let mut m=0.0;let mut v=Vec3::ZERO;
  for i in 0..self.nodes.len(){let mi=self.get_mass(i);m+=mi;v+=self.nodes[i].v*mi;}
  if m>0.0{v/m}else{Vec3::ZERO}}
 pub fn set_velocity(&mut self,v:Vec3){for n in &mut self.nodes{n.v=v;}}
 pub fn add_velocity(&mut self,v:Vec3){for n in &mut self.nodes{n.v+=v;}}
 pub fn add_force(&mut self,force:Vec3){for n in &mut self.nodes{if n.inv_mass>0.0{n.f+=force;}}}
 pub fn add_force_to_node(&mut self,node:usize,force:Vec3){
  if let Some(n)=self.nodes.get_mut(node){n.f+=force;}}
 /// Aerodynamic drag on one face: force opposing face velocity, scaled by
 /// projected area and medium density (simplified V/F two-sided model).
 pub fn add_aero_force_to_face(&mut self,face:usize,wind:Vec3,density:f64){
  let Some(f)=self.faces.get(face).copied()else{return};
  let vel=(self.nodes[f.n[0]].v+self.nodes[f.n[1]].v+self.nodes[f.n[2]].v)/3.0;
  let rel=wind-vel;let speed=rel.length();if speed<1e-12{return;}
  let proj=f.normal.dot(rel/speed).abs();
  let force=rel*(0.5*density*speed*f.rest_area*proj/3.0);
  for &i in &f.n{self.nodes[i].f+=force;}}
 pub fn update_bounds(&mut self){
  if self.nodes.is_empty(){self.bounds_min=Vec3::ZERO;self.bounds_max=Vec3::ZERO;return;}
  let mut lo=self.nodes[0].x;let mut hi=lo;
  for n in &self.nodes{lo=lo.component_min(n.x);hi=hi.component_max(n.x);}
  let m=Vec3::new(self.collision_margin,self.collision_margin,self.collision_margin);
  self.bounds_min=lo-m;self.bounds_max=hi+m;}
 pub fn update_node_areas(&mut self){for n in &mut self.nodes{n.area=0.0;}
  for f in self.faces.clone(){let a=(self.nodes[f.n[1]].x-self.nodes[f.n[0]].x)
   .cross(self.nodes[f.n[2]].x-self.nodes[f.n[0]].x).length()*0.5/3.0;
   for &i in &f.n{self.nodes[i].area+=a;}}}
 pub fn update_normals(&mut self){for n in &mut self.nodes{n.n=Vec3::ZERO;}
  for fi in 0..self.faces.len(){let f=self.faces[fi];
   let cr=(self.nodes[f.n[1]].x-self.nodes[f.n[0]].x)
    .cross(self.nodes[f.n[2]].x-self.nodes[f.n[0]].x);
   self.faces[fi].normal=cr.normalized();
   for &i in &f.n{self.nodes[i].n+=cr;}}
  for n in &mut self.nodes{n.n=n.n.normalized();}}
 pub fn update_constants(&mut self){self.rest_volume=self.volume();
  self.rest_center=self.center_of_mass();self.update_normals();self.update_bounds();}
 pub fn translate(&mut self,d:Vec3){for n in &mut self.nodes{n.x+=d;n.q+=d;}
  self.update_bounds();}
 pub fn rotate(&mut self,axis:Vec3,angle:f64){let a=axis.normalized();
  if a.length2()==0.0{return;}let (s,c)=(angle.sin(),angle.cos());
  let rot=|p:Vec3|p*c+a.cross(p)*s+a*(a.dot(p)*(1.0-c));
  for n in &mut self.nodes{n.x=rot(n.x);n.q=rot(n.q);n.v=rot(n.v);}
  self.update_normals();self.update_bounds();}
 pub fn transform(&mut self,basis:[Vec3;3],origin:Vec3){
  let xf=|p:Vec3|Vec3::new(basis[0].dot(p),basis[1].dot(p),basis[2].dot(p))+origin;
  for n in &mut self.nodes{n.x=xf(n.x);n.q=xf(n.q);}self.update_bounds();}
 /// One position-based-dynamics step: predict, project links/tetras,
 /// then recover velocities. Returns max link strain after projection.
 pub fn step(&mut self,dt:f64,iterations:usize)->f64{
  if dt<=0.0{return 0.0;}
  let damp=(1.0-self.damping).clamp(0.0,1.0);
  for n in &mut self.nodes{n.q=n.x;
   if n.inv_mass>0.0&&!n.attached{
    n.v=(n.v+(self.gravity+n.f*n.inv_mass)*dt)*damp;n.x+=n.v*dt;}
   n.f=Vec3::ZERO;}
  for _ in 0..iterations.max(1){self.solve_links();self.solve_tetra_volumes();}
  for n in &mut self.nodes{if n.inv_mass>0.0&&!n.attached{n.v=(n.x-n.q)/dt;}}
  self.update_bounds();self.max_link_strain()}
 fn solve_links(&mut self){for li in 0..self.links.len(){let l=self.links[li];
  let k=self.materials.get(l.material).map(|m|m.k_lst).unwrap_or(1.0).clamp(0.0,1.0);
  let (ia,ib)=(self.nodes[l.a].inv_mass,self.nodes[l.b].inv_mass);
  let w=ia+ib;if w<=0.0{continue;}
  let d=self.nodes[l.b].x-self.nodes[l.a].x;let len=d.length();
  if len<1e-12{continue;}
  let corr=d*((len-l.rest)/len*k/w);
  if !self.nodes[l.a].attached{self.nodes[l.a].x+=corr*ia;}
  if !self.nodes[l.b].attached{self.nodes[l.b].x-=corr*ib;}}}
 fn solve_tetra_volumes(&mut self){for ti in 0..self.tetras.len(){let t=self.tetras[ti];
  let k=self.materials.get(t.material).map(|m|m.k_vst).unwrap_or(1.0).clamp(0.0,1.0);
  if k<=0.0{continue;}
  let p:[Vec3;4]=[self.nodes[t.n[0]].x,self.nodes[t.n[1]].x,
   self.nodes[t.n[2]].x,self.nodes[t.n[3]].x];
  // Gradients of signed volume wrt each vertex.
  let grad=[(p[2]-p[1]).cross(p[3]-p[1])/6.0,(p[2]-p[0]).cross(p[3]-p[0])/(-6.0),
            (p[1]-p[0]).cross(p[3]-p[0])/6.0,(p[1]-p[0]).cross(p[2]-p[0])/(-6.0)];
  let vol=(p[1]-p[0]).dot((p[2]-p[0]).cross(p[3]-p[0]))/6.0;
  let mut denom=0.0;for i in 0..4{denom+=self.nodes[t.n[i]].inv_mass*grad[i].length2();}
  if denom<1e-14{continue;}
  let lambda=-(vol-t.rest_volume)*k/denom;
  for i in 0..4{let idx=t.n[i];if !self.nodes[idx].attached{
   let w=self.nodes[idx].inv_mass;self.nodes[idx].x+=grad[i]*(lambda*w);}}}}
 pub fn max_link_strain(&self)->f64{self.links.iter().map(|l|{
  if l.rest<=0.0{0.0}else{((self.nodes[l.b].x-self.nodes[l.a].x).length()-l.rest).abs()/l.rest}
  }).fold(0.0,f64::max)}
 /// Moller-Trumbore ray cast against faces; returns (face, fraction).
 pub fn ray_cast(&self,from:Vec3,to:Vec3)->Option<(usize,f64)>{
  let dir=to-from;let mut best:Option<(usize,f64)>=None;
  for (fi,f) in self.faces.iter().enumerate(){
   let (a,b,c)=(self.nodes[f.n[0]].x,self.nodes[f.n[1]].x,self.nodes[f.n[2]].x);
   let e1=b-a;let e2=c-a;let p=dir.cross(e2);let det=e1.dot(p);
   if det.abs()<1e-12{continue;}
   let inv=1.0/det;let tv=from-a;let u=tv.dot(p)*inv;
   if !(0.0..=1.0).contains(&u){continue;}
   let q=tv.cross(e1);let v=dir.dot(q)*inv;
   if v<0.0||u+v>1.0{continue;}
   let t=e2.dot(q)*inv;
   if (0.0..=1.0).contains(&t)&&best.map(|(_,bt)|t<bt).unwrap_or(true){best=Some((fi,t));}}
  best}
 pub fn disable_collision_with(&mut self,object:u64){
  if !self.disabled_collision_objects.contains(&object){
   self.disabled_collision_objects.push(object);}}
 pub fn collision_enabled_with(&self,object:u64)->bool{
  !self.disabled_collision_objects.contains(&object)}
}
#[cfg(test)] mod tests{use super::*;
 fn cloth()->SoftBody{let mut b=SoftBody::new();b.gravity=Vec3::ZERO;
  b.append_node(Vec3::ZERO,1.0);b.append_node(Vec3::new(1.0,0.0,0.0),1.0);
  b.append_node(Vec3::new(1.0,1.0,0.0),1.0);b.append_node(Vec3::new(0.0,1.0,0.0),1.0);
  b.append_link(0,1,0);b.append_link(1,2,0);b.append_link(2,3,0);b.append_link(3,0,0);
  b.append_face([0,1,2],0);b.append_face([0,2,3],0);b}
 #[test] fn mass_and_bounds(){let mut b=cloth();b.set_total_mass(8.0,false);
  assert!((b.total_mass()-8.0).abs()<1e-9);assert_eq!(b.bounds_max.x,1.0);}
 #[test] fn stretched_link_recovers(){let mut b=cloth();
  b.nodes[1].x.x=2.0;let s=b.step(0.016,20);assert!(s<0.05,"strain {s}");}
 #[test] fn ray_hits_cloth(){let b=cloth();
  let hit=b.ray_cast(Vec3::new(0.5,0.5,1.0),Vec3::new(0.5,0.5,-1.0));
  assert!(hit.is_some()&&(hit.unwrap().1-0.5).abs()<1e-9);}
 #[test] fn gravity_moves_down(){let mut b=cloth();b.gravity=Vec3::new(0.0,-10.0,0.0);
  b.step(0.1,1);assert!(b.center_of_mass().y<0.5);}
}
