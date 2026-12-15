//! Add-on UI translations dictionary registration.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.app.translations.0.py";
pub const ORIGINAL_LINES: u32 = 93;
pub const STATUS: &str = "written-partial: bpy.app.translations register/unregister (tuple-to-dict conversion logic)";
use std::collections::BTreeMap;
pub type MsgKey=(&'static str,&'static str);
pub type TranslationsDict=BTreeMap<&'static str,BTreeMap<MsgKey,&'static str>>;
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Entry{ pub key:MsgKey,
    pub sources:&'static [&'static str], pub lang:&'static str,
    pub translation:&'static str, pub is_fuzzy:bool }
pub const ENTRIES:[Entry;3]=[
    Entry{key:("*",""),sources:&[],lang:"fr_FR",translation:"Project-Id-Version: Copy Settings 0.1.5",is_fuzzy:false},
    Entry{key:("Operator","Render: Copy Settings"),sources:&["bpy.types.SCENE_OT_render_copy_settings"],
        lang:"fr_FR",translation:"Rendu: copier réglages",is_fuzzy:false},
    Entry{key:("*","Copy render settings from current scene to others"),
        sources:&["bpy.types.SCENE_OT_render_copy_settings"],lang:"fr_FR",
        translation:"Copier les réglages de rendu depuis la scène courante vers d’autres",is_fuzzy:false}];
pub fn build_dict(entries:&[Entry])->TranslationsDict{
    let mut dict=TranslationsDict::new();
    for e in entries{ if !e.translation.is_empty() && !e.is_fuzzy{
        dict.entry(e.lang).or_default().insert(e.key,e.translation); } }
    dict }
pub fn register_steps(module:&str)->Vec<String>{
    vec![format!("translations.register({module}, translations_dict)")] }
pub fn unregister_steps(module:&str)->Vec<String>{
    vec![format!("translations.unregister({module})")] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn dict_skips_fuzzy_and_empty(){
        let mut entries=ENTRIES.to_vec();
        entries.push(Entry{key:("*","x"),sources:&[],lang:"fr_FR",translation:"y",is_fuzzy:true});
        let d=build_dict(&entries); assert_eq!(d["fr_FR"].len(),3);
        assert_eq!(d["fr_FR"][&("Operator","Render: Copy Settings")],"Rendu: copier réglages"); } }
