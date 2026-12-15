//! Add-on keymap registration Shift+Alt+K.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.KeyMaps.1.py";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: bpy keyconfigs.addon keymap registration (register/unregister logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct KeymapItem{ pub idname:&'static str,
    pub key_type:&'static str, pub value:&'static str, pub shift:bool, pub alt:bool,
    pub use_all_regions:bool }
#[derive(Clone,Debug,PartialEq)] pub struct Keymap{ pub name:&'static str,
    pub space_type:&'static str, pub items:Vec<KeymapItem> }
#[derive(Clone,Debug,Default,PartialEq)] pub struct AddonKeymaps{ pub stored:Vec<Keymap> }
impl AddonKeymaps{
    pub fn register_keymaps(&mut self,addon_config_available:bool){
        if !addon_config_available{ return; } // None in background mode
        self.stored.push(Keymap{name:"3D View",space_type:"VIEW_3D",items:vec![
            KeymapItem{idname:"view3d.view_selected",key_type:"K",value:"PRESS",
                shift:true,alt:true,use_all_regions:true}]}); }
    pub fn unregister_keymaps(&mut self){
        for km in self.stored.iter_mut(){ km.items.clear(); }
        self.stored.clear(); } }
pub const NOTES:[&str;3]=["only manipulate keyconfigs.addon, not user keymaps",
    "users can customize/disable in Keymap Preferences",
    "add-ons cannot create new modal keymaps via Python (modal=True for existing)"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn register_unregister(){ let mut km=AddonKeymaps::default();
        km.register_keymaps(false); assert!(km.stored.is_empty());
        km.register_keymaps(true);
        assert_eq!(km.stored[0].items[0].idname,"view3d.view_selected");
        km.unregister_keymaps(); assert!(km.stored.is_empty()); } }
