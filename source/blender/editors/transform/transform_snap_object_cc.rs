//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap_object.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap_object.cc";
pub const ORIGINAL_LINES: u32 = 1654;
pub const STATUS: &str = "written-partial: BVH/depsgraph/dupli iteration replaced by element lists; projected-distance uses world distance";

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

pub const MAX_CLIPPLANE_LEN:usize=6;
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum SnapOcclusionTest{#[default]None,InFront,All}
#[derive(Clone,Debug,Default)] pub struct SnapObjectParams{pub snap_target_select:u32,pub use_occlusion_test:bool}
#[derive(Clone,Debug)] pub struct Object{pub name:String,pub id:u64,pub obmat:Mat4,pub bound_min:Vec3,pub bound_max:Vec3,
 pub selected:bool,pub active:bool,pub selectable:bool,pub edited:bool,pub is_dupli:bool,pub kind:ObjectKind}
impl Default for Object{fn default()->Self{Self{name:String::new(),id:0,obmat:IDENTITY4,bound_min:[-1.0;3],bound_max:[1.0;3],
 selected:false,active:false,selectable:true,edited:false,is_dupli:false,kind:ObjectKind::Mesh}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum ObjectKind{#[default]Mesh,Armature,Camera,Curve,Lattice,Empty,Other}
#[derive(Clone,Debug,Default)] pub struct SnapObjectHitDepth{pub object_index:u32,pub depth:f32,pub loc:Vec3,pub normal:Vec3}
#[derive(Clone,Debug)] pub struct Runtime{pub snap_to_flag:u32,pub params:SnapObjectParams,pub ray_start:Vec3,pub ray_dir:Vec3,
 pub init_co:Vec3,pub curr_co:Vec3,pub win_size:[f32;2],pub mval:[f32;2],pub clip_planes:Vec<[f32;4]>,
 pub occlusion_plane:[f32;4],pub has_occlusion_plane:bool,pub object_index:u32,pub hit_list:Vec<SnapObjectHitDepth>,
 pub occlusion_test_edit:SnapOcclusionTest}
impl Default for Runtime{fn default()->Self{Self{snap_to_flag:0,params:SnapObjectParams::default(),ray_start:[0.0;3],
 ray_dir:[0.0,0.0,-1.0],init_co:[0.0;3],curr_co:[0.0;3],win_size:[800.0,600.0],mval:[0.0;2],clip_planes:Vec::new(),
 occlusion_plane:[0.0;4],has_occlusion_plane:false,object_index:0,hit_list:Vec::new(),occlusion_test_edit:SnapOcclusionTest::None}}}
#[derive(Clone,Debug)] pub struct Output{pub loc:Vec3,pub no:Vec3,pub index:i32,pub obmat:Mat4,pub ob:Option<u64>,
 pub ray_depth_max:f32,pub dist_px_sq:f32}
impl Default for Output{fn default()->Self{Self{loc:[0.0;3],no:[0.0,0.0,1.0],index:-1,obmat:IDENTITY4,ob:None,
 ray_depth_max:f32::MAX,dist_px_sq:f32::MAX}}}
#[derive(Clone,Debug,Default)] pub struct SnapObjectContext{pub runtime:Runtime,pub ret:Output,pub grid_size:f32}
pub fn snap_object_context_create()->SnapObjectContext{SnapObjectContext::default()}
pub fn snap_object_context_destroy(_sctx:SnapObjectContext){}
pub fn occlusion_plane_create(loc:Vec3,normal:Vec3)->[f32;4]{let n=v_norm(normal).unwrap_or([0.0,0.0,1.0]);
 [n[0],n[1],n[2],-v_dot(n,loc)]}
pub fn plane_side(plane:[f32;4],p:Vec3)->f32{plane[0]*p[0]+plane[1]*p[1]+plane[2]*p[2]+plane[3]}
pub fn test_projected_vert_dist(curr:Vec3,vert:Vec3)->f32{v_dist_sq(curr,vert)}
pub fn test_projected_edge_dist(curr:Vec3,a:Vec3,b:Vec3)->(f32,Vec3,f32){let (co,t)=closest_on_segment(curr,a,b);(v_dist_sq(curr,co),co,t)}
pub fn test_projected_face_midpoint_dist(curr:Vec3,verts:&[Vec3])->(f32,Vec3){
 if verts.is_empty(){return (f32::MAX,[0.0;3]);}let mut s=[0.0;3];for v in verts{s=v_add(s,*v);}
 let mid=v_scale(s,1.0/verts.len() as f32);(v_dist_sq(curr,mid),mid)}

#[derive(Clone,Debug)] pub struct SnapData{pub clip_planes:Vec<[f32;4]>,pub obmat:Mat4,pub is_persp:bool,
 pub use_backface_culling:bool,pub nearest_index:i32,pub nearest_co:Vec3,pub nearest_no:Vec3,pub nearest_dist_sq:f32,pub curr_co:Vec3}
impl SnapData{pub fn new(sctx:&SnapObjectContext,obmat:Mat4)->Self{Self{clip_planes:sctx.runtime.clip_planes.clone(),
  obmat,is_persp:true,use_backface_culling:false,nearest_index:-2,nearest_co:[0.0;3],nearest_no:[0.0,0.0,1.0],
  nearest_dist_sq:f32::MAX,curr_co:sctx.runtime.curr_co}}
 pub fn clip_planes_enable(&mut self,sctx:&SnapObjectContext,_ob:&Object,skip_occlusion:bool){
  self.clip_planes=sctx.runtime.clip_planes.clone();
  if !skip_occlusion&&sctx.runtime.has_occlusion_plane&&self.clip_planes.len()<=MAX_CLIPPLANE_LEN{
   self.clip_planes.push(sctx.runtime.occlusion_plane);}}
 fn clipped(&self,w:Vec3)->bool{self.clip_planes.iter().any(|p|plane_side(*p,w)<0.0)}
 fn consider(&mut self,co:Vec3,no:Vec3,index:i32)->bool{if self.clipped(co){return false;}
  let d=v_dist_sq(co,self.curr_co);if d<self.nearest_dist_sq{self.nearest_dist_sq=d;self.nearest_co=co;
   self.nearest_no=no;self.nearest_index=index;true}else{false}}
 pub fn snap_boundbox(&self,min:Vec3,max:Vec3)->bool{
  let corners=[[min[0],min[1],min[2]],[max[0],min[1],min[2]],[min[0],max[1],min[2]],[min[0],min[1],max[2]],
   [max[0],max[1],min[2]],[max[0],min[1],max[2]],[min[0],max[1],max[2]],[max[0],max[1],max[2]]];
  corners.iter().any(|c|!self.clipped(mat4_point(&self.obmat,*c)))}
 pub fn snap_point(&mut self,co:Vec3,index:i32)->bool{let w=mat4_point(&self.obmat,co);self.consider(w,[0.0,0.0,1.0],index)}
 pub fn snap_edge(&mut self,va:Vec3,vb:Vec3,edge_index:i32)->bool{
  let a=mat4_point(&self.obmat,va);let b=mat4_point(&self.obmat,vb);
  let (_,co,_)=test_projected_edge_dist(self.curr_co,a,b);self.consider(co,[0.0,0.0,1.0],edge_index)}
 pub fn snap_edge_points_impl(&mut self,sctx:&SnapObjectContext,va:Vec3,vb:Vec3,edge_index:i32)->u32{
  let flag=sctx.runtime.snap_to_flag;let mut out=snap_mode::NONE;
  if flag&snap_mode::TO_EDGE_ENDPOINT!=0&&(self.snap_point(va,edge_index)||self.snap_point(vb,edge_index)){out=snap_mode::TO_EDGE_ENDPOINT;}
  if flag&snap_mode::TO_EDGE_MIDPOINT!=0&&self.snap_point(v_scale(v_add(va,vb),0.5),edge_index){out=snap_mode::TO_EDGE_MIDPOINT;}
  if flag&(snap_mode::TO_EDGE|snap_mode::TO_EDGE_PERPENDICULAR)!=0&&self.snap_edge(va,vb,edge_index){out=snap_mode::TO_EDGE;}out}
 pub fn register_result(&self,sctx:&mut SnapObjectContext,ob:&Object){
  if self.nearest_index!=-2&&self.nearest_dist_sq<sctx.ret.dist_px_sq{sctx.ret.loc=self.nearest_co;
   sctx.ret.no=self.nearest_no;sctx.ret.index=self.nearest_index;sctx.ret.obmat=self.obmat;
   sctx.ret.ob=Some(ob.id);sctx.ret.dist_px_sq=self.nearest_dist_sq;}}
 pub fn register_result_raycast(sctx:&mut SnapObjectContext,ob:&Object,obmat:Mat4,hit:&RayHit,is_in_front:bool){
  let depth=if is_in_front{hit.depth}else{hit.depth};
  if depth<sctx.ret.ray_depth_max{sctx.ret.ray_depth_max=depth;sctx.ret.loc=hit.loc;sctx.ret.no=hit.normal;
   sctx.ret.index=hit.index;sctx.ret.obmat=obmat;sctx.ret.ob=Some(ob.id);}}}
#[derive(Clone,Copy,Debug)] pub struct RayHit{pub loc:Vec3,pub normal:Vec3,pub depth:f32,pub index:i32}
pub fn raycast_tri_backface_culling_test(dir:Vec3,v0:Vec3,v1:Vec3,v2:Vec3)->Option<Vec3>{
 let n=v_norm(v_cross(v_sub(v1,v0),v_sub(v2,v0)))?;if v_dot(dir,n)>0.0{None}else{Some(n)}}
/// Moller-Trumbore ray/triangle, returns depth along normalized dir.
pub fn ray_tri(origin:Vec3,dir:Vec3,v0:Vec3,v1:Vec3,v2:Vec3,cull_backface:bool)->Option<RayHit>{
 let e1=v_sub(v1,v0);let e2=v_sub(v2,v0);let p=v_cross(dir,e2);let det=v_dot(e1,p);
 if det.abs()<1e-9{return None;}if cull_backface&&det<0.0{return None;}
 let inv=1.0/det;let tv=v_sub(origin,v0);let u=v_dot(tv,p)*inv;if !(0.0..=1.0).contains(&u){return None;}
 let q=v_cross(tv,e1);let v=v_dot(dir,q)*inv;if v<0.0||u+v>1.0{return None;}
 let depth=v_dot(e2,q)*inv;if depth<0.0{return None;}
 let normal=v_norm(v_cross(e1,e2)).unwrap_or([0.0,0.0,1.0]);
 Some(RayHit{loc:v_add(origin,v_scale(dir,depth)),normal,depth,index:-1})}
pub fn hit_depth_create(object_index:u32,hit:RayHit)->SnapObjectHitDepth{
 SnapObjectHitDepth{object_index,depth:hit.depth,loc:hit.loc,normal:hit.normal}}
pub fn hit_depth_cmp(a:&SnapObjectHitDepth,b:&SnapObjectHitDepth)->std::cmp::Ordering{
 a.depth.partial_cmp(&b.depth).unwrap_or(std::cmp::Ordering::Equal)}
pub fn raycast_all_cb(data:&mut Vec<SnapObjectHitDepth>,object_index:u32,hit:RayHit){data.push(hit_depth_create(object_index,hit));}
pub fn snap_object_is_snappable(sctx:&SnapObjectContext,ob:&Object)->bool{let sel=sctx.runtime.params.snap_target_select;
 if sel&snap_target::NOT_SELECTED!=0&&ob.selected{return false;}
 if sel&snap_target::NOT_ACTIVE!=0&&ob.active{return false;}
 if sel&snap_target::ONLY_SELECTABLE!=0&&!ob.selectable{return false;}
 if sel&snap_target::NOT_EDITED!=0&&ob.edited{return false;}
 if sel&snap_target::NOT_NONEDITED!=0&&!ob.edited{return false;}true}
pub fn iter_snap_objects<'a>(sctx:&SnapObjectContext,objects:&'a [Object])->Vec<&'a Object>{
 objects.iter().filter(|o|snap_object_is_snappable(sctx,o)).collect()}
pub fn data_for_snap(ob:&Object)->Mat4{ob.obmat}
pub fn data_for_snap_dupli(ob:&Object,dupli_mat:Mat4)->Mat4{if ob.is_dupli{dupli_mat}else{ob.obmat}}
pub fn snap_object_center(sctx:&mut SnapObjectContext,ob:&Object,obmat:Mat4,flag:u32)->u32{
 if flag&snap_mode::TO_ORIGIN==0{return snap_mode::NONE;}
 let mut d=SnapData::new(sctx,obmat);if d.snap_point([0.0;3],-1){d.register_result(sctx,ob);snap_mode::TO_ORIGIN}else{snap_mode::NONE}}
pub fn cb_snap_vert(data:&mut SnapData,index:usize,co:Vec3){data.snap_point(co,index as i32);}
pub fn cb_snap_edge(data:&mut SnapData,index:usize,a:Vec3,b:Vec3){data.snap_edge(a,b,index as i32);}
pub fn cb_snap_face_midpoint(data:&mut SnapData,index:usize,verts:&[Vec3]){
 let (_,mid)=test_projected_face_midpoint_dist(data.curr_co,verts);
 let local=mid;data.snap_point(local,index as i32);}
pub fn nearest_world_tree(sctx:&mut SnapObjectContext,ob:&Object,points:&[Vec3],obmat:Mat4)->bool{
 let mut d=SnapData::new(sctx,obmat);let mut any=false;
 for (i,p) in points.iter().enumerate(){any|=d.snap_point(*p,i as i32);}
 if any{d.register_result(sctx,ob);}any}
pub fn nearest_world_object_fn(sctx:&mut SnapObjectContext,ob:&Object,points:&[Vec3])->u32{
 if nearest_world_tree(sctx,ob,points,ob.obmat){snap_mode::TO_POINT}else{snap_mode::NONE}}
pub fn nearest_world_objects(sctx:&mut SnapObjectContext,objects:&[Object],points:&dyn Fn(&Object)->Vec<Vec3>)->u32{
 let mut out=snap_mode::NONE;for ob in iter_snap_objects(sctx,objects){out|=nearest_world_object_fn(sctx,ob,&points(ob));}out}
pub fn raycast_obj_fn(sctx:&mut SnapObjectContext,ob:&Object,tris:&[(Vec3,Vec3,Vec3)],cull:bool)->bool{
 let mut best:Option<RayHit>=None;
 for (i,(a,b,c)) in tris.iter().enumerate(){let wa=mat4_point(&ob.obmat,*a);let wb=mat4_point(&ob.obmat,*b);let wc=mat4_point(&ob.obmat,*c);
  if let Some(mut hit)=ray_tri(sctx.runtime.ray_start,sctx.runtime.ray_dir,wa,wb,wc,cull){hit.index=i as i32;
   if best.map(|h|hit.depth<h.depth).unwrap_or(true){best=Some(hit);}}}
 match best{Some(hit)=>{SnapData::register_result_raycast(sctx,ob,ob.obmat,&hit,false);true}None=>false}}
pub fn raycast_objects(sctx:&mut SnapObjectContext,objects:&[Object],tris:&dyn Fn(&Object)->Vec<(Vec3,Vec3,Vec3)>,cull:bool)->bool{
 let mut any=false;for ob in iter_snap_objects(sctx,objects){any|=raycast_obj_fn(sctx,ob,&tris(ob),cull);}any}
pub fn snap_grid(sctx:&mut SnapObjectContext,grid_size:f32)->bool{
 if sctx.runtime.snap_to_flag&snap_mode::TO_GRID==0||grid_size<=0.0{return false;}
 let c=sctx.runtime.curr_co;sctx.ret.loc=[(c[0]/grid_size).round()*grid_size,(c[1]/grid_size).round()*grid_size,0.0];
 sctx.ret.no=[0.0,0.0,1.0];sctx.ret.index=-1;true}
pub fn snap_object_project_ray(sctx:&mut SnapObjectContext,objects:&[Object],tris:&dyn Fn(&Object)->Vec<(Vec3,Vec3,Vec3)>)->bool{
 raycast_objects(sctx,objects,tris,false)}
pub fn snap_object_project_ray_all(sctx:&mut SnapObjectContext,objects:&[Object],tris:&dyn Fn(&Object)->Vec<(Vec3,Vec3,Vec3)>)->usize{
 let mut hits=Vec::new();
 for ob in iter_snap_objects(sctx,objects){for (a,b,c) in tris(ob){
  if let Some(hit)=ray_tri(sctx.runtime.ray_start,sctx.runtime.ray_dir,mat4_point(&ob.obmat,a),mat4_point(&ob.obmat,b),mat4_point(&ob.obmat,c),false){
   raycast_all_cb(&mut hits,ob.id as u32,hit);}}}
 hits.sort_by(hit_depth_cmp);let n=hits.len();sctx.runtime.hit_list=hits;n}
#[cfg(test)] mod tests{use super::*;
 #[test] fn ray_hits_tri(){let h=ray_tri([0.25,0.25,1.0],[0.0,0.0,-1.0],[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0],false).unwrap();
  assert!((h.depth-1.0).abs()<1e-6);}
 #[test] fn target_select_filters(){let mut s=SnapObjectContext::default();s.runtime.params.snap_target_select=snap_target::NOT_SELECTED;
  let ob=Object{selected:true,..Default::default()};assert!(!snap_object_is_snappable(&s,&ob));}
 #[test] fn grid_snap(){let mut s=SnapObjectContext::default();s.runtime.snap_to_flag=snap_mode::TO_GRID;s.runtime.curr_co=[1.24,2.6,0.0];
  assert!(snap_grid(&mut s,0.5));assert_eq!(s.ret.loc,[1.0,2.5,0.0]);}}
