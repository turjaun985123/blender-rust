//! Rust equivalent of upstream `source/blender/editors/transform/transform_orientations.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_orientations.cc";
pub const ORIGINAL_LINES: u32 = 1599;
pub const STATUS: &str = "written-partial: scene/view-layer/bone/curve/mesh selection access via stand-ins; gimbal uses euler-order axes only";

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

#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum OrientType{Global=0,Local=1,Normal=2,View=3,Gimbal=4,Cursor=5,Parent=6,CustomMatrix=1023,Custom=1024}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] #[repr(i32)]
pub enum OrientationKind{None=0,Normal=1,Vert=2,Edge=3,Face=4}
impl OrientationKind{pub fn uses_plane(self)->bool{matches!(self,Self::Normal|Self::Edge|Self::Face)}}
#[derive(Clone,Debug)] pub struct TransformOrientation{pub name:String,pub mat:Mat3}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum RotMode{#[default]Xyz,Xzy,Yxz,Yzx,Zxy,Zyx,AxisAngle,Quaternion}
impl RotMode{pub fn is_euler(self)->bool{!matches!(self,Self::AxisAngle|Self::Quaternion)}
 pub fn order(self)->[usize;3]{match self{Self::Xyz=>[0,1,2],Self::Xzy=>[0,2,1],Self::Yxz=>[1,0,2],Self::Yzx=>[1,2,0],Self::Zxy=>[2,0,1],_=>[2,1,0]}}}
#[derive(Clone,Debug,Default)] pub struct Object{pub name:String,pub mat:Mat3,pub parent_mat:Option<Mat3>,pub rot_mode:RotMode,pub euler:[f32;3],pub axis_angle:[f32;4],pub is_armature:bool}
impl Object{pub fn new(name:&str)->Self{Self{name:name.into(),mat:IDENTITY3,..Default::default()}}}
#[derive(Clone,Debug,Default)] pub struct PoseChannel{pub name:String,pub bone_mat:Mat3,pub parent_mat:Option<Mat3>,pub rot_mode:RotMode,pub euler:[f32;3],pub selected:bool,pub transflag:u32}
#[derive(Clone,Debug,Default)] pub struct Scene{pub orientations:Vec<TransformOrientation>,pub active_orientation:Option<usize>}
#[derive(Clone,Debug,Default)] pub struct View3D{pub view_mat:Mat3,pub cursor_mat:Mat3,pub orient_index:i32}
#[derive(Clone,Debug,Default)] pub struct Context{pub scene:Scene,pub view:Option<View3D>,pub active:Option<Object>,pub edit:Option<Object>}
#[derive(Clone,Debug,Default)] pub struct TransInfo{pub orient_index:i32,pub spacename:String}

pub fn find_orientation_name<'a>(scene:&'a Scene,name:&str)->Option<&'a TransformOrientation>{scene.orientations.iter().find(|o|o.name==name)}
pub fn unique_orientation_name(scene:&Scene,base:&str)->String{
 if find_orientation_name(scene,base).is_none(){return base.to_string();}
 for i in 1..1000{let cand=format!("{base}.{i:03}");if find_orientation_name(scene,&cand).is_none(){return cand;}}
 format!("{base}.999")}
pub fn add_matrix_space(scene:&mut Scene,mat:Mat3,name:&str,overwrite:bool)->usize{
 if overwrite{if let Some(i)=scene.orientations.iter().position(|o|o.name==name){scene.orientations[i].mat=mat;scene.active_orientation=Some(i);return i;}}
 let unique=unique_orientation_name(scene,name);scene.orientations.push(TransformOrientation{name:unique,mat});
 let i=scene.orientations.len()-1;scene.active_orientation=Some(i);i}
pub fn bif_clear_transform_orientation(ctx:&mut Context){ctx.scene.orientations.clear();ctx.scene.active_orientation=None;}
pub fn bif_count_transform_orientation(ctx:&Context)->usize{ctx.scene.orientations.len()}
pub fn bif_remove_transform_orientation_index(ctx:&mut Context,index:usize){
 if index<ctx.scene.orientations.len(){ctx.scene.orientations.remove(index);
  ctx.scene.active_orientation=match ctx.scene.active_orientation{Some(a) if a==index=>None,Some(a) if a>index=>Some(a-1),other=>other};}}
pub fn bif_remove_transform_orientation(ctx:&mut Context,name:&str){
 if let Some(i)=ctx.scene.orientations.iter().position(|o|o.name==name){bif_remove_transform_orientation_index(ctx,i);}}
pub fn bif_select_transform_orientation(ctx:&mut Context,name:&str)->bool{
 match ctx.scene.orientations.iter().position(|o|o.name==name){Some(i)=>{ctx.scene.active_orientation=Some(i);true}None=>false}}
pub fn apply_transform_orientation(ts:&TransformOrientation)->(Mat3,String){(ts.mat,ts.name.chars().take(63).collect())}

fn orthonormalize(m:Mat3)->Option<Mat3>{let x=v_norm(m[0])?;let y=v_norm(v_sub(m[1],v_scale(x,v_dot(m[1],x))))?;let z=v_cross(x,y);Some([x,y,z])}
pub fn create_view_space(ctx:&Context)->Option<Mat3>{ctx.view.as_ref().and_then(|v|orthonormalize(v.view_mat))}
pub fn create_object_space(ob:&Object)->Option<Mat3>{orthonormalize(ob.mat)}
pub fn create_bone_space(pchan:&PoseChannel)->Option<Mat3>{orthonormalize(pchan.bone_mat)}
pub fn create_curve_space(tangents:&[Vec3])->Option<Mat3>{let t=*tangents.first()?;let mut m=IDENTITY3;
 if create_space_normal_tangent(&mut m,[0.0,0.0,1.0],t){Some(m)}else{None}}
pub fn create_mesh_space(normals:&[Vec3],plane:Vec3)->Option<Mat3>{
 if normals.is_empty(){return None;}let mut avg=[0.0;3];for n in normals{avg=v_add(avg,*n);}
 let mut m=IDENTITY3;if create_space_normal_tangent(&mut m,avg,plane){Some(m)}else if create_space_normal(&mut m,avg){Some(m)}else{None}}
pub fn bif_create_transform_orientation(ctx:&mut Context,name:&str,mat:Mat3,overwrite:bool)->bool{
 if orthonormalize(mat).is_none(){return false;}add_matrix_space(&mut ctx.scene,mat,name,overwrite);true}

pub fn transform_orientations_create_from_axis(mat:&mut Mat3,x:Vec3,y:Vec3,z:Vec3)->bool{
 let (Some(x),Some(y),Some(z))=(v_norm(x),v_norm(y),v_norm(z))else{return false};
 if v_dot(x,y).abs()>1e-4||v_dot(y,z).abs()>1e-4||v_dot(x,z).abs()>1e-4{return false;}*mat=[x,y,z];true}
pub fn create_space_normal(mat:&mut Mat3,normal:Vec3)->bool{match v_norm(normal){None=>false,Some(z)=>{
 let h=if z[2].abs()<0.9{[0.0,0.0,1.0]}else{[1.0,0.0,0.0]};let x=v_norm(v_cross(h,z)).unwrap_or([1.0,0.0,0.0]);
 *mat=[x,v_cross(z,x),z];true}}}
pub fn create_space_normal_tangent(mat:&mut Mat3,normal:Vec3,tangent:Vec3)->bool{
 let (Some(z),Some(t))=(v_norm(normal),v_norm(tangent))else{return false};
 let Some(y)=v_norm(v_sub(t,v_scale(z,v_dot(t,z))))else{return false};*mat=[v_cross(y,z),y,z];true}
pub fn create_space_normal_tangent_or_fallback(mat:&mut Mat3,n:Vec3,t:Vec3){
 if !create_space_normal_tangent(mat,n,t)&&!create_space_normal(mat,n){*mat=IDENTITY3;}}

pub fn test_rotmode_euler(mode:RotMode)->bool{mode.is_euler()}
fn axis_rot(axis:usize,ang:f32)->Mat3{let (s,c)=(ang.sin(),ang.cos());
 match axis{0=>[[1.0,0.0,0.0],[0.0,c,s],[0.0,-s,c]],1=>[[c,0.0,-s],[0.0,1.0,0.0],[s,0.0,c]],_=>[[c,s,0.0],[-s,c,0.0],[0.0,0.0,1.0]]}}
fn mat3_mul(a:&Mat3,b:&Mat3)->Mat3{let mut o=[[0.0;3];3];for i in 0..3{o[i]=mat3_mul_vec(a,b[i]);}o}
/// Gimbal axes: successive euler-order rotations applied to unit axes.
pub fn gimbal_axis(mode:RotMode,euler:[f32;3])->Option<Mat3>{if !mode.is_euler(){return None;}
 let order=mode.order();let mut acc=IDENTITY3;let mut cols=[[0.0;3];3];
 for (k,&ax) in order.iter().enumerate(){let mut unit=[0.0;3];unit[ax]=1.0;cols[ax]=mat3_mul_vec(&acc,unit);
  if k<2{acc=mat3_mul(&acc,&axis_rot(ax,euler[ax]));}}Some(cols)}
pub fn axis_angle_to_gimbal_axis(axis_angle:[f32;4])->Option<Mat3>{
 let axis=v_norm([axis_angle[0],axis_angle[1],axis_angle[2]])?;let mut m=IDENTITY3;
 create_space_normal(&mut m,axis).then_some(m)}
pub fn gimbal_axis_object(ob:&Object)->Option<Mat3>{gimbal_axis(ob.rot_mode,ob.euler)}
pub fn gimbal_axis_pose(_ob:&Object,pchan:&PoseChannel)->Option<Mat3>{gimbal_axis(pchan.rot_mode,pchan.euler)}

pub fn handle_object_parent_orientation(ob:&Object)->Mat3{ob.parent_mat.and_then(orthonormalize).unwrap_or(IDENTITY3)}
pub fn handle_armature_parent_orientation(pchan:&PoseChannel)->Mat3{pchan.parent_mat.and_then(orthonormalize).unwrap_or(IDENTITY3)}
pub fn calc_orientation_from_type(ctx:&Context,ty:OrientType,custom:Option<Mat3>)->Mat3{
 match ty{OrientType::Global=>IDENTITY3,
  OrientType::Local=>ctx.active.as_ref().and_then(create_object_space).unwrap_or(IDENTITY3),
  OrientType::View=>create_view_space(ctx).unwrap_or(IDENTITY3),
  OrientType::Cursor=>ctx.view.as_ref().and_then(|v|orthonormalize(v.cursor_mat)).unwrap_or(IDENTITY3),
  OrientType::Parent=>ctx.active.as_ref().map(handle_object_parent_orientation).unwrap_or(IDENTITY3),
  OrientType::Gimbal=>ctx.active.as_ref().and_then(gimbal_axis_object).unwrap_or(IDENTITY3),
  OrientType::Normal=>ctx.edit.as_ref().and_then(create_object_space).unwrap_or(IDENTITY3),
  OrientType::CustomMatrix=>custom.and_then(orthonormalize).unwrap_or(IDENTITY3),
  OrientType::Custom=>ctx.scene.active_orientation.and_then(|i|ctx.scene.orientations.get(i)).map(|o|o.mat).unwrap_or(IDENTITY3)}}
pub fn calc_orientation_from_type_ex(ctx:&Context,index:i32,custom:Option<Mat3>)->(i32,Mat3){
 let ty=match index{1=>OrientType::Local,2=>OrientType::Normal,3=>OrientType::View,4=>OrientType::Gimbal,5=>OrientType::Cursor,6=>OrientType::Parent,1023=>OrientType::CustomMatrix,x if x>=1024=>OrientType::Custom,_=>OrientType::Global};
 (index,calc_orientation_from_type(ctx,ty,custom))}
pub fn transform_orientation_matrix_get(ctx:&Context,index:i32,custom:Option<Mat3>)->(i32,Mat3){calc_orientation_from_type_ex(ctx,index,custom)}
pub fn transform_orientations_spacename_get(t:&TransInfo)->&str{&t.spacename}
pub fn transform_orientations_current_set(t:&mut TransInfo,idx:i32){t.orient_index=idx;}
pub const TRANSFLAG_SELECTED:u32=1;
pub fn bone_children_clear_transflag(channels:&mut [PoseChannel],flag:u32){for c in channels{c.transflag&=!flag;}}
pub fn armature_bone_transflags_update(channels:&mut [PoseChannel]){for c in channels{
 if c.selected{c.transflag|=TRANSFLAG_SELECTED;}else{c.transflag&=!TRANSFLAG_SELECTED;}}}
/// Derive normal/plane from selected element normals and an edge direction.
pub fn get_transform_orientation(normals:&[Vec3],edge:Option<Vec3>)->(OrientationKind,Vec3,Vec3){
 if normals.is_empty(){return (OrientationKind::None,[0.0,0.0,1.0],[0.0,1.0,0.0]);}
 let mut avg=[0.0;3];for n in normals{avg=v_add(avg,*n);}
 let normal=v_norm(avg).unwrap_or([0.0,0.0,1.0]);
 let plane=edge.and_then(v_norm).unwrap_or([0.0,1.0,0.0]);
 let kind=if edge.is_some(){OrientationKind::Edge}else if normals.len()==1{OrientationKind::Face}else{OrientationKind::Normal};
 (kind,normal,plane)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn unique_names(){let mut s=Scene::default();add_matrix_space(&mut s,IDENTITY3,"Face",false);
  assert_eq!(unique_orientation_name(&s,"Face"),"Face.001");add_matrix_space(&mut s,IDENTITY3,"Face",true);assert_eq!(s.orientations.len(),1);}
 #[test] fn normal_tangent_plane_is_y(){let mut m=IDENTITY3;assert!(create_space_normal_tangent(&mut m,[0.0,0.0,1.0],[0.0,1.0,0.0]));assert!((m[1][1]-1.0).abs()<1e-6);}
 #[test] fn gimbal_zero_euler_identity(){assert_eq!(gimbal_axis(RotMode::Xyz,[0.0;3]).unwrap(),IDENTITY3);}
 #[test] fn remove_adjusts_active(){let mut c=Context::default();add_matrix_space(&mut c.scene,IDENTITY3,"A",false);add_matrix_space(&mut c.scene,IDENTITY3,"B",false);
  bif_remove_transform_orientation_index(&mut c,0);assert_eq!(c.scene.active_orientation,Some(0));}}
