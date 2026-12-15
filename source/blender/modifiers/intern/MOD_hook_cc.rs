//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_hook.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_hook.cc";
pub const ORIGINAL_LINES: u32 = 571;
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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Hook",name:"Hook",struct_name:"HookModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE,icon:"ICON_HOOK",properties:&["object","subtarget","vertex_group","invert_vertex_group","strength","falloff_type","falloff_radius","use_falloff_uniform","custom_curve"],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:true};
pub const FLAG_UNIFORM_SPACE:i8=1<<0; pub const FLAG_INVERT_VGROUP:i8=1<<1;
pub const FALLOFF_NONE:i8=0; pub const FALLOFF_CURVE:i8=1; pub const FALLOFF_SHARP:i8=2;
pub const FALLOFF_SMOOTH:i8=3; pub const FALLOFF_ROOT:i8=4; pub const FALLOFF_LINEAR:i8=5;
pub const FALLOFF_CONST:i8=6; pub const FALLOFF_SPHERE:i8=7; pub const FALLOFF_INV_SQUARE:i8=8;
#[derive(Clone,Debug)] pub struct HookModifierData{pub object:Option<String>,pub subtarget:String,pub flag:i8,pub falloff_type:i8,pub parentinv:Mat4,pub cent:Vec3,pub falloff:f32,pub curfalloff:Vec<Vec2>,pub indexar:Option<Vec<i32>>,pub force:f32,pub name:String}
impl Default for HookModifierData{fn default()->Self{Self{object:None,subtarget:String::new(),flag:0,falloff_type:FALLOFF_SMOOTH,parentinv:IDENTITY,cent:[0.0;3],falloff:0.0,curfalloff:vec![[0.0,0.0],[1.0,1.0]],indexar:None,force:1.0,name:String::new()}}}
pub fn is_disabled(d:&HookModifierData)->bool{d.object.is_none()}
pub fn eval_curve(curve:&[Vec2],x:f32)->f32{
 if curve.is_empty(){return x;} if x<=curve[0][0]{return curve[0][1];}
 for w in curve.windows(2){if x<=w[1][0]{let t=safe_div(x-w[0][0],w[1][0]-w[0][0]);return w[0][1]+(w[1][1]-w[0][1])*t;}}
 curve[curve.len()-1][1]}
/// Falloff factor for squared distance to the hook centre.
pub fn hook_falloff(d:&HookModifierData,len_sq:f32)->f32{
 let falloff=if d.falloff_type==FALLOFF_NONE{0.0}else{d.falloff};
 let falloff_sq=falloff*falloff;
 if falloff_sq==0.0{return d.force;}
 if len_sq>falloff_sq{return 0.0;}
 if len_sq<=0.0{return d.force;}
 let fac=match d.falloff_type{
  FALLOFF_CONST=>1.0,
  FALLOFF_INV_SQUARE=>1.0-len_sq/falloff_sq,
  _=>{let base=1.0-len_sq.sqrt()/falloff;
   match d.falloff_type{
    FALLOFF_CURVE=>eval_curve(&d.curfalloff,base),
    FALLOFF_SHARP=>base*base,
    FALLOFF_SMOOTH=>3.0*base*base-2.0*base*base*base,
    FALLOFF_ROOT=>base.sqrt(),
    FALLOFF_SPHERE=>(2.0*base-base*base).max(0.0).sqrt(),
    _=>base}}};
 fac*d.force}
/// Deform by the hook matrix (world_to_object * target * parentinv,
/// composed by the caller). Vertex selection: explicit index array when
/// present, else the named vertex group, else nothing (upstream rule).
pub fn deform_verts(d:&HookModifierData,mesh:&Mesh,positions:&mut[Vec3],hook_matrix:&Mat4){
 if d.force==0.0{return;}
 let group=mesh.group_index(&d.name);
 let uniform=d.flag&FLAG_UNIFORM_SPACE!=0;
 let cent=if uniform{mat_dir(&d.parentinv,d.cent)}else{d.cent};
 let apply=|positions:&mut[Vec3],j:usize|{
  let co=positions[j];
  let len_sq=if uniform{let u=mat_dir(&d.parentinv,co);vdot(vsub(cent,u),vsub(cent,u))}
   else{vdot(vsub(cent,co),vsub(cent,co))};
  let mut fac=hook_falloff(d,len_sq);
  if let Some(g)=group{let w=mesh.weight(j,Some(g));
   fac*=if d.flag&FLAG_INVERT_VGROUP!=0{1.0-w}else{w};}
  if fac!=0.0{positions[j]=vlerp(co,mat_point(hook_matrix,co),fac);}};
 if let Some(indices)=&d.indexar{
  for &j in indices{if j>=0&&(j as usize)<positions.len(){apply(positions,j as usize);}}}
 else if group.is_some(){
  for j in 0..positions.len(){apply(positions,j);}}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel_kids("hook","Hook",&["object","subtarget","vertex_group","invert_vertex_group","strength"],vec![panel("falloff","Falloff",&["falloff_type","falloff_radius","use_falloff_uniform","custom_curve"])])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=HookModifierData::default();assert_eq!(d.falloff_type,FALLOFF_SMOOTH);assert_eq!(d.force,1.0);assert!(is_disabled(&d));}
 #[test] fn falloff_centre_and_edge(){let mut d=HookModifierData::default();d.falloff=2.0;
  assert_eq!(hook_falloff(&d,0.0),1.0);assert_eq!(hook_falloff(&d,9.0),0.0);}
 #[test] fn index_hook_moves(){let m=Mesh::default();let mut d=HookModifierData::default();
  d.object=Some("Empty".into());d.indexar=Some(vec![0]);
  let mut p=vec![[0.0;3],[5.0,0.0,0.0]];
  let mut mat=IDENTITY;mat[3][0]=1.0;
  deform_verts(&d,&m,&mut p,&mat);assert_eq!(p[0][0],1.0);assert_eq!(p[1][0],5.0);}}
