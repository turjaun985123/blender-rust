//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_subsurf_cc.rs` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_subsurf_cc.rs";
pub const ORIGINAL_LINES: u32 = 484;
pub const STATUS: &str = "written-partial: OpenSubdiv evaluator, CCG/adaptive subdivision and exact custom-normal/UV interpolation approximated by Catmull-Clark-style averaging";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a); if l>1e-12{vscale(a,1.0/l)}else{[0.0,0.0,0.0]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{let w=m[0][3]*p[0]+m[1][3]*p[1]+m[2][3]*p[2]+m[3][3];let q=[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]];if w.abs()>1e-12{vscale(q,1.0/w)}else{q}}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn set_weight(&mut self,vert:usize,group:u32,w:f32){if self.deform.len()<=vert{self.deform.resize(vert+1,Vec::new());}let d=&mut self.deform[vert];if let Some(e)=d.iter_mut().find(|(i,_)|*i==group){e.1=w;}else{d.push((group,w));}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0,0.0,0.0];}let mut n=[0.0f32;3];for i in 0..f.len(){let a=self.positions[f[i]];let b=self.positions[f[(i+1)%f.len()]];n=vadd(n,vcross(a,b));}vnorm(n)}
 pub fn face_area(&self,f:&[usize])->f32{if f.len()<3{return 0.0;}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}0.5*vlen(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=vscale(self.face_normal(f),self.face_area(f));for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{OnlyDeform,Constructive,NonGeometrical}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_NO_USER_ADD:u32=1<<8;
pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub type_id:i32,pub kind:ModifierKind,pub flags:u32,pub properties:&'static[&'static str],pub depends_on_time:bool}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Subdivision",name:"Subdivision Surface",struct_name:"SubsurfModifierData",type_id:1,kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_ACCEPTS_CVS,properties:&["subdivision_type","levels","render_levels","uv_smooth","boundary_smooth","use_crease","show_only_control_edges","use_custom_normals","adaptive_space","adaptive_pixel_size","adaptive_object_edge_length"],depends_on_time:false};
pub const FLAG_INCREMENTAL:i16=1<<0;pub const FLAG_CONTROL_EDGES:i16=1<<2;pub const FLAG_USE_CREASE:i16=1<<4;
pub const FLAG_USE_CUSTOM_NORMALS:i16=1<<5;pub const FLAG_USE_RECURSIVE:i16=1<<6;pub const FLAG_USE_ADAPTIVE:i16=1<<7;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum SubdivType{CatmullClark=0,Simple=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum UvSmooth{None=0,PreserveCorners=1,PreserveCornersAndJunctions=2,PreserveCornersJunctionsAndConcave=3,PreserveBoundaries=4,All=5}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BoundarySmooth{All=0,PreserveCorners=1}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum AdaptiveSpace{Pixel=0,Object=1}
#[derive(Clone,Debug)] pub struct SubsurfModifierData{pub subdiv_type:SubdivType,pub levels:i16,pub render_levels:i16,pub flags:i16,
 pub uv_smooth:UvSmooth,pub quality:i16,pub boundary_smooth:BoundarySmooth,pub adaptive_space:AdaptiveSpace,
 pub adaptive_pixel_size:f32,pub adaptive_object_edge_length:f32,pub creases:Vec<([usize;2],f32)>}
impl Default for SubsurfModifierData{fn default()->Self{Self{subdiv_type:SubdivType::CatmullClark,levels:1,render_levels:2,
 flags:FLAG_USE_CREASE|FLAG_CONTROL_EDGES,uv_smooth:UvSmooth::PreserveBoundaries,quality:3,boundary_smooth:BoundarySmooth::All,
 adaptive_space:AdaptiveSpace::Pixel,adaptive_pixel_size:1.0,adaptive_object_edge_length:0.01,creases:Vec::new()}}}
pub fn levels_for(d:&SubsurfModifierData,render:bool)->i32{(if render{d.render_levels}else{d.levels}).max(0) as i32}
pub fn is_disabled(d:&SubsurfModifierData,render:bool)->bool{levels_for(d,render)==0}
fn centroid(mesh:&Mesh,f:&[usize])->Vec3{let mut s=[0.0f32;3];for &v in f{s=vadd(s,mesh.positions[v]);}vscale(s,1.0/f.len().max(1) as f32)}
/// One subdivision step. Quads/ngons become one quad per corner;
/// Catmull-Clark positions use face/edge/vertex averaging, Simple uses
/// plain midpoints. Creased edges pull edge points toward the midpoint.
pub fn subdivide_once(d:&SubsurfModifierData,mesh:&Mesh)->Mesh{
 let face_pts:Vec<Vec3>=mesh.faces.iter().map(|f|centroid(mesh,f)).collect();
 let mut edge_keys:Vec<[usize;2]>=Vec::new();let mut edge_pts:Vec<Vec3>=Vec::new();
 let mut edge_id=|a:usize,b:usize,mesh:&Mesh,keys:&mut Vec<[usize;2]>,pts:&mut Vec<Vec3>|->usize{
  let k=if a<b{[a,b]}else{[b,a]};
  if let Some(i)=keys.iter().position(|x|*x==k){return i;}
  let mid=vscale(vadd(mesh.positions[a],mesh.positions[b]),0.5);
  let crease=if d.flags&FLAG_USE_CREASE!=0{d.creases.iter().find(|(e,_)|*e==k).map(|(_,c)|*c).unwrap_or(0.0)}else{0.0};
  let mut p=mid;
  if d.subdiv_type==SubdivType::CatmullClark{
   let adj:Vec<usize>=mesh.faces.iter().enumerate().filter(|(_,f)|f.contains(&a)&&f.contains(&b)).map(|(i,_)|i).collect();
   if !adj.is_empty(){let mut s=vadd(mesh.positions[a],mesh.positions[b]);
    for &fi in &adj{s=vadd(s,face_pts[fi]);}
    p=vscale(s,1.0/(2+adj.len()) as f32);
    // Standard CC edge rule weights endpoints+face points equally in
    // pairs; the average above is its uniform-valence equivalent.
    p=vlerp(p,mid,crease.clamp(0.0,1.0));}}
  keys.push(k);pts.push(p);keys.len()-1};
 // Vertex points.
 let n=mesh.positions.len();let mut vert_pts=mesh.positions.clone();
 if d.subdiv_type==SubdivType::CatmullClark{
  for v in 0..n{
   let adj_faces:Vec<usize>=mesh.faces.iter().enumerate().filter(|(_,f)|f.contains(&v)).map(|(i,_)|i).collect();
   if adj_faces.is_empty(){continue;}
   let mut neighbours:Vec<usize>=Vec::new();
   for &fi in &adj_faces{let f=&mesh.faces[fi];if let Some(pos)=f.iter().position(|x|*x==v){
    for nb in [f[(pos+f.len()-1)%f.len()],f[(pos+1)%f.len()]]{if !neighbours.contains(&nb){neighbours.push(nb);}}}}
   let valence=neighbours.len().max(1) as f32;
   let mut f_avg=[0.0f32;3];for &fi in &adj_faces{f_avg=vadd(f_avg,face_pts[fi]);}
   f_avg=vscale(f_avg,1.0/adj_faces.len() as f32);
   let mut e_avg=[0.0f32;3];for &nb in &neighbours{e_avg=vadd(e_avg,vscale(vadd(mesh.positions[v],mesh.positions[nb]),0.5));}
   e_avg=vscale(e_avg,1.0/valence);
   // (F + 2E + (n-3)P)/n
   vert_pts[v]=vscale(vadd(vadd(f_avg,vscale(e_avg,2.0)),vscale(mesh.positions[v],valence-3.0)),1.0/valence);
  }}
 let mut out=Mesh{vertex_group_names:mesh.vertex_group_names.clone(),..Default::default()};
 out.positions.extend_from_slice(&vert_pts);
 // Reserve slots: face points then edge points appended on demand.
 let face_base=out.positions.len();out.positions.extend_from_slice(&face_pts);
 let mut keys:Vec<[usize;2]>=Vec::new();let mut pts:Vec<Vec3>=Vec::new();
 for f in &mesh.faces{for i in 0..f.len(){edge_id(f[i],f[(i+1)%f.len()],mesh,&mut keys,&mut pts);}}
 let edge_base=face_base+face_pts.len();
 let find_edge=|a:usize,b:usize,keys:&Vec<[usize;2]>|->usize{let k=if a<b{[a,b]}else{[b,a]};keys.iter().position(|x|*x==k).unwrap_or(0)};
 let mut new_faces:Vec<Vec<usize>>=Vec::new();
 for (fi,f) in mesh.faces.iter().enumerate(){
  for i in 0..f.len(){
   let v=f[i];let prev=f[(i+f.len()-1)%f.len()];let next=f[(i+1)%f.len()];
   new_faces.push(vec![v,edge_base+find_edge(v,next,&keys),face_base+fi,edge_base+find_edge(prev,v,&keys)]);
  }}
 out.positions.extend_from_slice(&pts);
 out.faces=new_faces;out.rebuild_edges();out}
pub fn modify_mesh(d:&SubsurfModifierData,mesh:&Mesh,render:bool)->Mesh{
 let mut cur=mesh.clone();for _ in 0..levels_for(d,render){cur=subdivide_once(d,&cur);}cur}
/// Deform matrices are identity for subdivided verts in this stand-in
/// (upstream derives them from the subdivision evaluator).
pub fn deform_matrices(mesh:&Mesh)->Vec<Mat4>{vec![IDENTITY;mesh.positions.len()]}
#[cfg(test)] mod tests{use super::*;
fn cube()->Mesh{let p=vec![[0.,0.,0.],[1.,0.,0.],[1.,1.,0.],[0.,1.,0.],[0.,0.,1.],[1.,0.,1.],[1.,1.,1.],[0.,1.,1.]];
 Mesh{positions:p,faces:vec![vec![0,3,2,1],vec![4,5,6,7],vec![0,1,5,4],vec![1,2,6,5],vec![2,3,7,6],vec![3,0,4,7]],..Default::default()}}
#[test] fn one_level_cube(){let o=modify_mesh(&SubsurfModifierData::default(),&cube(),false);
 assert_eq!(o.faces.len(),24);assert!(o.positions.len()>8);}
#[test] fn zero_levels_disabled(){let mut d=SubsurfModifierData::default();d.levels=0;assert!(is_disabled(&d,false));}}

