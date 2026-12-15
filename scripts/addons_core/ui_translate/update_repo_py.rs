//! I18n work/Blender repo update, cleanup and statistics operator plans.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/ui_translate/update_repo.py";
pub const ORIGINAL_LINES: u32 = 273;
pub const STATUS: &str = "written-partial: bpy operators, subprocess POT extraction, _bl_i18n_utils PO processing, multiprocessing";
use std::collections::BTreeMap;
pub const USE_CONCURRENT_MODULE:bool=true;
pub const CONCURRENT_CHUNKSIZE:usize=4;
pub const CONCURRENT_TIMEOUT_SECS:u64=120;
pub const MP_CONTEXT:&str="forkserver";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct OperatorSpec{pub name:&'static str,pub bl_idname:&'static str,
    pub bl_label:&'static str,pub description:&'static str,
    pub properties:&'static [(&'static str,&'static str)]}
pub const OPERATORS:&[OperatorSpec]=&[
 OperatorSpec{name:"UI_OT_i18n_updatetranslation_work_repo",
  bl_idname:"ui.i18n_updatetranslation_work_repo",bl_label:"Update I18n Work Repository",
  description:"Update i18n working repository (po files)",
  properties:&[("use_skip_pot_gen","BoolProperty default=false")]},
 OperatorSpec{name:"UI_OT_i18n_cleanuptranslation_work_repo",
  bl_idname:"ui.i18n_cleanuptranslation_work_repo",bl_label:"Clean up I18n Work Repository",
  description:"Clean up i18n working repository (po files)",properties:&[]},
 OperatorSpec{name:"UI_OT_i18n_updatetranslation_blender_repo",
  bl_idname:"ui.i18n_updatetranslation_blender_repo",bl_label:"Update I18n Blender Repository",
  description:"Update i18n data (po files) in Blender source code repository",properties:&[]},
 OperatorSpec{name:"UI_OT_i18n_updatetranslation_statistics",
  bl_idname:"ui.i18n_updatetranslation_statistics",bl_label:"Update I18n Statistics",
  description:"Create or extend a 'i18n_info.txt' Text datablock",properties:&[]},
];
pub const CLASSES:&[&str]=&["UI_OT_i18n_updatetranslation_work_repo",
 "UI_OT_i18n_cleanuptranslation_work_repo","UI_OT_i18n_updatetranslation_blender_repo",
 "UI_OT_i18n_updatetranslation_statistics"];
pub const STATISTICS_REPORT_NAME:&str="i18n_info.txt";
pub fn pot_extraction_command(binary_path:&str,extract_script:&str,settings_json:&str)->Vec<String>{
    vec![binary_path.into(),"--background".into(),"--factory-startup".into(),
        "--python".into(),extract_script.into(),"--".into(),
        "--no_checks".into(),"--settings".into(),settings_json.into()] }
pub fn asan_options(existing:&str)->String{ format!("exitcode=0:{}",existing) }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct ProgressPlan{pub begin:(i64,i64),pub updates:Vec<i64>}
pub fn work_repo_progress(num_langs:i64,skip_pot:bool)->ProgressPlan{
    let mut updates=vec![0];
    if !skip_pot{ updates.push(1); }
    for p in 0..num_langs{ updates.push(p+2); }
    ProgressPlan{begin:(0,num_langs+1),updates} }
pub fn cleanup_progress(num_langs:i64)->ProgressPlan{
    ProgressPlan{begin:(0,num_langs+1),
        updates:(0..=num_langs).collect()} }
pub fn initial_stats()->BTreeMap<String,f64>{
    BTreeMap::from([("DEFAULT".into(),1.0),("en_US".into(),1.0)]) }
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct LangRef{pub name:String,pub uid:String,pub po_path:String,pub use_lang:bool}
pub fn statistics_report(langs:&[LangRef],infos:&BTreeMap<String,(String,Vec<String>)>)->String{
    let mut buff=String::new();
    for lng in langs{
        if !lng.use_lang{ continue; } // original prints skipping message
        buff.push_str(&format!("Processing {} language ({}, {}).\n",lng.name,lng.uid,lng.po_path));
        if let Some((info,errs))=infos.get(&lng.uid){
            buff.push_str(info);
            if !errs.is_empty(){
                buff.push_str("    WARNING! Po contains following errors:\n");
                buff.push_str(&format!("        {}\n",errs.join("\n        ")));
            }
        }
        buff.push_str("\n\n");
    }
    buff
}
pub fn append_statistics(existing:&str,new:&str)->String{
    format!("{}\n{}",existing,new) }
pub fn languages_menu_path(i18n_root:&str,languages_file:&str)->String{
    format!("{}/{}",i18n_root.trim_end_matches('/'),languages_file) }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn repo(){
  assert_eq!(OPERATORS.len(),4);
  assert_eq!(pot_extraction_command("blender","extract.py","{}")[1],"--background");
  assert_eq!(work_repo_progress(2,false).updates,vec![0,1,2,3]);
  assert_eq!(initial_stats()["en_US"],1.0);
 } }
