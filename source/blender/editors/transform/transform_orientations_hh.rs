//! Rust equivalent of upstream `source/blender/editors/transform/transform_orientations.hh` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_orientations.hh";
pub const ORIGINAL_LINES: u32 = 97;
pub const STATUS: &str = "written-partial: context/object/pose types are local stand-ins";

pub type Vec3=[f32;3]; pub type Mat3=[[f32;3];3]; pub type Mat4=[[f32;4];4];
pub fn v_add(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn v_sub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn v_scale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn v_dot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn v_cross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn v_len(a:Vec3)->f32{v_dot(a,a).sqrt()}
pub fn v_norm(a:Vec3)->Option<Vec3>{let l=v_len(a); if l>1e-8{Some(v_scale(a,1.0/l))}else{None}}
pub fn v_dist_sq(a:Vec3,b:Vec3)->f32{let d=v_sub(a,b);v_dot(d,d)}
pub const IDENTITY3:Mat3=[[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
pub fn mat3_from_columns(x:Vec3,y:Vec3,z:Vec3)->Mat3{[x,y,z]}
pub fn mat3_mul_vec(m:&Mat3,v:Vec3)->Vec3{v_add(v_add(v_scale(m[0],v[0]),v_scale(m[1],v[1])),v_scale(m[2],v[2]))}
pub fn mat4_point(m:&Mat4,p:Vec3)->Vec3{let mut o=[m[3][0],m[3][1],m[3][2]];for i in 0..3{for j in 0..3{o[j]+=m[i][j]*p[i];}}o}
pub fn mat4_dir(m:&Mat4,p:Vec3)->Vec3{let mut o=[0.0;3];for i in 0..3{for j in 0..3{o[j]+=m[i][j]*p[i];}}o}
pub const IDENTITY4:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn closest_on_segment(p:Vec3,a:Vec3,b:Vec3)->(Vec3,f32){let ab=v_sub(b,a);let d=v_dot(ab,ab);let t=if d>1e-12{(v_dot(v_sub(p,a),ab)/d).clamp(0.0,1.0)}else{0.0};(v_add(a,v_scale(ab,t)),t)}

/// Orientation result kinds returned when deriving a space from selection.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum OrientationKind{None=0,Normal=1,Vert=2,Edge=3,Face=4}
impl OrientationKind{pub fn uses_plane(self)->bool{matches!(self,Self::Normal|Self::Edge|Self::Face)}}
/// DNA View3D orientation indices (V3D_ORIENT_*), custom slots start at 1024.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum OrientType{Global=0,Local=1,Normal=2,View=3,Gimbal=4,Cursor=5,Parent=6,CustomMatrix=1023,Custom=1024}
impl OrientType{pub fn from_index(i:i32)->Self{match i{1=>Self::Local,2=>Self::Normal,3=>Self::View,4=>Self::Gimbal,5=>Self::Cursor,6=>Self::Parent,1023=>Self::CustomMatrix,x if x>=1024=>Self::Custom,_=>Self::Global}}
 pub fn is_custom(self)->bool{matches!(self,Self::Custom|Self::CustomMatrix)}}
#[derive(Clone,Debug,Default)] pub struct TransformOrientation{pub name:String,pub mat:Mat3}
#[derive(Clone,Debug,Default)] pub struct Object{pub name:String,pub mat:Mat3,pub parent_mat:Option<Mat3>,pub rot_mode:RotMode,pub euler:[f32;3],pub axis_angle:[f32;4]}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum RotMode{#[default]Xyz,Xzy,Yxz,Yzx,Zxy,Zyx,AxisAngle,Quaternion}
impl RotMode{pub fn is_euler(self)->bool{!matches!(self,Self::AxisAngle|Self::Quaternion)}}
#[derive(Clone,Debug,Default)] pub struct PoseChannel{pub name:String,pub bone_mat:Mat3,pub rot_mode:RotMode,pub euler:[f32;3]}
#[derive(Clone,Debug,Default)] pub struct TransInfo{pub orient_index:i32,pub spacename:String,pub custom_mat:Option<Mat3>}
pub fn transform_orientations_current_set(t:&mut TransInfo,idx:i32){t.orient_index=idx;}
pub fn transform_orientations_spacename_get<'a>(t:&'a TransInfo,_ty:i32)->&'a str{&t.spacename}
pub fn create_space_normal(mat:&mut Mat3,normal:Vec3)->bool{match v_norm(normal){None=>false,Some(z)=>{
 let helper=if z[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};
 let x=v_norm(v_cross(helper,z)).unwrap_or([1.0,0.0,0.0]);let y=v_cross(z,x);*mat=mat3_from_columns(x,y,z);true}}}
pub fn create_space_normal_tangent(mat:&mut Mat3,normal:Vec3,tangent:Vec3)->bool{
 let (Some(z),Some(t))=(v_norm(normal),v_norm(tangent))else{return false};
 let y_raw=v_sub(t,v_scale(z,v_dot(t,z)));let Some(y)=v_norm(y_raw)else{return false};
 let x=v_cross(y,z);*mat=mat3_from_columns(x,y,z);true}
pub fn create_space_normal_tangent_or_fallback(mat:&mut Mat3,normal:Vec3,tangent:Vec3){
 if !create_space_normal_tangent(mat,normal,tangent)&&!create_space_normal(mat,normal){*mat=IDENTITY3;}}
pub fn transform_orientations_create_from_axis(mat:&mut Mat3,x:Vec3,y:Vec3,z:Vec3)->bool{
 let (Some(x),Some(y),Some(z))=(v_norm(x),v_norm(y),v_norm(z))else{return false};
 if v_dot(x,y).abs()>1e-4||v_dot(y,z).abs()>1e-4||v_dot(x,z).abs()>1e-4{return false;}
 *mat=mat3_from_columns(x,y,z);true}
pub fn apply_transform_orientation(ts:&TransformOrientation)->(Mat3,String){(ts.mat,ts.name.clone())}
#[cfg(test)] mod tests{use super::*;
 #[test] fn normal_space_is_orthonormal(){let mut m=IDENTITY3;assert!(create_space_normal(&mut m,[0.0,0.0,2.0]));assert!((v_len(m[0])-1.0).abs()<1e-6);}
 #[test] fn fallback_identity(){let mut m=[[0.0;3];3];create_space_normal_tangent_or_fallback(&mut m,[0.0;3],[0.0;3]);assert_eq!(m,IDENTITY3);}
 #[test] fn custom_index(){assert!(OrientType::from_index(1025).is_custom());}}
