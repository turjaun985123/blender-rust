//! Create point light object, link, place, select, activate.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Object.0.py";
pub const ORIGINAL_LINES: u32 = 28;
pub const STATUS: &str = "written-partial: bpy.data lights/objects and view-layer linking (creation sequence over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct LightObject{ pub name:String,
    pub light_type:&'static str, pub location:[f64;3], pub selected:bool,
    pub active:bool, pub linked_collection:String }
pub fn example(active_collection:&str)->LightObject{
    LightObject{name:"New Light".into(),light_type:"POINT",
        location:[5.0,5.0,5.0],selected:true,active:true,
        linked_collection:active_collection.into()} }
pub fn steps()->Vec<&'static str>{ vec![
    "lights.new(name=New Light, type=POINT)","objects.new(name=New Light, object_data=light)",
    "active_layer_collection.collection.objects.link(light_object)",
    "location = (5, 5, 5)","select_set(True)","view_layer.objects.active = light_object"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn light(){ let obj=example("Collection");
        assert_eq!(obj.location,[5.0,5.0,5.0]); assert!(obj.selected && obj.active); } }
