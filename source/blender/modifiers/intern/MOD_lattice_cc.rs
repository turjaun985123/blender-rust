//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_lattice.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_lattice.cc";
pub const ORIGINAL_LINES: u32 = 192;
pub const STATUS: &str = "written-partial: trilinear lattice interpolation; B-spline/key interpolation types of BKE lattice omitted";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"Lattice",name:"Lattice",struct_name:"LatticeModifierData",kind:ModifierKind::OnlyDeform,flags:FLAG_ACCEPTS_CVS|FLAG_ACCEPTS_VERTEX_COS_ONLY|FLAG_SUPPORTS_EDITMODE,icon:"ICON_MOD_LATTICE",properties:&["object","vertex_group","invert_vertex_group","strength"],depends_on_time:false,has_deform:true,has_modify_mesh:false,has_panel:true};
pub const FLAG_INVERT_VGROUP:i16=1<<0;
#[derive(Clone,Debug)] pub struct LatticeModifierData{pub object:Option<String>,pub object_is_lattice:bool,pub name:String,pub strength:f32,pub flag:i16}
impl Default for LatticeModifierData{fn default()->Self{Self{object:None,object_is_lattice:false,name:String::new(),strength:1.0,flag:0}}}
pub fn is_disabled(d:&LatticeModifierData)->bool{d.object.is_none()||!d.object_is_lattice}
/// Lattice cage stand-in: rest/deformed control points on a regular grid
/// spanning [min,max] in lattice-object space.
#[derive(Clone,Debug)] pub struct Lattice{pub dims:[usize;3],pub min:Vec3,pub max:Vec3,pub rest:Vec<Vec3>,pub deformed:Vec<Vec3>}
impl Lattice{
 pub fn index(&self,x:usize,y:usize,z:usize)->usize{x+self.dims[0]*(y+self.dims[1]*z)}
 fn sample(&self,points:&[Vec3],uvw:Vec3)->Vec3{
  let mut lo=[0usize;3];let mut frac=[0.0f32;3];
  for axis in 0..3{
   let t=uvw[axis].clamp(0.0,1.0)*(self.dims[axis]-1) as f32;
   lo[axis]=(t.floor() as usize).min(self.dims[axis]-2.max(0));
   frac[axis]=t-lo[axis] as f32;}
  let mut out=[0.0f32;3];
  for corner in 0..8{
   let mut idx=[0usize;3];let mut w=1.0f32;
   for axis in 0..3{
    let hi=(corner>>axis)&1==1;
    idx[axis]=(lo[axis]+if hi{1}else{0}).min(self.dims[axis]-1);
    w*=if hi{frac[axis]}else{1.0-frac[axis]};}
   out=vadd(out,vscale(points[self.index(idx[0],idx[1],idx[2])],w));}
  out}
 pub fn deform_point(&self,p:Vec3)->Vec3{
  let uvw=[safe_div(p[0]-self.min[0],self.max[0]-self.min[0]),
           safe_div(p[1]-self.min[1],self.max[1]-self.min[1]),
           safe_div(p[2]-self.min[2],self.max[2]-self.min[2])];
  // Offset of the deformed cage relative to rest, added to the point so
  // points outside the cage keep their relative position.
  vadd(p,vsub(self.sample(&self.deformed,uvw),self.sample(&self.rest,uvw)))}}
/// Positions are in lattice space (caller composes object transforms).
pub fn deform_verts(d:&LatticeModifierData,mesh:&Mesh,lattice:&Lattice,positions:&mut[Vec3]){
 if is_disabled(d){return;}
 let group=mesh.group_index(&d.name);
 for i in 0..positions.len(){
  let mut w=d.strength*mesh.weight(i,group);
  if d.flag&FLAG_INVERT_VGROUP!=0&&group.is_some(){w=d.strength*(1.0-mesh.weight(i,group));}
  if w!=0.0{positions[i]=vlerp(positions[i],lattice.deform_point(positions[i]),w);}}}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("lattice","Lattice",&["object","vertex_group","invert_vertex_group","strength"])]}
#[cfg(test)] mod tests{use super::*;
 fn cage()->Lattice{let mut rest=Vec::new();
  for z in 0..2{for y in 0..2{for x in 0..2{rest.push([x as f32,y as f32,z as f32]);}}}
  Lattice{dims:[2,2,2],min:[0.0;3],max:[1.0;3],deformed:rest.clone(),rest}}
 #[test] fn defaults(){let d=LatticeModifierData::default();assert_eq!(d.strength,1.0);assert!(is_disabled(&d));}
 #[test] fn identity_cage_no_move(){let lat=cage();assert_eq!(lat.deform_point([0.5,0.5,0.5]),[0.5,0.5,0.5]);}
 #[test] fn shifted_cage_moves(){let mut lat=cage();for p in lat.deformed.iter_mut(){p[0]+=1.0;}
  assert_eq!(lat.deform_point([0.5,0.5,0.5])[0],1.5);}}
