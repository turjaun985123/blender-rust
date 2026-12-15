//! Rig type discovery: recursively scan rig directories, import modules, index Rig classes and IMPLEMENTATION rigs.
pub const ORIGINAL_PATH:&str="scripts/addons_core/rigify/rig_lists.py";
pub const ORIGINAL_LINES:u32=116;
pub const STATUS:&str="written-partial: filesystem scan and Python module import (importlib) of rig modules";
use std::collections::BTreeMap;
/// Entry classification during the recursive scan.
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub enum EntryKind{Skip,Directory,RigModule,Warning}
/// get_rigs() stop cases: names starting '.' or '_' are skipped;
/// names with 2+ dots, or directories containing a dot, warn and skip;
/// directories recurse, '.py' files are rig modules, rest ignored.
pub fn classify_entry(name:&str,is_dir:bool)->EntryKind{
    if name.starts_with('.')||name.starts_with('_'){return EntryKind::Skip;}
    if name.matches('.').count()>=2||(is_dir&&name.contains('.')){return EntryKind::Warning;}
    if is_dir{EntryKind::Directory}
    else if name.ends_with(".py"){EntryKind::RigModule}
    else{EntryKind::Skip}
}
pub fn warning_message(base_path:&[&str],path:&[&str],name:&str)->String{
    let mut parts:Vec<&str>=base_path.to_vec();parts.extend(path);parts.push(name);
    format!("Warning: {:?}, filename contains a '.', skipping",parts.join("/"))
}
/// Rig key is the dotted sub-path without the .py suffix.
pub fn rig_key(path:&[&str],file_name:&str)->String{
    let mut parts:Vec<&str>=path.to_vec();
    parts.push(file_name.strip_suffix(".py").unwrap_or(file_name));
    parts.join(".")
}
pub fn module_path(base_path:&[&str],path:&[&str],file_name:&str)->String{
    let mut parts:Vec<&str>=base_path.to_vec();parts.extend(path);
    parts.push(file_name.strip_suffix(".py").unwrap_or(file_name));
    parts.join(".")
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct RigEntry{pub module:String,pub feature_set:String,pub has_rig_class:bool,pub implementation:bool}
/// In-memory equivalent of the rigs / implementation_rigs globals.
#[derive(Debug,Default,Clone)]
pub struct RigRegistry{
    pub rigs:BTreeMap<String,RigEntry>,
    pub implementation_rigs:BTreeMap<String,String>,
}
impl RigRegistry{
    /// A module joins rigs only if it defines Rig; it joins
    /// implementation_rigs only if IMPLEMENTATION is truthy.
    pub fn add_module(&mut self,key:&str,module:&str,feature_set:&str,has_rig:bool,implementation:bool){
        if has_rig{self.rigs.insert(key.to_string(),RigEntry{module:module.to_string(),feature_set:feature_set.to_string(),has_rig_class:true,implementation});}
        if implementation{self.implementation_rigs.insert(key.to_string(),module.to_string());}
    }
    pub fn merge(&mut self,other:RigRegistry){
        self.rigs.extend(other.rigs);
        self.implementation_rigs.extend(other.implementation_rigs);
    }
    /// get_rig_class(): module of the Rig class, None on missing key.
    pub fn get_rig_class_module(&self,name:&str)->Option<&str>{
        self.rigs.get(name).map(|e|e.module.as_str())
    }
    /// get_external_rigs() first phase: drop every non-default
    /// feature-set rig (and its implementation entry) before reloading.
    pub fn clear_external(&mut self,default_feature_set:&str){
        let drop_keys:Vec<String>=self.rigs.iter()
            .filter(|(_,e)|e.feature_set!=default_feature_set)
            .map(|(k,_)|k.clone()).collect();
        for k in drop_keys{self.rigs.remove(&k);self.implementation_rigs.remove(&k);}
    }
}
/// Scan ordering: directory entries are sorted before processing, and a
/// missing directory yields an empty listing rather than an error.
pub fn sorted_entries(mut names:Vec<String>)->Vec<String>{names.sort();names}
/// get_internal_rigs(): base path is the package path plus RIG_DIR.
pub fn internal_base_path(package:&str,rig_dir:&str)->Vec<String>{
    let mut parts:Vec<String>=package.split('.').map(|s|s.to_string()).collect();
    parts.pop();parts.push(rig_dir.to_string());parts
}
/// External feature-set load failure message (traceback printed too,
/// and the set is marked as exception before continuing).
pub fn feature_set_error(feature_set:&str)->String{
    format!("Rigify Error: Could not load feature set '{}' rigs: exception occurred.\n",feature_set)
}
#[cfg(test)]
mod tests{use super::*;
#[test]fn discovery_rules(){
    assert_eq!(classify_entry("_private.py",false),EntryKind::Skip);
    assert_eq!(classify_entry("a.b.py",false),EntryKind::Warning);
    assert_eq!(classify_entry("limbs",true),EntryKind::Directory);
    assert_eq!(classify_entry("arm.py",false),EntryKind::RigModule);
    assert_eq!(rig_key(&["limbs"],"arm.py"),"limbs.arm");
    let mut reg=RigRegistry::default();
    reg.add_module("limbs.arm","pkg.rigs.limbs.arm","default",true,false);
    reg.add_module("ext.x","ext.x","ext",true,true);
    reg.clear_external("default");
    assert!(reg.get_rig_class_module("limbs.arm").is_some());
    assert!(reg.get_rig_class_module("ext.x").is_none());
    assert!(reg.implementation_rigs.is_empty());
}}
