//! Rust port of the DNA definitions in `source/blender/makesdna/DNA_gpu_types.h`.
//!
//! Field order, field names, fixed array sizes, explicit padding
//! members and enumeration values follow the original header, since
//! DNA layout is part of the .blend file format. Pointers stay raw
//! pointers (null by default) so member sizes match the C layout;
//! ownership/lifetime rules live in the code that uses these types,
//! exactly as in the original. Types defined in other headers are
//! duplicated locally where they are enumerations, and represented
//! by opaque stand-ins where they are structs (see STATUS).

#![allow(non_camel_case_types, non_upper_case_globals, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_gpu_types.h";
pub const ORIGINAL_LINES: usize = 27;
pub const STATUS: &str = "written";

/// DNA struct `GPUDOFSettings`; member order is serialization-relevant.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GPUDOFSettings {
    pub focus_distance: f32,
    pub fstop: f32,
    pub focal_length: f32,
    pub sensor: f32,
    pub rotation: f32,
    pub ratio: f32,
    pub num_blades: i32,
    pub high_quality: i32,
}
impl Default for GPUDOFSettings {
    fn default() -> Self {
        Self {
            focus_distance: 0.0,
            fstop: 0.0,
            focal_length: 0.0,
            sensor: 0.0,
            rotation: 0.0,
            ratio: 0.0,
            num_blades: 0,
            high_quality: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_construct() {
        let _ = GPUDOFSettings::default();
    }
}
