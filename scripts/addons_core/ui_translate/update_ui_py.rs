//! I18n update settings data, panel layout, init/select operators.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/ui_translate/update_ui.py";
pub const ORIGINAL_LINES: u32 = 267;
pub const STATUS: &str = "written-partial: bpy PropertyGroup/Panel/Operator, _bl_i18n_utils list_po_dir";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct PropSpec{pub identifier:&'static str,pub name:&'static str,
    pub description:&'static str,pub prop_type:&'static str,pub default:&'static str}
pub const LANGUAGE_PROPS:&[PropSpec]=&[
 PropSpec{identifier:"uid",name:"Language ID",description:"ISO code (eg. \"fr_FR\")",prop_type:"StringProperty",default:""},
 PropSpec{identifier:"num_id",name:"Numeric ID",description:"Numeric ID (read only!)",prop_type:"IntProperty",default:"0 min=0"},
 PropSpec{identifier:"name",name:"Language Name",description:"Language label (eg. \"French (Français)\")",prop_type:"StringProperty",default:""},
 PropSpec{identifier:"use",name:"Use",description:"If this language should be used in the current operator",prop_type:"BoolProperty",default:"true"},
 PropSpec{identifier:"po_path",name:"PO Work File Path",description:"Path to the relevant po file in the work repository",prop_type:"StringProperty subtype=FILE_PATH",default:""},
 PropSpec{identifier:"po_path_blender",name:"PO Blender File Path",description:"Path to the relevant po file in Blender's source repository",prop_type:"StringProperty subtype=FILE_PATH",default:""},
];
pub const SETTINGS_PROPS:&[PropSpec]=&[
 PropSpec{identifier:"langs",name:"Languages",description:"Languages to update in work repository",prop_type:"CollectionProperty<I18nUpdateTranslationLanguage>",default:""},
 PropSpec{identifier:"active_lang",name:"Active Language",description:"Index of active language in langs collection",prop_type:"IntProperty",default:"0"},
 PropSpec{identifier:"pot_path",name:"POT File Path",description:"Path to the pot template file",prop_type:"StringProperty subtype=FILE_PATH",default:""},
 PropSpec{identifier:"is_init",name:"",description:"Whether these settings have already been auto-set or not",prop_type:"BoolProperty options=HIDDEN",default:"false"},
];
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct Language{pub uid:String,pub num_id:i64,pub name:String,pub use_lang:bool,
    pub po_path:String,pub po_path_blender:String}
#[derive(Debug,Clone,PartialEq,Eq,Default)]
pub struct UpdateSettings{pub langs:Vec<Language>,pub active_lang:i64,
    pub pot_path:String,pub is_init:bool}
pub const PANEL_LABEL:&str="I18n Update Translation";
pub const PANEL_SPACE:&str="PROPERTIES";
pub const PANEL_REGION:&str="WINDOW";
pub const PANEL_CONTEXT:&str="render";
pub fn draw_plan(s:&UpdateSettings)->Vec<String>{
    if !s.is_init{
        return vec!["label:Could not init languages data!".into(),
            "label:Please edit the preferences of the UI Translate add-on".into(),
            "operator:ui.i18n_updatetranslation_init_settings text=Init Settings".into()];
    }
    let deselect=s.langs.iter().any(|l|l.use_lang);
    let mut v=vec![
        "split:0.75".into(),
        "template_list:UI_UL_i18n_languages rows=8".into(),
        "operator:ui.i18n_updatetranslation_init_settings text=Reset Settings".into(),
        format!("operator:ui.i18n_updatetranslation_settings_select text={} use_select={}",
            if deselect{"Deselect All"}else{"Select All"},!deselect),
        "operator:ui.i18n_updatetranslation_settings_select text=Invert Selection use_invert=true".into(),
        "separator".into(),
        "operator:ui.i18n_updatetranslation_work_repo text=Update Work Repository".into(),
        "operator:ui.i18n_cleanuptranslation_work_repo text=Clean up Work Repository".into(),
        "separator".into(),
        "operator:ui.i18n_updatetranslation_blender_repo text=Update Blender Repository".into(),
        "separator".into(),
        "operator:ui.i18n_updatetranslation_statistics text=Statistics".into(),
    ];
    if s.active_lang>=0&&(s.active_lang as usize)<s.langs.len(){
        let lng=&s.langs[s.active_lang as usize];
        v.push(format!("label:[{}]: {:?} ({})",lng.uid,lng.name,lng.num_id));
        v.push("prop:use".into()); v.push("prop:po_path".into());
        v.push("prop:po_path_blender".into());
    }
    v.push("separator".into()); v.push("prop:pot_path".into());
    v.push("separator".into()); v.push("label:Add-ons:".into());
    for (text,op) in [("Refresh I18n Data...","ui.i18n_addon_translation_update"),
                      ("Export PO...","ui.i18n_addon_translation_export"),
                      ("Import PO...","ui.i18n_addon_translation_import")]{
        v.push(format!("operator:ui.i18n_addon_translation_invoke text={} op_id={}",text,op));
    }
    v
}
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct PoDirEntry{pub can_use:bool,pub uid:String,pub num_id:i64,
    pub name:String,pub isocode:String,pub po_path_work:String}
pub fn init_settings(s:&mut UpdateSettings,work_is_dir:bool,blender_po_is_dir:bool,
    root_blender_po:&str,entries:&[PoDirEntry],pot_path:&str)->bool{
    s.langs.clear();
    if !(work_is_dir&&blender_po_is_dir){ s.is_init=false; return false; }
    for e in entries{
        let mut lng=Language{uid:e.uid.clone(),num_id:e.num_id,name:e.name.clone(),
            use_lang:e.can_use,..Default::default()};
        if e.can_use{
            lng.po_path=e.po_path_work.clone();
            lng.po_path_blender=format!("{}/{}.po",root_blender_po.trim_end_matches('/'),e.isocode);
        }
        s.langs.push(lng);
    }
    s.pot_path=pot_path.into(); s.is_init=true; true
}
pub fn select_languages(s:&mut UpdateSettings,use_select:bool,use_invert:bool){
    for lng in &mut s.langs{
        lng.use_lang=if use_invert{!lng.use_lang}else{use_select}; }
}
pub const OPERATORS:&[(&str,&str,&str)]=&[
 ("UI_OT_i18n_updatetranslation_init_settings","ui.i18n_updatetranslation_init_settings","Init I18n Update Settings"),
 ("UI_OT_i18n_updatetranslation_settings_select","ui.i18n_updatetranslation_settings_select","Init I18n Update Select Languages")];
pub const CLASSES:&[&str]=&["I18nUpdateTranslationLanguage","I18nUpdateTranslationSettings",
 "UI_UL_i18n_languages","UI_PT_i18n_update_translations_settings",
 "UI_OT_i18n_updatetranslation_init_settings","UI_OT_i18n_updatetranslation_settings_select"];
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn update_ui(){
  let mut s=UpdateSettings::default();
  let entries=vec![PoDirEntry{can_use:true,uid:"fr_FR".into(),num_id:1,
      name:"French".into(),isocode:"fr".into(),po_path_work:"/work/fr.po".into()}];
  assert!(init_settings(&mut s,true,true,"/blender/po",&entries,"blender.pot"));
  assert_eq!(s.langs[0].po_path_blender,"/blender/po/fr.po");
  select_languages(&mut s,false,true);
  assert!(!s.langs[0].use_lang);
  assert_eq!(CLASSES.len(),6);
 } }
