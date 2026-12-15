//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap_object_mesh.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap_object_mesh.cc";
pub const ORIGINAL_LINES: u32 = 723;
pub const STATUS: &str = "written-partial: BVH trees replaced by element scans; evaluated-mesh access via stand-in";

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

#[derive(Clone,Debug,Default)] pub struct SnapTargetTrees{pub corner_tris:Vec<usize>,pub loose_edges:Vec<usize>,pub loose_verts:Vec<usize>}
pub fn build_trees(mesh:&Mesh,skip_hidden:bool)->SnapTargetTrees{
 let hidden=|i:usize|skip_hidden&&mesh.hidden_verts.get(i).copied().unwrap_or(false);
 let corner_tris=(0..mesh.tris.len()).filter(|&i|!mesh.tris[i].iter().any(|&v|hidden(v))).collect();
 let used:Vec<[usize;2]>=mesh.tris.iter().flat_map(|t|[[t[0],t[1]],[t[1],t[2]],[t[2],t[0]]]).collect();
 let loose_edges=(0..mesh.edges.len()).filter(|&i|{let e=mesh.edges[i];
  !used.iter().any(|u|(u[0]==e[0]&&u[1]==e[1])||(u[0]==e[1]&&u[1]==e[0]))}).collect();
 let mut vert_used=vec![false;mesh.verts.len()];for e in &mesh.edges{vert_used[e[0]]=true;vert_used[e[1]]=true;}
 let loose_verts=(0..mesh.verts.len()).filter(|&i|!vert_used[i]&&!hidden(i)).collect();
 SnapTargetTrees{corner_tris,loose_edges,loose_verts}}
#[derive(Clone,Debug)] pub struct SnapDataMesh{pub inner:SnapData,pub mesh:Mesh}
impl SnapDataMesh{pub fn corner_tris(&self)->Vec<usize>{build_trees(&self.mesh,false).corner_tris}
 pub fn loose_edges(&self)->Vec<usize>{build_trees(&self.mesh,false).loose_edges}
 pub fn loose_verts(&self)->Vec<usize>{build_trees(&self.mesh,false).loose_verts}}
pub fn mesh_snap_mode_supported(flag:u32)->bool{flag&(snap_mode::TO_GEOM|snap_mode::TO_VOLUME)!=0}
pub fn cb_snap_tri_verts(data:&mut SnapData,mesh:&Mesh,tri:usize){for v in mesh.tris[tri]{data.snap_point(mesh.verts[v],v as i32);}}
pub fn cb_snap_edge_verts(data:&mut SnapData,mesh:&Mesh,edge:usize){for v in mesh.edges[edge]{data.snap_point(mesh.verts[v],v as i32);}}
pub fn cb_snap_tri_edges(data:&mut SnapData,mesh:&Mesh,tri:usize){let t=mesh.tris[tri];
 for (a,b) in [(t[0],t[1]),(t[1],t[2]),(t[2],t[0])]{data.snap_edge(mesh.verts[a],mesh.verts[b],tri as i32);}}
pub fn cb_snap_tri_faces_midpoint(data:&mut SnapData,mesh:&Mesh,tri:usize){data.snap_point(mesh.tri_center(tri),tri as i32);}
pub fn mesh_corner_tris_raycast_backface_culling_cb(dir:Vec3,mesh:&Mesh,tri:usize)->bool{
 v_dot(dir,mesh.tri_normal(tri))<=0.0}
pub fn raycast_mesh(sctx:&mut SnapObjectContext,ob:&Object,mesh:&Mesh,ray_start:Vec3,ray_dir:Vec3,cull:bool)->bool{
 let mut best:Option<(Vec3,Vec3,f32,usize)>=None;
 for i in 0..mesh.tris.len(){let v=mesh.tri_verts(i);
  let w=[mat4_point(&ob.obmat,v[0]),mat4_point(&ob.obmat,v[1]),mat4_point(&ob.obmat,v[2])];
  if let Some((loc,no,depth))=ray_tri(ray_start,ray_dir,w[0],w[1],w[2],cull){
   if best.map(|b|depth<b.2).unwrap_or(true){best=Some((loc,no,depth,i));}}}
 match best{Some((loc,no,depth,i))=>{sctx.ret.loc=loc;sctx.ret.no=no;sctx.ret.index=i as i32;
  sctx.ret.ob=Some(ob.id);sctx.ret.dist_sq=depth*depth;true}None=>false}}
pub fn nearest_world_mesh(sctx:&mut SnapObjectContext,ob:&Object,mesh:&Mesh,trees:&SnapTargetTrees,flag:u32)->u32{
 let mut data=SnapData::new(sctx,ob.obmat);let mut out=snap_mode::NONE;
 if flag&snap_mode::TO_VERTEX!=0{for &i in &trees.loose_verts{if data.snap_point(mesh.verts[i],i as i32){out=snap_mode::TO_POINT;}}
  for &i in &trees.corner_tris{let before=data.nearest_dist_sq;cb_snap_tri_verts(&mut data,mesh,i);
   if data.nearest_dist_sq<before{out=snap_mode::TO_POINT;}}}
 if flag&snap_mode::TO_EDGE_ELEMENTS!=0{for &i in &trees.loose_edges{let e=mesh.edges[i];
   if data.snap_edge(mesh.verts[e[0]],mesh.verts[e[1]],i as i32){out=snap_mode::TO_EDGE;}}
  for &i in &trees.corner_tris{let before=data.nearest_dist_sq;cb_snap_tri_edges(&mut data,mesh,i);
   if data.nearest_dist_sq<before{out=snap_mode::TO_EDGE;}}}
 if flag&snap_mode::TO_FACE_MIDPOINT!=0{for &i in &trees.corner_tris{let before=data.nearest_dist_sq;
   cb_snap_tri_faces_midpoint(&mut data,mesh,i);if data.nearest_dist_sq<before{out=snap_mode::TO_FACE_MIDPOINT;}}}
 if out!=snap_mode::NONE{data.register_result(sctx,ob);}out}
pub fn snap_polygon_mesh(sctx:&mut SnapObjectContext,ob:&Object,mesh:&Mesh,flag:u32,face_index:usize)->u32{
 if flag&snap_mode::TO_FACE_MIDPOINT==0||face_index>=mesh.tris.len(){return snap_mode::NONE;}
 let mut data=SnapData::new(sctx,ob.obmat);cb_snap_tri_faces_midpoint(&mut data,mesh,face_index);
 data.register_result(sctx,ob);sctx.ret.no=mesh.tri_normal(face_index);snap_mode::TO_FACE_MIDPOINT}
pub fn snap_edge_points_mesh(sctx:&mut SnapObjectContext,ob:&Object,mesh:&Mesh,edge_index:usize)->u32{
 if edge_index>=mesh.edges.len(){return snap_mode::NONE;}
 let e=mesh.edges[edge_index];let flag=sctx.runtime.snap_to_flag;let mut data=SnapData::new(sctx,ob.obmat);
 let mut out=snap_mode::NONE;
 if flag&snap_mode::TO_EDGE_ENDPOINT!=0&&(data.snap_point(mesh.verts[e[0]],edge_index as i32)||data.snap_point(mesh.verts[e[1]],edge_index as i32)){out=snap_mode::TO_EDGE_ENDPOINT;}
 if flag&snap_mode::TO_EDGE_MIDPOINT!=0&&data.snap_point(v_scale(v_add(mesh.verts[e[0]],mesh.verts[e[1]]),0.5),edge_index as i32){out=snap_mode::TO_EDGE_MIDPOINT;}
 if flag&snap_mode::TO_EDGE!=0&&data.snap_edge(mesh.verts[e[0]],mesh.verts[e[1]],edge_index as i32){out=snap_mode::TO_EDGE;}
 if out!=snap_mode::NONE{data.register_result(sctx,ob);}out}
pub fn snap_mesh(sctx:&mut SnapObjectContext,ob:&Object,mesh:&Mesh,flag:u32,skip_hidden:bool)->u32{
 if !mesh_snap_mode_supported(flag){return snap_mode::NONE;}
 let trees=build_trees(mesh,skip_hidden);nearest_world_mesh(sctx,ob,mesh,&trees,flag)}
pub fn snap_object_mesh(sctx:&mut SnapObjectContext,ob:&Object,mesh:&Mesh,flag:u32,skip_hidden:bool)->u32{
 snap_mesh(sctx,ob,mesh,flag,skip_hidden)}
pub fn snap_object_mesh_with_trees(sctx:&mut SnapObjectContext,ob:&Object,mesh:&Mesh,flag:u32,trees:&SnapTargetTrees,_is_editmesh:bool)->u32{
 nearest_world_mesh(sctx,ob,mesh,trees,flag)}
#[cfg(test)] mod tests{use super::*;
 fn quad()->Mesh{Mesh{verts:vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
  edges:vec![[0,1],[1,2],[2,3],[3,0]],tris:vec![[0,1,2],[0,2,3]],..Default::default()}}
 #[test] fn vertex_snap(){let mut s=SnapObjectContext::default();s.runtime.curr_co=[0.05,0.0,0.0];
  assert_eq!(snap_object_mesh(&mut s,&Object::default(),&quad(),snap_mode::TO_VERTEX,false),snap_mode::TO_POINT);}
 #[test] fn raycast_face(){let mut s=SnapObjectContext::default();
  assert!(raycast_mesh(&mut s,&Object::default(),&quad(),[0.25,0.25,1.0],[0.0,0.0,-1.0],false));assert_eq!(s.ret.loc[2],0.0);}
 #[test] fn midpoint(){let mut s=SnapObjectContext::default();s.runtime.curr_co=[0.66,0.33,0.0];
  assert_eq!(snap_object_mesh(&mut s,&Object::default(),&quad(),snap_mode::TO_FACE_MIDPOINT,false),snap_mode::TO_FACE_MIDPOINT);}}
