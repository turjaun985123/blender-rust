//! I18n settings operators and add-on preferences property table.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/ui_translate/settings.py";
pub const ORIGINAL_LINES: u32 = 194;
pub const STATUS: &str = "written-partial: bpy Operator/AddonPreferences, _bl_i18n_utils settings JSON";
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct OperatorSpec{pub name:&'static str,pub bl_idname:&'static str,
    pub bl_label:&'static str,pub description:&'static str,
    pub properties:&'static [(&'static str,&'static str,&'static str)]}
pub const OPERATORS:&[OperatorSpec]=&[
 OperatorSpec{name:"UI_OT_i18n_settings_load",bl_idname:"ui.i18n_settings_load",
  bl_label:"I18n Load Settings",
  description:"Load translations' settings from a persistent JSON file",
  properties:&[("filepath","StringProperty","subtype=FILE_PATH"),
               ("filter_glob","StringProperty","default=*.json options=HIDDEN")]},
 OperatorSpec{name:"UI_OT_i18n_settings_save",bl_idname:"ui.i18n_settings_save",
  bl_label:"I18n Save Settings",
  description:"Save translations' settings in a persistent JSON file",
  properties:&[("filepath","StringProperty","subtype=FILE_PATH"),
               ("filter_glob","StringProperty","default=*.json options=HIDDEN")]},
];
#[derive(Debug,Clone,PartialEq,Eq)]
pub struct PreferenceProp{pub identifier:&'static str,pub name:&'static str,
    pub description:&'static str,pub prop_type:&'static str,
    pub subtype:&'static str,pub default:&'static str}
pub const PREFERENCE_PROPS:&[PreferenceProp]=&[
 PreferenceProp{identifier:"WARN_MSGID_NOT_CAPITALIZED",name:"Warn Msgid Not Capitalized",
  description:"Warn about messages not starting by a capitalized letter (with a few allowed exceptions!)",
  prop_type:"BoolProperty",subtype:"",default:"true"},
 PreferenceProp{identifier:"FRIBIDI_LIB",name:"Fribidi Library",
  description:"The FriBidi C compiled library (.so under Linux, .dll under windows...), you'll likely have to edit it if you're under Windows, e.g. using the one included in Blender libraries repository",
  prop_type:"StringProperty",subtype:"FILE_PATH",default:"libfribidi.so.0"},
 PreferenceProp{identifier:"SOURCE_DIR",name:"Source Root",
  description:"The Blender source root path",
  prop_type:"StringProperty",subtype:"FILE_PATH",default:"blender"},
 PreferenceProp{identifier:"I18N_DIR",name:"Translation Root",
  description:"The bf-translation repository",
  prop_type:"StringProperty",subtype:"FILE_PATH",default:"i18n"},
 PreferenceProp{identifier:"SPELL_CACHE",name:"Spell Cache",
  description:"A cache storing validated msgids, to avoid re-spellchecking them",
  prop_type:"StringProperty",subtype:"FILE_PATH",default:"/tmp/.spell_cache"},
 PreferenceProp{identifier:"PY_SYS_PATHS",name:"Import Paths",
  description:"Additional paths to add to sys.path (';' separated)",
  prop_type:"StringProperty",subtype:"",default:""},
 PreferenceProp{identifier:"persistent_data_path",name:"Persistent Data Path",
  description:"The name of a json file storing those settings (unfortunately, Blender's system does not work here)",
  prop_type:"StringProperty",subtype:"FILE_PATH",default:""},
];
pub const CLASSES:&[&str]=&["UI_OT_i18n_settings_load","UI_OT_i18n_settings_save","UI_AP_i18n_settings"];
pub const WARNING_TEXT:&str="WARNING: preferences are lost when add-on is disabled, be sure to use \"Save Persistent\" if you want to keep your settings!";
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum InvokeResult{ RunningModal, Execute }
pub fn invoke(filepath_set:bool)->InvokeResult{
    if filepath_set{InvokeResult::Execute}else{InvokeResult::RunningModal} }
#[derive(Debug,Clone,PartialEq,Eq)]
pub enum ExecuteResult{ Cancelled, Finished }
pub fn execute_load(filepath:&str,has_settings:bool)->ExecuteResult{
    if filepath.is_empty()||!has_settings{ExecuteResult::Cancelled}else{ExecuteResult::Finished} }
pub fn execute_save(filepath:&str,has_settings:bool)->ExecuteResult{ execute_load(filepath,has_settings) }
/// Preferences draw layout plan in order.
pub fn draw_plan()->Vec<String>{
    let mut v=vec![format!("label:{}",WARNING_TEXT)];
    for p in &PREFERENCE_PROPS[..6]{ v.push(format!("prop:{}",p.identifier)); }
    v.push("separator".into());
    v.push("split:0.75".into());
    v.push("prop:persistent_data_path".into());
    v.push("operator:ui.i18n_settings_save text=Save filepath=persistent_data_path".into());
    v.push("operator:ui.i18n_settings_load text=Load filepath=persistent_data_path".into());
    v.push("operator:ui.i18n_settings_save text=Save Persistent To...".into());
    v.push("operator:ui.i18n_settings_load text=Load Persistent From...".into());
    v
}
/// Top module name for preferences bl_idname.
pub fn preferences_bl_idname(module:&str)->&str{ module.split('.').next().unwrap_or(module) }
#[cfg(test)]
mod tests{ use super::*;
 #[test] fn settings(){
  assert_eq!(PREFERENCE_PROPS.len(),7);
  assert_eq!(invoke(false),InvokeResult::RunningModal);
  assert_eq!(execute_load("",true),ExecuteResult::Cancelled);
  assert_eq!(preferences_bl_idname("ui_translate.settings"),"ui_translate");
 } }
