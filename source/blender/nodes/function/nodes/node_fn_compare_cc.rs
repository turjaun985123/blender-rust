//! Rust conversion of upstream Blender file `source/blender/nodes/function/nodes/node_fn_compare.cc`.
//!
//! Node definition (socket/property tables) plus execution logic over
//! local stand-in types; no upstream code copied. Self-contained: this
//! file does not depend on sibling conversions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/function/nodes/node_fn_compare.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1111;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: GPU shader generation and data-block comparison omitted; all scalar/vector/color/string modes implemented";

/// Registered node type idname (empty for non-node files).
pub const IDNAME: &str = "FunctionNodeCompare";
/// UI name of the node (empty for non-node files).
pub const UI_NAME: &str = "Compare";
/// UI description of the node.
pub const UI_DESCRIPTION: &str = "Perform a comparison operation on the two given inputs";
/// Node class constant name from the original registration.
pub const NODE_CLASS: &str = "NODE_CLASS_CONVERTER";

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
 SocketDecl{name:"C",identifier:"C",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Angle",identifier:"Angle",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Epsilon",identifier:"Epsilon",kind:SocketKind::Float,direction:Direction::Input},
 SocketDecl{name:"Result",identifier:"Result",kind:SocketKind::Bool,direction:Direction::Output},
];
/// RNA property names exposed in the node layout.
pub const PROPERTIES:&[&str]=&["data_type",
 "mode",
 "operation"];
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

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CompareOperation{LessThan,LessEqual,GreaterThan,GreaterEqual,
 Equal,NotEqual,Brighter,Darker}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CompareMode{Element,Length,Average,DotProduct,Direction}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum CompareDataType{Float,Int,Vector,Color,String,Bool,Rotation,Matrix}
impl CompareOperation{
 pub fn apply_scalar(&self,a:f32,b:f32,epsilon:f32)->bool{match self{
  Self::LessThan=>a<b,Self::LessEqual=>a<=b,
  Self::GreaterThan=>a>b,Self::GreaterEqual=>a>=b,
  Self::Equal=>(a-b).abs()<=epsilon,
  Self::NotEqual=>(a-b).abs()>epsilon,
  Self::Brighter=>a>b,Self::Darker=>a<b}}}
pub fn compare_float(op:CompareOperation,a:f32,b:f32,epsilon:f32)->bool{
 op.apply_scalar(a,b,epsilon)}
pub fn compare_int(op:CompareOperation,a:i32,b:i32)->bool{
 op.apply_scalar(a as f32,b as f32,0.0)}
pub fn compare_bool(op:CompareOperation,a:bool,b:bool)->bool{
 match op{CompareOperation::Equal=>a==b,CompareOperation::NotEqual=>a!=b,
          _=>false}}
pub fn compare_string(op:CompareOperation,a:&str,b:&str)->bool{match op{
 CompareOperation::Equal=>a==b,CompareOperation::NotEqual=>a!=b,
 CompareOperation::LessThan=>a<b,CompareOperation::LessEqual=>a<=b,
 CompareOperation::GreaterThan=>a>b,CompareOperation::GreaterEqual=>a>=b,
 _=>false}}
fn luminance(c:Color)->f32{0.2126*c[0]+0.7152*c[1]+0.0722*c[2]}
pub fn compare_color(op:CompareOperation,a:Color,b:Color,epsilon:f32)->bool{
 match op{
  CompareOperation::Brighter=>luminance(a)>luminance(b),
  CompareOperation::Darker=>luminance(a)<luminance(b),
  CompareOperation::Equal=>a.iter().zip(b.iter())
     .all(|(x,y)|(x-y).abs()<=epsilon),
  CompareOperation::NotEqual=>a.iter().zip(b.iter())
     .any(|(x,y)|(x-y).abs()>epsilon),
  _=>op.apply_scalar(luminance(a),luminance(b),epsilon)}}
/// Vector compare. Element mode is component-wise AND for ordering ops;
/// `c` is the third input used by Dot Product mode; `angle` (radians)
/// is the threshold for Direction mode; epsilon for Equal.
pub fn compare_vector(op:CompareOperation,mode:CompareMode,
                      a:Vec3,b:Vec3,c:f32,angle:f32,epsilon:f32)->bool{
 match mode{
  CompareMode::Element=>match op{
   CompareOperation::Equal=>(0..3).all(|i|(a[i]-b[i]).abs()<=epsilon),
   CompareOperation::NotEqual=>(0..3).any(|i|(a[i]-b[i]).abs()>epsilon),
   _=>(0..3).all(|i|op.apply_scalar(a[i],b[i],epsilon))},
  CompareMode::Length=>op.apply_scalar(v_len(a),v_len(b),epsilon),
  CompareMode::Average=>op.apply_scalar(
    (a[0]+a[1]+a[2])/3.0,(b[0]+b[1]+b[2])/3.0,epsilon),
  CompareMode::DotProduct=>op.apply_scalar(v_dot(a,b),c,epsilon),
  CompareMode::Direction=>{
   let (la,lb)=(v_len(a),v_len(b));
   if la<1e-12||lb<1e-12{return false;}
   let cosang=(v_dot(a,b)/(la*lb)).clamp(-1.0,1.0);
   let ang=cosang.acos();
   match op{CompareOperation::Equal=>ang<=angle,
            CompareOperation::NotEqual=>ang>angle,
            _=>op.apply_scalar(ang,angle,epsilon)}}}}
pub fn compare_rotation(op:CompareOperation,a:Quat,b:Quat,epsilon:f32)->bool{
 // Angle between rotations.
 let d=(a[0]*b[0]+a[1]*b[1]+a[2]*b[2]+a[3]*b[3]).abs().clamp(0.0,1.0);
 let ang=2.0*d.acos();
 match op{CompareOperation::Equal=>ang<=epsilon,
          CompareOperation::NotEqual=>ang>epsilon,_=>false}}
pub fn compare_matrix(op:CompareOperation,a:&Mat4,b:&Mat4,epsilon:f32)->bool{
 let eq=(0..4).all(|c|(0..4).all(|r|(a[c][r]-b[c][r]).abs()<=epsilon));
 match op{CompareOperation::Equal=>eq,CompareOperation::NotEqual=>!eq,_=>false}}

#[cfg(test)]
mod tests{
 use super::*;
#[test]fn modes(){
  assert!(compare_vector(CompareOperation::LessThan,CompareMode::Length,
    [1.0,0.0,0.0],[0.0,2.0,0.0],0.0,0.0,0.0));
  assert!(compare_vector(CompareOperation::Equal,CompareMode::Direction,
    [1.0,0.0,0.0],[2.0,0.0,0.0],0.0,0.01,0.0));
  assert!(compare_color(CompareOperation::Brighter,
    [1.0,1.0,1.0,1.0],[0.0,0.0,0.0,1.0],0.0));
  assert!(compare_float(CompareOperation::Equal,1.0,1.05,0.1));}
}
