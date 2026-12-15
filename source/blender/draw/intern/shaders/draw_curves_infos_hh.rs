//! Rust equivalent of upstream `source/blender/draw/intern/shaders/draw_curves_infos.hh` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/shaders/draw_curves_infos.hh";
pub const ORIGINAL_LINES: u32 = 23;
pub const STATUS: &str = "written";

pub const CURVES_PER_THREADGROUP:u32=64;
pub const POINTS_BY_CURVES_SLOT:i32=0;
pub const CURVE_TYPE_SLOT:i32=1;
pub const CURVE_RESOLUTION_SLOT:i32=2;
pub const EVALUATED_POINT_SLOT:i32=3;
pub const CURVE_CYCLIC_SLOT:i32=4;
pub const HANDLES_POS_LEFT_SLOT:i32=5;
pub const HANDLES_POS_RIGHT_SLOT:i32=6;
pub const BEZIER_OFFSETS_SLOT:i32=7;
pub const CURVES_ORDER_SLOT:i32=CURVE_RESOLUTION_SLOT;
pub const BASIS_CACHE_SLOT:i32=HANDLES_POS_LEFT_SLOT;
pub const CONTROL_WEIGHTS_SLOT:i32=HANDLES_POS_RIGHT_SLOT;
pub const BASIS_CACHE_OFFSET_SLOT:i32=BEZIER_OFFSETS_SLOT;
pub const POINT_POSITIONS_SLOT:i32=8;
pub const POINT_RADII_SLOT:i32=9;
pub const EVALUATED_POS_RAD_SLOT:i32=10;
pub const POINT_ATTR_SLOT:i32=8;
pub const EVALUATED_ATTR_SLOT:i32=9;
pub const EVALUATED_TIME_SLOT:i32=8;
pub const CURVES_LENGTH_SLOT:i32=9;

#[derive(Clone,Copy,Debug,Default)]
pub struct ShaderCreateInfoConfig{
    pub gpu_shader:bool,
    pub glsl_cpp_stubs:bool,
}
pub const INCLUDED_HEADERS: &[&str] = &[
    "gpu_shader_compat.hh",
    "draw_attribute_shader_shared.hh",
    "draw_object_infos_infos.hh",
    "draw_curves_defines.hh",
    "gpu_shader_create_info.hh",
];
pub fn drw_hair_info_defined(config:ShaderCreateInfoConfig)->bool{
    config.glsl_cpp_stubs}
pub fn pragma_once(config:ShaderCreateInfoConfig)->bool{config.gpu_shader}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn slots(){
        assert_eq!(EVALUATED_POS_RAD_SLOT,10);
        assert_eq!(CURVES_ORDER_SLOT,CURVE_RESOLUTION_SLOT);
        assert!(drw_hair_info_defined(ShaderCreateInfoConfig{
            gpu_shader:false,glsl_cpp_stubs:true}));
    }
}
