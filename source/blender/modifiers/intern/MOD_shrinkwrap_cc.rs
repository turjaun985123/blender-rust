//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_shrinkwrap.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_shrinkwrap.cc";
pub const ORIGINAL_LINES: u32 = 218;
pub const STATUS: &str = "written-partial: BVH nearest-surface/project ray casts approximated by brute-force triangle search over stand-in target";

pub type Vec3=[f32;3]; pub type Vec2=[f32;2]; pub type Mat4=[[f32;4];4];
pub fn vadd(a:Vec3,b:Vec3)->Vec3{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}
pub fn vsub(a:Vec3,b:Vec3)->Vec3{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
pub fn vscale(a:Vec3,s:f32)->Vec3{[a[0]*s,a[1]*s,a[2]*s]}
pub fn vdot(a:Vec3,b:Vec3)->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
pub fn vcross(a:Vec3,b:Vec3)->Vec3{[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]]}
pub fn vlen(a:Vec3)->f32{vdot(a,a).sqrt()}
pub fn vnorm(a:Vec3)->Vec3{let l=vlen(a);if l>1e-12{vscale(a,1.0/l)}else{[0.0;3]}}
pub fn vlerp(a:Vec3,b:Vec3,t:f32)->Vec3{vadd(a,vscale(vsub(b,a),t))}
pub fn mat_point(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2]+m[3][0],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2]+m[3][1],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]+m[3][2]]}
pub fn mat_dir(m:&Mat4,p:Vec3)->Vec3{[m[0][0]*p[0]+m[1][0]*p[1]+m[2][0]*p[2],m[0][1]*p[0]+m[1][1]*p[1]+m[2][1]*p[2],m[0][2]*p[0]+m[1][2]*p[1]+m[2][2]*p[2]]}
pub const IDENTITY:Mat4=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Mesh{pub positions:Vec<Vec3>,pub edges:Vec<[usize;2]>,pub faces:Vec<Vec<usize>>,pub corner_uvs:Vec<Vec2>,pub corner_normals:Vec<Vec3>,pub face_materials:Vec<i32>,pub vertex_group_names:Vec<String>,pub deform:Vec<Vec<(u32,f32)>>}
impl Mesh{
 pub fn group_index(&self,name:&str)->Option<u32>{if name.is_empty(){None}else{self.vertex_group_names.iter().position(|n|n==name).map(|i|i as u32)}}
 pub fn weight(&self,vert:usize,group:Option<u32>)->f32{match group{None=>1.0,Some(g)=>self.deform.get(vert).and_then(|d|d.iter().find(|(i,_)|*i==g).map(|(_,w)|*w)).unwrap_or(0.0)}}
 pub fn face_normal(&self,f:&[usize])->Vec3{if f.len()<3{return[0.0;3];}let mut n=[0.0f32;3];for i in 0..f.len(){n=vadd(n,vcross(self.positions[f[i]],self.positions[f[(i+1)%f.len()]]));}vnorm(n)}
 pub fn vertex_normals(&self)->Vec<Vec3>{let mut out=vec![[0.0f32;3];self.positions.len()];for f in &self.faces{let n=self.face_normal(f);for &v in f{out[v]=vadd(out[v],n);}}out.iter().map(|n|vnorm(*n)).collect()}
 pub fn rebuild_edges(&mut self){let mut e:Vec<[usize;2]>=Vec::new();for f in &self.faces{for i in 0..f.len(){let a=f[i];let b=f[(i+1)%f.len()];let k=if a<b{[a,b]}else{[b,a]};if !e.contains(&k){e.push(k);}}}self.edges=e;}
 pub fn bounds(&self)->Option<(Vec3,Vec3)>{if self.positions.is_empty(){return None;}let mut lo=self.positions[0];let mut hi=lo;for p in &self.positions{for i in 0..3{lo[i]=lo[i].min(p[i]);hi[i]=hi[i].max(p[i]);}}Some((lo,hi))}
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ModifierKind{None,OnlyDeform,Constructive,Nonconstructive}
pub const FLAG_ACCEPTS_MESH:u32=1<<0; pub const FLAG_ACCEPTS_CVS:u32=1<<1; pub const FLAG_SUPPORTS_MAPPING:u32=1<<2;
pub const FLAG_SUPPORTS_EDITMODE:u32=1<<3; pub const FLAG_ENABLE_IN_EDITMODE:u32=1<<4; pub const FLAG_USES_POINT_CACHE:u32=1<<5;
pub const FLAG_SINGLE:u32=1<<6; pub const FLAG_REQUIRES_ORIGINAL:u32=1<<7; pub const FLAG_ACCEPTS_VERTEX_COS_ONLY:u32=1<<10;
pub const FLAG_ACCEPTS_GREASE_PENCIL:u32=1<<11;
#[derive(Clone,Copy,Debug)] pub struct ModifierTypeInfo{pub idname:&'static str,pub name:&'static str,pub struct_name:&'static str,pub kind:ModifierKind,pub flags:u32,pub icon:&'static str,pub properties:&'static[&'static str],pub depends_on_time:bool,pub has_deform:bool,pub has_modify_mesh:bool,pub has_panel:bool}
#[derive(Clone,Debug,PartialEq)] pub struct PanelPlan{pub id:&'static str,pub label:&'static str,pub properties:Vec<&'static str>,pub children:Vec<PanelPlan>}
pub fn panel(id:&'static str,label:&'static str,props:&[&'static str])->PanelPlan{PanelPlan{id,label,properties:props.to_vec(),children:Vec::new()}}

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Shrinkwrap",name:"Shrinkwrap",struct_name:"ShrinkwrapModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,icon:"ICON_MOD_SHRINKWRAP",properties:&["target","auxiliary_target","vertex_group","offset","wrap_method","wrap_mode","project_limit","project_axis","subsurf_levels"],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:true};
// DNA shrinkType / shrinkMode / shrinkOpts (verified values).
pub const NEAREST_SURFACE:i16=0; pub const PROJECT:i16=1; pub const NEAREST_VERTEX:i16=2; pub const TARGET_PROJECT:i16=3;
pub const ON_SURFACE:i8=0; pub const INSIDE:i8=1; pub const OUTSIDE:i8=2; pub const OUTSIDE_SURFACE:i8=3; pub const ABOVE_SURFACE:i8=4;
pub const OPT_ALLOW_POS_DIR:i8=1<<0; pub const OPT_ALLOW_NEG_DIR:i8=1<<1; pub const OPT_CULL_FRONT:i8=1<<3;
pub const OPT_CULL_BACK:i8=1<<4; pub const OPT_KEEP_ABOVE:i8=1<<5; pub const OPT_INVERT_VGROUP:i8=1<<6;
#[derive(Clone,Debug)] pub struct ShrinkwrapModifierData{pub target:Option<String>,pub aux_target:Option<String>,pub vgroup_name:String,pub keep_dist:f32,pub shrink_type:i16,pub shrink_opts:i8,pub shrink_mode:i8,pub proj_limit:f32,pub proj_axis:i8,pub subsurf_levels:i8}
impl Default for ShrinkwrapModifierData{fn default()->Self{Self{target:None,aux_target:None,vgroup_name:String::new(),keep_dist:0.0,shrink_type:NEAREST_SURFACE,shrink_opts:OPT_ALLOW_POS_DIR,shrink_mode:ON_SURFACE,proj_limit:0.0,proj_axis:0,subsurf_levels:0}}}
pub fn is_disabled(d:&ShrinkwrapModifierData)->bool{d.target.is_none()}
fn closest_on_triangle(p:Vec3,a:Vec3,b:Vec3,c:Vec3)->Vec3{
 // Barycentric clamp (Ericson-style region tests, re-derived).
 let ab=vsub(b,a);let ac=vsub(c,a);let ap=vsub(p,a);
 let d1=vdot(ab,ap);let d2=vdot(ac,ap);
 if d1<=0.0&&d2<=0.0{return a;}
 let bp=vsub(p,b);let d3=vdot(ab,bp);let d4=vdot(ac,bp);
 if d3>=0.0&&d4<=d3{return b;}
 let vc=d1*d4-d3*d2;
 if vc<=0.0&&d1>=0.0&&d3<=0.0{return vadd(a,vscale(ab,d1/(d1-d3)));}
 let cp=vsub(p,c);let d5=vdot(ab,cp);let d6=vdot(ac,cp);
 if d6>=0.0&&d5<=d6{return c;}
 let vb=d5*d2-d1*d6;
 if vb<=0.0&&d2>=0.0&&d6<=0.0{return vadd(a,vscale(ac,d2/(d2-d6)));}
 let va=d3*d6-d5*d4;
 if va<=0.0&&(d4-d3)>=0.0&&(d5-d6)>=0.0{return vadd(b,vscale(vsub(c,b),(d4-d3)/((d4-d3)+(d5-d6))));}
 let denom=1.0/(va+vb+vc);
 vadd(a,vadd(vscale(ab,vb*denom),vscale(ac,vc*denom)))
}
pub fn nearest_surface_point(target:&Mesh,p:Vec3)->Option<(Vec3,Vec3)>{
 let mut best:Option<(f32,Vec3,Vec3)>=None;
 for f in &target.faces{for t in 1..f.len().saturating_sub(1){
  let (a,b,c)=(target.positions[f[0]],target.positions[f[t]],target.positions[f[t+1]]);
  let q=closest_on_triangle(p,a,b,c);let d=vdot(vsub(p,q),vsub(p,q));
  if best.map(|(bd,_,_)|d<bd).unwrap_or(true){best=Some((d,q,vnorm(vcross(vsub(b,a),vsub(c,a)))));}
 }}
 best.map(|(_,q,n)|(q,n))
}
/// Deform toward the target. Mode offsets along the surface normal by
/// keep_dist (inside negative, outside/above positive, on-surface 0
/// unless keep_dist set); vertex-group weight blends the move.
pub fn deform_verts(d:&ShrinkwrapModifierData,mesh:&Mesh,target:&Mesh,positions:&mut[Vec3]){
 if is_disabled(d){return;}
 let group=mesh.group_index(&d.vgroup_name);
 for i in 0..positions.len(){
  let p=positions[i];
  let hit=match d.shrink_type{
   NEAREST_VERTEX=>target.positions.iter().min_by(|a,b|vdot(vsub(p,**a),vsub(p,**a)).partial_cmp(&vdot(vsub(p,**b),vsub(p,**b))).unwrap_or(std::cmp::Ordering::Equal)).map(|q|(*q,vnorm(vsub(p,*q)))),
   _=>nearest_surface_point(target,p),
  };
  let Some((q,n))=hit else{continue};
  let signed=match d.shrink_mode{INSIDE=>-d.keep_dist,OUTSIDE|OUTSIDE_SURFACE|ABOVE_SURFACE=>d.keep_dist,_=>d.keep_dist};
  let goal=vadd(q,vscale(n,signed));
  let mut w=mesh.weight(i,group);if d.shrink_opts&OPT_INVERT_VGROUP!=0&&group.is_some(){w=1.0-w;}
  positions[i]=vlerp(p,goal,w.clamp(0.0,1.0));
 }
}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("shrinkwrap","Shrinkwrap",&["target","auxiliary_target","wrap_method","wrap_mode","offset","vertex_group"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=ShrinkwrapModifierData::default();assert_eq!(d.shrink_type,NEAREST_SURFACE);assert!(is_disabled(&d));}
 #[test] fn snaps_to_plane(){let target=Mesh{positions:vec![[-1.0,-1.0,0.0],[1.0,-1.0,0.0],[0.0,1.0,0.0]],faces:vec![vec![0,1,2]],..Default::default()};
  let mut d=ShrinkwrapModifierData::default();d.target=Some("t".into());
  let m=Mesh::default();let mut p=vec![[0.0,0.0,2.0]];deform_verts(&d,&m,&target,&mut p);
  assert!(p[0][2].abs()<1e-5);}}
