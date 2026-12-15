//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_shape.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_shape.cc";
pub const ORIGINAL_LINES: u32 = 337;
pub const STATUS: &str = "written-partial: UsdImaging gprim adapters tessellation, BKE mesh allocation/edge calc, generic primvar conversion";


use std::collections::HashMap;
pub const MOD_MESHSEQ_READ_COLOR:i32=1<<3;
#[derive(Clone,Debug,Default)] pub struct Mesh{pub positions:Vec<[f32;3]>,pub face_offsets:Vec<i32>,pub corner_verts:Vec<i32>,pub smooth:bool,pub active_color:String,pub attrs:HashMap<String,Vec<f32>>}
impl Mesh{pub fn faces_num(&self)->usize{self.face_offsets.len().saturating_sub(1)}}
#[derive(Clone,Debug,Default)] pub struct ShapePrim{pub type_name:String,pub valid:bool,pub positions:Vec<[f32;3]>,pub face_indices:Vec<i32>,pub face_counts:Vec<i32>,pub animating_attrs:Vec<String>,pub primvars:Vec<(String,bool,bool,Vec<f32>)>} // name,is_array,is_color,vals
#[derive(Clone,Debug)] pub struct UsdShapeReader{pub prim:ShapePrim,pub primvar_time_varying:HashMap<String,bool>,pub cache_modifier:bool,pub errors:Vec<String>}
impl UsdShapeReader{
 pub fn new(prim:ShapePrim)->Self{Self{prim,primvar_time_varying:HashMap::new(),cache_modifier:false,errors:vec![]}}
 pub fn create_object(&self)->Mesh{Mesh::default()}
 fn read_mesh_values(&mut self)->Option<(Vec<[f32;3]>,Vec<i32>,Vec<i32>)>{
  match self.prim.type_name.as_str(){
   "Capsule"|"Capsule_1"|"Cylinder"|"Cylinder_1"|"Cone"|"Cube"|"Sphere"|"Plane"=>
     Some((self.prim.positions.clone(),self.prim.face_indices.clone(),self.prim.face_counts.clone())),
   other=>{self.errors.push(format!("Unhandled Gprim type: {other}"));None}}}
 pub fn read_mesh(&mut self,existing:Option<Mesh>,read_flags:i32)->Option<Mesh>{
  if !self.prim.valid{return existing;}
  let (pos,idx,counts)=self.read_mesh_values()?;
  Some(self.mesh_from_prim(existing,read_flags,pos,idx,counts))}
 fn mesh_from_prim(&mut self,existing:Option<Mesh>,read_flags:i32,pos:Vec<[f32;3]>,idx:Vec<i32>,counts:Vec<i32>)->Mesh{
  let reuse=existing.as_ref().map_or(false,|m|m.positions.len()==pos.len()&&m.faces_num()==counts.len());
  let mut mesh=if reuse{existing.unwrap()}else{Mesh::default()};
  mesh.positions=pos;
  let mut offsets=vec![0i32];let mut acc=0;
  for c in &counts{acc+=c;offsets.push(acc);}
  mesh.face_offsets=offsets;mesh.corner_verts=idx;
  mesh.smooth=self.prim.type_name!="Cube";
  if read_flags&MOD_MESHSEQ_READ_COLOR!=0{self.apply_primvars(&mut mesh);}
  mesh}
 fn apply_primvars(&mut self,mesh:&mut Mesh){
  let mut active=String::new();
  for (name,is_array,is_color,vals) in self.prim.primvars.clone(){
   if !is_array{continue;}
   if self.primvar_time_varying.get(&name)==Some(&false){continue;}
   if is_color&&(active.is_empty()||name=="displayColor"){active=name.clone();}
   mesh.attrs.insert(name.clone(),vals);
   self.primvar_time_varying.entry(name).or_insert(false);
  }
  if !active.is_empty(){mesh.active_color=active;}}
 pub fn is_time_varying(&mut self)->bool{
  if self.primvar_time_varying.values().any(|f|*f){return true;}
  let relevant:&[&str]=match self.prim.type_name.as_str(){
   "Capsule"|"Cylinder"|"Cone"=>&["axis","height","radius"],
   "Capsule_1"|"Cylinder_1"=>&["axis","height","radiusTop","radiusBottom"],
   "Cube"=>&["size"],"Sphere"=>&["radius"],"Plane"=>&["width","length","axis"],
   other=>{self.errors.push(format!("Unhandled Gprim type: {other}"));return false;}};
  self.prim.animating_attrs.iter().any(|a|relevant.contains(&a.as_str()))}
 pub fn read_object_data(&mut self,read_flags:i32)->Option<Mesh>{
  let m=self.read_mesh(Some(Mesh::default()),read_flags);
  if self.is_time_varying(){self.cache_modifier=true;}m}
}
#[cfg(test)] mod tests{use super::*;#[test] fn cube_not_smooth(){let p=ShapePrim{type_name:"Cube".into(),valid:true,positions:vec![[0.0;3];8],face_counts:vec![4,4],face_indices:vec![0,1,2,3,4,5,6,7],..Default::default()};let mut r=UsdShapeReader::new(p);let m=r.read_mesh(None,0).unwrap();assert!(!m.smooth);assert_eq!(m.face_offsets,vec![0,4,8]);}
#[test] fn unknown(){let mut r=UsdShapeReader::new(ShapePrim{type_name:"Torus".into(),valid:true,..Default::default()});assert!(r.read_mesh(None,0).is_none());}}
