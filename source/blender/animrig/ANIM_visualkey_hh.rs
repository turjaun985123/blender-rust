//! Rust port of upstream Blender file `source/blender/animrig/ANIM_visualkey.hh` (self-contained stand-ins; no module wiring).
pub const ORIGINAL_PATH: &str = "source/blender/animrig/ANIM_visualkey.hh";
pub const ORIGINAL_LINES: u32 = 37;
pub const STATUS: &str = "written-partial: evaluated matrix supplied as transform record";

#[derive(Clone,Debug,PartialEq)]
pub struct VisualTransform{pub loc:[f32;3],pub rot_euler:[f32;3],pub rot_quat:[f32;4],
    pub scale:[f32;3],pub rotation_mode:i32}
pub fn visualkey_can_use(struct_name:&str,prop_name:&str)->bool{
    matches!(struct_name,"Object"|"PoseBone")
        &&matches!(prop_name,"location"|"rotation_euler"|"rotation_quaternion"
            |"rotation_axis_angle"|"scale") }
pub fn visualkey_get_values(struct_name:&str,prop_name:&str,
    evaluated:&VisualTransform,fallback:&[f32])->Vec<f32>{
    if !visualkey_can_use(struct_name,prop_name){return fallback.to_vec();}
    match prop_name{"location"=>evaluated.loc.to_vec(),
        "rotation_euler"=>evaluated.rot_euler.to_vec(),
        "rotation_quaternion"=>evaluated.rot_quat.to_vec(),
        "scale"=>evaluated.scale.to_vec(),
        _=>fallback.to_vec()} }
#[cfg(test)] mod tests{use super::*;
    #[test] fn visual_values(){let t=VisualTransform{loc:[1.0,2.0,3.0],
        rot_euler:[0.0;3],rot_quat:[1.0,0.0,0.0,0.0],scale:[1.0;3],rotation_mode:2};
        assert!(visualkey_can_use("PoseBone","location"));
        assert!(!visualkey_can_use("Material","location"));
        assert_eq!(visualkey_get_values("Object","location",&t,&[0.0]),vec![1.0,2.0,3.0]);}
}

