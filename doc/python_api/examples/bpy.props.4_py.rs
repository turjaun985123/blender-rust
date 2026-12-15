//! Property update callback on Scene.testprop.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.props.4.py";
pub const ORIGINAL_LINES: u32 = 34;
pub const STATUS: &str = "written-partial: bpy.props.FloatProperty update callback (callback logic over stand-ins)";
#[derive(Clone,Debug,Default,PartialEq)] pub struct Scene{ pub testprop:f64, pub log:Vec<String> }
pub fn update_func(scene_name:&str)->String{
    format!("my test function <bpy_struct, Scene({scene_name:?})>") }
impl Scene{ pub fn set_testprop(&mut self,value:f64){
    self.testprop=value; self.log.push(update_func("Scene")); } }
pub const NOTE:&str="operator update callbacks receive OperatorProperties, not the operator";
#[cfg(test)] mod tests{ use super::*;
    #[test] fn update_fires(){ let mut s=Scene::default(); s.set_testprop(11.0);
        assert_eq!(s.testprop,11.0); assert_eq!(s.log.len(),1); } }
