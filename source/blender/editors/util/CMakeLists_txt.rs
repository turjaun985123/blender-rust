//! Rust equivalent of upstream `source/blender/editors/util/CMakeLists.txt` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/util/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 137;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME:&str="bf_editor_util";
pub const INCLUDE_DIRS:&[&str]=&["../include","../space_sequencer","../../makesrna","../../nodes",
 "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SOURCES:&[&str]=&["ed_draw.cc","ed_transverts.cc","ed_util.cc","ed_util_imbuf.cc","ed_util_ops.cc",
 "ed_viewer_path.cc","gizmo_utils.cc","numinput.cc","select_utils.cc"];
pub const HEADER_SOURCES:&[&str]=&["../include/BIF_glutil.hh","../include/ED_anim_api.hh","../include/ED_armature.hh",
 "../include/ED_curve.hh","../include/ED_gizmo_library.hh","../include/ED_mesh.hh","../include/ED_object.hh",
 "../include/ED_scene.hh","../include/ED_screen.hh","../include/ED_sequencer.hh","../include/ED_transform.hh",
 "../include/ED_undo.hh","../include/ED_util.hh","../include/ED_view3d.hh","../include/UI_interface.hh",
 "../include/UI_resources.hh","../include/UI_view2d.hh"];
pub const LIBRARIES:&[&str]=&["bf::animrig","bf::asset_system","bf::blenfont","bf::blenkernel","bf::blenlib",
 "bf::blentranslation","bf::bmesh","bf::depsgraph","bf::dna","bf::gpu","bf::imbuf","bf::intern::clog",
 "bf::intern::guardedalloc","bf::sequencer","bf::windowmanager"];
pub const PYTHON_DEFINE:&str="WITH_PYTHON";
pub const PYTHON_INCLUDE:&str="../../python";
pub const DEPENDS_ON_RNA:bool=true;
pub fn include_dirs(with_python:bool)->Vec<&'static str>{let mut v=INCLUDE_DIRS.to_vec();
 if with_python{v.push(PYTHON_INCLUDE);}v}
#[cfg(test)] mod tests{use super::*;
 #[test] fn python_optional(){assert_eq!(include_dirs(false).len(),5);assert_eq!(include_dirs(true).len(),6);
  assert!(SOURCES.contains(&"ed_draw.cc"));}}
