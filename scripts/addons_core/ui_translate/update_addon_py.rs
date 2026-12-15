//! Add-on translation update/import/export operator logic.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/ui_translate/update_addon.py";
pub const ORIGINAL_LINES: u32 = 380;
pub const STATUS: &str = "written-partial: bpy operators, addon_utils, _bl_i18n_utils extraction/PO/PY translation IO";
use std::collections::BTreeSet;
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct OperatorSpec{pub name:&'static str,pub bl_idname:&'static str,
    pub bl_label:&'static str,pub description:&'static str,
    pub properties:&'static [(&'static str,&'static str)]}
pub const OPERATORS:&[OperatorSpec]=&[
 OperatorSpec{name:"UI_OT_i18n_addon_translation_invoke",
  bl_idname:"ui.i18n_addon_translation_invoke",bl_label:"Update I18n Add-on",
  description:"Wrapper operator which will invoke given op after setting its module_name",
  properties:&[("module_name","EnumProperty items=enum_addons"),
               ("op_id","StringProperty")]},
 OperatorSpec{name:"UI_OT_i18n_addon_translation_update",
  bl_idname:"ui.i18n_addon_translation_update",bl_label:"Update I18n Add-on",
  description:"Update given add-on's translation data (found as a py tuple in the add-on's source code)",
  properties:&[("module_name","EnumProperty items=enum_addons")]},
 OperatorSpec{name:"UI_OT_i18n_addon_translation_import",
  bl_idname:"ui.i18n_addon_translation_import",bl_label:"I18n Add-on Import",
  description:"Import given add-on's translation data from PO files",
  properties:&[("module_name","EnumProperty items=enum_addons"),
               ("directory","StringProperty subtype=FILE_PATH maxlen=1024 options=HIDDEN,SKIP_SAVE")]},
 OperatorSpec{name:"UI_OT_i18n_addon_translation_export",
  bl_idname:"ui.i18n_addon_translation_export",bl_label:"I18n Add-on Export",
  description:"Export given add-on's translation data as PO files",
  properties:&[("module_name","EnumProperty items=enum_addons"),
               ("use_export_pot","BoolProperty default=true"),
               ("use_update_existing","BoolProperty default=true"),
               ("directory","StringProperty subtype=FILE_PATH maxlen=1024 options=HIDDEN,SKIP_SAVE")]},
];
pub const CLASSES:&[&str]=&["UI_OT_i18n_addon_translation_invoke",
 "UI_OT_i18n_addon_translation_update","UI_OT_i18n_addon_translation_import",
 "UI_OT_i18n_addon_translation_export"];
pub fn validate_module(module_name:&str,active_addon:Option<&str>,found:bool)
    ->Result<String,String>{
    let name=active_addon.unwrap_or(module_name);
    if name.is_empty(){ return Err("No add-on module given!".into()); }
    if !found{ return Err(format!("Add-on '{}' not found!",name)); }
    Ok(name.into())
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct AddonInfo{pub module:String,pub name:String,pub description:String,
    pub support:String,pub file:String,pub has_translation:bool}
pub fn enum_addons(modules:&[AddonInfo])->Vec<(String,String,String)>{
    let mut out:Vec<(String,String,String)>=modules.iter()
        .filter(|m|m.support!="OFFICIAL")
        .map(|m|(m.module.clone(),
            if m.has_translation{format!("* {}",m.name)}else{m.name.clone()},
            m.description.clone())).collect();
    out.sort_by(|a,b|a.1.cmp(&b.1));
    out
}
pub fn module_source_dir(file:&str)->String{
    if file.ends_with("__init__.py"){
        file.rsplit_once('/').map(|(d,_)|d.to_string()).unwrap_or_default()
    } else { file.into() } }
pub fn resolve_operator_path(op_id:&str)->Option<Vec<String>>{
    if op_id.is_empty(){return None;}
    Some(op_id.split('.').map(|s|s.into()).collect()) }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct LangRef{pub name:String,pub uid:String,pub use_lang:bool}
/// UIDs to update: enabled non-skipped langs + existing trans keys minus
/// official langs and parser template/py ids.
pub fn update_uids(langs:&[LangRef],skip:&BTreeSet<String>,trans_keys:&BTreeSet<String>,
    template_id:&str,py_id:&str)->BTreeSet<String>{
    let mut uids:BTreeSet<String>=langs.iter()
        .filter(|l|l.use_lang&&!skip.contains(&l.uid))
        .map(|l|l.uid.clone()).collect();
    let official:BTreeSet<String>=langs.iter().map(|l|l.uid.clone()).collect();
    for k in trans_keys{
        if !official.contains(k)&&k!=template_id&&k!=py_id{ uids.insert(k.clone()); } }
    uids
}
pub fn dst_path(directory:&str,uid:&str,kind:&str,template_id:&str,
    uid_is_dir:bool,py_dst:Option<&str>,fallback:&str)->String{
    match kind{
        "PO"=>{
            if uid==template_id{ format!("{}/blender.pot",directory.trim_end_matches('/')) }
            else if uid_is_dir{ format!("{}/{}/{}.po",directory.trim_end_matches('/'),uid,uid) }
            else{ format!("{}/{}.po",directory.trim_end_matches('/'),uid) }
        }
        "PY"=>py_dst.unwrap_or(fallback).into(),
        _=>fallback.into(),
    }
}
pub fn import_candidates(langs:&[LangRef],skip:&BTreeSet<String>,
    best_match:&dyn Fn(&str)->Option<String>)->Vec<(String,String)>{
    langs.iter().filter(|l|l.use_lang&&!skip.contains(&l.uid))
        .filter_map(|l|best_match(&l.uid).map(|po|(l.uid.clone(),po))).collect() }
pub fn export_uids(langs:&[LangRef],skip:&BTreeSet<String>,use_export_pot:bool,
    template_id:&str,best_match:&dyn Fn(&str)->Option<String>)->Vec<String>{
    let mut uids=if use_export_pot{vec![template_id.to_string()]}else{vec![]};
    for lng in langs{
        if skip.contains(&lng.uid)||!lng.use_lang{continue;}
        if let Some(uid)=best_match(&lng.uid){ uids.push(uid); }
    }
    uids
}
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn addon(){
  assert_eq!(OPERATORS.len(),4);
  let mods=vec![AddonInfo{module:"a".into(),name:"Zed".into(),description:"d".into(),
      support:"COMMUNITY".into(),file:"/a/__init__.py".into(),has_translation:true},
    AddonInfo{module:"b".into(),name:"Official".into(),description:"d".into(),
      support:"OFFICIAL".into(),file:"/b.py".into(),has_translation:false}];
  assert_eq!(enum_addons(&mods),vec![("a".into(),"* Zed".into(),"d".into())]);
  assert_eq!(module_source_dir("/a/__init__.py"),"/a");
  assert_eq!(dst_path("/out","fr","PO","TEMPLATE",true,None,""),"/out/fr/fr.po");
  assert_eq!(dst_path("/out","TEMPLATE","PO","TEMPLATE",false,None,""),"/out/blender.pot");
 } }
