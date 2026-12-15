//! Rust port of upstream Blender file `source/blender/blenlib/BLI_fixed_string.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_fixed_string.hh";
pub const ORIGINAL_LINES: u32 = 32;
pub const STATUS: &str = "written";

//! Compile-time fixed-size string (upstream: `blender::FixedString<N>`),
//! used as a non-type template argument, e.g. for `UString` literals.
//! `N` includes the trailing NUL, exactly like the C++ array size.

/// Fixed-size byte string including the terminating NUL (`FixedString`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FixedString<const N: usize> {
    pub data: [u8; N],
}

impl<const N: usize> FixedString<N> {
    /// Build from a byte-string literal of the same length (incl. NUL).
    pub const fn new(data: [u8; N]) -> Self {
        Self { data }
    }
    /// Bytes without the trailing NUL, if present.
    pub const fn as_bytes(&self) -> &[u8] {
        let mut len = N;
        if len > 0 && self.data[len - 1] == 0 {
            len -= 1;
        }
        // const slice trimming
        let (head, _) = self.data.split_at(len);
        head
    }
    pub fn as_str(&self) -> Option<&str> {
        std::str::from_utf8(self.as_bytes()).ok()
    }
    pub const fn len(&self) -> usize {
        self.as_bytes().len()
    }
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// `fixed_string!(b"abc\0")` convenience mirroring the C++ deduction.
macro_rules! fixed_string {
    ($lit:literal) => {
        FixedString::new(*$lit)
    };
}
pub(crate) use fixed_string;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn literal_round_trip() {
        const S: FixedString<4> = FixedString::new(*b"abc\0");
        assert_eq!(S.as_str(), Some("abc"));
        assert_eq!(S.len(), 3);
        assert!(FixedString::new(*b"\0").is_empty());
    }
}
