//! Rust port of upstream Blender file `source/blender/makesdna/DNA_userdef_enums.h` (DNA type definitions).
//!
//! Field order and types mirror the original so the .blend DNA layout
//! stays recognizable: `#[repr(C)]` structs, fixed arrays, raw pointers
//! for runtime links (never serialized as-is), enums as their underlying
//! integer type plus named constants holding the serialized values.
//! `char` arrays are byte arrays (`[u8; N]`), as in the file format.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

pub const ORIGINAL_PATH: &str = "source/blender/makesdna/DNA_userdef_enums.h";
pub const ORIGINAL_LINES: u32 = 57;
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

/// Stored as `i32` in DNA; values below are the serialized discriminants.
pub type eDupli_ID_Flags = i32;
pub const USER_DUP_MESH: eDupli_ID_Flags = ((1 << 0)) as eDupli_ID_Flags;
pub const USER_DUP_CURVE: eDupli_ID_Flags = ((1 << 1)) as eDupli_ID_Flags;
pub const USER_DUP_SURF: eDupli_ID_Flags = ((1 << 2)) as eDupli_ID_Flags;
pub const USER_DUP_FONT: eDupli_ID_Flags = ((1 << 3)) as eDupli_ID_Flags;
pub const USER_DUP_MBALL: eDupli_ID_Flags = ((1 << 4)) as eDupli_ID_Flags;
pub const USER_DUP_LAMP: eDupli_ID_Flags = ((1 << 5)) as eDupli_ID_Flags;
pub const USER_DUP_MAT: eDupli_ID_Flags = ((1 << 7)) as eDupli_ID_Flags;
pub const USER_DUP_ARM: eDupli_ID_Flags = ((1 << 9)) as eDupli_ID_Flags;
pub const USER_DUP_ACT: eDupli_ID_Flags = ((1 << 10)) as eDupli_ID_Flags;
pub const USER_DUP_PSYS: eDupli_ID_Flags = ((1 << 11)) as eDupli_ID_Flags;
pub const USER_DUP_LIGHTPROBE: eDupli_ID_Flags = ((1 << 12)) as eDupli_ID_Flags;
pub const USER_DUP_GPENCIL: eDupli_ID_Flags = ((1 << 13)) as eDupli_ID_Flags;
pub const USER_DUP_CURVES: eDupli_ID_Flags = ((1 << 14)) as eDupli_ID_Flags;
pub const USER_DUP_POINTCLOUD: eDupli_ID_Flags = ((1 << 15)) as eDupli_ID_Flags;
pub const USER_DUP_VOLUME: eDupli_ID_Flags = ((1 << 16)) as eDupli_ID_Flags;
pub const USER_DUP_LATTICE: eDupli_ID_Flags = ((1 << 17)) as eDupli_ID_Flags;
pub const USER_DUP_CAMERA: eDupli_ID_Flags = ((1 << 18)) as eDupli_ID_Flags;
pub const USER_DUP_SPEAKER: eDupli_ID_Flags = ((1 << 19)) as eDupli_ID_Flags;
pub const USER_DUP_NTREE: eDupli_ID_Flags = ((1 << 20)) as eDupli_ID_Flags;
pub const USER_DUP_OBDATA: eDupli_ID_Flags = ((!0) & ((1 << 24) - 1)) as eDupli_ID_Flags;
pub const USER_DUP_OBJECT: eDupli_ID_Flags = ((1 << 24)) as eDupli_ID_Flags;
pub const USER_DUP_LINKED_ID: eDupli_ID_Flags = ((1 << 30)) as eDupli_ID_Flags;


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_layout() {
        assert_eq!(USER_DUP_MESH, ((1 << 0)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_CURVE, ((1 << 1)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_SURF, ((1 << 2)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_FONT, ((1 << 3)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_MBALL, ((1 << 4)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_LAMP, ((1 << 5)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_MAT, ((1 << 7)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_ARM, ((1 << 9)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_ACT, ((1 << 10)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_PSYS, ((1 << 11)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_LIGHTPROBE, ((1 << 12)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_GPENCIL, ((1 << 13)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_CURVES, ((1 << 14)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_POINTCLOUD, ((1 << 15)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_VOLUME, ((1 << 16)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_LATTICE, ((1 << 17)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_CAMERA, ((1 << 18)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_SPEAKER, ((1 << 19)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_NTREE, ((1 << 20)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_OBDATA, ((!0) & ((1 << 24) - 1)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_OBJECT, ((1 << 24)) as eDupli_ID_Flags);
        assert_eq!(USER_DUP_LINKED_ID, ((1 << 30)) as eDupli_ID_Flags);
        let _: eDupli_ID_Flags = Default::default();
    }
}
