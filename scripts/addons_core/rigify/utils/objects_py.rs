//! ArtifactManager: reuse/create/temp/cleanup lifecycle over owned model.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/utils/objects.py";
pub const ORIGINAL_LINES: u32 = 206;
pub const STATUS: &str = "written-partial: bpy object/data creation, user_remap, visibility";
use std::collections::BTreeMap;
pub const OBJECT_DATA_KINDS:&[(&str,Option<&str>)]=&[
 ("EMPTY",None),("MESH",Some("meshes")),("CURVE",Some("curves")),("SURFACE",Some("curves")),
 ("FONT",Some("curves")),("META",Some("metaballs")),("CURVES",Some("hair_curves")),
 ("POINTCLOUD",Some("pointclouds")),("VOLUME",Some("volumes")),
 ("GREASEPENCIL",Some("grease_pencils")),("ARMATURE",Some("armatures")),("LATTICE",Some("lattices"))];
pub fn create_object_data(obj_type:&str,_name:&str)->Result<Option<&'static str>,String>{
    OBJECT_DATA_KINDS.iter().find(|e|e.0==obj_type).map(|e|e.1)
        .ok_or_else(||format!("Invalid object type {}",obj_type)) }
#[derive(Debug,Clone,PartialEq,Default)]
pub struct Artifact{pub name:String,pub obj_type:String,pub data_name:Option<String>,
    pub hide_viewport:bool,pub hide_render:bool,pub visible:bool,
    pub owner_rig:Option<String>,pub artifact_id:ArtifactId,
    pub parent:Option<String>,pub parent_type:String}
#[derive(Debug,Clone,PartialEq,Default)]
pub enum ArtifactId{ #[default] None, Temporary, Key(String,String) }
#[derive(Debug,Default)]
pub struct ArtifactManager{
    pub generator_obj:String, pub collection:Option<String>,
    pub used_artifacts:Vec<String>, pub temp_artifacts:Vec<String>,
    pub artifact_reuse_table:BTreeMap<(String,String),String>,
    pub objects:BTreeMap<String,Artifact>,
}
fn strip_org(n:&str)->&str{n.strip_prefix("ORG-").unwrap_or(n)}
impl ArtifactManager{
    pub fn new(generator_obj:&str)->Self{Self{generator_obj:generator_obj.into(),..Default::default()}}
    pub fn make_name(&self,owner_base_bone:&str,name:&str)->String{
        format!("{}:{}:{}",self.generator_obj,strip_org(owner_base_bone),name) }
    pub fn create_new(&mut self,owner:&str,obj_type:&str,name:&str)->Result<String,String>{
        Ok(self.find_or_create(owner,obj_type,name,true)?.1) }
    pub fn find_or_create(&mut self,owner:&str,obj_type:&str,name:&str,recreate:bool)
        ->Result<(bool,String),String>{
        create_object_data(obj_type,name)?;
        let obj_name=self.make_name(owner,name);
        let key=(owner.to_string(),name.to_string());
        let mut existing=self.artifact_reuse_table.get(&key).cloned();
        if let Some(obj_id)=existing.clone(){
            if let Some(obj)=self.objects.get(&obj_id){
                if obj.obj_type!=obj_type{
                    if self.used_artifacts.contains(&obj_id){
                        return Err(format!("duplicate reuse of artifact object {}",obj.name)); }
                    self.artifact_reuse_table.remove(&key);
                    self.objects.remove(&obj_id);
                    existing=None;
                }
            }
        }
        let (found,obj_id)=if let Some(obj_id)=existing{
            if self.used_artifacts.contains(&obj_id){
                let n=self.objects.get(&obj_id).map(|o|o.name.clone()).unwrap_or_default();
                return Err(format!("duplicate reuse of artifact object {}",n)); }
            let obj_id=if recreate{
                // rename old -OLD, create new, remap users, remove old
                if let Some(old)=self.objects.get_mut(&obj_id){
                    old.name.push_str("-OLD");
                    if let Some(d)=&mut old.data_name{ d.push_str("-OLD"); } }
                let new_id=obj_name.clone();
                self.objects.insert(new_id.clone(),Artifact{name:obj_name.clone(),
                    obj_type:obj_type.into(),data_name:create_object_data(obj_type,&obj_name)?
                        .map(|_|obj_name.clone()),visible:true,..Default::default()});
                self.artifact_reuse_table.insert(key.clone(),new_id.clone());
                self.objects.remove(&obj_id);
                new_id
            } else { obj_id };
            if let Some(obj)=self.objects.get_mut(&obj_id){
                obj.hide_viewport=false;
                if !obj.visible{ obj.visible=true; } // hide_set(False); error if still hidden in bpy
                obj.name=obj_name.clone();
                if obj.data_name.is_some(){ obj.data_name=Some(obj_name.clone()); }
            }
            (true,obj_id)
        } else {
            let obj_id=obj_name.clone();
            self.objects.insert(obj_id.clone(),Artifact{name:obj_name.clone(),
                obj_type:obj_type.into(),
                data_name:create_object_data(obj_type,&obj_name)?.map(|_|obj_name.clone()),
                visible:true,..Default::default()});
            self.artifact_reuse_table.insert(key.clone(),obj_id.clone());
            (false,obj_id)
        };
        self.used_artifacts.push(obj_id.clone());
        if let Some(obj)=self.objects.get_mut(&obj_id){
            obj.owner_rig=Some(self.generator_obj.clone());
            obj.artifact_id=ArtifactId::Key(key.0.clone(),key.1.clone());
            obj.parent=Some(self.generator_obj.clone());
            obj.parent_type="OBJECT".into();
            // matrix_parent_inverse and matrix_basis = Identity(4)
        }
        Ok((found,obj_id))
    }
    pub fn new_temporary(&mut self,owner:&str,obj_type:&str,name:&str)->Result<String,String>{
        create_object_data(obj_type,name)?;
        let obj_name=format!("TEMP:{}",self.make_name(owner,name));
        let id=obj_name.clone();
        self.objects.insert(id.clone(),Artifact{name:obj_name,obj_type:obj_type.into(),
            visible:true,owner_rig:Some(self.generator_obj.clone()),
            artifact_id:ArtifactId::Temporary,..Default::default()});
        self.temp_artifacts.push(id.clone());
        Ok(id)
    }
    pub fn remove_temporary(&mut self,obj:&str){
        self.temp_artifacts.retain(|o|o!=obj); self.objects.remove(obj); }
    /// Scan existing objects owned by armature; orphan/invalid ids removed.
    pub fn generate_init_existing(&mut self,armature:&str)->Vec<String>{
        let mut removed=vec![];
        let ids:Vec<String>=self.objects.keys().cloned().collect();
        for id in ids{
            let (owner,aid)=match self.objects.get(&id){
                Some(o)=>(o.owner_rig.clone(),o.artifact_id.clone()),None=>continue };
            if owner.as_deref()!=Some(armature){continue;}
            match aid{
                ArtifactId::Key(a,b)=>{ self.artifact_reuse_table.insert((a,b),id); }
                _=>{ removed.push(id.clone()); self.objects.remove(&id); }
            }
        }
        removed
    }
    pub fn generate_cleanup(&mut self){
        for id in std::mem::take(&mut self.temp_artifacts){ self.objects.remove(&id); }
        let keys:Vec<_>=self.artifact_reuse_table.keys().cloned().collect();
        for key in keys{
            let id=self.artifact_reuse_table[&key].clone();
            if self.used_artifacts.contains(&id){
                if let Some(o)=self.objects.get_mut(&id){ o.hide_viewport=true; o.hide_render=true; }
            } else {
                self.artifact_reuse_table.remove(&key);
                self.objects.remove(&id);
            }
        }
    }
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn artifacts(){
  assert_eq!(create_object_data("EMPTY","x").unwrap(),None);
  assert!(create_object_data("BOGUS","x").is_err());
  let mut m=ArtifactManager::new("Rig");
  let (found,id)=m.find_or_create("ORG-arm.L","MESH","wgt").unwrap();
  assert!(!found); assert_eq!(id,"Rig:arm.L:wgt");
  assert!(m.find_or_create("ORG-arm.L","MESH","wgt",false).is_err()); // duplicate reuse
  m.generate_cleanup();
  assert!(m.objects[&id].hide_viewport);
 } }
