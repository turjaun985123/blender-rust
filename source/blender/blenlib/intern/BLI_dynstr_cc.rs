//! Rust port of upstream Blender file `source/blender/blenlib/intern/BLI_dynstr.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/BLI_dynstr.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 182;
/// Conversion status of this file.
pub const STATUS: &str = "written";

//! Implementation of the dynamic string ADT. Upstream keeps a linked list
//! of heap (or memarena) chunks, each a NUL-terminated copy of one append;
//! here the chunks are owned byte vectors with the same observable
//! behavior: appends are copied, `curlen` tracks the total, flattening
//! concatenates in order, and the memarena variant only changes how
//! `clear` releases storage (a no-op distinction with owned chunks).
//! `vsprintf`-based formatting becomes `format_args!`.

/// One appended piece (`DynStrElem`).
#[derive(Clone, Debug)]
struct DynStrElem {
    /// Bytes without the trailing NUL upstream stores.
    bytes: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct DynStr {
    elems: Vec<DynStrElem>,
    curlen: usize,
    uses_memarena: bool,
}

/// `BLI_dynstr_new`.
pub fn bli_dynstr_new() -> DynStr {
    DynStr::default()
}

/// `BLI_dynstr_new_memarena`.
pub fn bli_dynstr_new_memarena() -> DynStr {
    DynStr { uses_memarena: true, ..DynStr::default() }
}

impl DynStr {
    pub fn uses_memarena(&self) -> bool {
        self.uses_memarena
    }
    fn push_bytes(&mut self, bytes: &[u8]) {
        self.curlen += bytes.len();
        self.elems.push(DynStrElem { bytes: bytes.to_vec() });
    }
    /// `BLI_dynstr_append` (C string: stops at the first NUL).
    pub fn append(&mut self, cstr: &[u8]) {
        let end = cstr.iter().position(|&b| b == 0).unwrap_or(cstr.len());
        self.push_bytes(&cstr[..end]);
    }
    pub fn append_str(&mut self, s: &str) {
        self.append(s.as_bytes());
    }
    /// `BLI_dynstr_nappend`: at most `len` bytes, stopping at a NUL.
    pub fn nappend(&mut self, cstr: &[u8], len: usize) {
        let clamped = &cstr[..len.min(cstr.len())];
        self.append(clamped);
    }
    /// `BLI_dynstr_appendf`/`vappendf` via Rust formatting. Upstream uses
    /// a 256-byte stack buffer and heap-allocates only past it; the result
    /// is identical either way.
    pub fn append_fmt(&mut self, args: std::fmt::Arguments<'_>) {
        use std::fmt::Write as _;
        let mut buf = String::new();
        let _ = buf.write_fmt(args);
        self.push_bytes(buf.as_bytes());
    }
    /// `BLI_dynstr_get_len`.
    pub fn get_len(&self) -> usize {
        self.curlen
    }
    /// `BLI_dynstr_get_cstring_ex`: write contents + NUL into `rets`,
    /// which must hold at least `get_len() + 1` bytes.
    pub fn get_cstring_ex(&self, rets: &mut [u8]) {
        debug_assert!(rets.len() >= self.curlen + 1);
        let mut pos = 0;
        for elem in &self.elems {
            rets[pos..pos + elem.bytes.len()].copy_from_slice(&elem.bytes);
            pos += elem.bytes.len();
        }
        debug_assert_eq!(pos, self.curlen);
        rets[self.curlen] = 0;
    }
    /// `BLI_dynstr_get_cstring`: owned NUL-terminated bytes.
    pub fn get_cstring(&self) -> Vec<u8> {
        let mut out = vec![0u8; self.curlen + 1];
        self.get_cstring_ex(&mut out);
        out
    }
    pub fn to_string_lossy(&self) -> String {
        let bytes = self.get_cstring();
        String::from_utf8_lossy(&bytes[..self.curlen]).into_owned()
    }
    /// `BLI_dynstr_clear`.
    pub fn clear(&mut self) {
        self.elems.clear();
        self.curlen = 0;
    }
}

pub fn bli_dynstr_append(ds: &mut DynStr, cstr: &[u8]) {
    ds.append(cstr);
}
pub fn bli_dynstr_nappend(ds: &mut DynStr, cstr: &[u8], len: usize) {
    ds.nappend(cstr, len);
}
pub fn bli_dynstr_get_len(ds: &DynStr) -> usize {
    ds.get_len()
}
pub fn bli_dynstr_get_cstring(ds: &DynStr) -> Vec<u8> {
    ds.get_cstring()
}
pub fn bli_dynstr_clear(ds: &mut DynStr) {
    ds.clear();
}
/// `BLI_dynstr_free`.
pub fn bli_dynstr_free(ds: DynStr) {
    drop(ds);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn append_variants() {
        let mut ds = bli_dynstr_new_memarena();
        assert!(ds.uses_memarena());
        bli_dynstr_append(&mut ds, b"ab\0ignored");
        bli_dynstr_nappend(&mut ds, b"cdef", 2);
        ds.append_fmt(format_args!("-{}", 7));
        assert_eq!(bli_dynstr_get_len(&ds), 6);
        assert_eq!(bli_dynstr_get_cstring(&ds), b"abcd-7\0");
        let mut buf = [0u8; 7];
        ds.get_cstring_ex(&mut buf);
        assert_eq!(&buf, b"abcd-7\0");
        bli_dynstr_clear(&mut ds);
        assert_eq!(ds.get_cstring(), vec![0]);
        bli_dynstr_free(ds);
    }
}
