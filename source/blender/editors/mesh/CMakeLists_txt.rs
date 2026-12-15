//! Build definition for bf_editor_mesh: sources, includes, libraries, options.
//! Original: `source/blender/editors/mesh/CMakeLists.txt` (94 lines). Stand-in types model editor data;
//! no upstream code copied.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 94;
pub const STATUS: &str = "written";

pub const LIBRARY_NAME:&str="bf_editor_mesh";
pub const INCLUDE_DIRS:&[&str]=&["../include","../uvedit","../../makesrna",
 "${CMAKE_BINARY_DIR}/source/blender/makesrna"];
pub const SYSTEM_INCLUDE_DIRS:&[&str]=&[];
pub const SOURCES:&[&str]=&[
 "editface.cc","editmesh_add.cc","editmesh_add_gizmo.cc",
 "editmesh_attribute.cc","editmesh_automerge.cc","editmesh_bevel.cc",
 "editmesh_bisect.cc","editmesh_circularize.cc",
 "editmesh_curve_edge_loops_between_selected.cc","editmesh_extrude.cc",
 "editmesh_extrude_screw.cc","editmesh_extrude_spin.cc",
 "editmesh_extrude_spin_gizmo.cc","editmesh_flatten.cc","editmesh_inset.cc",
 "editmesh_intersect.cc","editmesh_knife.cc","editmesh_knife_project.cc",
 "editmesh_loopcut.cc","editmesh_path.cc","editmesh_polybuild.cc",
 "editmesh_preselect_edgering.cc","editmesh_preselect_elem.cc",
 "editmesh_relax_edge_loops.cc","editmesh_rip.cc","editmesh_rip_edge.cc",
 "editmesh_select.cc","editmesh_select_similar.cc",
 "editmesh_set_sharpness_by_angle.cc","editmesh_space_edge_loops_evenly.cc",
 "editmesh_fit_edge_loops_to_annotation.cc","editmesh_tools.cc",
 "editmesh_undo.cc","editmesh_utils.cc","mesh_data.cc","mesh_join.cc",
 "mesh_mirror.cc","mesh_ops.cc","meshtools.cc","mesh_intern.hh",
];
pub const LIBRARIES:&[&str]=&[
 "bf::blenfont","bf::blenkernel","bf::blenlib","bf::blentranslation",
 "bf::bmesh","bf::depsgraph","bf::dna","bf::draw","bf::functions",
 "bf::geometry","bf::gpu","bf::imbuf","bf::intern::clog",
 "bf::intern::guardedalloc","bf::render","bf::windowmanager",
];
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub struct BuildOptions{pub with_freestyle:bool,pub with_bullet:bool,
 pub with_gmp:bool}
impl BuildOptions{
 pub fn definitions(&self)->Vec<&'static str>{
  let mut d=Vec::new();
  if self.with_freestyle{d.push("WITH_FREESTYLE");}
  if self.with_bullet{d.push("WITH_BULLET");}
  if self.with_gmp{d.push("WITH_GMP");}
  d}
}
/// add_dependencies(bf_editor_mesh bf_rna) for RNA_prototypes.hh.
pub const DEPENDENCIES:&[&str]=&["bf_rna"];
pub fn source_count()->usize{SOURCES.len()}
pub fn has_source(name:&str)->bool{SOURCES.contains(&name)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn tables(){assert_eq!(LIBRARY_NAME,"bf_editor_mesh");
  assert!(has_source("editmesh_bevel.cc"));
  assert_eq!(BuildOptions{with_gmp:true,..Default::default()}
   .definitions(),vec!["WITH_GMP"]);}
}
