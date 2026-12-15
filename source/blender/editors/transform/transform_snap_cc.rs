//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap.cc";
pub const ORIGINAL_LINES: u32 = 1806;
pub const STATUS: &str = "written-partial: drawing, gizmo and per-space tool-settings access via stand-ins";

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

pub mod snap_flag{pub const SCE_SNAP:u16=1<<0;pub const SCE_SNAP_ROTATE:u16=1<<1;pub const SCE_SNAP_PEEL_OBJECT:u16=1<<2;
 pub const SCE_SNAP_NOT_TO_ACTIVE:u16=1<<4;pub const SCE_SNAP_ABS_GRID:u16=1<<5;pub const SCE_SNAP_BACKFACE_CULLING:u16=1<<6;
 pub const SCE_SNAP_KEEP_ON_SAME_OBJECT:u16=1<<7;pub const SCE_SNAP_TO_INCLUDE_EDITED:u16=1<<8;
 pub const SCE_SNAP_TO_INCLUDE_NONEDITED:u16=1<<9;pub const SCE_SNAP_TO_ONLY_SELECTABLE:u16=1<<10;}
pub mod snap_mode{pub const NONE:u32=0;pub const TO_POINT:u32=1<<0;pub const TO_EDGE_MIDPOINT:u32=1<<1;pub const TO_EDGE_ENDPOINT:u32=1<<2;
 pub const TO_EDGE_PERPENDICULAR:u32=1<<3;pub const TO_EDGE:u32=1<<4;pub const TO_FACE:u32=1<<5;pub const TO_VOLUME:u32=1<<6;
 pub const TO_GRID:u32=1<<7;pub const TO_INCREMENT:u32=1<<8;pub const INDIVIDUAL_NEAREST:u32=1<<9;pub const INDIVIDUAL_PROJECT:u32=1<<10;
 pub const TO_FACE_MIDPOINT:u32=1<<11;pub const TO_ORIGIN:u32=1<<12;pub const TO_VERTEX:u32=TO_POINT|TO_EDGE_ENDPOINT;
 pub const TO_GEOM:u32=TO_VERTEX|TO_EDGE|TO_FACE|TO_FACE_MIDPOINT|TO_EDGE_MIDPOINT|TO_EDGE_PERPENDICULAR;
 pub const TO_EDGE_ELEMENTS:u32=TO_EDGE|TO_EDGE_ENDPOINT|TO_EDGE_MIDPOINT|TO_EDGE_PERPENDICULAR;}
pub mod snap_target{pub const ALL:u32=0;pub const NOT_SELECTED:u32=1<<0;pub const NOT_ACTIVE:u32=1<<1;pub const NOT_EDITED:u32=1<<2;
 pub const ONLY_SELECTABLE:u32=1<<3;pub const NOT_NONEDITED:u32=1<<4;}

pub const SNAP_MIN_DISTANCE:i32=30;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum SpaceType{#[default]View3d,Image,Node,Sequencer,Nla,Action,Clip,Uv}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum TransMode{#[default]Translate,Rotate,Scale,Other}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum SnapSource{#[default]Closest=0,Center=1,Median=2,Active=3}
#[derive(Clone,Debug,Default)] pub struct ToolSettings{pub snap_flag:u16,pub snap_mode:u32,pub snap_uv_mode:u32,pub snap_anim_mode:u32,
 pub snap_flag_node:u16,pub snap_flag_seq:u16,pub snap_flag_anim:u16,pub snap_uv_flag:u16,pub snap_target:SnapSource,
 pub angle_increment_deg:f32,pub angle_increment_precision_deg:f32,pub grid_increment:f32}
#[derive(Clone,Debug,Default)] pub struct TransSnap{pub flag:u16,pub mode:u32,pub source:SnapSource,pub snap_source:Vec3,
 pub snap_target:Vec3,pub snap_normal:Vec3,pub valid:bool,pub increment:f32,pub increment_precision:f32,
 pub angle_increment:f32,pub angle_increment_precision:f32,pub points:Vec<Vec3>,pub selected_point:Option<usize>}
#[derive(Clone,Debug,Default)] pub struct TransData{pub loc:Vec3,pub iloc:Vec3,pub center:Vec3,pub selected:bool}
#[derive(Clone,Debug,Default)] pub struct TransInfo{pub spacetype:SpaceType,pub mode:TransMode,pub modifiers:u32,
 pub tsnap:TransSnap,pub tool:ToolSettings,pub data:Vec<TransData>,pub center:Vec3,pub mouse:[f32;2],pub precision:bool}
pub const MOD_SNAP:u32=1; pub const MOD_SNAP_INVERT:u32=2; pub const MOD_PRECISION:u32=4;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum EditObjectKind{#[default]None,Mesh,Curve,Armature,Lattice,Metaball,Text,GreasePencil}
pub fn bif_snapping_supported(kind:EditObjectKind)->bool{kind!=EditObjectKind::None}
pub fn snap_use_backface_culling(t:&TransInfo)->bool{t.tsnap.flag&snap_flag::SCE_SNAP_BACKFACE_CULLING!=0}
pub fn valid_snap(t:&TransInfo)->bool{t.tsnap.valid}
pub fn transform_snap_flag_from_modifiers_set(t:&mut TransInfo){
 if t.modifiers&MOD_SNAP!=0{t.tsnap.flag^=snap_flag::SCE_SNAP;}}
pub fn transform_snap_is_active(t:&TransInfo)->bool{t.tsnap.flag&snap_flag::SCE_SNAP!=0}
pub fn transform_mode_use_snap(t:&TransInfo)->bool{matches!(t.mode,TransMode::Translate|TransMode::Rotate|TransMode::Scale)}
pub fn do_force_increment_snap(t:&TransInfo)->bool{t.tsnap.mode&snap_mode::TO_INCREMENT!=0&&transform_snap_is_active(t)}
pub fn using_snapping_normal(t:&TransInfo)->bool{t.tsnap.mode&(snap_mode::TO_FACE|snap_mode::TO_VOLUME)!=0}
pub fn valid_snapping_normal(t:&TransInfo)->bool{using_snapping_normal(t)&&v_len(t.tsnap.snap_normal)>1e-8}
pub fn reset_snapping(t:&mut TransInfo){t.tsnap.valid=false;t.tsnap.snap_normal=[0.0;3];}
pub fn free_snapping(t:&mut TransInfo){reset_snapping(t);t.tsnap.points.clear();t.tsnap.selected_point=None;}
/// Drawing is represented as the marker list a renderer would consume.
pub fn draw_snapping(t:&TransInfo)->Vec<Vec3>{if valid_snap(t){vec![t.tsnap.snap_target]}else{Vec::new()}}
pub fn handle_snapping(t:&mut TransInfo,mouse:[f32;2])->bool{t.mouse=mouse;transform_snap_is_active(t)}

pub fn snap_flag_from_spacetype(t:&TransInfo)->u16{match t.spacetype{SpaceType::Node=>t.tool.snap_flag_node,
 SpaceType::Sequencer=>t.tool.snap_flag_seq,SpaceType::Nla|SpaceType::Action=>t.tool.snap_flag_anim,
 SpaceType::Image|SpaceType::Uv=>t.tool.snap_uv_flag,_=>t.tool.snap_flag}}
pub fn transform_snap_flag_from_spacetype_ptr(t:&mut TransInfo)->&mut u16{match t.spacetype{
 SpaceType::Node=>&mut t.tool.snap_flag_node,SpaceType::Sequencer=>&mut t.tool.snap_flag_seq,
 SpaceType::Nla|SpaceType::Action=>&mut t.tool.snap_flag_anim,SpaceType::Image|SpaceType::Uv=>&mut t.tool.snap_uv_flag,
 _=>&mut t.tool.snap_flag}}
pub fn snap_mode_from_spacetype(t:&TransInfo)->u32{match t.spacetype{SpaceType::Image|SpaceType::Uv=>t.tool.snap_uv_mode,
 SpaceType::Nla|SpaceType::Action=>t.tool.snap_anim_mode,_=>t.tool.snap_mode}}
pub fn snap_target_select_from_spacetype_and_tool_settings(t:&TransInfo)->u32{
 let mut out=snap_target::ALL;
 if t.tsnap.flag&snap_flag::SCE_SNAP_NOT_TO_ACTIVE!=0{out|=snap_target::NOT_ACTIVE;}
 if t.tsnap.flag&snap_flag::SCE_SNAP_TO_ONLY_SELECTABLE!=0{out|=snap_target::ONLY_SELECTABLE;}
 if t.tsnap.flag&snap_flag::SCE_SNAP_TO_INCLUDE_EDITED==0{out|=snap_target::NOT_EDITED;}
 if t.tsnap.flag&snap_flag::SCE_SNAP_TO_INCLUDE_NONEDITED==0{out|=snap_target::NOT_NONEDITED;}out}
pub fn init_snapping_mode(t:&mut TransInfo){t.tsnap.flag=snap_flag_from_spacetype(t);t.tsnap.mode=snap_mode_from_spacetype(t);t.tsnap.source=t.tool.snap_target;}
pub fn transform_snap_grid_init(t:&TransInfo)->(Vec3,f32){let g=if t.tool.grid_increment>0.0{t.tool.grid_increment}else{1.0};([g,g,g],g*0.1)}
pub fn init_snap_angle_increments(t:&mut TransInfo){
 let deg=if t.tool.angle_increment_deg>0.0{t.tool.angle_increment_deg}else{5.0};
 let prec=if t.tool.angle_increment_precision_deg>0.0{t.tool.angle_increment_precision_deg}else{1.0};
 t.tsnap.angle_increment=deg.to_radians();t.tsnap.angle_increment_precision=prec.to_radians();}
pub fn transform_snap_reset_from_mode(t:&mut TransInfo,operator_snap:Option<bool>){
 init_snapping_mode(t);if let Some(on)=operator_snap{if on{t.tsnap.flag|=snap_flag::SCE_SNAP;}else{t.tsnap.flag&=!snap_flag::SCE_SNAP;}}}
pub fn init_snapping(t:&mut TransInfo,operator_snap:Option<bool>){transform_snap_reset_from_mode(t,operator_snap);
 init_snap_angle_increments(t);let (g,p)=transform_snap_grid_init(t);t.tsnap.increment=g[0];t.tsnap.increment_precision=p;reset_snapping(t);}

pub fn tranform_snap_target_median_calc(t:&TransInfo)->Vec3{
 if t.data.is_empty(){return t.center;}let mut s=[0.0;3];for d in &t.data{s=v_add(s,d.loc);}v_scale(s,1.0/t.data.len() as f32)}
pub fn snap_source_median(t:&mut TransInfo){t.tsnap.snap_source=tranform_snap_target_median_calc(t);}
pub fn snap_source_center(t:&mut TransInfo){t.tsnap.snap_source=t.center;}
pub fn snap_source_active(t:&mut TransInfo){if let Some(d)=t.data.iter().find(|d|d.selected){t.tsnap.snap_source=d.loc;}}
pub fn snap_source_closest(t:&mut TransInfo){let target=t.tsnap.snap_target;
 if let Some(d)=t.data.iter().min_by(|a,b|v_dist_sq(a.loc,target).partial_cmp(&v_dist_sq(b.loc,target)).unwrap_or(std::cmp::Ordering::Equal)){t.tsnap.snap_source=d.loc;}}
pub fn tranform_snap_source_restore_context(t:&mut TransInfo){match t.tsnap.source{SnapSource::Median=>snap_source_median(t),
 SnapSource::Center=>snap_source_center(t),SnapSource::Active=>snap_source_active(t),SnapSource::Closest=>snap_source_closest(t)}}

pub fn snap_increment_apply(t:&TransInfo,loc:Vec3)->Vec3{let inc=transform_snap_increment_get(t);
 if inc<=0.0{return loc;}let abs=t.tsnap.flag&snap_flag::SCE_SNAP_ABS_GRID!=0;
 let mut out=[0.0;3];for i in 0..3{out[i]=if abs{(loc[i]/inc).round()*inc}else{loc[i]};}out}
pub fn transform_snap_increment_get(t:&TransInfo)->f32{
 if t.precision||t.modifiers&MOD_PRECISION!=0{t.tsnap.increment_precision}else{t.tsnap.increment}}
pub fn transform_snap_increment_ex(t:&TransInfo,_use_local:bool,val:&mut Vec3)->bool{
 if !do_force_increment_snap(t){return false;}*val=snap_increment_apply(t,*val);true}
pub fn transform_snap_increment(t:&TransInfo,val:&mut Vec3)->bool{transform_snap_increment_ex(t,false,val)}
pub fn snap_angle(value:f32,increment:f32)->f32{if increment>0.0{(value/increment).round()*increment}else{value}}
pub fn snap_grid_uv(grid_dist:[f32;2],val:[f32;2])->[f32;2]{
 [(val[0]/grid_dist[0].max(1e-8)).round()*grid_dist[0],(val[1]/grid_dist[1].max(1e-8)).round()*grid_dist[1]]}

pub fn apply_face_project(t:&TransInfo,loc:Vec3)->Option<Vec3>{let n=v_norm(t.tsnap.snap_normal)?;
 Some(v_sub(loc,v_scale(n,v_dot(v_sub(loc,t.tsnap.snap_target),n))))}
pub fn apply_face_nearest(t:&TransInfo,td:&mut TransData){if let Some(p)=apply_face_project(t,td.loc){td.loc=p;}}
pub fn transform_snap_project_individual_is_active(t:&TransInfo)->bool{
 transform_snap_is_active(t)&&t.tsnap.mode&snap_mode::INDIVIDUAL_PROJECT!=0}
pub fn transform_snap_project_individual_apply(t:&mut TransInfo){if !transform_snap_project_individual_is_active(t){return;}
 let snap=t.tsnap.clone();let tt=TransInfo{tsnap:snap,..Default::default()};
 for d in &mut t.data{apply_face_nearest(&tt,d);}}
pub fn transform_snap_mixed_is_active(t:&TransInfo)->bool{
 transform_snap_is_active(t)&&(t.tsnap.mode&snap_mode::TO_GEOM!=0)&&(t.tsnap.mode&(snap_mode::TO_GRID|snap_mode::TO_INCREMENT)!=0)}
pub fn transform_snap_mixed_apply(t:&TransInfo,vec:&mut Vec3){
 if valid_snap(t){*vec=v_add(*vec,v_sub(t.tsnap.snap_target,t.tsnap.snap_source));}
 else{let _=transform_snap_increment(t,vec);}}
/// Peel: nearest hit along a ray through layered surfaces (stand-in list).
pub fn peel_objects_transform(hits:&[(Vec3,Vec3,f32)],use_peel:bool)->Option<(Vec3,Vec3,f32)>{
 if hits.is_empty(){return None;}if use_peel&&hits.len()>1{Some(hits[1])}else{Some(hits[0])}}
pub fn add_snap_point(t:&mut TransInfo){t.tsnap.points.push(t.tsnap.snap_target);t.tsnap.selected_point=Some(t.tsnap.points.len()-1);}
pub fn update_selected_snap_point(t:&mut TransInfo)->bool{match t.tsnap.selected_point{
 Some(i) if i<t.tsnap.points.len()=>{t.tsnap.points[i]=t.tsnap.snap_target;true}_=>false}}
pub fn remove_snap_point(t:&mut TransInfo){if let Some(i)=t.tsnap.selected_point.take(){if i<t.tsnap.points.len(){t.tsnap.points.remove(i);}}}
pub fn get_snap_point(t:&TransInfo)->Vec3{t.tsnap.selected_point.and_then(|i|t.tsnap.points.get(i).copied()).unwrap_or(t.tsnap.snap_target)}
pub fn transform_snap_distance_len_squared_fn(_t:&TransInfo,p1:Vec3,p2:Vec3)->f32{v_dist_sq(p1,p2)}
#[cfg(test)] mod tests{use super::*;
 #[test] fn modifier_toggles(){let mut t=TransInfo::default();t.modifiers=MOD_SNAP;transform_snap_flag_from_modifiers_set(&mut t);assert!(transform_snap_is_active(&t));}
 #[test] fn abs_grid_increment(){let mut t=TransInfo::default();t.tsnap.flag=snap_flag::SCE_SNAP|snap_flag::SCE_SNAP_ABS_GRID;
  t.tsnap.mode=snap_mode::TO_INCREMENT;t.tsnap.increment=0.5;let mut v=[1.24,0.0,0.0];assert!(transform_snap_increment(&t,&mut v));assert_eq!(v[0],1.0);}
 #[test] fn face_project(){let mut t=TransInfo::default();t.tsnap.snap_normal=[0.0,0.0,1.0];t.tsnap.snap_target=[0.0,0.0,2.0];
  assert_eq!(apply_face_project(&t,[1.0,1.0,5.0]).unwrap(),[1.0,1.0,2.0]);}
 #[test] fn angle_defaults(){let mut t=TransInfo::default();init_snap_angle_increments(&mut t);assert!((t.tsnap.angle_increment-5f32.to_radians()).abs()<1e-6);}}
