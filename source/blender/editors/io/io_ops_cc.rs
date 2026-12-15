//! Editor conversion (stand-in types, no upstream code copied).
pub const ORIGINAL_PATH: &str = "source/blender/editors/io/io_ops.cc";
pub const ORIGINAL_LINES: u32 = 107;
pub const STATUS: &str = "written";

#[derive(Clone,Copy,Debug)]
pub struct Registration{pub operator:&'static str,pub feature:Option<&'static str>,
 pub file_handler:Option<&'static str>}
const fn r(op:&'static str,f:Option<&'static str>,h:Option<&'static str>)->Registration{
 Registration{operator:op,feature:f,file_handler:h}}
/// ED_operatortypes_io registration table, in upstream order.
pub const REGISTRATIONS:&[Registration]=&[
 r("WM_OT_alembic_import",Some("WITH_ALEMBIC"),Some("alembic_file_handler_add")),
 r("WM_OT_alembic_export",Some("WITH_ALEMBIC"),None),
 r("WM_OT_usd_import",Some("WITH_USD"),Some("usd_file_handler_add")),
 r("WM_OT_usd_export",Some("WITH_USD"),None),
 r("WM_OT_grease_pencil_import_svg",Some("WITH_IO_GREASE_PENCIL"),Some("grease_pencil_file_handler_add")),
 r("WM_OT_grease_pencil_export_svg",Some("WITH_PUGIXML"),None),
 r("WM_OT_grease_pencil_export_pdf",Some("WITH_HARU"),None),
 r("CACHEFILE_OT_open",None,None),r("CACHEFILE_OT_reload",None,None),
 r("CACHEFILE_OT_layer_add",None,None),r("CACHEFILE_OT_layer_remove",None,None),
 r("CACHEFILE_OT_layer_move",None,None),
 r("WM_OT_obj_export",Some("WITH_IO_WAVEFRONT_OBJ"),Some("obj_file_handler_add")),
 r("WM_OT_obj_import",Some("WITH_IO_WAVEFRONT_OBJ"),None),
 r("WM_OT_ply_export",Some("WITH_IO_PLY"),Some("ply_file_handler_add")),
 r("WM_OT_ply_import",Some("WITH_IO_PLY"),None),
 r("WM_OT_stl_import",Some("WITH_IO_STL"),Some("stl_file_handler_add")),
 r("WM_OT_stl_export",Some("WITH_IO_STL"),None),
 r("WM_OT_spz_import",Some("WITH_IO_SPZ"),Some("spz_file_handler_add")),
 r("WM_OT_fbx_import",Some("WITH_IO_FBX"),Some("fbx_file_handler_add")),
 r("WM_OT_otio_export",Some("WITH_OPENTIMELINEIO"),Some("otio_file_handler_add")),
 r("WM_OT_otio_import",Some("WITH_OPENTIMELINEIO"),None),
 r("WM_OT_drop_import_file",None,None),
];
pub fn ed_operatortypes_io(features:&[&str])->Vec<&'static str>{
 REGISTRATIONS.iter().filter(|x|x.feature.map_or(true,|f|features.contains(&f)))
  .map(|x|x.operator).collect()}
pub fn file_handlers(features:&[&str])->Vec<&'static str>{
 REGISTRATIONS.iter().filter(|x|x.feature.map_or(true,|f|features.contains(&f)))
  .filter_map(|x|x.file_handler).collect()}
/// ED_dropbox_drop_import_file is always registered last.
pub const DROPBOX:&str="ED_dropbox_drop_import_file";
#[cfg(test)] mod tests{use super::*;
 #[test] fn gating(){let base=ed_operatortypes_io(&[]);
  assert!(base.contains(&"CACHEFILE_OT_open")&&!base.contains(&"WM_OT_usd_import"));
  assert!(ed_operatortypes_io(&["WITH_USD"]).contains(&"WM_OT_usd_export"));}}
