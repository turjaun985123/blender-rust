//! Rust port of `extern/md4c/CMakeLists.txt` (third-party: Blender build glue GPL-2.0-or-later; md4c MIT).
//! Self-contained; no verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/md4c/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 21;
pub const STATUS: &str = "written";

/// Build description mirroring blender_add_lib(extern_md4c ...).
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct LibrarySpec{pub name:&'static str,pub alias:&'static str,
 pub sources:&'static [&'static str],pub public_includes:&'static [&'static str],
 pub system_includes:&'static [&'static str],pub link_libraries:&'static [&'static str]}
pub const EXTERN_MD4C:LibrarySpec=LibrarySpec{
 name:"extern_md4c",alias:"bf::extern::md4c",
 sources:&["md4c.c","md4c.h"],public_includes:&["."],
 system_includes:&[],link_libraries:&[]};
impl LibrarySpec{
 pub fn is_header_only(&self)->bool{self.sources.iter().all(|s|s.ends_with(".h"))}
 pub fn has_source(&self,file:&str)->bool{self.sources.contains(&file)}
 pub fn cmake_snippet(&self)->String{
  format!("blender_add_lib({} \"{}\" \"{}\" \"{}\" \"{}\")\nadd_library({} ALIAS {})",
   self.name,self.sources.join(";"),self.public_includes.join(";"),
   self.system_includes.join(";"),self.link_libraries.join(";"),self.alias,self.name)}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn spec(){assert!(EXTERN_MD4C.has_source("md4c.c"));assert!(!EXTERN_MD4C.is_header_only());
  assert!(EXTERN_MD4C.cmake_snippet().contains("bf::extern::md4c"));}
}
