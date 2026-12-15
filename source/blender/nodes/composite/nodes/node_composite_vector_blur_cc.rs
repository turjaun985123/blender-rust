// Rust conversion of upstream Blender file `source/blender/nodes/composite/nodes/node_composite_vector_blur.cc`.
//
// Node definition (socket/property tables) plus execution logic over
// local stand-in types; no upstream code copied. Self-contained: this
// file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/composite/nodes/node_composite_vector_blur.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 714;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU/compositor pass execution, tiling and depth-aware gather omitted; CPU reference gather implemented";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "CompositorNodeVecBlur";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Vector Blur";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Uses the vector speed render pass to blur the image pixels in 2D";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_OP_FILTER";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum SocketKind{Bool,Int,Float,Vector,Color,String,Rotation,Matrix,
 IntVector,Menu,Geometry,Bundle,Closure,Extend}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Direction{Input,Output}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SocketDecl{pub name:&'static str,pub identifier:&'static str,
 pub kind:SocketKind,pub direction:Direction}
/// Declared sockets in declaration order (dynamic sockets, where the
/// original builds them from storage, are represented by their static
/// declaration entries).
pub const SOCKETS:&[SocketDecl]=&[
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Input},
 SocketDecl{name:"Image",identifier:"Image",kind:SocketKind::Color,direction:Direction::Output},
 SocketDecl{name:"Speed",identifier:"Speed",kind:SocketKind::Vector,direction:Direction::Input},
 SocketDecl{name:"Depth",identifier:"Z",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Samples",identifier:"Samples",kind:SocketKind::Int,direction:Direction::Input},
 SocketDecl{name:"Shutter",identifier:"Shutter",kind:SocketKind::Float,direction:Direction::Input},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&[];
pub fn inputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Input)}
pub fn outputs()->impl Iterator<Item=&'static SocketDecl>{
 SOCKETS.iter().filter(|s|s.direction==Direction::Output)}
pub fn socket(name:&str,direction:Direction)->Option<&'static SocketDecl>{
 SOCKETS.iter().find(|s|s.name==name&&s.direction==direction)}

pub type Vec3=[f32;3]; pub type Vec4=[f32;4]; pub type Color=[f32;4];
/// Quaternion stored as (w,x,y,z), Blender rotation convention.
pub type Quat=[f32;4];
/// Column-major 4x4 matrix: m[column][row].
pub type Mat4=[[f32;4];4];
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn v_add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v_sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v_scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v_dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v_cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v_len(a:Vec3)->f32{v_dot(a,a).sqrt()}
pub fn v_norm(a:Vec3)->Vec3{let l=v_len(a);if l>1e-12{v_scale(a,1.0/l)}else{[0.0,0.0,0.0]}}
pub fn v_lerp(a:Vec3,b:Vec3,t:f32)->Vec3{v_add(a,v_scale(v_sub(b,a),t.clamp(0.0,1.0)))}
pub fn q_norm(q:Quat)->Quat{let l=(q[0]*q[0]+q[1]*q[1]+q[2]*q[2]+q[3]*q[3]).sqrt();
 if l>1e-12{[q[0]/l,q[1]/l,q[2]/l,q[3]/l]}else{[1.0,0.0,0.0,0.0]}}
pub fn q_mul(a:Quat,b:Quat)->Quat{q_norm([
 a[0]*b[0]-a[1]*b[1]-a[2]*b[2]-a[3]*b[3],
 a[0]*b[1]+a[1]*b[0]+a[2]*b[3]-a[3]*b[2],
 a[0]*b[2]-a[1]*b[3]+a[2]*b[0]+a[3]*b[1],
 a[0]*b[3]+a[1]*b[2]-a[2]*b[1]+a[3]*b[0]])}
pub fn q_conj(q:Quat)->Quat{[q[0],-q[1],-q[2],-q[3]]}
pub fn q_axis_angle(axis:Vec3,angle:f32)->Quat{let n=v_norm(axis);
 if v_len(n)==0.0{return [1.0,0.0,0.0,0.0];}let h=angle*0.5;let s=h.sin();
 q_norm([h.cos(),n[0]*s,n[1]*s,n[2]*s])}
pub fn q_rotate(q:Quat,v:Vec3)->Vec3{let q=q_norm(q);let u=[q[1],q[2],q[3]];
 v_add(v_add(v_scale(v,q[0]*q[0]-v_dot(u,u)),v_scale(u,2.0*v_dot(u,v))),
       v_scale(v_cross(u,v),2.0*q[0]))}
pub fn q_slerp(a:Quat,b:Quat,t:f32)->Quat{let a=q_norm(a);let mut b=q_norm(b);
 let mut d=a[0]*b[0]+a[1]*b[1]+a[2]*b[2]+a[3]*b[3];
 if d<0.0{b=[-b[0],-b[1],-b[2],-b[3]];d=-d;}
 if d>0.9995{return q_norm([a[0]+(b[0]-a[0])*t,a[1]+(b[1]-a[1])*t,
   a[2]+(b[2]-a[2])*t,a[3]+(b[3]-a[3])*t]);}
 let th=d.clamp(-1.0,1.0).acos();let s=th.sin();
 let wa=((1.0-t)*th).sin()/s;let wb=(t*th).sin()/s;
 q_norm([a[0]*wa+b[0]*wb,a[1]*wa+b[1]*wb,a[2]*wa+b[2]*wb,a[3]*wa+b[3]*wb])}
/// XYZ intrinsic Euler (radians) to quaternion: q = qz? applied as X then Y then Z
/// via quaternion composition qz*qy*qx matching Blender XYZ order convention used here.
pub fn euler_xyz_to_quat(e:Vec3)->Quat{
 let qx=q_axis_angle([1.0,0.0,0.0],e[0]);
 let qy=q_axis_angle([0.0,1.0,0.0],e[1]);
 let qz=q_axis_angle([0.0,0.0,1.0],e[2]);
 q_mul(qz,q_mul(qy,qx))}
pub fn quat_to_euler_xyz(q:Quat)->Vec3{let q=q_norm(q);let (w,x,y,z)=(q[0],q[1],q[2],q[3]);
 let m00=1.0-2.0*(y*y+z*z);let m10=2.0*(x*y+z*w);let m20=2.0*(x*z-y*w);
 let m21=2.0*(y*z+x*w);let m22=1.0-2.0*(x*x+y*y);
 // For R = Rz*Ry*Rx: m20 = -sin(y)
 let ey=(-m20).clamp(-1.0,1.0).asin();
 if ey.cos().abs()>1e-6{[m21.atan2(m22),ey,m10.atan2(m00)]}
 else{[ (2.0*(x*w-y*z)).atan2(1.0-2.0*(x*x+z*z)),ey,0.0]}}
pub fn quat_to_mat3_cols(q:Quat)->[Vec3;3]{
 [q_rotate(q,[1.0,0.0,0.0]),q_rotate(q,[0.0,1.0,0.0]),q_rotate(q,[0.0,0.0,1.0])]}
pub fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{let mut r=[[0.0;4];4];
 for c in 0..4{for row in 0..4{let mut s=0.0;for k in 0..4{s+=a[k][row]*b[c][k];}r[c][row]=s;}}r}
pub fn mat_transpose(m:&Mat4)->Mat4{let mut r=[[0.0;4];4];
 for c in 0..4{for row in 0..4{r[row][c]=m[c][row];}}r}
pub fn mat_apply_point(m:&Mat4,p:Vec3)->Vec3{
 let w=m[0][3]*p[0]+m[1][3]*p[1]+m[2][3]*p[2]+m[3][3];
 let r=[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],
        m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],
        m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]];
 if w.abs()>1e-12&& (w-1.0).abs()>1e-12{v_scale(r,1.0/w)}else{r}}
pub fn mat_apply_dir(m:&Mat4,d:Vec3)->Vec3{
 [m[0][0]*d[0]+m[1][0]*d[1]+m[2][0]*d[2],
  m[0][1]*d[0]+m[1][1]*d[1]+m[2][1]*d[2],
  m[0][2]*d[0]+m[1][2]*d[1]+m[2][2]*d[2]]}
fn det3(m:[[f32;3];3])->f32{
 m[0][0]*(m[1][1]*m[2][2]-m[1][2]*m[2][1])
-m[0][1]*(m[1][0]*m[2][2]-m[1][2]*m[2][0])
+m[0][2]*(m[1][0]*m[2][1]-m[1][1]*m[2][0])}
pub fn mat_det(m:&Mat4)->f32{let mut s=0.0;
 for c in 0..4{let mut sub=[[0.0;3];3];let mut sc=0;
  for cc in 0..4{if cc==c{continue;}for r in 0..3{sub[sc][r]=m[cc][r+1];}sc+=1;}
  let sign=if c%2==0{1.0}else{-1.0};s+=sign*m[c][0]*det3(sub);}s}
pub fn mat_inverse(m:&Mat4)->Option<Mat4>{let d=mat_det(m);
 if d.abs()<1e-12{return None;}
 // adjugate via cofactors (row-major view a[row][col]=m[col][row])
 let a=|r:usize,c:usize|m[c][r];
 let mut inv=[[0.0;4];4];
 for r in 0..4{for c in 0..4{
   let mut sub=[[0.0;3];3];let mut sr=0;
   for rr in 0..4{if rr==c{continue;}let mut sc=0;
     for cc in 0..4{if cc==r{continue;}sub[sr][sc]=a(rr,cc);sc+=1;}sr+=1;}
   let sign=if (r+c)%2==0{1.0}else{-1.0};
   inv[c][r]=sign*det3(sub)/d;}}
 Some(inv)}
pub fn compose_trs(t:Vec3,q:Quat,s:Vec3)->Mat4{let cols=quat_to_mat3_cols(q);
 let mut m=IDENTITY;
 for c in 0..3{for r in 0..3{m[c][r]=cols[c][r]*s[c];}}
 m[3]=[t[0],t[1],t[2],1.0];m}
pub fn decompose_trs(m:&Mat4)->(Vec3,Quat,Vec3){
 let t=[m[3][0],m[3][1],m[3][2]];
 let mut scale=[0.0;3];let mut cols=[[0.0;3];3];
 for c in 0..3{let col=[m[c][0],m[c][1],m[c][2]];scale[c]=v_len(col);
   cols[c]=if scale[c]>1e-12{v_scale(col,1.0/scale[c])}else{col};}
 if mat_det(m)<0.0{scale[0]=-scale[0];cols[0]=v_scale(cols[0],-1.0);}
 // rotation matrix (row-major) from columns -> quaternion
 let (m00,m10,m20)=(cols[0][0],cols[0][1],cols[0][2]);
 let (m01,m11,m21)=(cols[1][0],cols[1][1],cols[1][2]);
 let (m02,m12,m22)=(cols[2][0],cols[2][1],cols[2][2]);
 let tr=m00+m11+m22;let q;
 if tr>0.0{let s=(tr+1.0).sqrt()*2.0;
   q=[0.25*s,(m21-m12)/s,(m02-m20)/s,(m10-m01)/s];}
 else if m00>m11&&m00>m22{let s=(1.0+m00-m11-m22).sqrt()*2.0;
   q=[(m21-m12)/s,0.25*s,(m01+m10)/s,(m02+m20)/s];}
 else if m11>m22{let s=(1.0+m11-m00-m22).sqrt()*2.0;
   q=[(m02-m20)/s,(m01+m10)/s,0.25*s,(m12+m21)/s];}
 else{let s=(1.0+m22-m00-m11).sqrt()*2.0;
   q=[(m10-m01)/s,(m02+m20)/s,(m12+m21)/s,0.25*s];}
 (t,q_norm(q),scale)}

#[derive(Clone,Debug,PartialEq)]
pub struct Image{pub width:usize,pub height:usize,pub pixels:Vec<Color>}
impl Image{
 pub fn new(width:usize,height:usize,fill:Color)->Self{Self{width,height,pixels:vec![fill;width*height]}}
 pub fn get(&self,x:i32,y:i32)->Color{
  let cx=x.clamp(0,self.width.saturating_sub(1) as i32)as usize;
  let cy=y.clamp(0,self.height.saturating_sub(1) as i32)as usize;
  self.pixels.get(cy*self.width+cx).copied().unwrap_or([0.0,0.0,0.0,1.0])}
 pub fn sample_bilinear(&self,x:f32,y:f32)->Color{
  let x0=x.floor() as i32;let y0=y.floor() as i32;
  let fx=x-x0 as f32;let fy=y-y0 as f32;let mut out=[0.0;4];
  for (dx,dy,w) in [(0,0,(1.0-fx)*(1.0-fy)),(1,0,fx*(1.0-fy)),(0,1,(1.0-fx)*fy),(1,1,fx*fy)]{
   let p=self.get(x0+dx,y0+dy);for i in 0..4{out[i]+=p[i]*w;}}out}
}
#[derive(Clone,Copy,Debug)]
pub struct VectorBlurParams{pub samples:i32,pub shutter:f32,pub curved:bool,
 pub iterations:u32,pub speed_min:f32,pub speed_max:f32}
impl Default for VectorBlurParams{fn default()->Self{
 Self{samples:32,shutter:0.5,curved:false,iterations:1,speed_min:0.0,speed_max:0.0}}}
/// Reference gather: average colour along the per-pixel 2D velocity,
/// centred on the pixel, spanning `shutter` frames. Depth gates samples
/// whose depth differs strongly from the centre depth (foreground bleed
/// suppression stand-in). Speed is in pixels/frame.
pub fn vector_blur(image:&Image,speed:&[Vec3],depth:&[f32],p:&VectorBlurParams)->Image{
 let mut out=Image::new(image.width,image.height,[0.0,0.0,0.0,1.0]);
 let samples=p.samples.clamp(1,256) as usize;
 for y in 0..image.height{for x in 0..image.width{
  let idx=y*image.width+x;
  let v=speed.get(idx).copied().unwrap_or([0.0;3]);
  let mut vx=v[0];let mut vy=v[1];
  let mag=(vx*vx+vy*vy).sqrt();
  if p.speed_max>0.0&&mag>p.speed_max{let s=p.speed_max/mag;vx*=s;vy*=s;}
  if mag<p.speed_min{vx=0.0;vy=0.0;}
  // Upstream gather_blur returns early for sub-half-pixel motion; with
  // exactly zero velocity the result is the centre pixel itself. Taking
  // it directly avoids f32 accumulation error from averaging `samples`
  // copies of the same colour (32 copies of 0.2 sum/divide to
  // 0.19999994, not 0.2), so zero speed is an exact identity.
  if vx==0.0&&vy==0.0{out.pixels[idx]=image.get(x as i32,y as i32);continue;}
  let centre_depth=depth.get(idx).copied().unwrap_or(0.0);
  let mut acc=[0.0f32;4];let mut wsum=0.0f32;
  for i in 0..samples{
   let t=if samples==1{0.0}else{i as f32/(samples-1)as f32-0.5};
   let sx=x as f32+vx*p.shutter*t;let sy=y as f32+vy*p.shutter*t;
   let d=depth.get((sy.round().clamp(0.0,(image.height-1)as f32)as usize)*image.width
        +(sx.round().clamp(0.0,(image.width-1)as f32)as usize)).copied().unwrap_or(centre_depth);
   // Reject samples far behind the centre surface.
   if centre_depth>0.0&&d>centre_depth*1.5+1e-6{continue;}
   let c=image.sample_bilinear(sx,sy);
   for k in 0..4{acc[k]+=c[k];}wsum+=1.0;}
  if wsum>0.0{for k in 0..4{acc[k]/=wsum;}}
  out.pixels[idx]=acc;}}
 out}
pub fn execute(image:&Image,speed:&[Vec3],depth:&[f32],p:&VectorBlurParams)->Image{
 let mut cur=vector_blur(image,speed,depth,p);
 for _ in 1..p.iterations.max(1){cur=vector_blur(&cur,speed,depth,p);}cur}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn zero_speed_is_identity(){
  let img=Image::new(3,2,[0.2,0.4,0.6,1.0]);
  let out=execute(&img,&vec![[0.0;3];6],&vec![0.0;6],&VectorBlurParams::default());
  assert_eq!(out.pixels,img.pixels);}
 #[test]fn blur_spreads_bright_pixel(){
  let mut img=Image::new(5,1,[0.0,0.0,0.0,1.0]);img.pixels[2]=[1.0,1.0,1.0,1.0];
  let out=vector_blur(&img,&vec![[4.0,0.0,0.0];5],&vec![0.0;5],
    &VectorBlurParams{samples:5,shutter:1.0,..Default::default()});
  assert!(out.pixels[1][0]>0.0&&out.pixels[2][0]<1.0);}
}
