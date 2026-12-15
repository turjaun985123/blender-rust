//! Rust port of upstream `extern/glog/src/symbolize.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., glog; see extern/glog/COPYING)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/glog/src/symbolize.h";
pub const ORIGINAL_LINES: u32 = 158;
pub const STATUS: &str = "written";

// Declaration header for Symbolize() and its installable callbacks.
pub type SymbolizeCallback = fn(fd: i32, pc: u64, out: &mut String, relocation: u64) -> i32;
pub type SymbolizeOpenObjectFileCallback =
    fn(pc: u64) -> Option<(i32, u64, u64, String)>; // fd, start, base, filename
#[derive(Default)]
pub struct SymbolizeHooks {
    pub callback: Option<SymbolizeCallback>,
    pub open_callback: Option<SymbolizeOpenObjectFileCallback>,
}
impl SymbolizeHooks {
    pub fn install_symbolize_callback(&mut self, cb: SymbolizeCallback) { self.callback = Some(cb); }
    pub fn install_symbolize_open_object_file_callback(&mut self, cb: SymbolizeOpenObjectFileCallback) {
        self.open_callback = Some(cb);
    }
}
pub const SIZEOF_VOID_P: usize = std::mem::size_of::<usize>();
pub fn symbolize_with<F: Fn(u64) -> Option<String>>(pc: u64, out_size: usize, lookup: F) -> Option<String> {
    let name = lookup(pc)?;
    if name.len() >= out_size { return None; } // needs room for NUL upstream
    Some(name)
}
pub fn get_section_header_by_name<'a>(sections: &'a [(String, u64, u64)], name: &str)
    -> Option<&'a (String, u64, u64)> {
    sections.iter().find(|(n, _, _)| n == name)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn hooks_and_bounds() {
        assert!(SIZEOF_VOID_P == 4 || SIZEOF_VOID_P == 8);
        assert_eq!(symbolize_with(1, 16, |_| Some("foo".into())).unwrap(), "foo");
        assert!(symbolize_with(1, 3, |_| Some("foo".into())).is_none());
        let secs = vec![(".symtab".to_string(), 0x100, 0x40)];
        assert!(get_section_header_by_name(&secs, ".symtab").is_some());
    }
}
