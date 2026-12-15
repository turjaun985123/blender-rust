//! Rust port of `extern/binreloc/include/binreloc.h`.
//! Third-party license: public domain (BinReloc, Hongli Lai). No verbatim upstream code.
//! Self-contained model of the public types/signatures and core logic.

pub const ORIGINAL_PATH: &str = "extern/binreloc/include/binreloc.h";
pub const ORIGINAL_LINES: u32 = 80;
pub const STATUS: &str = "written";

use std::path::PathBuf;
/// Error codes returned by br_init/br_init_lib (BrInitError).
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BrInitError {
    NoMem, OpenMaps, ReadMaps, InvalidMaps, Disabled }
impl BrInitError {
    pub fn code(self)->i32{ match self { Self::NoMem=>0, Self::OpenMaps=>1, Self::ReadMaps=>2, Self::InvalidMaps=>3, Self::Disabled=>4 } }
    pub fn message(self)->&'static str{ match self {
        Self::NoMem=>"Cannot allocate memory",
        Self::OpenMaps=>"Unable to open /proc/self/maps",
        Self::ReadMaps=>"Unable to read from /proc/self/maps",
        Self::InvalidMaps=>"The file format of /proc/self/maps is invalid",
        Self::Disabled=>"BinReloc is disabled (ENABLE_BINRELOC not defined)" } }
}
/// Mangled symbol names used to avoid ELF symbol collisions.
pub const MANGLED_PREFIX: &str = "zLhm65070058860608_";
pub const SYMBOLS: &[&str] = &["br_init","br_init_lib","br_find_exe","br_find_exe_dir",
    "br_find_prefix","br_find_bin_dir","br_find_sbin_dir","br_find_data_dir",
    "br_find_locale_dir","br_find_lib_dir","br_find_libexec_dir","br_find_etc_dir",
    "br_strcat","br_build_path","br_dirname"];
pub fn mangled(name:&str)->String{ format!("{MANGLED_PREFIX}{name}") }
/// Directory kinds resolvable relative to the executable prefix.
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum BrDir { Exe, ExeDir, Prefix, Bin, Sbin, Data, Locale, Lib, Libexec, Etc }
impl BrDir {
    pub fn suffix(self)->&'static str{ match self { Self::Exe=>"",Self::ExeDir=>"bin",Self::Prefix=>"",
        Self::Bin=>"bin",Self::Sbin=>"sbin",Self::Data=>"share",Self::Locale=>"share/locale",
        Self::Lib=>"lib",Self::Libexec=>"libexec",Self::Etc=>"etc" } }
    pub fn resolve(self,prefix:&std::path::Path,default:Option<PathBuf>)->PathBuf{
        let s=self.suffix(); if s.is_empty() { prefix.to_path_buf() } else { prefix.join(s) }
            .canonicalize().unwrap_or_else(|_| default.unwrap_or_else(||prefix.join(s)))
    }
}
#[cfg(test)] mod tests { use super::*;
 #[test] fn header(){ assert_eq!(BrInitError::Disabled.code(),4);
   assert_eq!(mangled("br_init"),"zLhm65070058860608_br_init");
   assert_eq!(BrDir::Data.suffix(),"share"); assert_eq!(SYMBOLS.len(),15); } }
