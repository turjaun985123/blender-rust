//! PropertyGroup with float/int custom properties on Object.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.PropertyGroup.0.py";
pub const ORIGINAL_LINES: u32 = 41;
pub const STATUS: &str = "written-partial: bpy PropertyGroup registration and PointerProperty attachment (values over stand-ins)";
pub const PROPERTIES: &[(&str, &str, &str)] = &[("custom_1", "FloatProperty", "My Float"),
    ("custom_2", "IntProperty", "My Int")];
pub const POINTER_TARGET: (&str, &str) = ("Object", "my_prop_grp");
#[derive(Clone, Copy, Debug, Default, PartialEq)] pub struct MyPropertyGroup { pub custom_1: f64, pub custom_2: i64 }
#[derive(Clone, Debug, Default)] pub struct ObjectStandIn { pub my_prop_grp: MyPropertyGroup }
pub fn registration_steps() -> Vec<&'static str> { vec!["register_class(MyPropertyGroup)",
    "Object.my_prop_grp = PointerProperty(type=MyPropertyGroup)"] }
/// The example's assignment: first object's custom_1 becomes 22.0.
pub fn example(objects: &mut [ObjectStandIn]) { if let Some(first) = objects.first_mut() {
    first.my_prop_grp.custom_1 = 22.0; } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn assigns() { let mut objects = vec![ObjectStandIn::default()]; example(&mut objects);
        assert_eq!(objects[0].my_prop_grp.custom_1, 22.0); } }
