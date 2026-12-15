//! CollectionProperty of scene setting items.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.props.3.py";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: bpy CollectionProperty on Scene (collection logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct SceneSettingItem{ pub name:String, pub value:i64 }
impl Default for SceneSettingItem{ fn default()->Self{
    Self{name:"Unknown".into(),value:22} } }
#[derive(Clone,Debug,Default,PartialEq)] pub struct Scene{ pub my_settings:Vec<SceneSettingItem> }
impl Scene{ pub fn add(&mut self)->&mut SceneSettingItem{
    self.my_settings.push(SceneSettingItem::default());
    self.my_settings.last_mut().unwrap() } }
pub fn example()->Scene{ let mut scene=Scene::default();
    { let item=scene.add(); item.name="Spam".into(); item.value=1000; }
    { let item=scene.add(); item.name="Eggs".into(); item.value=30; }
    scene }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn collection(){ let s=example(); assert_eq!(s.my_settings.len(),2);
        assert_eq!(s.my_settings[0].name,"Spam"); assert_eq!(s.my_settings[1].value,30); } }
