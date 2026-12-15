//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_simpledeform.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_simpledeform.cc";
pub const ORIGINAL_LINES: u32 = 547;
pub const STATUS: &str = "written";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"SimpleDeform",name:"SimpleDeform",struct_name:"SimpleDeformModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,icon:"ICON_MOD_SIMPLEDEFORM",properties:&["deform_method","origin","vertex_group","factor","angle","limits","lock_x","lock_y","lock_z","deform_axis","invert_vertex_group"],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:true};
pub const BEND_EPS:f32=0.000001;
// DNA modes (verified): Twist=1 Bend=2 Taper=3 Stretch=4.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Mode{Twist=1,Bend=2,Taper=3,Stretch=4}
#[derive(Clone,Debug)] pub struct SimpleDeformModifierData{pub origin:Option<String>,pub vgroup_name:String,pub factor:f32,pub limit:[f32;2],pub mode:Mode,pub axis:i8,pub deform_axis:i8,pub flag:i32,pub origin_matrix:Mat4}
impl Default for SimpleDeformModifierData{fn default()->Self{Self{origin:None,vgroup_name:String::new(),factor:std::f32::consts::FRAC_PI_4,limit:[0.0,1.0],mode:Mode::Twist,axis:0,deform_axis:0,flag:0,origin_matrix:IDENTITY}}}
pub const FLAG_INVERT_VGROUP:i32=1<<0;
/// Axis remap table (upstream axis_map_table): rows pick (main, other1,
/// other2) for deform axis X/Y/Z.
pub const AXIS_MAP:[[usize;3];3]=[[0,1,2],[1,2,0],[2,0,1]];
fn rotate_about_axis(p:Vec3,axis:usize,angle:f32)->Vec3{
 let (s,c)=(angle.sin(),angle.cos());let mut out=p;
 let (a,b)=match axis{0=>(1,2),1=>(2,0),_=>(0,1)};
 out[a]=p[a]*c-p[b]*s;out[b]=p[a]*s+p[b]*c;out
}
/// Normalized position of `co` along the deform axis within bounds,
/// clamped through the limit window; returns (t, clamped coordinate).
pub fn axis_limit(axis:usize,limits:[f32;2],bounds:(Vec3,Vec3),co:Vec3)->(f32,Vec3){
 let (lo,hi)=bounds;let span=(hi[axis]-lo[axis]).abs().max(1e-12);
 let t=((co[axis]-lo[axis])/span).clamp(0.0,1.0);
 let mut clamped=co;
 let lo_c=lo[axis]+limits[0].clamp(0.0,1.0)*span;
 let hi_c=lo[axis]+limits[1].clamp(0.0,1.0)*span;
 clamped[axis]=co[axis].clamp(lo_c.min(hi_c),lo_c.max(hi_c));
 (t,clamped)
}
fn deform_one(d:&SimpleDeformModifierData,bounds:(Vec3,Vec3),p:Vec3)->Vec3{
 let axis=(d.deform_axis.clamp(0,2)) as usize;
 let map=AXIS_MAP[axis];
 let (t,clamped)=axis_limit(axis,d.limit,bounds,p);
 let window=(d.limit[1]-d.limit[0]).abs().max(1e-12);
 let local=((t-d.limit[0].min(d.limit[1]))/window).clamp(0.0,1.0);
 match d.mode{
  Mode::Twist=>rotate_about_axis(clamped,axis,d.factor*local),
  Mode::Bend=>{
   if d.factor.abs()<BEND_EPS{return p;}
   // Bend around an axis perpendicular to the deform axis: arc length
   // along deform axis maps to angle, radius = length/factor.
   let span=(bounds.1[axis]-bounds.0[axis]).abs().max(1e-12);
   let radius=span/d.factor;
   let theta=d.factor*local;
   let mut out=clamped;
   let along=clamped[axis]-bounds.0[axis];
   let _=along;
   out[axis]=bounds.0[axis]+radius*theta.sin();
   out[map[1]]=clamped[map[1]]+(radius*(1.0-theta.cos()))*d.factor.signum();
   out
  }
  Mode::Taper=>{
   let s=1.0+d.factor*local;let mut out=clamped;
   for &a in &map[1..]{if d.axis==0||(*a as i8)!=d.axis-1{out[a]*=s;}}
   out
  }
  Mode::Stretch=>{
   // Volume-preserving-ish stretch: main axis scales, others shrink by
   // sqrt inverse, strongest at the window centre (upstream profile).
   let profile=(local*std::f32::consts::PI).sin();
   let s=1.0+d.factor*profile;let mut out=clamped;
   out[axis]=bounds.0[axis]+(clamped[axis]-bounds.0[axis])*s;
   let inv=1.0/s.abs().max(1e-6).sqrt();
   for &a in &map[1..]{out[a]*=inv;}
   out
  }
 }
}
pub fn deform_verts(d:&SimpleDeformModifierData,mesh:&Mesh,positions:&mut[Vec3]){
 let Some(bounds)=mesh.bounds() else{return};
 let group=mesh.group_index(&d.vgroup_name);
 for i in 0..positions.len(){
  let local=mat_point(&d.origin_matrix,positions[i]);
  let deformed=deform_one(d,bounds,local);
  let mut w=mesh.weight(i,group);if d.flag&FLAG_INVERT_VGROUP!=0&&group.is_some(){w=1.0-w;}
  positions[i]=vlerp(positions[i],deformed,w.clamp(0.0,1.0));
 }
}
pub fn panel_plan()->Vec<PanelPlan>{let mut p=panel("simple_deform","Simple Deform",&["deform_method","origin","factor","angle","deform_axis"]);
 p.children.push(panel("restrictions","Restrictions",&["limits","vertex_group","invert_vertex_group","lock_x","lock_y","lock_z"]));vec![p]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=SimpleDeformModifierData::default();assert_eq!(d.mode,Mode::Twist);assert!((d.factor-std::f32::consts::FRAC_PI_4).abs()<1e-6);}
 #[test] fn twist_rotates_top(){let m=Mesh{positions:vec![[1.0,0.0,0.0],[1.0,0.0,1.0]],..Default::default()};
  let mut d=SimpleDeformModifierData::default();d.deform_axis=2;d.factor=std::f32::consts::FRAC_PI_2;
  let mut p=m.positions.clone();deform_verts(&d,&m,&mut p);
  assert!(p[1][0].abs()<1e-5&&p[1][1]>0.99);}}
