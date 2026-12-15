//! bf_editor_io build definition as data tables.
//! Stand-ins replace DNA/WM/RNA types; logic is substantive over them.
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 139;
pub const STATUS: &str = "written";

pub const LIB_NAME:&str="bf_editor_io";
pub const INC:&[&str]=&["../include","../../io/alembic","../../io/common","../../io/fbx",
 "../../io/grease_pencil","../../io/otio","../../io/ply","../../io/spz","../../io/stl",
 "../../io/usd","../../io/wavefront_obj","../../makesrna",
 "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const INC_SYS:&[&str]=&[];
pub const SRC:&[&str]=&["io_alembic.cc","io_cache.cc","io_drop_import_file.cc","io_fbx_ops.cc",
 "io_grease_pencil.cc","io_obj.cc","io_ops.cc","io_otio_ops.cc","io_ply_ops.cc","io_spz_ops.cc",
 "io_stl_ops.cc","io_usd.cc","io_utils.cc",
 "io_alembic.hh","io_cache.hh","io_drop_import_file.hh","io_fbx_ops.hh","io_grease_pencil.hh",
 "io_obj.hh","io_ops.hh","io_otio_ops.hh","io_ply_ops.hh","io_spz_ops.hh","io_stl_ops.hh",
 "io_usd.hh","io_utils.hh"];
pub const LIB_PRIVATE:&[&str]=&["bf::blenkernel","bf::blenlib","bf::blentranslation","bf::bmesh",
 "bf::depsgraph","bf::dna","bf::intern::guardedalloc","bf::intern::clog","bf::sequencer",
 "bf::windowmanager"];
/// (option, extra library if any, compile definition)
pub const OPTIONAL:&[(&str,Option<&str>,&str)]=&[
 ("WITH_IO_WAVEFRONT_OBJ",Some("bf_io_wavefront_obj"),"WITH_IO_WAVEFRONT_OBJ"),
 ("WITH_IO_PLY",Some("bf_io_ply"),"WITH_IO_PLY"),
 ("WITH_IO_SPZ",Some("bf_io_spz"),"WITH_IO_SPZ"),
 ("WITH_IO_STL",Some("bf_io_stl"),"WITH_IO_STL"),
 ("WITH_IO_FBX",Some("bf_io_fbx"),"WITH_IO_FBX"),
 ("WITH_IO_GREASE_PENCIL",Some("bf_io_grease_pencil"),"WITH_IO_GREASE_PENCIL"),
 ("WITH_ALEMBIC",Some("bf_io_alembic"),"WITH_ALEMBIC"),
 ("WITH_USD",Some("bf_io_usd"),"WITH_USD"),
 ("WITH_OPENTIMELINEIO",Some("bf_io_otio"),"WITH_OPENTIMELINEIO"),
 ("WITH_PUGIXML",None,"WITH_PUGIXML")];
pub const USD_EXTRA_LIB:&str="bf::dependencies::optional::usd";
#[derive(Clone,Debug,Default)] pub struct BuildConfig{pub enabled:Vec<&'static str>}
impl BuildConfig{
 pub fn is_enabled(&self,option:&str)->bool{self.enabled.contains(&option)}
 pub fn libraries(&self)->Vec<&'static str>{
  let mut libs:Vec<&'static str>=LIB_PRIVATE.to_vec();
  for (opt,lib,_) in OPTIONAL{
   if self.is_enabled(opt){if let Some(l)=lib{libs.push(l);}
    if *opt=="WITH_USD"{libs.push(USD_EXTRA_LIB);}}}
  libs}
 pub fn definitions(&self)->Vec<&'static str>{
  OPTIONAL.iter().filter(|(opt,_,_)|self.is_enabled(opt)).map(|(_,_,d)|*d).collect()}
 pub fn blender_add_lib_call(&self)->String{
  format!("blender_add_lib({} SRC INC INC_SYS LIB[{}])",LIB_NAME,self.libraries().join(", "))}
}
#[cfg(test)] mod tests{use super::*;
 #[test] fn tables(){assert_eq!(SRC.len(),26);assert!(INC_SYS.is_empty());
  assert!(SRC.contains(&"io_alembic.cc")&&SRC.contains(&"io_utils.hh"));}
 #[test] fn optional_libs(){let c=BuildConfig{enabled:vec!["WITH_ALEMBIC","WITH_USD","WITH_PUGIXML"]};
  assert!(c.libraries().contains(&"bf_io_alembic"));
  assert!(c.libraries().contains(&USD_EXTRA_LIB));
  assert_eq!(c.definitions().len(),3);}
 #[test] fn disabled_by_default(){let c=BuildConfig::default();
  assert_eq!(c.libraries().len(),LIB_PRIVATE.len());assert!(c.definitions().is_empty());}}
