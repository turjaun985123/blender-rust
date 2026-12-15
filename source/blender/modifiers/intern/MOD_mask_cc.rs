//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_mask.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_mask.cc";
pub const ORIGINAL_LINES: u32 = 816;
pub const STATUS: &str = "written-partial: smooth-mode interpolated face reconstruction simplified";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Mask",name:"Mask",struct_name:"MaskModifierData",kind:ModifierKind::Nonconstructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_MASK",properties:&["mode","armature","vertex_group","invert_vertex_group","use_smooth","threshold"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
pub const MODE_VGROUP:i16=0; pub const MODE_ARM:i16=1;
pub const FLAG_INV:i16=1<<0; pub const FLAG_SMOOTH:i16=1<<1;
#[derive(Clone,Debug)] pub struct MaskModifierData{pub ob_arm:Option<String>,pub ob_arm_is_armature:bool,pub vgroup:String,pub mode:i16,pub flag:i16,pub threshold:f32}
impl Default for MaskModifierData{fn default()->Self{Self{ob_arm:None,ob_arm_is_armature:false,vgroup:String::new(),mode:MODE_VGROUP,flag:0,threshold:0.0}}}
pub fn is_disabled(d:&MaskModifierData)->bool{d.ob_arm.is_some()&&!d.ob_arm_is_armature}
pub fn vertex_mask_vgroup(mesh:&Mesh,group:u32,threshold:f32)->Vec<bool>{
 (0..mesh.positions.len()).map(|i|mesh.weight(i,Some(group))>threshold).collect()}
/// Armature mode: kept when a selected bone's group weights the vert
/// above threshold. `selected_bone_groups` = group indices with a
/// selected pose bone of the same name.
pub fn vertex_mask_armature(mesh:&Mesh,selected_bone_groups:&[u32],threshold:f32)->Vec<bool>{
 (0..mesh.positions.len()).map(|i|{
  mesh.deform.get(i).map(|d|d.iter().any(|(g,w)|selected_bone_groups.contains(g)&&*w>threshold)).unwrap_or(false)}).collect()}
fn interp_factor(mesh:&Mesh,group:u32,threshold:f32,a:usize,b:usize)->f32{
 // Where along a->b the weight crosses the threshold.
 let wa=mesh.weight(a,Some(group));let wb=mesh.weight(b,Some(group));
 if (wb-wa).abs()<1e-12{0.5}else{((threshold-wa)/(wb-wa)).clamp(0.0,1.0)}}
pub fn modify_mesh(d:&MaskModifierData,mesh:&Mesh,selected_bone_groups:&[u32])->Mesh{
 let invert=d.flag&FLAG_INV!=0;
 if mesh.deform.is_empty()||mesh.vertex_group_names.is_empty(){
  return if invert{mesh.clone()}else{Mesh{vertex_group_names:mesh.vertex_group_names.clone(),..Default::default()}};}
 if mesh.positions.is_empty(){return mesh.clone();}
 let group=mesh.group_index(&d.vgroup);
 let mut mask=match d.mode{
  MODE_ARM=>{if d.ob_arm.is_none(){return mesh.clone();}
   vertex_mask_armature(mesh,selected_bone_groups,d.threshold)}
  MODE_VGROUP=>{match group{None=>return mesh.clone(),
   Some(g)=>vertex_mask_vgroup(mesh,g,d.threshold)}}
  _=>return mesh.clone()};
 if invert{for m in mask.iter_mut(){*m=!*m;}}
 let smooth=d.mode==MODE_VGROUP&&d.flag&FLAG_SMOOTH!=0&&group.is_some();
 let mut result=Mesh{vertex_group_names:mesh.vertex_group_names.clone(),..Default::default()};
 let mut vmap=vec![-1i32;mesh.positions.len()];
 for i in 0..mesh.positions.len(){if mask[i]{
  vmap[i]=result.positions.len() as i32;
  result.positions.push(mesh.positions[i]);
  result.deform.push(mesh.deform.get(i).cloned().unwrap_or_default());}}
 // Smooth mode: interpolated verts where edges cross the threshold.
 let mut edge_interp:Vec<Option<usize>>=vec![None;mesh.edges.len()];
 if smooth{let g=group.unwrap();
  for (ei,e) in mesh.edges.iter().enumerate(){
   if mask[e[0]]!=mask[e[1]]{
    let t=interp_factor(mesh,g,d.threshold,e[0],e[1]);
    result.positions.push(vlerp(mesh.positions[e[0]],mesh.positions[e[1]],t));
    result.deform.push(vec![(g,d.threshold)]);
    edge_interp[ei]=Some(result.positions.len()-1);}}}
 for (ei,e) in mesh.edges.iter().enumerate(){
  match(vmap[e[0]],vmap[e[1]],edge_interp[ei]){
   (a,b,_)if a>=0&&b>=0=>result.edges.push([a as usize,b as usize]),
   (a,_,Some(x))if a>=0=>result.edges.push([a as usize,x]),
   (_,b,Some(x))if b>=0=>result.edges.push([b as usize,x]),
   _=>{}}}
 for (fi,f) in mesh.faces.iter().enumerate(){
  let mut new_face:Vec<usize>=Vec::new();
  for i in 0..f.len(){
   let a=f[i];let b=f[(i+1)%f.len()];
   if vmap[a]>=0{new_face.push(vmap[a] as usize);}
   if smooth&&mask[a]!=mask[b]{
    if let Some(ei)=mesh.edges.iter().position(|e|(e[0]==a&&e[1]==b)||(e[0]==b&&e[1]==a)){
     if let Some(x)=edge_interp[ei]{new_face.push(x);}}}}
  if new_face.len()>=3{
   result.faces.push(new_face);
   result.face_materials.push(mesh.face_materials.get(fi).copied().unwrap_or(0));}}
 result}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("mask","Mask",&["mode","armature","vertex_group","invert_vertex_group","use_smooth","threshold"])]}
#[cfg(test)] mod tests{use super::*;
 fn quad()->Mesh{Mesh{positions:vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
  edges:vec![[0,1],[1,2],[2,3],[3,0]],faces:vec![vec![0,1,2,3]],
  vertex_group_names:vec!["g".into()],
  deform:vec![vec![(0,1.0)],vec![(0,1.0)],vec![],vec![]],..Default::default()}}
 #[test] fn defaults(){let d=MaskModifierData::default();assert_eq!(d.mode,MODE_VGROUP);assert_eq!(d.threshold,0.0);}
 #[test] fn keeps_weighted_edge_only(){let mut d=MaskModifierData::default();d.vgroup="g".into();
  let r=modify_mesh(&d,&quad(),&[]);assert_eq!(r.positions.len(),2);assert_eq!(r.edges.len(),1);assert!(r.faces.is_empty());}
 #[test] fn invert_keeps_rest(){let mut d=MaskModifierData::default();d.vgroup="g".into();d.flag=FLAG_INV;
  let r=modify_mesh(&d,&quad(),&[]);assert_eq!(r.positions.len(),2);}}
