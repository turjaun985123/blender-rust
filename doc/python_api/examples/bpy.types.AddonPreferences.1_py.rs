//! Add-on preferences with filepath/number/boolean.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.AddonPreferences.1.py";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: bpy AddonPreferences/Operator registration and preferences lookup (draw/report logic)";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct BlInfo{ pub name:&'static str,
    pub author:&'static str, pub version:(u32,u32), pub blender:(u32,u32,u32),
    pub location:&'static str, pub description:&'static str, pub category:&'static str }
pub const BL_INFO:BlInfo=BlInfo{name:"Example Add-on Preferences",author:"Your Name Here",
    version:(1,0),blender:(2,65,0),location:"SpaceBar Search -> Add-on Preferences Example",
    description:"Example Add-on",category:"Object"};
#[derive(Clone,Debug,PartialEq)] pub struct ExampleAddonPreferences{
    pub filepath:String, pub number:i64, pub boolean:bool }
impl Default for ExampleAddonPreferences{ fn default()->Self{
    Self{filepath:String::new(),number:4,boolean:false} } }
impl ExampleAddonPreferences{
    pub fn draw(&self)->Vec<&'static str>{ vec![
        "label: This is a preferences view for our add-on",
        "prop: filepath","prop: number","prop: boolean"] }
    pub fn info(&self)->String{
        format!("Path: {}, Number: {}, Boolean {}",self.filepath,self.number,self.boolean) } }
pub const OPERATOR:(&str,&str)=("object.addon_prefs_example","Add-on Preferences Example");
pub fn register()->Vec<&'static str>{ vec![
    "register_class(OBJECT_OT_addon_prefs_example)","register_class(ExampleAddonPreferences)"] }
pub fn unregister()->Vec<&'static str>{ vec![
    "unregister_class(OBJECT_OT_addon_prefs_example)","unregister_class(ExampleAddonPreferences)"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn prefs(){ let p=ExampleAddonPreferences::default();
        assert_eq!(p.info(),"Path: , Number: 4, Boolean false");
        assert_eq!(p.draw().len(),4); } }
