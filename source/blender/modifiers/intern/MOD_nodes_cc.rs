//! Rust equivalent of upstream `source/blender/modifiers/intern/MOD_nodes.cc` over local stand-in types.
//! Self-contained; no module wiring. DNA-verified fields/defaults where applicable.

pub const ORIGINAL_PATH: &str = "source/blender/modifiers/intern/MOD_nodes.cc";
pub const ORIGINAL_LINES: u32 = 2235;
pub const STATUS: &str = "written-partial: node-tree execution, simulation/bake caches and gizmo/viewer side effects modelled as records; evaluator supplied by caller";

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

pub const TYPE_INFO:ModifierTypeInfo=ModifierTypeInfo{idname:"GeometryNodes",name:"GeometryNodes",struct_name:"NodesModifierData",kind:ModifierKind::Constructive,flags:FLAG_ACCEPTS_MESH|FLAG_ACCEPTS_CVS|FLAG_SUPPORTS_EDITMODE|FLAG_ENABLE_IN_EDITMODE|FLAG_SUPPORTS_MAPPING|FLAG_ACCEPTS_GREASE_PENCIL,icon:"ICON_GEOMETRY_NODES",properties:&["node_group","bake_directory","bake_target"],depends_on_time:true,has_deform:false,has_modify_mesh:true,has_panel:true};
pub const MAX_DELTA_FRAMES:f32=1.0;
#[derive(Clone,Debug,PartialEq)] pub enum PropertyValue{Float(f32),Int(i32),Bool(bool),Vector(Vec3),String(String),Object(Option<String>),Collection(Option<String>),Material(Option<String>)}
#[derive(Clone,Debug)] pub struct InterfaceItem{pub name:String,pub identifier:String,pub in_out:InOut,pub default_value:PropertyValue}
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum InOut{Input,Output}
#[derive(Clone,Debug,Default)] pub struct Bake{pub id:i32,pub name:String,pub frame_start:i32,pub frame_end:i32,pub baked:bool,pub packed:bool}
#[derive(Clone,Debug)] pub struct NodesModifierData{pub node_group:Option<String>,pub properties:Vec<(String,PropertyValue)>,pub bake_directory:Option<String>,pub bake_target_packed:bool,pub bakes:Vec<Bake>,pub warnings_panel_open:bool}
impl Default for NodesModifierData{fn default()->Self{Self{node_group:None,properties:Vec::new(),bake_directory:None,bake_target_packed:true,bakes:Vec::new(),warnings_panel_open:true}}}
pub fn is_disabled(d:&NodesModifierData)->bool{d.node_group.is_none()}
/// Interface sync: keep stored values for identifiers that still exist,
/// seed defaults for new inputs, drop removed ones (upstream
/// MOD_nodes_update_interface / update_system_properties core).
pub fn update_interface(d:&mut NodesModifierData,interface:&[InterfaceItem]){
 let mut next:Vec<(String,PropertyValue)>=Vec::new();
 for item in interface.iter().filter(|i|i.in_out==InOut::Input){
  let value=d.properties.iter().find(|(id,_)|*id==item.identifier).map(|(_,v)|v.clone()).unwrap_or_else(||item.default_value.clone());
  next.push((item.identifier.clone(),value));
 }
 d.properties=next;
}
/// Dependencies declared by settings: object/collection/material inputs
/// become depsgraph relations; time dependence is queried separately.
#[derive(Clone,Debug,PartialEq)] pub struct Relation{pub kind:&'static str,pub target:String}
pub fn find_dependencies(d:&NodesModifierData)->Vec<Relation>{
 let mut out=Vec::new();
 for (_,v) in &d.properties{match v{
  PropertyValue::Object(Some(o))=>out.push(Relation{kind:"object",target:o.clone()}),
  PropertyValue::Collection(Some(c))=>out.push(Relation{kind:"collection",target:c.clone()}),
  PropertyValue::Material(Some(m))=>out.push(Relation{kind:"material",target:m.clone()}),
  _=>{}}}
 out
}
pub fn depends_on_time(d:&NodesModifierData,node_group_uses_time:bool)->bool{!is_disabled(d)&&node_group_uses_time}
/// Bake bookkeeping: drop bakes whose id left the node group, add new
/// ones (update_bakes_from_node_group / remove_outdated_bake_caches).
pub fn update_bakes(d:&mut NodesModifierData,bake_ids:&[(i32,String)]){
 d.bakes.retain(|b|bake_ids.iter().any(|(id,_)|*id==b.id));
 for (id,name) in bake_ids{if !d.bakes.iter().any(|b|b.id==*id){
  d.bakes.push(Bake{id:*id,name:name.clone(),frame_start:1,frame_end:250,baked:false,packed:d.bake_target_packed});}}
}
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BakeFrameIndices{pub prev:i32,pub next:i32,pub factor:f32}
/// Frame indices for reading a bake/simulation cache at a fractional
/// frame: clamp to the baked range, interpolate between neighbours.
pub fn get_bake_frame_indices(frame:f32,start:i32,end:i32)->BakeFrameIndices{
 let clamped=frame.clamp(start as f32,end as f32);
 let prev=clamped.floor() as i32;let next=(prev+1).min(end);
 BakeFrameIndices{prev,next,factor:if next>prev{clamped-prev as f32}else{0.0}}
}
/// Side-effect nodes reachable for viewer/baking/gizmo paths, modelled
/// as id lists the evaluator must force-evaluate.
#[derive(Clone,Debug,Default)] pub struct SideEffects{pub viewer:Vec<i32>,pub baking:Vec<i32>,pub gizmos:Vec<i32>}
pub fn find_side_effect_nodes(viewer_path:&[i32],bakes:&[Bake],active_gizmos:&[i32])->SideEffects{
 SideEffects{viewer:viewer_path.to_vec(),baking:bakes.iter().filter(|b|!b.baked).map(|b|b.id).collect(),gizmos:active_gizmos.to_vec()}
}
/// Modify: disabled (no node group) passes geometry through; otherwise
/// the caller-supplied evaluator runs the tree over the stand-in mesh.
pub fn modify_mesh<F:FnOnce(&NodesModifierData,&Mesh)->Mesh>(d:&NodesModifierData,mesh:&Mesh,evaluate:F)->Mesh{
 if is_disabled(d){mesh.clone()}else{evaluate(d,mesh)}
}
pub fn panel_plan()->Vec<PanelPlan>{vec![panel("geometry_nodes","Geometry Nodes",&["node_group"]),panel("warnings","Warnings",&[]),panel("bakes","Bakes",&["bake_directory","bake_target"])]}
#[cfg(test)] mod tests{use super::*;
 #[test] fn disabled_without_group(){let d=NodesModifierData::default();assert!(is_disabled(&d));assert!(d.warnings_panel_open);}
 #[test] fn interface_sync_keeps_values(){let mut d=NodesModifierData::default();
  d.properties=vec![("a".into(),PropertyValue::Float(2.0)),("gone".into(),PropertyValue::Int(1))];
  update_interface(&mut d,&[InterfaceItem{name:"A".into(),identifier:"a".into(),in_out:InOut::Input,default_value:PropertyValue::Float(0.0)}]);
  assert_eq!(d.properties.len(),1);assert_eq!(d.properties[0].1,PropertyValue::Float(2.0));}
 #[test] fn bake_indices_clamp(){let i=get_bake_frame_indices(10.5,1,250);assert_eq!((i.prev,i.next),(10,11));assert_eq!(i.factor,0.5);}}
