//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_meshsequencecache.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_meshsequencecache.cc";
pub const ORIGINAL_LINES: u32 = 462;
pub const STATUS: &str = "written-partial: Alembic/USD cache readers omitted; read-flag application over supplied cache mesh";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Vec4=[f32;4]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vdist(a:Vec3,b:Vec3)->f32{vlen(vsub(a,b))}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
pub fn safe_div(a:f32,b:f32)->f32{if b==0.0{0.0}else{a/b}}
pub fn safe_rcp(a:f32)->f32{if a==0.0{0.0}else{1.0/a}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
 pub fn neighbours(&self)->Vec<Vec<usize>>{let mut n=vec![Vec::new();self.positions.len()];for e in &self.edges{if e[0]<n.len()&&e[1]<n.len(){if !n[e[0]].contains(&e[1]){n[e[0]].push(e[1]);}if !n[e[1]].contains(&e[0]){n[e[1]].push(e[0]);}}}n}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}
pub fn panel_kids(id:&'static str,label:&'static str,props:&[&'static str],kids:Vec<PanelPlan>)->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:kids}}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"MeshSequenceCache",name:"MeshSequenceCache",struct_name:"MeshSeqCacheModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS,icon:"ICON_MOD_MESHDEFORM",properties:&["cache_file","object_path","read_data","use_vertex_interpolation","velocity_scale"],depends_on_time:true,has_deform:false,has_modify_mesh:true,has_panel:true};
pub const READ_VERT:i8=1<<0; pub const READ_POLY:i8=1<<1; pub const READ_UV:i8=1<<2;
pub const READ_COLOR:i8=1<<3; pub const INTERPOLATE_VERTICES:i8=1<<4; pub const READ_ATTRIBUTES:i8=1<<5;
// MOD_MESHSEQ_READ_ALL (init_data value).
pub const READ_ALL:i8=READ_VERT|READ_POLY|READ_UV|READ_COLOR|INTERPOLATE_VERTICES|READ_ATTRIBUTES;
pub const CACHE_ALEMBIC:i32=0; pub const CACHE_USD:i32=1; pub const CACHE_INVALID:i32=2;
pub const VELOCITY_UNIT_FRAME:i32=0; pub const VELOCITY_UNIT_SECOND:i32=1;
#[derive(Clone,Debug)] pub struct MeshSeqCacheModifierData{pub cache_file:Option<String>,pub object_path:String,
 pub read_flag:i8,pub velocity_scale:f32,pub reader_object_path:String}
impl Default for MeshSeqCacheModifierData{fn default()->Self{Self{cache_file:None,object_path:String::new(),
 read_flag:READ_ALL,velocity_scale:1.0,reader_object_path:String::new()}}}
pub fn is_disabled(d:&MeshSeqCacheModifierData)->bool{d.cache_file.is_none()||d.object_path.is_empty()}
pub fn depends_on_time(d:&MeshSeqCacheModifierData)->bool{d.cache_file.is_some()}
pub fn reader_needs_open(d:&MeshSeqCacheModifierData,has_reader:bool)->bool{
 !has_reader||d.reader_object_path!=d.object_path}
/// Velocity scale for motion blur: per-frame units scale by fps.
pub fn effective_velocity_scale(d:&MeshSeqCacheModifierData,velocity_unit:i32,fps:f32)->f32{
 if velocity_unit==VELOCITY_UNIT_FRAME{d.velocity_scale*fps}else{d.velocity_scale}}
pub fn frame_offset(frame:f64,override_frame:f64,use_override:bool,scale:f64)->f64{
 if use_override{override_frame}else{frame*scale}}
/// Apply a cache mesh according to read flags. Vertex interpolation
/// blends toward `next_positions` by `interp_factor` when topology and
/// counts match (upstream heuristic); ORCO evaluation with unchanged
/// topology returns the input untouched.
pub fn modify_mesh(d:&MeshSeqCacheModifierData,input:&Mesh,cache:&Mesh,next_positions:Option<&[Vec3]>,interp_factor:f32,for_orco:bool,topology_changed:bool)->Mesh{
 if is_disabled(d){return input.clone();}
 if for_orco&&!topology_changed{return input.clone();}
 let mut result=input.clone();
 if d.read_flag&READ_POLY!=0{
  result.faces=cache.faces.clone();result.edges=cache.edges.clone();
  result.face_materials=cache.face_materials.clone();}
 if d.read_flag&READ_VERT!=0{
  result.positions=cache.positions.clone();
  if d.read_flag&INTERPOLATE_VERTICES!=0{
   if let Some(next)=next_positions{
    if next.len()==result.positions.len()&&!topology_changed{
     for i in 0..result.positions.len(){
      result.positions[i]=vlerp(result.positions[i],next[i],interp_factor.clamp(0.0,1.0));}}}}}
 if d.read_flag&READ_UV!=0{result.corner_uvs=cache.corner_uvs.clone();}
 if d.read_flag&READ_COLOR!=0{result.corner_normals=cache.corner_normals.clone();}
 if result.edges.is_empty()&&!result.faces.is_empty(){result.rebuild_edges();}
 result}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("mesh_sequence_cache","MeshSequenceCache",
 &["cache_file","object_path","read_data","use_vertex_interpolation"],
 vec![panel("time","Time",&["override_frame","frame_scale"]),
  panel("velocity","Velocity",&["velocity_name","velocity_unit","velocity_scale"]),
  panel("override_layers","Override Layers",&["override_layers"])])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=MeshSeqCacheModifierData::default();
  assert_eq!(d.read_flag,READ_ALL);assert_eq!(d.velocity_scale,1.0);assert!(is_disabled(&d));}
 #[test] fn read_flags_gate(){let input=Mesh{positions:vec![[0.0;3]],..Default::default()};
  let cache=Mesh{positions:vec![[1.0,0.0,0.0]],faces:vec![vec![0,0,0]],..Default::default()};
  let mut d=MeshSeqCacheModifierData::default();
  d.cache_file=Some("a.abc".into());d.object_path="/mesh".into();d.read_flag=READ_VERT;
  let r=modify_mesh(&d,&input,&cache,None,0.0,false,false);
  assert_eq!(r.positions[0][0],1.0);assert!(r.faces.is_empty());}}
