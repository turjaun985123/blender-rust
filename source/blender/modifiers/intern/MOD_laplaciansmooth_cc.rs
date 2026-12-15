//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_laplaciansmooth.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_laplaciansmooth.cc";
pub const ORIGINAL_LINES: u32 = 585;
pub const STATUS: &str = "written-partial: explicit cotangent/umbrella steps instead of implicit Eigen least-squares solve";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"LaplacianSmooth",name:"LaplacianSmooth",struct_name:"LaplacianSmoothModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_SMOOTH",properties:&["lambda","lambda_border","repeat","vertex_group","invert_vertex_group","use_x","use_y","use_z","use_volume_preserve","use_normalized"],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:true};
pub const FLAG_X:i16=1<<1; pub const FLAG_Y:i16=1<<2; pub const FLAG_Z:i16=1<<3;
pub const FLAG_PRESERVE_VOLUME:i16=1<<4; pub const FLAG_NORMALIZED:i16=1<<5; pub const FLAG_INVERT_VGROUP:i16=1<<6;
pub const MIN_AREA:f32=0.00001;
#[derive(Clone,Debug)] pub struct LaplacianSmoothModifierData{pub lambda:f32,pub lambda_border:f32,pub defgrp_name:String,pub flag:i16,pub repeat:i16}
impl Default for LaplacianSmoothModifierData{fn default()->Self{Self{lambda:0.01,lambda_border:0.01,defgrp_name:String::new(),
 flag:FLAG_X|FLAG_Y|FLAG_Z|FLAG_PRESERVE_VOLUME|FLAG_NORMALIZED,repeat:1}}}
pub fn is_disabled(d:&LaplacianSmoothModifierData)->bool{d.flag&(FLAG_X|FLAG_Y|FLAG_Z)==0}
pub fn cotangent(a:Vec3,b:Vec3,c:Vec3)->f32{ // cot of angle at a in tri abc
 let u=vsub(b,a);let v=vsub(c,a);let cr=vlen(vcross(u,v));
 if cr<1e-12{0.0}else{vdot(u,v)/cr}}
/// Signed volume via tetrahedra from the centroid (fan triangulation).
pub fn compute_volume(center:Vec3,positions:&[Vec3],faces:&[Vec<usize>])->f32{
 let mut vol=0.0f32;
 for f in faces{if f.len()<3{continue;}
  for i in 1..f.len()-1{
   let a=vsub(positions[f[0]],center);let b=vsub(positions[f[i]],center);let c=vsub(positions[f[i+1]],center);
   vol+=vdot(a,vcross(b,c))/6.0;}}
 vol.abs()}
pub fn volume_preservation(positions:&mut[Vec3],centroid:Vec3,vini:f32,vend:f32,flag:i16){
 if vend==0.0{return;}
 let beta=(vini/vend).powf(1.0/3.0);
 for p in positions.iter_mut(){
  if flag&FLAG_X!=0{p[0]=(p[0]-centroid[0])*beta+centroid[0];}
  if flag&FLAG_Y!=0{p[1]=(p[1]-centroid[1])*beta+centroid[1];}
  if flag&FLAG_Z!=0{p[2]=(p[2]-centroid[2])*beta+centroid[2];}}}
/// Cotangent-weighted Laplacian smoothing; boundary verts (edge count !=
/// face count) use the umbrella operator with lambda_border. Sign of
/// lambda selects shrink vs inflate direction, as upstream.
pub fn deform_verts(d:&LaplacianSmoothModifierData,mesh:&Mesh,positions:&mut[Vec3]){
 if positions.is_empty()||is_disabled(d){return;}
 let n=positions.len();
 let group=mesh.group_index(&d.defgrp_name);
 let mut centroid=[0.0f32;3];for p in positions.iter(){centroid=vadd(centroid,*p);}
 centroid=vscale(centroid,1.0/n as f32);
 // Cotangent edge weights + ring areas + degeneracy flags.
 let mut weights:Vec<Vec<(usize,f32)>>=vec![Vec::new();n];
 let mut ring_area=vec![0.0f32;n];let mut face_count=vec![0usize;n];let mut zero=vec![false;n];
 let mut add_w=|weights:&mut Vec<Vec<(usize,f32)>>,a:usize,b:usize,w:f32|{
  if let Some(e)=weights[a].iter_mut().find(|(i,_)|*i==b){e.1+=w;}else{weights[a].push((b,w));}};
 for f in &mesh.faces{
  for i in 0..f.len(){
   let prev=f[(i+f.len()-1)%f.len()];let curr=f[i];let next=f[(i+1)%f.len()];
   face_count[curr]+=1;
   let area=0.5*vlen(vcross(vsub(positions[prev],positions[curr]),vsub(positions[next],positions[curr])));
   if area<MIN_AREA{zero[curr]=true;}
   ring_area[prev]+=area;ring_area[curr]+=area;ring_area[next]+=area;
   let w=0.5*cotangent(positions[curr],positions[next],positions[prev]);
   add_w(&mut weights,next,prev,w);add_w(&mut weights,prev,next,w);}}
 let nb=mesh.neighbours();
 for _ in 0..d.repeat.max(0){
  let src=positions.to_vec();
  let vini=if d.flag&FLAG_PRESERVE_VOLUME!=0{compute_volume(centroid,&src,&mesh.faces)}else{0.0};
  for i in 0..n{
   if zero[i]{continue;}
   let boundary=nb[i].len()!=face_count[i];
   let mut wpaint=mesh.weight(i,group);
   if d.flag&FLAG_INVERT_VGROUP!=0&&group.is_some(){wpaint=1.0-wpaint;}
   let lam=if boundary{d.lambda_border}else{d.lambda};
   let dir=if lam>=0.0{1.0}else{-1.0};
   let target:Vec3=if boundary{
    if nb[i].is_empty(){continue;}
    // Scale-dependent umbrella: inverse-length weights.
    let mut sum=[0.0f32;3];let mut tot=0.0f32;
    for &m in &nb[i]{let w=safe_rcp(vdist(src[i],src[m]));sum=vadd(sum,vscale(src[m],w));tot+=w;}
    if tot==0.0{continue;}vscale(sum,1.0/tot)}
   else{
    let mut sum=[0.0f32;3];let mut tot=0.0f32;
    for &(m,w) in &weights[i]{sum=vadd(sum,vscale(src[m],w));tot+=w;}
    if tot==0.0{continue;}
    // Normalized: plain cotangent mean. Else area-scaled step.
    let mean=vscale(sum,1.0/tot);
    if d.flag&FLAG_NORMALIZED!=0{mean}
    else{vlerp(src[i],mean,(1.0/(4.0*ring_area[i].max(MIN_AREA))).min(1.0))}};
   let step=dir*lam.abs()*wpaint*(if boundary{2.0}else{1.0});
   for axis in 0..3{
    let enabled=match axis{0=>d.flag&FLAG_X!=0,1=>d.flag&FLAG_Y!=0,_=>d.flag&FLAG_Z!=0};
    if enabled{positions[i][axis]=src[i][axis]+(target[axis]-src[i][axis])*step.clamp(-1.0,1.0);}}}
  if d.flag&FLAG_PRESERVE_VOLUME!=0{
   let vend=compute_volume(centroid,positions,&mesh.faces);
   volume_preservation(positions,centroid,vini,vend,d.flag);}}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("laplacian_smooth","LaplacianSmooth",&["lambda","lambda_border","repeat","vertex_group","invert_vertex_group","use_x","use_y","use_z","use_volume_preserve","use_normalized"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=LaplacianSmoothModifierData::default();assert_eq!(d.lambda,0.01);assert!(!is_disabled(&d));}
 #[test] fn volume_of_cube(){let p=vec![[0.0;3],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,1.0,1.0],[0.0,1.0,1.0]];
  let f=vec![vec![0,3,2,1],vec![4,5,6,7],vec![0,1,5,4],vec![1,2,6,5],vec![2,3,7,6],vec![3,0,4,7]];
  assert!((compute_volume([0.5,0.5,0.5],&p,&f)-1.0).abs()<1e-5);}}
