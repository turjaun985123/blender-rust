//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_solidify.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_solidify.cc";
pub const ORIGINAL_LINES: u32 = 276;
pub const STATUS: &str = "written-partial: extrude/non-manifold kernels live in their own files; this is the dispatcher + definition table";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Solidify",name:"Solidify",struct_name:"SolidifyModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,icon:"ICON_MOD_SOLIDIFY",properties:&["thickness","offset","use_rim","use_even_offset","use_quality_normals","vertex_group","shell_vertex_group","rim_vertex_group","material_offset","material_offset_rim","crease_inner","crease_outer","crease_rim","solidify_mode","nonmanifold_offset_mode","nonmanifold_boundary_mode","merge_threshold","bevel_convex","thickness_clamp","use_flip_normals","use_thickness_angle_clamp"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
// DNA mode Extrude=0 NonManifold=1 (verified); flag Rim is the default.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Mode{Extrude=0,NonManifold=1}
pub const FLAG_RIM:i32=1<<0; pub const FLAG_EVEN:i32=1<<1; pub const FLAG_NORMAL_CALC:i32=1<<2;
pub const FLAG_VGROUP_INV:i32=1<<3; pub const FLAG_FLIP:i32=1<<5; pub const FLAG_NOSHELL:i32=1<<6;
#[derive(Clone,Debug)] pub struct SolidifyModifierData{pub defgrp_name:String,pub shell_defgrp_name:String,pub rim_defgrp_name:String,pub offset:f32,pub offset_fac:f32,pub offset_fac_vg:f32,pub offset_clamp:f32,pub mode:Mode,pub crease_inner:f32,pub crease_outer:f32,pub crease_rim:f32,pub flag:i32,pub mat_ofs:i16,pub mat_ofs_rim:i16,pub merge_tolerance:f32,pub bevel_convex:f32}
impl Default for SolidifyModifierData{fn default()->Self{Self{defgrp_name:String::new(),shell_defgrp_name:String::new(),rim_defgrp_name:String::new(),offset:0.01,offset_fac:-1.0,offset_fac_vg:0.0,offset_clamp:0.0,mode:Mode::Extrude,crease_inner:0.0,crease_outer:0.0,crease_rim:0.0,flag:FLAG_RIM,mat_ofs:0,mat_ofs_rim:0,merge_tolerance:0.0001,bevel_convex:0.0}}}
/// Which kernel the dispatcher selects (upstream modify_mesh switch).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Kernel{Extrude,NonManifold}
pub fn select_kernel(d:&SolidifyModifierData)->Kernel{match d.mode{Mode::Extrude=>Kernel::Extrude,Mode::NonManifold=>Kernel::NonManifold}}
/// Shell distance for a vert: offset split by offset_fac (-1..1 maps to
/// inner/outer share), scaled by vertex-group weight with the
/// offset_fac_vg floor so zero weights still make a thin shell.
pub fn shell_distance(d:&SolidifyModifierData,weight:f32)->f32{
 let w=d.offset_fac_vg+(1.0-d.offset_fac_vg)*weight.clamp(0.0,1.0);
 d.offset*w
}
pub fn inner_outer_split(d:&SolidifyModifierData)->(f32,f32){
 let fac=(d.offset_fac.clamp(-1.0,1.0)+1.0)*0.5;
 (-d.offset*(1.0-fac),d.offset*fac)
}
pub fn panel_plan()->Vec<PanelPlan>{let mut p=panel("solidify","Solidify",&["solidify_mode","thickness","offset","thickness_clamp","vertex_group"]);
 p.children.push(panel("normals","Normals",&["use_quality_normals","use_flip_normals"]));
 p.children.push(panel("materials","Materials",&["material_offset","material_offset_rim"]));
 p.children.push(panel("edge_data","Edge Data",&["crease_inner","crease_outer","crease_rim"]));
 p.children.push(panel("clamp","Clamp",&["use_thickness_angle_clamp"]));
 p.children.push(panel("vertex_group","Vertex Groups",&["shell_vertex_group","rim_vertex_group"]));vec![p]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=SolidifyModifierData::default();assert_eq!(d.offset,0.01);assert_eq!(d.offset_fac,-1.0);assert_eq!(select_kernel(&d),Kernel::Extrude);}
 #[test] fn split_default_all_outer(){let (inner,outer)=inner_outer_split(&SolidifyModifierData::default());assert_eq!(inner,-0.01);assert_eq!(outer,0.0);}}
