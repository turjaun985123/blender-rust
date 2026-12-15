//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_reader_stage.cc` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_reader_stage.cc";
pub const ORIGINAL_LINES: u32 = 1010;
pub const STATUS: &str = "written-partial: pxr stage traversal/prim typing, BKE collections/objects/modifiers, material reader and hook invocation";


use std::collections::{HashMap,HashSet};
pub type Mat4=[[f32;4];4];
pub fn rot_x_90()->Mat4{let mut m=[[0.0;4];4];m[0][0]=1.0;m[1][2]=1.0;m[2][1]=-1.0;m[3][3]=1.0;m}
#[derive(Clone,Debug,Default)] pub struct Prim{
 pub path:String,pub type_name:String,pub valid:bool,pub defined:bool,pub active:bool,
 pub loaded:bool,pub abstract_:bool,pub is_instance:bool,pub in_prototype:bool,
 pub visibility:String,pub visibility_time_varying:bool,pub purpose:String,
 pub children:Vec<Prim>,pub custom_data_keys:Vec<String>,pub proto_targets:Vec<String>,
 pub has_xform_ops:bool,pub resets_xform_stack:bool,pub ancestor_time_varying:bool,
 pub skeleton_path:String,pub has_armature_modifier:bool,pub object:Option<String>}
impl Prim{
 pub fn name(&self)->&str{self.path.rsplit('/').next().unwrap_or("")}
 pub fn is_a(&self,types:&[&str])->bool{types.contains(&self.type_name.as_str())}
 pub fn parent_path(&self)->String{match self.path.rfind('/'){Some(0)|None=>"/".into(),Some(i)=>self.path[..i].to_string()}}}
pub const PRIMITIVE_TYPES:[&str;8]=["Capsule","Capsule_1","Cylinder","Cylinder_1","Cone","Cube","Sphere","Plane"];
pub fn is_primitive_prim(p:&Prim)->bool{p.is_a(&PRIMITIVE_TYPES)}
pub fn is_dome_light(p:&Prim)->bool{p.is_a(&["DomeLight","DomeLight_1"])}
#[derive(Clone,Debug,Default)] pub struct ImportParams{
 pub support_scene_instancing:bool,pub import_shapes:bool,pub import_cameras:bool,
 pub import_curves:bool,pub import_meshes:bool,pub import_lights:bool,pub import_volumes:bool,
 pub import_skeletons:bool,pub import_points:bool,pub import_visible_only:bool,
 pub import_guide:bool,pub import_proxy:bool,pub import_render:bool,pub merge_parent_xform:bool,
 pub import_defined_only:bool,pub scale:f64,pub apply_unit_conversion_scale:bool,
 pub mtl_name_collision_make_unique:bool}
#[derive(Clone,Debug)] pub struct ImportSettings{
 pub blender_stage_version_prior_44:bool,pub do_convert_mat:bool,pub conversion_mat:Mat4,
 pub stage_meters_per_unit:f64,pub skip_prefix:String,pub scene_scale:f64,
 pub usd_path_to_mat:HashMap<String,String>,pub mat_name_to_mat:HashMap<String,String>,
 pub usd_path_to_mat_for_hook:HashMap<String,String>,pub mat_import_hook_sources:HashSet<String>}
impl Default for ImportSettings{fn default()->Self{Self{blender_stage_version_prior_44:false,do_convert_mat:false,conversion_mat:rot_x_90(),stage_meters_per_unit:1.0,skip_prefix:String::new(),scene_scale:1.0,usd_path_to_mat:HashMap::new(),mat_name_to_mat:HashMap::new(),usd_path_to_mat_for_hook:HashMap::new(),mat_import_hook_sources:HashSet::new()}}}
/// Y-up stages need the +90 degree X conversion; Z-up needs none.
pub fn convert_to_z_up(up_axis:&str,s:&mut ImportSettings){
 if up_axis=="Z"{return;}s.do_convert_mat=true;s.conversion_mat=rot_x_90();}
/// Walk a single-child chain of Blender-generated roots to find the prefix
/// to skip on re-import; "/" collapses to empty.
pub fn find_prefix_to_skip(root:&Prim)->String{
 let mut path=String::new();let mut cur=root;
 loop{
  if cur.children.len()!=1{break;}
  let child=&cur.children[0];
  if !child.custom_data_keys.iter().any(|k|k=="Blender:generated"){break;}
  path=format!("{}/{}",path,child.name());cur=child;
 }
 path}
pub fn determine_blender_compat(doc:&str,s:&mut ImportSettings){
 if doc.starts_with("Blender v"){s.blender_stage_version_prior_44=doc<"Blender v4.4";}}
#[derive(Clone,Debug,Default,PartialEq)] pub struct Reader{
 pub path:String,pub kind:String,pub name:String,pub parent:Option<usize>,pub refcount:i32,
 pub object:Option<String>,pub use_parent_xform:bool,pub resets_xform_stack:bool,
 pub ancestor_time_varying:bool,pub skeleton_path:String,pub proto_path:String,
 pub is_in_instancer_proto:bool,pub parent_type:String,pub has_xform_ops:bool,
 pub has_armature_modifier:bool,pub armature_object:Option<String>,pub parent_is_armature:bool,pub prim_type:String}
#[derive(Clone,Debug,Default)] pub struct Collection{pub name:String,pub hide_viewport:bool,pub hide_render:bool,pub objects:Vec<String>,pub children:Vec<Collection>}
#[derive(Clone,Debug,Default)] pub struct UsdStageReader{
 pub stage_valid:bool,pub params:ImportParams,pub settings:ImportSettings,
 pub readers:Vec<Reader>,pub dome_light_readers:Vec<Reader>,pub material_paths:Vec<String>,
 pub proto_readers:HashMap<String,Vec<usize>>,pub instancer_proto_readers:HashMap<String,Vec<usize>>,
 pub warnings:Vec<String>,pub fake_user_materials:Vec<String>}
impl UsdStageReader{
 pub fn new(stage_valid:bool,params:ImportParams,up_axis:&str,doc:&str,meters_per_unit:f64,root:&Prim)->Self{
  let mut settings=ImportSettings::default();
  if stage_valid{determine_blender_compat(doc,&mut settings);convert_to_z_up(up_axis,&mut settings);
   settings.skip_prefix=find_prefix_to_skip(root);}
  settings.stage_meters_per_unit=meters_per_unit;
  settings.scene_scale=params.scale;
  if params.apply_unit_conversion_scale{settings.scene_scale*=meters_per_unit;}
  Self{stage_valid,params,settings,..Default::default()}}
 pub fn valid(&self)->bool{self.stage_valid}
 fn reader_for(&self,p:&Prim,kind:&str)->Reader{
  Reader{path:p.path.clone(),kind:kind.into(),name:p.name().to_string(),refcount:1,
   object:p.object.clone(),resets_xform_stack:p.resets_xform_stack,
   ancestor_time_varying:p.ancestor_time_varying,skeleton_path:p.skeleton_path.clone(),
   has_xform_ops:p.has_xform_ops,has_armature_modifier:p.has_armature_modifier,prim_type:p.type_name.clone(),..Default::default()}}
 /// Reader kind selection honoring import toggles; dome lights return None
 /// (handled as world), imageables fall back to Xform.
 pub fn create_reader_if_allowed(&self,p:&Prim)->Option<Reader>{
  let q=&self.params;
  let kind=if q.support_scene_instancing&&p.is_instance{"Instance"}
   else if q.import_shapes&&is_primitive_prim(p){"Shape"}
   else if p.type_name=="PointInstancer"{"PointInstancer"}
   else if q.import_cameras&&p.type_name=="Camera"{"Camera"}
   else if q.import_curves&&p.type_name=="BasisCurves"{"BasisCurves"}
   else if q.import_curves&&p.type_name=="NurbsCurves"{"Nurbs"}
   else if q.import_meshes&&p.type_name=="Mesh"{"Mesh"}
   else if q.import_lights&&is_dome_light(p){return None;}
   else if q.import_lights&&p.is_a(&["BoundableLightBase","NonboundableLightBase","RectLight","SphereLight","DistantLight","DiskLight"]){"Light"}
   else if q.import_volumes&&p.type_name=="Volume"{"Volume"}
   else if p.type_name=="ParticleField3DGaussianSplat"{"ParticleField"}
   else if q.import_skeletons&&p.type_name=="Skeleton"{"Skeleton"}
   else if q.import_points&&p.type_name=="Points"{"Points"}
   else if p.type_name!="Scope"&&!p.type_name.is_empty(){"Xform"}
   else{return None;};
  Some(self.reader_for(p,kind))}
 /// Cache readers ignore import toggles but exclude dome lights.
 pub fn create_reader_for_cache(&self,p:&Prim)->Option<Reader>{
  let kind=if self.params.support_scene_instancing&&p.is_instance{"Instance"}
   else if is_primitive_prim(p){"Shape"}
   else if p.type_name=="BasisCurves"{"BasisCurves"}
   else if p.type_name=="NurbsCurves"{"Nurbs"}
   else if p.type_name=="Mesh"{"Mesh"}
   else if p.type_name=="ParticleField3DGaussianSplat"{"ParticleField"}
   else if p.type_name=="Points"{"Points"}
   else if p.type_name=="PointInstancer"{"PointInstancer"}
   else if is_dome_light(p){return None;}
   else if !p.type_name.is_empty(){"Xform"}else{return None;};
  Some(self.reader_for(p,kind))}
 pub fn include_by_visibility(&self,p:&Prim)->bool{
  if !self.params.import_visible_only{return true;}
  if p.visibility.is_empty()||p.visibility_time_varying{return true;}
  p.visibility!="invisible"}
 pub fn include_by_purpose(&self,p:&Prim)->bool{
  if self.params.import_skeletons&&p.type_name=="Skeleton"{return true;}
  if self.params.import_guide&&self.params.import_proxy&&self.params.import_render{return true;}
  match p.purpose.as_str(){"guide"=>self.params.import_guide,"proxy"=>self.params.import_proxy,
   "render"=>self.params.import_render,_=>true}}
 fn merge_with_parent(&self,r:&mut Reader)->bool{
  if !self.params.merge_parent_xform||r.kind=="Instance"||r.use_parent_xform{return false;}
  if r.parent_type!="Xform"{return false;}
  if r.prim_type=="Xform"||r.prim_type=="Scope"{return false;}
  if r.has_xform_ops||r.resets_xform_stack{return false;}
  r.use_parent_xform=true;true}
 fn collect(&mut self,p:&Prim,pruned:&HashSet<String>,defined_only:bool,out:&mut Vec<Reader>,parent_type:&str)->Option<usize>{
  if !self.include_by_purpose(p)||!self.include_by_visibility(p){return None;}
  if is_dome_light(p){let mut d=self.reader_for(p,"DomeLight");d.refcount=1;self.dome_light_readers.push(d);}
  let mut child_idx=Vec::new();
  for child in &p.children{
   if pruned.contains(&child.path){continue;}
   if !(child.active&&child.loaded&&!child.abstract_){continue;}
   if defined_only&&!child.defined{continue;}
   if let Some(i)=self.collect(child,pruned,defined_only,out,&p.type_name){child_idx.push(i);}
  }
  if p.path=="/"{return None;}
  if !self.settings.skip_prefix.is_empty()&&self.settings.skip_prefix.starts_with(&p.path){return None;}
  if child_idx.len()==1{
   let i=child_idx[0];
   if self.merge_with_parent(&mut out[i]){return Some(i);}
  }
  if p.type_name=="Material"{self.material_paths.push(p.path.clone());return None;}
  let mut reader=self.create_reader_if_allowed(p)?;
  reader.parent_type=parent_type.to_string();
  let idx=out.len();out.push(reader);
  for ci in child_idx{
   if out[ci].resets_xform_stack&&out[ci].ancestor_time_varying{continue;}
   out[ci].parent=Some(idx);
  }
  Some(idx)}
 pub fn collect_readers(&mut self,root:&Prim,prototypes:&[Prim]){
  if !self.valid(){return;}
  self.clear_readers();
  let instancer_protos=self.collect_point_instancer_proto_paths(root,prototypes);
  let mut out=Vec::new();
  self.collect(root,&instancer_protos,self.params.import_defined_only,&mut out,"");
  self.readers=out;
  if self.params.support_scene_instancing{
   for proto in prototypes{
    let mut prs=Vec::new();
    self.collect(proto,&instancer_protos,true,&mut prs,"");
    let base=self.readers.len();
    let idxs:Vec<usize>=(0..prs.len()).map(|i|base+i).collect();
    self.readers.extend(prs);
    self.proto_readers.insert(proto.path.clone(),idxs);
   }
  }
  if !instancer_protos.is_empty(){self.create_point_instancer_proto_readers(root,&instancer_protos);}
 }
 fn find_prim<'a>(&self,p:&'a Prim,path:&str)->Option<&'a Prim>{
  if p.path==path{return Some(p);}
  p.children.iter().find_map(|c|self.find_prim(c,path))}
 fn create_point_instancer_proto_readers(&mut self,root:&Prim,paths:&HashSet<String>){
  for path in paths{
   if let Some(proto)=self.find_prim(root,path).cloned(){
    let mut prs=Vec::new();
    self.collect(&proto,paths,false,&mut prs,"");
    for r in &mut prs{r.is_in_instancer_proto=true;}
    let base=self.readers.len();
    let idxs:Vec<usize>=(0..prs.len()).map(|i|base+i).collect();
    self.readers.extend(prs);
    self.instancer_proto_readers.insert(path.clone(),idxs);
   }}}
 fn collect_proto_paths_rec(&self,p:&Prim,out:&mut HashSet<String>){
  for child in &p.children{
   if child.defined&&(!self.include_by_purpose(child)||!self.include_by_visibility(child)){continue;}
   if !self.params.support_scene_instancing&&child.in_prototype{continue;}
   if child.type_name=="PointInstancer"{for t in &child.proto_targets{out.insert(t.clone());}}
   self.collect_proto_paths_rec(child,out);
  }}
 pub fn collect_point_instancer_proto_paths(&self,root:&Prim,prototypes:&[Prim])->HashSet<String>{
  let mut out=HashSet::new();
  if !self.stage_valid{return out;}
  self.collect_proto_paths_rec(root,&mut out);
  for proto in prototypes{self.collect_proto_paths_rec(proto,&mut out);}
  out}
 /// Bind armature modifiers on skinned meshes to their skeleton's object;
 /// reparent mesh to armature (identity parent-inverse) unless cycle.
 pub fn process_armature_modifiers(&mut self){
  let mut arm:HashMap<String,String>=HashMap::new();
  for r in &self.readers{if r.kind=="Skeleton"{if let Some(o)=&r.object{arm.insert(r.path.clone(),o.clone());}}}
  for i in 0..self.readers.len(){
   let r=&self.readers[i];
   if r.kind!="Mesh"||!r.has_armature_modifier||r.object.is_none(){continue;}
   match arm.get(&r.skeleton_path){
    Some(obj)=>{let obj=obj.clone();self.readers[i].armature_object=Some(obj);
     if self.readers[i].object.as_deref()!=self.readers[i].armature_object.as_deref(){
      self.readers[i].parent_is_armature=true;}}
    None=>{let p=r.skeleton_path.clone();self.warnings.push(format!("no armature for skeleton {p}"));}
   }}}
 pub fn import_all_materials(&mut self,existing:&HashSet<String>)->Vec<String>{
  let mut created=Vec::new();
  for path in self.material_paths.clone(){
   if existing.contains(&path)||self.settings.usd_path_to_mat.contains_key(&path){continue;}
   let name=path.rsplit('/').next().unwrap_or("").to_string();
   self.settings.mat_name_to_mat.insert(name.clone(),name.clone());
   if self.params.mtl_name_collision_make_unique{self.settings.usd_path_to_mat.insert(path.clone(),name.clone());}
   if self.settings.mat_import_hook_sources.contains(&path){
    self.settings.usd_path_to_mat_for_hook.insert(path,name.clone());}
   created.push(name);
  }created}
 pub fn fake_users_for_unused_materials(&mut self,users:&HashMap<String,i32>){
  self.fake_user_materials=self.settings.usd_path_to_mat.values()
   .filter(|m|users.get(*m).copied().unwrap_or(0)==0).cloned().collect();}
 pub fn find_material_import_hook_sources(&mut self,root:&Prim,hookable:&HashSet<String>){
  fn walk(p:&Prim,hookable:&HashSet<String>,out:&mut HashSet<String>){
   if p.type_name=="Material"&&hookable.contains(&p.path){out.insert(p.path.clone());}
   for c in &p.children{walk(c,hookable,out);}}
  walk(root,hookable,&mut self.settings.mat_import_hook_sources);}
 /// Returns paths whose hook failed and fell back to preview-surface import.
 pub fn call_material_import_hooks(&self,hook_results:&HashMap<String,bool>)->Vec<String>{
  self.settings.usd_path_to_mat_for_hook.keys()
   .filter(|p|!hook_results.get(*p).copied().unwrap_or(false)).cloned().collect()}
 pub fn clear_readers(&mut self){self.readers.clear();self.proto_readers.clear();
  self.instancer_proto_readers.clear();self.dome_light_readers.clear();}
 pub fn sort_readers(&mut self){
  self.readers.sort_by(|a,b|a.name.to_lowercase().cmp(&b.name.to_lowercase()).then(a.path.cmp(&b.path)));}
 pub fn integer_digits(mut n:usize)->usize{let mut d=1;while n>=10{n/=10;d+=1;}d}
 pub fn proto_collection_name(index:usize,total:usize)->String{
  format!("proto_{:0width$}",index,width=Self::integer_digits(total))}
 pub fn create_proto_collections(&self)->Option<Collection>{
  if self.proto_readers.is_empty()&&self.instancer_proto_readers.is_empty(){return None;}
  let mut all=Collection{name:"prototypes".into(),hide_viewport:true,hide_render:true,..Default::default()};
  for idxs in self.proto_readers.values(){
   let mut c=Collection{name:"proto".into(),..Default::default()};
   for i in idxs{if let Some(o)=&self.readers[*i].object{c.objects.push(o.clone());}}
   all.children.push(c);
  }
  Some(all)}
}
#[cfg(test)] mod tests{use super::*;
 fn prim(path:&str,t:&str)->Prim{Prim{path:path.into(),type_name:t.into(),valid:true,defined:true,active:true,loaded:true,..Default::default()}}
 #[test] fn reader_selection(){let mut s=UsdStageReader::default();s.params.import_meshes=true;s.params.import_lights=true;
  assert_eq!(s.create_reader_if_allowed(&prim("/m","Mesh")).unwrap().kind,"Mesh");
  assert!(s.create_reader_if_allowed(&prim("/d","DomeLight")).is_none());}
 #[test] fn purpose_visibility(){let mut s=UsdStageReader::default();s.params.import_visible_only=true;
  let mut p=prim("/g","Mesh");p.purpose="guide".into();assert!(!s.include_by_purpose(&p));
  p.visibility="invisible".into();assert!(!s.include_by_visibility(&p));
  p.visibility_time_varying=true;assert!(s.include_by_visibility(&p));}
 #[test] fn prefix_and_compat(){let mut root=prim("/","");let mut a=prim("/root","Xform");a.custom_data_keys=vec!["Blender:generated".into()];root.children=vec![a];
  assert_eq!(find_prefix_to_skip(&root),"/root");
  let mut s=ImportSettings::default();determine_blender_compat("Blender v4.3",&mut s);assert!(s.blender_stage_version_prior_44);}
 #[test] fn proto_name(){assert_eq!(UsdStageReader::proto_collection_name(3,120),"proto_003");}}
