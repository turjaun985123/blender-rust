//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_multires.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_multires.cc";
pub const ORIGINAL_LINES: u32 = 482;
pub const STATUS: &str = "written-partial: OpenSubdiv Catmull-Clark evaluation omitted; linear subdivision stand-in, no displacement grids";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Multires",name:"Multires",struct_name:"MultiresModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_REQUIRES_ORIGINAL,icon:"ICON_MOD_MULTIRES",properties:&["levels","sculpt_levels","render_levels","quality","uv_smooth","boundary_smooth"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
pub const FLAG_CONTROL_EDGES:i8=1<<0; pub const FLAG_PLAIN_UV_DEPRECATED:i8=1<<1;
pub const FLAG_USE_CREASE:i8=1<<2; pub const FLAG_USE_CUSTOM_NORMALS:i8=1<<3;
pub const FLAG_USE_SCULPT_BASE_MESH:i8=1<<4;
pub const UV_SMOOTH_PRESERVE_BOUNDARIES:i16=4; pub const BOUNDARY_SMOOTH_ALL:i16=0;
#[derive(Clone,Debug)] pub struct MultiresModifierData{pub lvl:i8,pub sculptlvl:i8,pub renderlvl:i8,pub totlvl:i8,
 pub flags:i8,pub quality:i16,pub uv_smooth:i16,pub boundary_smooth:i16}
impl Default for MultiresModifierData{fn default()->Self{Self{lvl:0,sculptlvl:0,renderlvl:0,totlvl:0,
 flags:FLAG_USE_CREASE|FLAG_CONTROL_EDGES,quality:4,
 uv_smooth:UV_SMOOTH_PRESERVE_BOUNDARIES,boundary_smooth:BOUNDARY_SMOOTH_ALL}}}
/// Level for the evaluation mode, capped by simplify when not ignored.
pub fn get_level(d:&MultiresModifierData,use_render:bool,sculpt_mode:bool,ignore_simplify:bool,simplify_level:i8)->i8{
 let mut level=if use_render{d.renderlvl}else if sculpt_mode{d.sculptlvl}else{d.lvl};
 if !ignore_simplify{level=level.min(simplify_level);}
 level.max(0)}
pub fn ccg_resolution(level:i8)->i32{(1i32<<level.max(0))+1}
pub fn use_ccg_path(d:&MultiresModifierData,sculpt_mode:bool,for_orco:bool,for_render:bool)->bool{
 sculpt_mode&&!for_orco&&!for_render&&d.flags&FLAG_USE_SCULPT_BASE_MESH==0}
fn midpoint(mesh:&mut Mesh,cache:&mut Vec<((usize,usize),usize)>,a:usize,b:usize)->usize{
 let key=if a<b{(a,b)}else{(b,a)};
 if let Some(&(_,i))=cache.iter().find(|(k,_)|*k==key){return i;}
 let p=vlerp(mesh.positions[a],mesh.positions[b],0.5);
 mesh.positions.push(p);mesh.deform.push(Vec::new());
 let i=mesh.positions.len()-1;cache.push((key,i));i}
/// One linear subdivision step: quads -> 4 quads, tris -> 4 tris,
/// other n-gons fan around their centroid.
pub fn subdivide_once(mesh:&Mesh)->Mesh{
 let mut result=Mesh{positions:mesh.positions.clone(),deform:mesh.deform.clone(),
  vertex_group_names:mesh.vertex_group_names.clone(),..Default::default()};
 if result.deform.len()<result.positions.len(){result.deform.resize(result.positions.len(),Vec::new());}
 let mut cache:Vec<((usize,usize),usize)>=Vec::new();
 for (fi,f) in mesh.faces.iter().enumerate(){
  let mat=mesh.face_materials.get(fi).copied().unwrap_or(0);
  if f.len()==4{
   let m01=midpoint(&mut result,&mut cache,f[0],f[1]);
   let m12=midpoint(&mut result,&mut cache,f[1],f[2]);
   let m23=midpoint(&mut result,&mut cache,f[2],f[3]);
   let m30=midpoint(&mut result,&mut cache,f[3],f[0]);
   let mut center=[0.0f32;3];for &v in f{center=vadd(center,mesh.positions[v]);}
   result.positions.push(vscale(center,0.25));result.deform.push(Vec::new());
   let c=result.positions.len()-1;
   for quad in[[f[0],m01,c,m30],[m01,f[1],m12,c],[c,m12,f[2],m23],[m30,c,m23,f[3]]]{
    result.faces.push(quad.to_vec());result.face_materials.push(mat);}}
  else if f.len()==3{
   let m01=midpoint(&mut result,&mut cache,f[0],f[1]);
   let m12=midpoint(&mut result,&mut cache,f[1],f[2]);
   let m20=midpoint(&mut result,&mut cache,f[2],f[0]);
   for tri in[[f[0],m01,m20],[m01,f[1],m12],[m20,m12,f[2]],[m01,m12,m20]]{
    result.faces.push(tri.to_vec());result.face_materials.push(mat);}}
  else if f.len()>4{
   let mut center=[0.0f32;3];for &v in f{center=vadd(center,mesh.positions[v]);}
   result.positions.push(vscale(center,1.0/f.len() as f32));result.deform.push(Vec::new());
   let c=result.positions.len()-1;
   for i in 0..f.len(){
    result.faces.push(vec![f[i],f[(i+1)%f.len()],c]);result.face_materials.push(mat);}}}
 result.rebuild_edges();result}
pub fn modify_mesh(d:&MultiresModifierData,mesh:&Mesh,level:i8)->Mesh{
 if level<=0||mesh.faces.is_empty(){return mesh.clone();}
 // Resolution below 3 (level 0) returns the input upstream as well.
 let mut result=mesh.clone();
 for _ in 0..level{result=subdivide_once(&result);}
 result}
/// Coarse-vertex deform (deform_matrices path): positions of the base
/// verts after subdivision smoothing; linear stand-in keeps them.
pub fn deform_coarse_vertices(_d:&MultiresModifierData,_mesh:&Mesh,positions:&mut[Vec3],level:i8){
 if level<=0{return;}
 // Linear subdivision does not move coarse vertices.
 let _=positions;}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("multires","Multires",
 &["levels","sculpt_levels","render_levels","use_sculpt_base_mesh","show_only_control_edges"],
 vec![panel("subdivisions","Subdivisions",&["subdivide","delete_higher","reshape","apply_base"]),
  panel("shape","Shape",&["rebuild_subdivisions","unsubdivide"]),
  panel("generate","Generate",&["save_external","filepath"]),
  panel("advanced","Advanced",&["quality","uv_smooth","boundary_smooth","use_creases","use_custom_normals"])])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=MultiresModifierData::default();
  assert_eq!(d.quality,4);assert_eq!(d.uv_smooth,4);assert_eq!(ccg_resolution(2),5);}
 #[test] fn quad_subdivides(){let m=Mesh{positions:vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0]],
   faces:vec![vec![0,1,2,3]],..Default::default()};
  let mut d=MultiresModifierData::default();d.lvl=1;
  let r=modify_mesh(&d,&m,1);assert_eq!(r.faces.len(),4);assert_eq!(r.positions.len(),9);}
 #[test] fn level_zero_identity(){let m=Mesh::default();
  assert_eq!(modify_mesh(&MultiresModifierData::default(),&m,0).faces.len(),0);}}
