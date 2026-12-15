//! Rust port of upstream Blender file `source/blender/blendthumb/src/blendthumb.hh` (commit 7d892b4e).
//! GPL-2.0-or-later. Logic reimplemented; OS/library calls are recorded
//! as action values for the host layer to execute.

pub const ORIGINAL_PATH: &str = "source/blender/blendthumb/src/blendthumb.hh";
pub const ORIGINAL_LINES: u32 = 52;
pub const STATUS: &str = "written";


/// Extracted thumbnail: RGBA bytes, row-major, `width * height * 4` long.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Thumbnail { pub data: Vec<u8>, pub width: i32, pub height: i32 }

impl Thumbnail {
    pub fn expected_data_len(&self) -> Option<usize> {
        if self.width <= 0 || self.height <= 0 { return None; }
        (self.width as usize).checked_mul(self.height as usize)?.checked_mul(4)
    }
    pub fn is_consistent(&self) -> bool { self.expected_data_len() == Some(self.data.len()) }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ThumbStatus {
    Ok = 0, FileErr = 1, CompressErr = 2, DecompressErr = 3,
    InvalidFile = 4, EarlyVersion = 5, InvalidThumb = 6, Error = 9,
}
impl ThumbStatus {
    pub fn code(self) -> i32 { self as i32 }
    pub fn from_code(c: i32) -> Option<Self> {
        Some(match c { 0 => Self::Ok, 1 => Self::FileErr, 2 => Self::CompressErr,
            3 => Self::DecompressErr, 4 => Self::InvalidFile, 5 => Self::EarlyVersion,
            6 => Self::InvalidThumb, 9 => Self::Error, _ => return None })
    }
}

/// MAKE_ID: pack four bytes little-endian into an i32 (endianness-sensitive upstream).
pub const fn make_id(a: u8, b: u8, c: u8, d: u8) -> i32 {
    ((d as i32) << 24) | ((c as i32) << 16) | ((b as i32) << 8) | (a as i32)
}
pub const ID_TEST: i32 = make_id(b'T', b'E', b'S', b'T');
pub const ID_REND: i32 = make_id(b'R', b'E', b'N', b'D');

/// Host-provided byte source (upstream `FileReader` vtable).
pub trait FileReader {
    fn read(&mut self, buf: &mut [u8]) -> usize;
    /// `None` = seeking unsupported (e.g. gzip stream).
    fn seek_cur(&mut self, len: i64) -> Option<i64>;
    fn close(&mut self) {}
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn ids_and_codes() {
        assert_eq!(ID_TEST.to_le_bytes(), *b"TEST");
        assert_eq!(ThumbStatus::from_code(5), Some(ThumbStatus::EarlyVersion));
        assert_eq!(ThumbStatus::from_code(7), None);
        assert!(Thumbnail { data: vec![0; 8], width: 2, height: 1 }.is_consistent());
    }
}
