//! Subscribe to active object location changes via msgbus.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.msgbus.1.py";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written-partial: bpy.msgbus.subscribe_rna and RNA updates (subscription/callback over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Subscription{ pub key:String, pub owner_id:u64,
    pub args:(i32,i32,i32) }
pub fn subscribe(owner_id:u64)->Subscription{
    Subscription{key:"context.object.location".into(),owner_id,args:(1,2,3)} }
pub fn msgbus_callback(args:(i32,i32,i32))->String{
    format!("Something changed! ({}, {}, {})",args.0,args.1,args.2) }
pub const TRIGGERS:[&str;2]=["Python API property change","UI sliders/fields/buttons"];
pub const NON_TRIGGERS:[&str;2]=["moving objects in 3D Viewport","animation system changes"];
pub const NOTES:[&str;3]=["callback changes not in undo steps",
    "callbacks postponed until operators finish",
    "once per property per update cycle"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn callback(){ assert_eq!(msgbus_callback(subscribe(1).args),
        "Something changed! (1, 2, 3)"); } }
