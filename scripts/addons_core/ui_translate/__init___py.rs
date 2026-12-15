//! Manage UI translations add-on registration.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/ui_translate/__init__.py";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: bpy class registration and preferences load";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct BlInfo{pub name:&'static str,pub author:&'static str,
    pub version:(u32,u32,u32),pub blender:(u32,u32,u32),pub location:&'static str,
    pub description:&'static str,pub doc_url:&'static str,
    pub support:&'static str,pub category:&'static str}
pub const BL_INFO:BlInfo=BlInfo{
    name:"Manage UI translations",author:"Blender Foundation",
    version:(2,1,0),blender:(4,2,0),
    location:"Render properties, I18n Update Translation panel",
    description:"Allows managing UI translations directly from Blender (update main .po files, update scripts' translations, etc.)",
    doc_url:"https://developer.blender.org/docs/handbook/translating/translator_guide/",
    support:"OFFICIAL",category:"System"};
pub const SUBMODULES:&[&str]=&["settings","update_repo","update_addon","update_ui"];
pub const SETTINGS_CLASSES:&[&str]=&["UI_OT_i18n_settings_load","UI_OT_i18n_settings_save","UI_AP_i18n_settings"];
pub const UPDATE_REPO_CLASSES:&[&str]=&["UI_OT_i18n_updatetranslation_work_repo",
 "UI_OT_i18n_cleanuptranslation_work_repo","UI_OT_i18n_updatetranslation_blender_repo",
 "UI_OT_i18n_updatetranslation_statistics"];
pub const UPDATE_ADDON_CLASSES:&[&str]=&["UI_OT_i18n_addon_translation_invoke",
 "UI_OT_i18n_addon_translation_update","UI_OT_i18n_addon_translation_import",
 "UI_OT_i18n_addon_translation_export"];
pub const UPDATE_UI_CLASSES:&[&str]=&["I18nUpdateTranslationLanguage",
 "I18nUpdateTranslationSettings","UI_UL_i18n_languages",
 "UI_PT_i18n_update_translations_settings","UI_OT_i18n_updatetranslation_init_settings",
 "UI_OT_i18n_updatetranslation_settings_select"];
pub fn classes()->Vec<&'static str>{
    [SETTINGS_CLASSES,UPDATE_REPO_CLASSES,UPDATE_ADDON_CLASSES,UPDATE_UI_CLASSES]
        .concat() }
pub fn register_plan(persistent_path_exists:bool,addon_present:bool)->Vec<String>{
    let mut v:Vec<String>=classes().iter().map(|c|format!("register_class:{}",c)).collect();
    v.push("WindowManager.i18n_update_settings=PointerProperty<I18nUpdateTranslationSettings>".into());
    if addon_present&&persistent_path_exists{
        v.push("preferences._settings.load(persistent_data_path,reset=true)".into()); }
    v
}
pub fn unregister_plan()->Vec<String>{
    let mut v:Vec<String>=classes().iter().map(|c|format!("unregister_class:{}",c)).collect();
    v.push("del WindowManager.i18n_update_settings".into()); v }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn init(){ assert_eq!(classes().len(),17); assert_eq!(BL_INFO.version,(2,1,0)); } }
