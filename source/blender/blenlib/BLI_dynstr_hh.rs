//! Rust port of upstream Blender file `source/blender/blenlib/BLI_dynstr.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_dynstr.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 106;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Dynamically sized string builder ADT: append pieces, then flatten to
//! one string. This header port provides the type and the `BLI_dynstr_*`
//! free functions; the chunk-list implementation is in the
//! `intern/BLI_dynstr.cc` port. `printf`-style `appendf` becomes
//! `format_args!`-based [`DynStr::append_fmt`].

use std::fmt::Write as _;

/// The abstract `DynStr` type (chunk list + cached length).
#[derive(Clone, Debug, Default)]
pub struct DynStr {
    chunks: Vec<String>,
    curlen: usize,
    /// True when created via the memarena variant; storage is unified
    /// here, the flag only records which constructor was used.
    pub uses_memarena: bool,
}

impl DynStr {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn new_memarena() -> Self {
        Self { uses_memarena: true, ..Self::default() }
    }
    pub fn append(&mut self, s: &str) {
        self.curlen += s.len();
        self.chunks.push(s.to_owned());
    }
    /// Append at most `len` bytes of `s` (not splitting a char boundary).
    pub fn nappend(&mut self, s: &str, len: usize) {
        let mut end = len.min(s.len());
        while end > 0 && !s.is_char_boundary(end) {
            end -= 1;
        }
        // Upstream stops at an embedded NUL within the clamped length.
        let slice = &s[..end];
        let slice = match slice.find('\0') {
            Some(pos) => &slice[..pos],
            None => slice,
        };
        self.append(slice);
    }
    pub fn append_fmt(&mut self, args: std::fmt::Arguments<'_>) {
        let mut buf = String::new();
        let _ = buf.write_fmt(args);
        self.append(&buf);
    }
    pub fn get_len(&self) -> usize {
        self.curlen
    }
    /// Flattened contents (`BLI_dynstr_get_cstring` without the NUL).
    pub fn get_cstring(&self) -> String {
        let mut out = String::with_capacity(self.curlen);
        self.get_cstring_ex(&mut out);
        out
    }
    /// Flatten into a caller-provided buffer (`..._get_cstring_ex`).
    pub fn get_cstring_ex(&self, out: &mut String) {
        for chunk in &self.chunks {
            out.push_str(chunk);
        }
    }
    /// NUL-terminated bytes, for C-facing callers.
    pub fn get_cstring_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.curlen + 1);
        for chunk in &self.chunks {
            out.extend_from_slice(chunk.as_bytes());
        }
        out.push(0);
        out
    }
    pub fn clear(&mut self) {
        self.chunks.clear();
        self.curlen = 0;
    }
    pub fn is_empty(&self) -> bool {
        self.curlen == 0
    }
}

pub fn bli_dynstr_new() -> DynStr {
    DynStr::new()
}
pub fn bli_dynstr_new_memarena() -> DynStr {
    DynStr::new_memarena()
}
pub fn bli_dynstr_append(ds: &mut DynStr, s: &str) {
    ds.append(s);
}
pub fn bli_dynstr_nappend(ds: &mut DynStr, s: &str, len: usize) {
    ds.nappend(s, len);
}
pub fn bli_dynstr_get_len(ds: &DynStr) -> usize {
    ds.get_len()
}
pub fn bli_dynstr_get_cstring(ds: &DynStr) -> String {
    ds.get_cstring()
}
pub fn bli_dynstr_clear(ds: &mut DynStr) {
    ds.clear();
}
/// `BLI_dynstr_free`: consuming drop.
pub fn bli_dynstr_free(ds: DynStr) {
    drop(ds);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn build_and_flatten() {
        let mut ds = bli_dynstr_new();
        bli_dynstr_append(&mut ds, "hello");
        ds.append_fmt(format_args!(" {} {}", "world", 42));
        bli_dynstr_nappend(&mut ds, "abcdef", 3);
        assert_eq!(bli_dynstr_get_len(&ds), 17);
        assert_eq!(bli_dynstr_get_cstring(&ds), "hello world 42abc");
        assert_eq!(ds.get_cstring_bytes().last(), Some(&0));
        bli_dynstr_clear(&mut ds);
        assert!(ds.is_empty());
        bli_dynstr_free(ds);
    }
}
