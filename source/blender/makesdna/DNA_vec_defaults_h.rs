//! Rust port of upstream Blender file `source/blender/makesdna/DNA_vec_defaults.h` (DNA type definitions).
//!
//! Field order and types mirror the original so the .blend DNA layout
//! stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
//! for runtime links (never serialized as-is), enums as their underlying
//! integer type plus named constants holding the serialized values.
//! `char` arrays are byte arrays (`[u8; N]`), as in the file format.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_vec_defaults.h";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

/// Build a fixed-size byte array from a string literal (NUL padded),
/// mirroring a C `char name[N] = "..."` initializer.
pub const fn dna_str<const N: usize>(s: &str) -> [u8; N] {
    let mut out = [0u8; N];
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && i < N { out[i] = bytes[i]; i += 1; }
    out
}

/// Array-initializer default from the original macro.
pub const _DNA_DEFAULT_UNIT_M4: [[f32; 4]; 4] = [  [1.0, 0.0, 0.0, 0.0],  [0.0, 1.0, 0.0, 0.0],  [0.0, 0.0, 1.0, 0.0],  [0.0, 0.0, 0.0, 1.0],  ];
/// Array-initializer default from the original macro.
pub const _DNA_DEFAULT_UNIT_M3: [[f32; 3]; 3] = [  [1.0, 0.0, 0.0],  [0.0, 1.0, 0.0],  [0.0, 0.0, 1.0],  ];
/// Array-initializer default from the original macro.
pub const _DNA_DEFAULT_UNIT_QT: [f32; 4] = [1.0, 0.0, 0.0, 0.0];


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        let _ = _DNA_DEFAULT_UNIT_M4;
        let _ = _DNA_DEFAULT_UNIT_M3;
        let _ = _DNA_DEFAULT_UNIT_QT;
    }
}
