//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap_object_curve.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap_object_curve.cc";
pub const ORIGINAL_LINES: u32 = 105;
pub const STATUS: &str = "written-partial: NURB/bezier data via stand-ins";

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

#[derive(Clone,Debug)] pub struct Object{pub id:u64,pub obmat:Mat4,pub bound_min:Vec3,pub bound_max:Vec3,pub edited:bool}
impl Default for Object{fn default()->Self{Self{id:0,obmat:IDENTITY4,bound_min:[-1.0;3],bound_max:[1.0;3],edited:false}}}
#[derive(Clone,Debug,Default)] pub struct SnapObjectParams{pub snap_target_select:u32}
#[derive(Clone,Debug)] pub struct Runtime{pub snap_to_flag:u32,pub params:SnapObjectParams,pub curr_co:Vec3,pub clip_planes:Vec<[f32;4]>}
impl Default for Runtime{fn default()->Self{Self{snap_to_flag:0,params:SnapObjectParams::default(),curr_co:[0.0;3],clip_planes:Vec::new()}}}
#[derive(Clone,Debug)] pub struct Output{pub loc:Vec3,pub no:Vec3,pub index:i32,pub obmat:Mat4,pub ob:Option<u64>,pub dist_sq:f32}
impl Default for Output{fn default()->Self{Self{loc:[0.0;3],no:[0.0,0.0,1.0],index:-1,obmat:IDENTITY4,ob:None,dist_sq:f32::MAX}}}
#[derive(Clone,Debug,Default)] pub struct SnapObjectContext{pub runtime:Runtime,pub ret:Output}
#[derive(Clone,Debug)] pub struct SnapData{pub obmat:Mat4,pub curr_co:Vec3,pub nearest_index:i32,pub nearest_co:Vec3,pub nearest_dist_sq:f32}
impl SnapData{pub fn new(sctx:&SnapObjectContext,obmat:Mat4)->Self{Self{obmat,curr_co:sctx.runtime.curr_co,nearest_index:-2,nearest_co:[0.0;3],nearest_dist_sq:f32::MAX}}
 pub fn snap_boundbox(&self,min:Vec3,max:Vec3)->bool{let c=mat4_point(&self.obmat,v_scale(v_add(min,max),0.5));
  v_dist_sq(c,self.curr_co)<=(v_len(v_sub(max,min))*2.0).powi(2)+self.nearest_dist_sq}
 pub fn snap_point(&mut self,co:Vec3,index:i32)->bool{let w=mat4_point(&self.obmat,co);let d=v_dist_sq(w,self.curr_co);
  if d<self.nearest_dist_sq{self.nearest_dist_sq=d;self.nearest_co=w;self.nearest_index=index;true}else{false}}
 pub fn snap_edge(&mut self,va:Vec3,vb:Vec3,index:i32)->bool{let a=mat4_point(&self.obmat,va);let b=mat4_point(&self.obmat,vb);
  let (co,_)=closest_on_segment(self.curr_co,a,b);let d=v_dist_sq(co,self.curr_co);
  if d<self.nearest_dist_sq{self.nearest_dist_sq=d;self.nearest_co=co;self.nearest_index=index;true}else{false}}
 pub fn register_result(&self,sctx:&mut SnapObjectContext,ob:&Object){
  if self.nearest_index!=-2&&self.nearest_dist_sq<sctx.ret.dist_sq{sctx.ret.loc=self.nearest_co;sctx.ret.index=self.nearest_index;
   sctx.ret.obmat=self.obmat;sctx.ret.ob=Some(ob.id);sctx.ret.dist_sq=self.nearest_dist_sq;}}}

#[derive(Clone,Debug,Default)] pub struct BezierPoint{pub handles:[Vec3;3],pub hidden:bool,pub selected:[bool;3],pub auto_align:[bool;2]}
#[derive(Clone,Debug,Default)] pub struct CurvePoint{pub co:Vec3,pub hidden:bool,pub selected:bool}
#[derive(Clone,Debug,Default)] pub struct Curve{pub beziers:Vec<BezierPoint>,pub points:Vec<CurvePoint>}
pub fn snap_curve(sctx:&mut SnapObjectContext,ob:&Object,curve:&Curve,use_obedit:bool)->u32{
 if sctx.runtime.snap_to_flag&snap_mode::TO_POINT==0{return snap_mode::NONE;}
 let mut nearest=SnapData::new(sctx,ob.obmat);
 if !use_obedit&&!nearest.snap_boundbox(ob.bound_min,ob.bound_max){return snap_mode::NONE;}
 let skip_selected=sctx.runtime.params.snap_target_select&snap_target::NOT_SELECTED!=0;
 let mut has_snap=false;
 for (i,b) in curve.beziers.iter().enumerate(){if use_obedit&&b.hidden{continue;}
  if use_obedit{
   if !skip_selected||!(b.selected[0]||(b.auto_align[0]&&b.selected[1])){has_snap|=nearest.snap_point(b.handles[0],i as i32);}
   if !skip_selected||!(b.selected[2]||(b.auto_align[1]&&b.selected[1])){has_snap|=nearest.snap_point(b.handles[2],i as i32);}}
  has_snap|=nearest.snap_point(b.handles[1],i as i32);}
 for (i,p) in curve.points.iter().enumerate(){if use_obedit&&(p.hidden||(skip_selected&&p.selected)){continue;}
  has_snap|=nearest.snap_point(p.co,i as i32);}
 if has_snap{nearest.register_result(sctx,ob);snap_mode::TO_POINT}else{snap_mode::NONE}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn center_snaps(){let mut s=SnapObjectContext::default();s.runtime.snap_to_flag=snap_mode::TO_POINT;s.runtime.curr_co=[0.0;3];
  let c=Curve{beziers:vec![BezierPoint{handles:[[-1.0,0.0,0.0],[0.0;3],[1.0,0.0,0.0]],..Default::default()}],points:vec![]};
  assert_eq!(snap_curve(&mut s,&Object::default(),&c,false),snap_mode::TO_POINT);}
 #[test] fn hidden_skipped_in_edit(){let mut s=SnapObjectContext::default();s.runtime.snap_to_flag=snap_mode::TO_POINT;
  let c=Curve{points:vec![CurvePoint{co:[0.0;3],hidden:true,selected:false}],..Default::default()};
  assert_eq!(snap_curve(&mut s,&Object::default(),&c,true),snap_mode::NONE);}}
