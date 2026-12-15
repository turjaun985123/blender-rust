//! Rust port of upstream Blender file `source/blender/blenlib/intern/string_ref.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/string_ref.cc";
pub const ORIGINAL_LINES: u32 = 63;
pub const STATUS: &str = "written";

//! The out-of-line `StringRefBase` pieces: stream output for
//! `StringRef`/`StringRefNull` (here: `Display`) and the truncating
//! copies into a fixed destination buffer (`MutableCStr`, here a
//! `&mut [u8]` including room for the NUL terminator).

use std::fmt;

/// Borrowed string view (`StringRef` / `StringRefNull`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StringRef<'a>(pub &'a str);

impl fmt::Display for StringRef<'_> {
    /// `operator<<(ostream, StringRef)`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl<'a> StringRef<'a> {
    pub fn new(s: &'a str) -> Self {
        Self(s)
    }
    pub fn size(&self) -> usize {
        self.0.len()
    }
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// `copy_utf8_truncated`: copy into `dst` (which must hold at
    /// least the NUL), truncating on a UTF-8 boundary. Returns the
    /// number of bytes written excluding the terminator.
    pub fn copy_utf8_truncated(&self, dst: &mut [u8]) -> usize {
        assert!(!dst.is_empty(), "destination must hold the terminator");
        let max = dst.len() - 1;
        let mut len = self.0.len().min(max);
        while len > 0 && !self.0.is_char_boundary(len) {
            len -= 1;
        }
        dst[..len].copy_from_slice(&self.0.as_bytes()[..len]);
        dst[len] = 0;
        len
    }

    /// `copy_bytes_truncated`: like above but may split UTF-8.
    pub fn copy_bytes_truncated(&self, dst: &mut [u8]) -> usize {
        assert!(!dst.is_empty(), "destination must hold the terminator");
        let len = self.0.len().min(dst.len() - 1);
        dst[..len].copy_from_slice(&self.0.as_bytes()[..len]);
        dst[len] = 0;
        len
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn truncated_copies() {
        let s = StringRef::new("héllo");
        let mut buf = [0u8; 4];
        // "hé" is 3 bytes; next char would not fit whole.
        assert_eq!(s.copy_utf8_truncated(&mut buf), 3);
        assert_eq!(&buf, b"h\xc3\xa9\0");
        let mut buf = [0u8; 3];
        assert_eq!(s.copy_bytes_truncated(&mut buf), 2);
        assert_eq!(format!("{}", s), "héllo");
    }
}
