//! Rust equivalent of upstream `source/blender/editors/undo/undo_system_types.cc` (write-only conversion).
//! Self-contained: local stand-in types replace DNA/RNA/context types.

pub const ORIGINAL_PATH: &str = "source/blender/editors/undo/undo_system_types.cc";
pub const ORIGINAL_LINES: u32 = 67;
pub const STATUS: &str = "written-partial: registration callbacks named, bodies live in their own modules";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum UndoTypeSlot{EditMode,Image,Sculpt,Particle,PaintCurve,Text,MemFile}
#[derive(Clone,Debug)] pub struct UndoTypeRegistration{pub register_fn:&'static str,pub slot:UndoTypeSlot}
/// Registration order: edit modes, paint modes, text, global memfile last.
pub const REGISTRATIONS:&[UndoTypeRegistration]=&[
 UndoTypeRegistration{register_fn:"ED_armature_undosys_type",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"ED_curve_undosys_type",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"ED_font_undosys_type",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"ED_lattice_undosys_type",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"ED_mball_undosys_type",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"ED_mesh_undosys_type",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"curves::undosys_type_register",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"pointcloud::undosys_type_register",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"ED_undosys_type_grease_pencil",slot:UndoTypeSlot::EditMode},
 UndoTypeRegistration{register_fn:"ED_image_undosys_type",slot:UndoTypeSlot::Image},
 UndoTypeRegistration{register_fn:"ed::sculpt_paint::undo::register_type",slot:UndoTypeSlot::Sculpt},
 UndoTypeRegistration{register_fn:"ED_particle_undosys_type",slot:UndoTypeSlot::Particle},
 UndoTypeRegistration{register_fn:"ED_paintcurve_undosys_type",slot:UndoTypeSlot::PaintCurve},
 UndoTypeRegistration{register_fn:"ED_text_undosys_type",slot:UndoTypeSlot::Text},
 UndoTypeRegistration{register_fn:"ED_memfile_undosys_type",slot:UndoTypeSlot::MemFile}];
#[derive(Clone,Debug,Default)] pub struct UndoSystem{pub types:Vec<&'static str>,
 pub image:Option<usize>,pub sculpt:Option<usize>,pub particle:Option<usize>,
 pub paintcurve:Option<usize>,pub text:Option<usize>,pub memfile:Option<usize>}
impl UndoSystem{fn append(&mut self,name:&'static str)->usize{self.types.push(name);self.types.len()-1}}
pub fn ed_undosys_type_init(sys:&mut UndoSystem){
 for reg in REGISTRATIONS{let idx=sys.append(reg.register_fn);
  match reg.slot{UndoTypeSlot::Image=>sys.image=Some(idx),UndoTypeSlot::Sculpt=>sys.sculpt=Some(idx),
   UndoTypeSlot::Particle=>sys.particle=Some(idx),UndoTypeSlot::PaintCurve=>sys.paintcurve=Some(idx),
   UndoTypeSlot::Text=>sys.text=Some(idx),UndoTypeSlot::MemFile=>sys.memfile=Some(idx),UndoTypeSlot::EditMode=>{}}}}
pub fn ed_undosys_type_free(sys:&mut UndoSystem){*sys=UndoSystem::default();}
#[cfg(test)] mod tests{use super::*;
 #[test] fn memfile_last(){let mut s=UndoSystem::default();ed_undosys_type_init(&mut s);
  assert_eq!(s.types.len(),15);assert_eq!(s.memfile,Some(14));assert_eq!(s.image,Some(9));
  ed_undosys_type_free(&mut s);assert!(s.types.is_empty());}}
