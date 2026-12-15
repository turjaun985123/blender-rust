//! Rust port of `extern/mantaflow/preprocessed/shapes.h` (third-party: MantaFlow, Apache-2.0).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/shapes.h";
pub const ORIGINAL_LINES: u32 = 671;
pub const STATUS: &str = "written-partial: PbClass/Python wrappers (_W_*), Grid/Mesh applyToGrid/collideMesh/generateMesh/generateLevelset bodies (in shapes.cpp) unported";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)]
pub enum GridType{TypeNone=0,TypeBox=1,TypeSphere=2,TypeCylinder=3,TypeSlope=4}
pub trait Shape{
 fn grid_type(&self)->GridType;
 fn center(&self)->Vec3{Vec3::ZERO}
 fn set_center(&mut self,_c:Vec3){}
 fn extent(&self)->Vec3{Vec3::ZERO}
 fn is_inside(&self,pos:Vec3)->bool;
 fn is_inside_grid(&self,i:i32,j:i32,k:i32)->bool{self.is_inside(Vec3::new(i as f32+0.5,j as f32+0.5,k as f32+0.5))}
 /// Signed-distance estimate where analytic; negative inside.
 fn signed_distance(&self,pos:Vec3)->f32{if self.is_inside(pos){-0.5}else{0.5}}
 /// Rasterise into a dense flag field (row-major x fastest), honouring respect mask.
 fn apply_to_grid(&self,dims:[usize;3],flags:&mut [bool],respect:Option<&[bool]>){
  for k in 0..dims[2]{for j in 0..dims[1]{for i in 0..dims[0]{
   let idx=(k*dims[1]+j)*dims[0]+i;
   if respect.map_or(true,|r|r.get(idx).copied().unwrap_or(false)){
     if let Some(f)=flags.get_mut(idx){*f=self.is_inside_grid(i as i32,j as i32,k as i32);}
   }}}}
 }
 /// Smooth (level-set-like) field: signed distance blurred by sigma, shifted.
 fn apply_to_grid_smooth(&self,dims:[usize;3],phi:&mut [f32],sigma:f32,shift:f32){
  let s=if sigma>0.0{sigma}else{1.0};
  for k in 0..dims[2]{for j in 0..dims[1]{for i in 0..dims[0]{
   let idx=(k*dims[1]+j)*dims[0]+i;
   let p=Vec3::new(i as f32+0.5,j as f32+0.5,k as f32+0.5);
   if let Some(v)=phi.get_mut(idx){*v=(self.signed_distance(p)-shift)/s;}
  }}}
 }
}
#[derive(Clone,Copy,Debug,Default)] pub struct NullShape;
impl Shape for NullShape{
 fn grid_type(&self)->GridType{GridType::TypeNone}
 fn is_inside(&self,_p:Vec3)->bool{false}
 fn signed_distance(&self,_p:Vec3)->f32{f32::INFINITY}
}
#[derive(Clone,Copy,Debug)]
pub struct BoxShape{pub p0:Vec3,pub p1:Vec3}
impl BoxShape{
 /// Mirrors Box(parent,center,p0,p1,size): explicit corners win, else center±size/2.
 pub fn new(center:Option<Vec3>,p0:Option<Vec3>,p1:Option<Vec3>,size:Option<Vec3>)->Self{
  if let (Some(a),Some(b))=(p0,p1){return Self{p0:a,p1:b};}
  let c=center.unwrap_or(Vec3::ZERO);let half=size.unwrap_or(Vec3::splat(1.0))*0.5;
  Self{p0:c-half,p1:c+half}}
 pub fn size(&self)->Vec3{self.p1-self.p0}
}
impl Shape for BoxShape{
 fn grid_type(&self)->GridType{GridType::TypeBox}
 fn center(&self)->Vec3{(self.p0+self.p1)*0.5}
 fn set_center(&mut self,c:Vec3){let dh=(self.p1-self.p0)*0.5;self.p0=c-dh;self.p1=c+dh;}
 fn extent(&self)->Vec3{self.size()}
 fn is_inside(&self,p:Vec3)->bool{p.x>=self.p0.x&&p.x<=self.p1.x&&p.y>=self.p0.y&&p.y<=self.p1.y&&p.z>=self.p0.z&&p.z<=self.p1.z}
 fn signed_distance(&self,p:Vec3)->f32{
  let c=self.center();let h=self.size()*0.5;let d=Vec3::new((p.x-c.x).abs()-h.x,(p.y-c.y).abs()-h.y,(p.z-c.z).abs()-h.z);
  let outside=Vec3::new(d.x.max(0.0),d.y.max(0.0),d.z.max(0.0)).norm();
  outside+d.x.max(d.y.max(d.z)).min(0.0)}
}
#[derive(Clone,Copy,Debug)]
pub struct Sphere{pub center:Vec3,pub radius:f32,pub scale:Vec3}
impl Sphere{
 pub fn new(center:Vec3,radius:f32,scale:Vec3)->Self{Self{center,radius:radius.abs(),scale}}
 fn local(&self,p:Vec3)->Vec3{Vec3::new((p.x-self.center.x)/self.scale.x.max(1e-6),(p.y-self.center.y)/self.scale.y.max(1e-6),(p.z-self.center.z)/self.scale.z.max(1e-6))}
}
impl Shape for Sphere{
 fn grid_type(&self)->GridType{GridType::TypeSphere}
 fn center(&self)->Vec3{self.center}
 fn set_center(&mut self,c:Vec3){self.center=c;}
 fn extent(&self)->Vec3{Vec3::splat(2.0*self.radius)}
 fn is_inside(&self,p:Vec3)->bool{self.local(p).norm2()<=self.radius*self.radius}
 fn signed_distance(&self,p:Vec3)->f32{self.local(p).norm()-self.radius}
}
#[derive(Clone,Copy,Debug)]
pub struct Cylinder{pub center:Vec3,pub radius:f32,pub z_dir:Vec3,pub half_len:f32}
impl Cylinder{
 /// `z` is axis vector; its length is half-length in upstream convention stored as mZ.
 pub fn new(center:Vec3,radius:f32,z:Vec3)->Self{let l=z.norm();Self{center,radius:radius.abs(),z_dir:if l>0.0{z/l}else{Vec3::new(0.0,0.0,1.0)},half_len:l}}
 pub fn set_radius(&mut self,r:f32){self.radius=r.abs();}
 pub fn set_z(&mut self,z:Vec3){*self=Self::new(self.center,self.radius,z);}
 fn axial_radial(&self,p:Vec3)->(f32,f32){let d=p-self.center;let a=d.dot(self.z_dir);let r=(d-self.z_dir*a).norm();(a,r)}
}
impl Shape for Cylinder{
 fn grid_type(&self)->GridType{GridType::TypeCylinder}
 fn center(&self)->Vec3{self.center}
 fn set_center(&mut self,c:Vec3){self.center=c;}
 fn extent(&self)->Vec3{Vec3::splat(2.0*(self.half_len*self.half_len+self.radius*self.radius).sqrt())}
 fn is_inside(&self,p:Vec3)->bool{let(a,r)=self.axial_radial(p);a.abs()<=self.half_len&&r<=self.radius}
 fn signed_distance(&self,p:Vec3)->f32{let(a,r)=self.axial_radial(p);(r-self.radius).max(a.abs()-self.half_len)}
}
#[derive(Clone,Copy,Debug)]
pub struct Slope{pub angle_xy:f32,pub angle_yz:f32,pub origin:f32,pub grid_size:Vec3}
impl Slope{
 pub fn new(angle_xy:f32,angle_yz:f32,origin:f32,grid_size:Vec3)->Self{Self{angle_xy,angle_yz,origin,grid_size}}
 /// Plane normal from the two slope angles.
 pub fn normal(&self)->Vec3{Vec3::new(-self.angle_xy.tan(),-self.angle_yz.tan(),1.0).normalized()}
}
impl Shape for Slope{
 fn grid_type(&self)->GridType{GridType::TypeSlope}
 fn center(&self)->Vec3{self.grid_size*0.5}
 fn extent(&self)->Vec3{self.grid_size}
 fn is_inside(&self,p:Vec3)->bool{self.signed_distance(p)<=0.0}
 fn signed_distance(&self,p:Vec3)->f32{self.normal().dot(p)-self.origin}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn box_center_move(){let mut b=BoxShape::new(Some(Vec3::ZERO),None,None,Some(Vec3::splat(2.0)));assert!(b.is_inside(Vec3::ZERO));b.set_center(Vec3::splat(10.0));assert!(!b.is_inside(Vec3::ZERO));assert!(b.is_inside(Vec3::splat(10.0)));}
 #[test] fn sphere_and_cylinder(){let s=Sphere::new(Vec3::ZERO,2.0,Vec3::splat(1.0));assert!(s.signed_distance(Vec3::ZERO)<0.0);let c=Cylinder::new(Vec3::ZERO,1.0,Vec3::new(0.0,0.0,3.0));assert!(c.is_inside(Vec3::new(0.5,0.0,2.9)));assert!(!c.is_inside(Vec3::new(0.0,0.0,3.1)));}
 #[test] fn rasterise(){let b=BoxShape::new(None,Some(Vec3::ZERO),Some(Vec3::splat(2.0)),None);let mut f=vec![false;27];b.apply_to_grid([3,3,3],&mut f,None);assert_eq!(f.iter().filter(|x|**x).count(),8);}
}
