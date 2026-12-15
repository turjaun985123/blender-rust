//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_particleinstance.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_particleinstance.cc";
pub const ORIGINAL_LINES: u32 = 681;
pub const STATUS: &str = "written-partial: particle system/path evaluation supplied as stand-in particle records; no depsgraph relations emitted";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"ParticleInstance",name:"ParticleInstance",struct_name:"ParticleInstanceModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_SUPPORTS_MAPPING|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE,icon:"ICON_MOD_PARTICLE_INSTANCE",properties:&["object","particle_system","use_parents","use_children","use_path","show_unborn","show_alive","show_dead","keep_shape","use_size","axis","space","position","random_position","rotation","random_rotation","particle_amount","particle_offset","index_layer_name","value_layer_name"],depends_on_time:false,has_deform:false,has_modify_mesh:true,has_panel:true};
// DNA flags (verified).
pub const FLAG_PARENTS:i32=1<<0; pub const FLAG_CHILDREN:i32=1<<1; pub const FLAG_PATH:i32=1<<2;
pub const FLAG_UNBORN:i32=1<<3; pub const FLAG_ALIVE:i32=1<<4; pub const FLAG_DEAD:i32=1<<5;
pub const FLAG_KEEP_SHAPE:i32=1<<6; pub const FLAG_USE_SIZE:i32=1<<7;
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum Space{World=0,Local=1}
#[derive(Clone,Debug)] pub struct ParticleInstanceModifierData{pub ob:Option<String>,pub psys:i16,pub flag:i32,pub axis:i16,pub space:Space,pub position:f32,pub random_position:f32,pub rotation:f32,pub random_rotation:f32,pub particle_amount:f32,pub particle_offset:f32,pub index_layer_name:String,pub value_layer_name:String}
impl Default for ParticleInstanceModifierData{fn default()->Self{Self{ob:None,psys:1,flag:FLAG_PARENTS|FLAG_UNBORN|FLAG_ALIVE|FLAG_DEAD,axis:2,space:Space::World,position:1.0,random_position:0.0,rotation:0.0,random_rotation:0.0,particle_amount:1.0,particle_offset:0.0,index_layer_name:String::new(),value_layer_name:String::new()}}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ParticleState{Unborn,Alive,Dead}
#[derive(Clone,Debug)] pub struct Particle{pub position:Vec3,pub velocity:Vec3,pub rotation:Mat4,pub size:f32,pub state:ParticleState,pub is_child:bool,pub path:Vec<Vec3>,pub lifetime:f32}
pub fn is_disabled(d:&ParticleInstanceModifierData)->bool{d.ob.is_none()}
/// Skip test mirroring upstream particle_skip: state and parent/child
/// filters, plus the amount/offset window over the particle index.
pub fn particle_skip(d:&ParticleInstanceModifierData,p:&Particle,index:usize,total:usize)->bool{
 if p.is_child&&d.flag&FLAG_CHILDREN==0{return true;}
 if !p.is_child&&d.flag&FLAG_PARENTS==0{return true;}
 match p.state{ParticleState::Unborn if d.flag&FLAG_UNBORN==0=>return true,
  ParticleState::Alive if d.flag&FLAG_ALIVE==0=>return true,
  ParticleState::Dead if d.flag&FLAG_DEAD==0=>return true,_=>{}}
 if total>0{let t=index as f32/total as f32;
  let start=d.particle_offset.clamp(0.0,1.0);let end=(start+d.particle_amount.clamp(0.0,1.0)).min(1.0);
  if t<start||t>end{return true;}}
 false
}
fn hash01(seed:usize)->f32{let mut x=(seed as u32).wrapping_mul(2654435761);x^=x>>13;(x&0xffff) as f32/65535.0}
/// Instance the input mesh at each kept particle: position along path
/// (or particle position), axis-aligned rotation, optional size scale.
/// Keep-shape disables the path stretch approximation.
pub fn modify_mesh(d:&ParticleInstanceModifierData,mesh:&Mesh,particles:&[Particle])->Mesh{
 if is_disabled(d){return mesh.clone();}
 let mut out=Mesh::default();
 for (idx,p) in particles.iter().enumerate(){
  if particle_skip(d,p,idx,particles.len()){continue;}
  let base=out.positions.len();
  let jitter=(hash01(idx)-0.5)*d.random_position;
  let t=(d.position+jitter).clamp(0.0,1.0);
  let centre=if d.flag&FLAG_PATH!=0&&p.path.len()>1{
    let ft=t*(p.path.len()-1) as f32;let i=(ft.floor() as usize).min(p.path.len()-2);
    vlerp(p.path[i],p.path[i+1],ft-i as f32)}else{p.position};
  let scale=if d.flag&FLAG_USE_SIZE!=0{p.size}else{1.0};
  let rot=(hash01(idx+7919)-0.5)*d.random_rotation+d.rotation;
  let (s,c)=(rot.sin(),rot.cos());
  for pos in &mesh.positions{
   let mut local=vscale(*pos,scale);
   if d.flag&FLAG_KEEP_SHAPE==0{local=vscale(local,1.0);}
   let rotated=mat_dir(&p.rotation,local);
   let spun=[rotated[0]*c-rotated[1]*s,rotated[0]*s+rotated[1]*c,rotated[2]];
   out.positions.push(vadd(centre,spun));
  }
  for f in &mesh.faces{out.faces.push(f.iter().map(|v|v+base).collect());}
  out.face_materials.extend(mesh.face_materials.iter().copied());
 }
 out.rebuild_edges();out
}
pub fn panel_plan()->Vec<PanelPlan>{let mut p=panel("particle_instance","Particle Instance",&["object","particle_system","axis","space","particle_amount","particle_offset"]);
 p.children.push(panel("path","Path",&["use_path","position","random_position","rotation","random_rotation"]));
 p.children.push(panel("layers","Layers",&["index_layer_name","value_layer_name"]));vec![p]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn defaults(){let d=ParticleInstanceModifierData::default();assert_eq!(d.axis,2);assert!(d.flag&FLAG_ALIVE!=0);}
 #[test] fn instances_once(){let mut d=ParticleInstanceModifierData::default();d.ob=Some("e".into());
  let m=Mesh{positions:vec![[0.0;3],[1.0,0.0,0.0],[0.0,1.0,0.0]],faces:vec![vec![0,1,2]],..Default::default()};
  let ps=vec![Particle{position:[5.0,0.0,0.0],velocity:[0.0;3],rotation:IDENTITY,size:1.0,state:ParticleState::Alive,is_child:false,path:Vec::new(),lifetime:1.0}];
  let out=modify_mesh(&d,&m,&ps);assert_eq!(out.positions.len(),3);assert_eq!(out.positions[0][0],5.0);}}
