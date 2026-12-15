//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_utils.hh";
pub const ORIGINAL_LINES: u32 = 40;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum InvokeResult{FileSelect,Dialog,RunningModal}
pub const DECLARATIONS:&[&str]=&["filesel_drop_import_invoke","poll_file_object_drop",
 "paths_from_operator_properties","paths_to_operator_properties"];
/// Contract: pointer holds `directory` + `files` collection, `filepath` fallback.
pub const REQUIRED_PROPERTIES:&[&str]=&["directory","files","filepath"];
pub fn has_required(props:&[&str])->bool{
 REQUIRED_PROPERTIES.iter().all(|p|props.contains(p))}
#[cfg(test)] mod tests{use super::*;
 #[test] fn contract(){assert!(has_required(&["filepath","files","directory"]));
  assert!(!has_required(&["filepath"]));}}
