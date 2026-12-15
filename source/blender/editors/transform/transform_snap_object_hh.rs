//! Rust equivalent of upstream `source/blender/editors/transform/transform_snap_object.hh` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/transform/transform_snap_object.hh";
pub const ORIGINAL_LINES: u32 = 312;
pub const STATUS: &str = "written-partial: BVH trees represented by element lists; depsgraph/view stand-ins";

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
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum SnapEditMeshTarget{#[default]Visible,All}
#[derive(Clone,Copy,Debug,PartialEq,Eq,Default)] pub enum SnapOcclusionTest{#[default]None,InFront,All}
#[derive(Clone,Debug,Default)] pub struct SnapObjectParams{pub snap_target_select:u32,pub use_occlusion_test:bool,pub editmesh_target:SnapEditMeshTarget}
#[derive(Clone,Debug,Default)] pub struct Mesh{pub verts:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub tris:Vec<[usize;3]>,pub hidden_verts:Vec<bool>}
#[derive(Clone,Debug,Default)] pub struct Object{pub name:String,pub id:u64,pub obmat:Mat4,pub selected:bool,pub active:bool,pub selectable:bool,pub edited:bool}
#[derive(Clone,Debug,Default)] pub struct SnapObjectHitDepth{pub object_index:u32,pub depth:f32,pub loc:Vec3}
/// Lazy element-tree stand-in: indices into mesh elements.
#[derive(Clone,Debug,Default)] pub struct SnapTargetTrees{pub corner_tris:Vec<usize>,pub loose_edges:Vec<usize>,pub loose_verts:Vec<usize>,pub built:[bool;3]}
#[derive(Clone,Debug)] pub struct SnapTargetTreesMesh{pub mesh:Mesh,pub skip_hidden:bool,pub trees:SnapTargetTrees}
impl SnapTargetTreesMesh{pub fn new(mesh:Mesh,skip_hidden:bool)->Self{Self{mesh,skip_hidden,trees:SnapTargetTrees::default()}}
 fn hidden(&self,i:usize)->bool{self.skip_hidden&&self.mesh.hidden_verts.get(i).copied().unwrap_or(false)}
 pub fn corner_tris(&mut self)->&[usize]{if !self.trees.built[0]{self.trees.corner_tris=(0..self.mesh.tris.len())
   .filter(|&i|!self.mesh.tris[i].iter().any(|&v|self.hidden(v))).collect();self.trees.built[0]=true;}&self.trees.corner_tris}
 pub fn loose_edges(&mut self)->&[usize]{if !self.trees.built[1]{let used:Vec<[usize;2]>=self.mesh.tris.iter()
   .flat_map(|t|[[t[0],t[1]],[t[1],t[2]],[t[2],t[0]]]).collect();
   self.trees.loose_edges=(0..self.mesh.edges.len()).filter(|&i|{let e=self.mesh.edges[i];
    !used.iter().any(|u|(u[0]==e[0]&&u[1]==e[1])||(u[0]==e[1]&&u[1]==e[0]))}).collect();self.trees.built[1]=true;}&self.trees.loose_edges}
 pub fn loose_verts(&mut self)->&[usize]{if !self.trees.built[2]{let mut used=vec![false;self.mesh.verts.len()];
   for e in &self.mesh.edges{used[e[0]]=true;used[e[1]]=true;}
   self.trees.loose_verts=(0..self.mesh.verts.len()).filter(|&i|!used[i]&&!self.hidden(i)).collect();self.trees.built[2]=true;}&self.trees.loose_verts}}
#[derive(Clone,Debug,Default)] pub struct SnapCache{pub trees:SnapTargetTrees}
#[derive(Clone,Debug,Default)] pub struct GridState{pub persmat:Mat4,pub planes:[[f32;4];4],pub size:f32,pub use_init_co:bool}
#[derive(Clone,Debug)] pub struct Runtime{pub snap_to_flag:u32,pub params:SnapObjectParams,pub ray_start:Vec3,pub ray_dir:Vec3,
 pub init_co:Vec3,pub curr_co:Vec3,pub win_size:[f32;2],pub mval:[f32;2],pub clip_planes:Vec<[f32;4]>,
 pub occlusion_plane:[f32;4],pub occlusion_plane_in_front:[f32;4],pub object_index:u32,
 pub hit_list:Vec<SnapObjectHitDepth>,pub occlusion_test_edit:SnapOcclusionTest,
 pub has_occlusion_plane:bool,pub has_occlusion_plane_in_front:bool}
impl Default for Runtime{fn default()->Self{Self{snap_to_flag:0,params:SnapObjectParams::default(),ray_start:[0.0;3],
 ray_dir:[0.0,0.0,-1.0],init_co:[0.0;3],curr_co:[0.0;3],win_size:[800.0,600.0],mval:[0.0;2],clip_planes:Vec::new(),
 occlusion_plane:[0.0;4],occlusion_plane_in_front:[0.0;4],object_index:0,hit_list:Vec::new(),
 occlusion_test_edit:SnapOcclusionTest::None,has_occlusion_plane:false,has_occlusion_plane_in_front:false}}}
#[derive(Clone,Debug)] pub struct Output{pub loc:Vec3,pub no:Vec3,pub index:i32,pub obmat:Mat4,pub ob:Option<u64>,pub data:Option<u64>,
 pub ray_depth_max:f32,pub ray_depth_max_in_front:f32,pub dist_px_sq:f32}
impl Default for Output{fn default()->Self{Self{loc:[0.0;3],no:[0.0,0.0,1.0],index:-1,obmat:IDENTITY4,ob:None,data:None,
 ray_depth_max:f32::MAX,ray_depth_max_in_front:f32::MAX,dist_px_sq:f32::MAX}}}
#[derive(Clone,Debug,Default)] pub struct SnapObjectContext{pub editmesh_caches:std::collections::HashMap<u64,SnapCache>,
 pub editmesh_target:SnapEditMeshTarget,pub grid:GridState,pub runtime:Runtime,pub ret:Output}
#[derive(Clone,Debug,Default)] pub struct RayCastAllData{pub obmat:Mat4,pub len_diff:f32,pub local_scale:f32,pub ob_uuid:u32,pub hit_list:Vec<SnapObjectHitDepth>}
#[derive(Clone,Debug)] pub struct SnapData{pub clip_planes:Vec<[f32;4]>,pub pmat_local:Mat4,pub obmat:Mat4,pub is_persp:bool,
 pub use_backface_culling:bool,pub nearest_index:i32,pub nearest_co:Vec3,pub nearest_dist_sq:f32,pub curr_co:Vec3}
impl SnapData{pub fn new(sctx:&SnapObjectContext,obmat:Mat4)->Self{Self{clip_planes:sctx.runtime.clip_planes.clone(),
  pmat_local:IDENTITY4,obmat,is_persp:true,use_backface_culling:false,nearest_index:-2,nearest_co:[0.0;3],
  nearest_dist_sq:f32::MAX,curr_co:sctx.runtime.curr_co}}
 pub fn clip_planes_enable(&mut self,sctx:&SnapObjectContext,skip_occlusion:bool){self.clip_planes=sctx.runtime.clip_planes.clone();
  if !skip_occlusion&&sctx.runtime.has_occlusion_plane{self.clip_planes.push(sctx.runtime.occlusion_plane);}}
 fn clipped(&self,world:Vec3)->bool{self.clip_planes.iter().any(|p|p[0]*world[0]+p[1]*world[1]+p[2]*world[2]+p[3]<0.0)}
 pub fn snap_point(&mut self,co:Vec3,index:i32)->bool{let world=mat4_point(&self.obmat,co);if self.clipped(world){return false;}
  let d=v_dist_sq(world,self.curr_co);if d<self.nearest_dist_sq{self.nearest_dist_sq=d;self.nearest_co=world;self.nearest_index=index;true}else{false}}
 pub fn snap_edge(&mut self,va:Vec3,vb:Vec3,edge_index:i32)->bool{
  let a=mat4_point(&self.obmat,va);let b=mat4_point(&self.obmat,vb);let (co,_)=closest_on_segment(self.curr_co,a,b);
  if self.clipped(co){return false;}let d=v_dist_sq(co,self.curr_co);
  if d<self.nearest_dist_sq{self.nearest_dist_sq=d;self.nearest_co=co;self.nearest_index=edge_index;true}else{false}}
 pub fn snap_boundbox(&self,min:Vec3,max:Vec3)->bool{let c=mat4_point(&self.obmat,v_scale(v_add(min,max),0.5));
  !self.clipped(c)&&v_dist_sq(c,self.curr_co)<=(v_len(v_sub(max,min))*2.0).powi(2)+self.nearest_dist_sq}
 pub fn register_result(&self,sctx:&mut SnapObjectContext,ob:&Object){
  if self.nearest_index!=-2&&self.nearest_dist_sq<sctx.ret.dist_px_sq{sctx.ret.loc=self.nearest_co;
   sctx.ret.index=self.nearest_index;sctx.ret.obmat=self.obmat;sctx.ret.ob=Some(ob.id);sctx.ret.dist_px_sq=self.nearest_dist_sq;}}}
pub fn raycast_tri_backface_culling_test(dir:Vec3,v0:Vec3,v1:Vec3,v2:Vec3)->Option<Vec3>{
 let n=v_norm(v_cross(v_sub(v1,v0),v_sub(v2,v0)))?;if v_dot(dir,n)>0.0{None}else{Some(n)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn loose_elements(){let mesh=Mesh{verts:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0],[2.0,2.0,0.0]],
  edges:vec![[0,1],[1,2],[2,0]],tris:vec![[0,1,2]],hidden_verts:vec![]};
  let mut t=SnapTargetTreesMesh::new(mesh,false);assert_eq!(t.loose_verts(),&[3]);assert!(t.loose_edges().is_empty());}
 #[test] fn backface_culled(){assert!(raycast_tri_backface_culling_test([0.0,0.0,1.0],[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]).is_none());}}
