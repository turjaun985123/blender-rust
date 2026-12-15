//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap_object_editmesh.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap_object_editmesh.cc";
pub const ORIGINAL_LINES: u32 = 374;
pub const STATUS: &str = "written-partial: BMesh/edit-mesh cache replaced by filtered element lists";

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

#[derive(Clone,Debug,Default)] pub struct Mesh{pub verts:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub tris:Vec<[usize;3]>,
 pub hidden_verts:Vec<bool>,pub selected_verts:Vec<bool>,pub vert_normals:Vec<Vec3>,pub face_normals:Vec<Vec3>}
impl Mesh{pub fn tri_verts(&self,i:usize)->[Vec3;3]{let t=self.tris[i];[self.verts[t[0]],self.verts[t[1]],self.verts[t[2]]]}
 pub fn tri_center(&self,i:usize)->Vec3{let v=self.tri_verts(i);v_scale(v_add(v_add(v[0],v[1]),v[2]),1.0/3.0)}
 pub fn tri_normal(&self,i:usize)->Vec3{if let Some(n)=self.face_normals.get(i){return *n;}
  let v=self.tri_verts(i);v_norm(v_cross(v_sub(v[1],v[0]),v_sub(v[2],v[0]))).unwrap_or([0.0,0.0,1.0])}}
pub fn ray_tri(origin:Vec3,dir:Vec3,v0:Vec3,v1:Vec3,v2:Vec3,cull_backface:bool)->Option<(Vec3,Vec3,f32)>{
 let e1=v_sub(v1,v0);let e2=v_sub(v2,v0);let p=v_cross(dir,e2);let det=v_dot(e1,p);
 if det.abs()<1e-9||(cull_backface&&det<0.0){return None;}
 let inv=1.0/det;let tv=v_sub(origin,v0);let u=v_dot(tv,p)*inv;if !(0.0..=1.0).contains(&u){return None;}
 let q=v_cross(tv,e1);let v=v_dot(dir,q)*inv;if v<0.0||u+v>1.0{return None;}
 let depth=v_dot(e2,q)*inv;if depth<0.0{return None;}
 Some((v_add(origin,v_scale(dir,depth)),v_norm(v_cross(e1,e2)).unwrap_or([0.0,0.0,1.0]),depth))}

#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum SnapEditMeshTarget{#[default]Visible,All}
#[derive(Clone,Debug,Default)] pub struct SnapTargetElems{pub verts:Vec<usize>,pub edges:Vec<usize>,pub faces:Vec<usize>}
#[derive(Clone,Debug,Default)] pub struct SnapTargetTreesEditMesh{pub elems:SnapTargetElems,pub mesh:Mesh}
#[derive(Clone,Debug,Default)] pub struct SnapCacheEditMesh{pub trees:SnapTargetTreesEditMesh,pub use_hide:bool,pub target:SnapEditMeshTarget}
pub fn get_mesh_ref<'a>(cache:&'a SnapCacheEditMesh)->&'a Mesh{&cache.trees.mesh}
pub fn calc_target_elems(mesh:&Mesh,target:SnapEditMeshTarget,use_hide:bool,skip_selected:bool)->SnapTargetElems{
 let vert_ok=|i:usize|{let hidden=mesh.hidden_verts.get(i).copied().unwrap_or(false);
  let selected=mesh.selected_verts.get(i).copied().unwrap_or(false);
  !(use_hide&&hidden)&&!(skip_selected&&selected)};
 let verts=(0..mesh.verts.len()).filter(|&i|vert_ok(i)).collect();
 let edges=(0..mesh.edges.len()).filter(|&i|{let e=mesh.edges[i];
  match target{SnapEditMeshTarget::Visible=>vert_ok(e[0])&&vert_ok(e[1]),SnapEditMeshTarget::All=>true}}).collect();
 let faces=(0..mesh.tris.len()).filter(|&i|{match target{
  SnapEditMeshTarget::Visible=>mesh.tris[i].iter().all(|&v|vert_ok(v)),SnapEditMeshTarget::All=>true}}).collect();
 SnapTargetElems{verts,edges,faces}}
pub fn create_mesh(mesh:&Mesh,elems:&SnapTargetElems)->Mesh{
 Mesh{verts:mesh.verts.clone(),edges:elems.edges.iter().map(|&i|mesh.edges[i]).collect(),
  tris:elems.faces.iter().map(|&i|mesh.tris[i]).collect(),hidden_verts:mesh.hidden_verts.clone(),
  selected_verts:mesh.selected_verts.clone(),vert_normals:mesh.vert_normals.clone(),face_normals:Vec::new()}}
pub fn snap_object_data_editmesh_get<'a>(caches:&'a mut std::collections::HashMap<u64,SnapCacheEditMesh>,
 id:u64,mesh:&Mesh,target:SnapEditMeshTarget,use_hide:bool,skip_selected:bool)->&'a SnapCacheEditMesh{
 caches.entry(id).or_insert_with(||{let elems=calc_target_elems(mesh,target,use_hide,skip_selected);
  let filtered=create_mesh(mesh,&elems);
  SnapCacheEditMesh{trees:SnapTargetTreesEditMesh{elems,mesh:filtered},use_hide,target}})}
pub fn editmesh_snap_mode_supported(flag:u32)->bool{flag&(snap_mode::TO_GEOM|snap_mode::TO_VOLUME)!=0}
pub fn editmesh_snapdata_init(mesh:&Mesh,target:SnapEditMeshTarget,use_hide:bool,skip_selected:bool)->SnapCacheEditMesh{
 let elems=calc_target_elems(mesh,target,use_hide,skip_selected);let filtered=create_mesh(mesh,&elems);
 SnapCacheEditMesh{trees:SnapTargetTreesEditMesh{elems,mesh:filtered},use_hide,target}}
pub fn snap_object_editmesh(sctx:&mut SnapObjectContext,ob:&Object,mesh:&Mesh,flag:u32,use_hide:bool,
 target:SnapEditMeshTarget)->u32{
 if !editmesh_snap_mode_supported(flag){return snap_mode::NONE;}
 let skip_selected=sctx.runtime.params.snap_target_select&snap_target::NOT_SELECTED!=0;
 let cache=editmesh_snapdata_init(mesh,target,use_hide,skip_selected);
 let filtered=get_mesh_ref(&cache);let elems=&cache.trees.elems;
 let mut data=SnapData::new(sctx,ob.obmat);let mut out=snap_mode::NONE;
 if flag&snap_mode::TO_VERTEX!=0{for &i in &elems.verts{if data.snap_point(mesh.verts[i],i as i32){out=snap_mode::TO_POINT;}}}
 if flag&snap_mode::TO_EDGE_ELEMENTS!=0{for &i in &elems.edges{let e=mesh.edges[i];
  if data.snap_edge(mesh.verts[e[0]],mesh.verts[e[1]],i as i32){out=snap_mode::TO_EDGE;}}}
 if flag&snap_mode::TO_FACE_MIDPOINT!=0{for &i in &elems.faces{
  if data.snap_point(mesh.tri_center(i),i as i32){out=snap_mode::TO_FACE_MIDPOINT;}}}
 let _=filtered;
 if out!=snap_mode::NONE{data.register_result(sctx,ob);}out}
#[cfg(test)] mod tests{use super::*;
 fn mesh()->Mesh{Mesh{verts:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],edges:vec![[0,1],[1,2],[2,0]],
  tris:vec![[0,1,2]],hidden_verts:vec![true,false,false],selected_verts:vec![false,true,false],..Default::default()}}
 #[test] fn hidden_and_selected_filtered(){let e=calc_target_elems(&mesh(),SnapEditMeshTarget::Visible,true,true);
  assert_eq!(e.verts,vec![2]);assert!(e.faces.is_empty());}
 #[test] fn editmesh_snap(){let mut s=SnapObjectContext::default();s.runtime.curr_co=[0.0,1.0,0.0];
  assert_eq!(snap_object_editmesh(&mut s,&Object::default(),&mesh(),snap_mode::TO_VERTEX,true,SnapEditMeshTarget::Visible),snap_mode::TO_POINT);}}
