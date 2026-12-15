//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_mirror.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_mirror.cc";
pub const ORIGINAL_LINES: u32 = 263;
pub const STATUS: &str = "written";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Mirror",name:"Mirror",struct_name:"MirrorModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_ACCEPTS_CVS,icon:"ICON_MOD_MIRROR",properties:&["use_axis","use_bisect_axis","use_bisect_flip_axis","mirror_object","use_clip","use_mirror_merge","merge_threshold","bisect_threshold"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
pub const FLAG_CLIPPING:i16=1<<0; pub const FLAG_MIRROR_U:i16=1<<1; pub const FLAG_MIRROR_V:i16=1<<2;
pub const FLAG_AXIS_X:i16=1<<3; pub const FLAG_AXIS_Y:i16=1<<4; pub const FLAG_AXIS_Z:i16=1<<5;
pub const FLAG_VGROUP:i16=1<<6; pub const FLAG_NO_MERGE:i16=1<<7;
pub const FLAG_BISECT_X:i16=1<<8; pub const FLAG_BISECT_Y:i16=1<<9; pub const FLAG_BISECT_Z:i16=1<<10;
pub const FLAG_BISECT_FLIP_X:i16=1<<11; pub const FLAG_BISECT_FLIP_Y:i16=1<<12; pub const FLAG_BISECT_FLIP_Z:i16=1<<13;
pub const FLAG_MIRROR_UDIM:i16=1<<14;
#[derive(Clone,Debug)] pub struct MirrorModifierData{pub flag:i16,pub tolerance:f32,pub bisect_threshold:f32,
 pub use_correct_order_on_merge:bool,pub uv_offset:Vec2,pub uv_offset_copy:Vec2,pub mirror_ob:Option<String>}
impl Default for MirrorModifierData{fn default()->Self{Self{flag:FLAG_AXIS_X|FLAG_VGROUP,tolerance:0.001,
 bisect_threshold:0.001,use_correct_order_on_merge:true,uv_offset:[0.0,0.0],uv_offset_copy:[0.0,0.0],mirror_ob:None}}}
fn flipped_group_name(name:&str)->Option<String>{
 for (a,b) in[(".L",".R"),(".R",".L"),("_L","_R"),("_R","_L"),(".l",".r"),(".r",".l")]{
  if let Some(stem)=name.strip_suffix(a){return Some(format!("{stem}{b}"));}}
 None}
/// Mirror across one axis plane through `center` (mirror-object origin in
/// local space). Bisect drops the far side first; clipping snaps verts
/// near the plane onto it; merge welds copies within tolerance.
pub fn mirror_apply_on_axis(d:&MirrorModifierData,mesh:&Mesh,axis:usize,center:Vec3)->Mesh{
 let bisect_flag=[FLAG_BISECT_X,FLAG_BISECT_Y,FLAG_BISECT_Z][axis];
 let flip_flag=[FLAG_BISECT_FLIP_X,FLAG_BISECT_FLIP_Y,FLAG_BISECT_FLIP_Z][axis];
 let bisect=d.flag&bisect_flag!=0;
 let flip=d.flag&flip_flag!=0;
 let keep=|p:Vec3|->bool{
  if !bisect{return true;}
  let dist=p[axis]-center[axis];
  if flip{dist<=d.bisect_threshold}else{dist>=-d.bisect_threshold}};
 let mut result=Mesh{vertex_group_names:mesh.vertex_group_names.clone(),..Default::default()};
 let mut vmap=vec![-1i32;mesh.positions.len()];
 for i in 0..mesh.positions.len(){if keep(mesh.positions[i]){
  let mut p=mesh.positions[i];
  if d.flag&FLAG_CLIPPING!=0&&(p[axis]-center[axis]).abs()<=d.tolerance{p[axis]=center[axis];}
  vmap[i]=result.positions.len() as i32;result.positions.push(p);
  result.deform.push(mesh.deform.get(i).cloned().unwrap_or_default());}}
 let orig_count=result.positions.len();
 // Mirrored copies, welded to originals on the plane when merging.
 let mut copy_map=vec![-1i32;mesh.positions.len()];
 for i in 0..mesh.positions.len(){if vmap[i]>=0{
  let mut p=result.positions[vmap[i] as usize];
  p[axis]=2.0*center[axis]-p[axis];
  let mut merged=None;
  if d.flag&FLAG_NO_MERGE==0{
   for j in 0..orig_count{
    if vdist(result.positions[j],p)<=d.tolerance{merged=Some(j);break;}}}
  copy_map[i]=match merged{Some(j)=>j as i32,None=>{
   result.positions.push(p);
   let mut deform=mesh.deform.get(i).cloned().unwrap_or_default();
   if d.flag&FLAG_VGROUP!=0{
    deform=deform.iter().map(|&(g,w)|{
     let name=&mesh.vertex_group_names[g as usize];
     let ng=flipped_group_name(name)
      .and_then(|n|mesh.vertex_group_names.iter().position(|x|*x==n))
      .map(|x|x as u32).unwrap_or(g);
     (ng,w)}).collect();}
   result.deform.push(deform);
   (result.positions.len()-1) as i32}};}}
 let push_face=|result:&mut Mesh,face:&[usize],map:&[i32],reverse:bool,material:i32|{
  let mut nf:Vec<usize>=face.iter().filter_map(|&v|{
   let m=map[v];if m>=0{Some(m as usize)}else{None}}).collect();
  if reverse{nf.reverse();}
  // Drop degenerate faces fully merged onto themselves.
  let mut uniq=nf.clone();uniq.sort_unstable();uniq.dedup();
  if nf.len()>=3&&uniq.len()>=3{
   result.faces.push(nf);result.face_materials.push(material);}};
 for (fi,f) in mesh.faces.iter().enumerate(){
  let mat=mesh.face_materials.get(fi).copied().unwrap_or(0);
  push_face(&mut result,f,&vmap,false,mat);
  push_face(&mut result,f,&copy_map,true,mat);}
 for e in &mesh.edges{
  if vmap[e[0]]>=0&&vmap[e[1]]>=0{result.edges.push([vmap[e[0]] as usize,vmap[e[1]] as usize]);}
  if copy_map[e[0]]>=0&&copy_map[e[1]]>=0&&copy_map[e[0]]!=copy_map[e[1]]{
   result.edges.push([copy_map[e[0]] as usize,copy_map[e[1]] as usize]);}}
 result.edges.sort_unstable();result.edges.dedup();
 // Corner UVs: originals offset, copies mirrored per U/V flags.
 if !mesh.corner_uvs.is_empty(){
  result.corner_uvs=mesh.corner_uvs.iter().map(|uv|
   [uv[0]+d.uv_offset[0],uv[1]+d.uv_offset[1]]).collect();
  let copies:Vec<Vec2>=mesh.corner_uvs.iter().map(|uv|{
   let mut u=uv[0]+d.uv_offset_copy[0];let mut v=uv[1]+d.uv_offset_copy[1];
   if d.flag&FLAG_MIRROR_U!=0{u=1.0-u;}
   if d.flag&FLAG_MIRROR_V!=0{v=1.0-v;}
   if d.flag&FLAG_MIRROR_UDIM!=0{u+=1.0;}
   [u,v]}).collect();
  result.corner_uvs.extend(copies);}
 result}
pub fn modify_mesh(d:&MirrorModifierData,mesh:&Mesh,center:Vec3)->Mesh{
 let mut result=mesh.clone();
 if d.flag&FLAG_AXIS_X!=0{result=mirror_apply_on_axis(d,&result,0,center);}
 if d.flag&FLAG_AXIS_Y!=0{result=mirror_apply_on_axis(d,&result,1,center);}
 if d.flag&FLAG_AXIS_Z!=0{result=mirror_apply_on_axis(d,&result,2,center);}
 result}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("mirror","Mirror",
 &["use_axis","use_bisect_axis","use_bisect_flip_axis","mirror_object","use_clip","use_mirror_merge","merge_threshold","bisect_threshold"],
 vec![panel("data","Data",&["use_mirror_u","mirror_offset_u","use_mirror_v","mirror_offset_v","offset_u","offset_v","use_mirror_vertex_groups","use_mirror_udim"])])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=MirrorModifierData::default();
  assert_eq!(d.flag,FLAG_AXIS_X|FLAG_VGROUP);assert_eq!(d.tolerance,0.001);}
 #[test] fn mirrors_quad_and_merges_plane(){
  let m=Mesh{positions:vec![[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
   faces:vec![vec![0,1,2,3]],..Default::default()};
  let r=modify_mesh(&MirrorModifierData::default(),&m,[0.0;3]);
  assert_eq!(r.positions.len(),6);assert_eq!(r.faces.len(),2);}}
