//! keyframe_insert example: key object location at frame 1.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.bpy_struct.keyframe_insert.0.py";
pub const ORIGINAL_LINES: u32 = 11;
pub const STATUS: &str = "written-partial: bpy object/animation data access (keyframe record logic written)";
#[derive(Clone, Debug, PartialEq)] pub struct Keyframe { pub data_path: &'static str, pub frame: i64,
    pub value: [f64; 3] }
pub fn example() -> ( [f64; 3], Keyframe ) { let location = [3.0, 4.0, 10.0];
    (location, Keyframe { data_path: "location", frame: 1, value: location }) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn keys_location() { let (loc, key) = example();
        assert_eq!(loc, [3.0, 4.0, 10.0]); assert_eq!(key.frame, 1); } }
