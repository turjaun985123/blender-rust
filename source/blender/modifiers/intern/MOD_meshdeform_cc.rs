//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_meshdeform.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_meshdeform.cc";
pub const ORIGINAL_LINES: u32 = 705;
pub const STATUS: &str = "written-partial: harmonic cage bind-weight computation (BKE) omitted; influences supplied";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"MeshDeform",name:"MeshDeform",struct_name:"MeshDeformModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_MESHDEFORM",properties:&["object","vertex_group","invert_vertex_group","precision","use_dynamic_bind"],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:true};
pub const FLAG_INVERT_VGROUP:i16=1<<0; pub const FLAG_DYNAMIC_BIND:i16=1<<1;
pub const MIN_INFLUENCE:f32=0.00001;
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Influence{pub vertex:i32,pub weight:f32}
#[derive(Clone,Debug,Default,PartialEq)] pub struct DynCell{pub offset:usize,pub influences:Vec<Influence>}
#[derive(Clone,Debug)] pub struct MeshDeformModifierData{pub object:Option<String>,pub object_is_mesh:bool,pub defgrp_name:String,
 pub gridsize:i16,pub flag:i16,pub bindinfluences:Vec<Influence>,pub bindoffsets:Vec<i32>,
 pub bindcagecos:Vec<Vec3>,pub verts_num:i32,pub cage_verts_num:i32,
 pub dyngrid:Vec<DynCell>,pub dyngridsize:i32,pub dyncellmin:Vec3,pub dyncellwidth:f32,pub dynverts:Vec<bool>,pub bindmat:Mat4}
impl Default for MeshDeformModifierData{fn default()->Self{Self{object:None,object_is_mesh:false,defgrp_name:String::new(),
 gridsize:5,flag:0,bindinfluences:Vec::new(),bindoffsets:Vec::new(),bindcagecos:Vec::new(),
 verts_num:0,cage_verts_num:0,dyngrid:Vec::new(),dyngridsize:0,dyncellmin:[0.0;3],dyncellwidth:0.0,
 dynverts:Vec::new(),bindmat:IDENTITY}}}
pub fn is_disabled(d:&MeshDeformModifierData)->bool{d.object.is_none()||!d.object_is_mesh}
pub fn is_bound(d:&MeshDeformModifierData)->bool{!d.bindcagecos.is_empty()}
/// Compact dense bind weights (verts x cage) into sparse influences,
/// dropping weights at or below MIN_INFLUENCE.
pub fn compact_influences(weights:&[f32],verts_num:usize,cage_verts_num:usize)->(Vec<Influence>,Vec<i32>){
 let mut influences=Vec::new();let mut offsets=vec![0i32];
 for b in 0..verts_num{
  for a in 0..cage_verts_num{
   let w=weights.get(a+b*cage_verts_num).copied().unwrap_or(0.0);
   if w>MIN_INFLUENCE{influences.push(Influence{vertex:a as i32,weight:w});}}
  offsets.push(influences.len() as i32);}
 (influences,offsets)}
/// Dynamic-bind trilinear blend over the 8 surrounding grid cells;
/// returns (weighted cage delta, total weight).
pub fn dynamic_bind(d:&MeshDeformModifierData,cage_delta:&[Vec3],vec:Vec3)->(Vec3,f32){
 let size=d.dyngridsize.max(1);
 let mut grid=[0.0f32;3];let mut cell=[0i32;3];let mut frac=[0.0f32;3];
 for i in 0..3{
  grid[i]=(vec[i]-d.dyncellmin[i]-d.dyncellwidth*0.5)/d.dyncellwidth;
  cell[i]=grid[i] as i32;frac[i]=grid[i]-cell[i] as f32;}
 let mut co=[0.0f32;3];let mut tot=0.0f32;
 for corner in 0..8{
  let mut idx=[0i32;3];let mut w=1.0f32;
  for axis in 0..3{
   let hi=(corner>>axis)&1==1;
   idx[axis]=(cell[axis]+if hi{1}else{0}).clamp(0,size-1);
   w*=if hi{frac[axis]}else{1.0-frac[axis]};}
  let a=(idx[0]+idx[1]*size+idx[2]*size*size) as usize;
  if let Some(c)=d.dyngrid.get(a){
   for inf in &c.influences{
    if let Some(&delta)=cage_delta.get(inf.vertex as usize){
     let cw=w*inf.weight;co=vadd(co,vscale(delta,cw));tot+=cw;}}}}
 (co,tot)}
/// Deform: cage vertex deltas (bind-space) weighted by bind influences,
/// scaled by vertex-group factor / total weight, added to positions.
/// `icage` maps cage-space deltas back to object space (3x3 in Mat4).
pub fn deform_verts(d:&MeshDeformModifierData,mesh:&Mesh,cage_positions:&[Vec3],icage:&Mat4,positions:&mut[Vec3])->Result<(),&'static str>{
 if d.object.is_none()||d.bindcagecos.is_empty(){return Ok(());}
 if d.verts_num as usize!=positions.len(){return Err("Vertices changed");}
 if d.cage_verts_num as usize!=cage_positions.len(){return Err("Cage vertices changed");}
 // Cage deltas in bind space.
 let cage_delta:Vec<Vec3>=(0..cage_positions.len()).map(|a|{
  vsub(mat_point(&d.bindmat,cage_positions[a]),d.bindcagecos[a])}).collect();
 let group=mesh.group_index(&d.defgrp_name);
 for i in 0..positions.len(){
  if d.flag&FLAG_DYNAMIC_BIND!=0&&!d.dynverts.get(i).copied().unwrap_or(false){continue;}
  let mut fac=1.0f32;
  if let Some(g)=group{fac=mesh.weight(i,Some(g));
   if d.flag&FLAG_INVERT_VGROUP!=0{fac=1.0-fac;}
   if fac<=0.0{continue;}}
  let(co,tot)=if d.flag&FLAG_DYNAMIC_BIND!=0{
   dynamic_bind(d,&cage_delta,positions[i])}
  else{
   let start=d.bindoffsets.get(i).copied().unwrap_or(0).max(0) as usize;
   let end=d.bindoffsets.get(i+1).copied().unwrap_or(0).max(0) as usize;
   let mut co=[0.0f32;3];let mut tot=0.0f32;
   for inf in d.bindinfluences.get(start..end).unwrap_or(&[]){
    if let Some(&delta)=cage_delta.get(inf.vertex as usize){
     co=vadd(co,vscale(delta,inf.weight));tot+=inf.weight;}}
   (co,tot)};
  if tot>0.0{
   positions[i]=vadd(positions[i],mat_dir(icage,vscale(co,fac/tot)));}}
 Ok(())}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("mesh_deform","MeshDeform",&["object","vertex_group","invert_vertex_group","precision","use_dynamic_bind","is_bound"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=MeshDeformModifierData::default();assert_eq!(d.gridsize,5);assert!(is_disabled(&d));}
 #[test] fn compact_drops_tiny(){let(inf,off)=compact_influences(&[0.5,0.000001,0.5],1,3);
  assert_eq!(inf.len(),2);assert_eq!(off,vec![0,2]);}
 #[test] fn cage_shift_moves_vert(){
  let mut d=MeshDeformModifierData::default();
  d.object=Some("Cage".into());d.object_is_mesh=true;
  d.bindcagecos=vec![[0.0;3]];d.verts_num=1;d.cage_verts_num=1;
  d.bindinfluences=vec![Influence{vertex:0,weight:1.0}];d.bindoffsets=vec![0,1];
  let m=Mesh::default();let mut p=vec![[1.0,0.0,0.0]];
  deform_verts(&d,&m,&[[0.0,2.0,0.0]],&IDENTITY,&mut p).unwrap();
  assert_eq!(p[0],[1.0,2.0,0.0]);}}
