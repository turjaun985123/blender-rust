//! keyframe_insert on a nested PropertyGroup value via a data path.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.bpy_struct.keyframe_insert.1.py";
pub const ORIGINAL_LINES: u32 = 36;
pub const STATUS: &str = "written-partial: bpy PropertyGroup/PointerProperty registration and armature data access (data-path logic written)";
pub const PROPERTY: (&str, &str, &str, f64) = ("nested", "FloatProperty", "Nested", 0.0);
pub const POINTER: (&str, &str, &str) = ("Bone", "my_prop", "MyProp");
pub const OBJECT_NAME: &str = "Armature"; pub const BONE_NAME: &str = "Bone";
pub const DATA_PATH: &str = "bones[\"Bone\"].my_prop.nested";
pub const FRAME: i64 = 1; pub const GROUP: &str = "Nested Group";
#[derive(Clone, Copy, Debug, Default)] pub struct MyPropGroup { pub nested: f64 }
#[derive(Clone, Debug, PartialEq)] pub struct KeyframeInsert { pub data_path: &'static str,
    pub frame: i64, pub group: &'static str, pub value: f64 }
pub fn registration_steps() -> Vec<&'static str> { vec!["register_class(MyPropGroup)",
    "Bone.my_prop = PointerProperty(type=MyPropGroup, name=MyProp)"] }
/// Set nested = 10 on the bone, then keyframe it through the data path.
pub fn example(bone_prop: &mut MyPropGroup) -> KeyframeInsert { bone_prop.nested = 10.0;
    KeyframeInsert { data_path: DATA_PATH, frame: FRAME, group: GROUP, value: bone_prop.nested } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn nested_key() { let mut prop = MyPropGroup::default();
        let key = example(&mut prop); assert_eq!(key.value, 10.0);
        assert_eq!(key.data_path, "bones[\"Bone\"].my_prop.nested"); } }
