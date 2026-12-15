//! FBX binary property type codes.
//! SPDX-License-Identifier: GPL-2.0-or-later
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/data_types.py";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

pub const BOOL: u8 = b'B';
pub const CHAR: u8 = b'C';
pub const INT8: u8 = b'Z';
pub const INT16: u8 = b'Y';
pub const INT32: u8 = b'I';
pub const INT64: u8 = b'L';
pub const FLOAT32: u8 = b'F';
pub const FLOAT64: u8 = b'D';
pub const BYTES: u8 = b'R';
pub const STRING: u8 = b'S';
pub const INT32_ARRAY: u8 = b'i';
pub const INT64_ARRAY: u8 = b'l';
pub const FLOAT32_ARRAY: u8 = b'f';
pub const FLOAT64_ARRAY: u8 = b'd';
pub const BOOL_ARRAY: u8 = b'b';
pub const BYTE_ARRAY: u8 = b'c';

/// Python `array` typecodes. The original probes `array.array` item sizes
/// at import (raising if no 4/8-byte int or float type exists); in Rust the
/// sizes are fixed by the type system, so the chosen codes are constants:
/// bool/byte are 1 byte, 'i'/'l' style ints resolve to 4/8 bytes on the
/// platforms Blender ships, 'f'/'d' are 4/8-byte floats.
pub const ARRAY_BOOL: char = 'b';
pub const ARRAY_BYTE: char = 'B';
pub const ARRAY_INT32: char = 'i';
pub const ARRAY_INT64: char = 'l';
pub const ARRAY_FLOAT32: char = 'f';
pub const ARRAY_FLOAT64: char = 'd';

/// (code, name, is_array) for every property type.
pub const ALL_TYPES: &[(u8, &str, bool)] = &[
    (BOOL, "BOOL", false), (CHAR, "CHAR", false), (INT8, "INT8", false),
    (INT16, "INT16", false), (INT32, "INT32", false), (INT64, "INT64", false),
    (FLOAT32, "FLOAT32", false), (FLOAT64, "FLOAT64", false),
    (BYTES, "BYTES", false), (STRING, "STRING", false),
    (INT32_ARRAY, "INT32_ARRAY", true), (INT64_ARRAY, "INT64_ARRAY", true),
    (FLOAT32_ARRAY, "FLOAT32_ARRAY", true), (FLOAT64_ARRAY, "FLOAT64_ARRAY", true),
    (BOOL_ARRAY, "BOOL_ARRAY", true), (BYTE_ARRAY, "BYTE_ARRAY", true),
];

pub fn type_name(code: u8) -> Option<&'static str> {
    ALL_TYPES.iter().find(|(c, _, _)| *c == code).map(|(_, n, _)| *n)
}
pub fn is_array_type(code: u8) -> bool {
    ALL_TYPES.iter().any(|(c, _, a)| *c == code && *a)
}
/// Fixed payload size for scalar numeric/bool/char types; None for
/// length-prefixed (BYTES/STRING) and array types.
pub fn scalar_size(code: u8) -> Option<usize> {
    match code {
        BOOL | CHAR | INT8 => Some(1),
        INT16 => Some(2),
        INT32 | FLOAT32 => Some(4),
        INT64 | FLOAT64 => Some(8),
        _ => None,
    }
}
/// Element size for array types.
pub fn array_elem_size(code: u8) -> Option<usize> {
    match code {
        BOOL_ARRAY | BYTE_ARRAY => Some(1),
        INT32_ARRAY | FLOAT32_ARRAY => Some(4),
        INT64_ARRAY | FLOAT64_ARRAY => Some(8),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codes() {
        assert_eq!(ALL_TYPES.len(), 16);
        assert_eq!(type_name(b'S'), Some("STRING"));
        assert!(is_array_type(b'd'));
        assert_eq!(scalar_size(b'L'), Some(8));
        assert_eq!(array_elem_size(b'i'), Some(4));
        assert_eq!(std::mem::size_of::<i32>(), 4);
        assert_eq!(std::mem::size_of::<f64>(), 8);
    }
}
