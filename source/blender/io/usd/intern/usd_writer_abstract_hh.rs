//! Rust equivalent of upstream `source/blender/io/usd/intern/usd_writer_abstract.hh` (USD io).
//! Self-contained stand-ins replace pxr/Blender types; logic is pure.
pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_writer_abstract.hh";
pub const ORIGINAL_LINES: u32 = 126;
pub const STATUS: &str = "written";


#[derive(Clone,Debug,Default)] pub struct ExportParams{
 pub export_animation:bool,pub export_materials:bool,pub export_custom_properties:bool,
 pub author_blender_name:bool,pub allow_unicode:bool,pub use_instancing:bool,
 pub root_prim_path:String,pub custom_properties_namespace:String,pub evaluation_mode:i32}
#[derive(Clone,Debug,Default)] pub struct ExporterContext{
 pub usd_path:String,pub export_file_path:String,pub params:ExportParams,pub time_code:f64}
#[derive(Clone,Debug,Default)] pub struct HierarchyContext{
 pub object_name:String,pub export_path:String,pub original_export_path:String,
 pub higher_up_export_path:String,pub is_prototype:bool,pub is_instance:bool,pub visible:bool}
/// Base writer declaration: frame/animation bookkeeping and shared helpers
/// (material library paths, visibility, extents, custom properties).
#[derive(Clone,Debug)] pub struct UsdAbstractWriter{
 pub ctx:ExporterContext,pub frame_has_been_written:bool,pub is_animated:bool}
impl UsdAbstractWriter{
 pub fn new(ctx:ExporterContext)->Self{Self{ctx,frame_has_been_written:false,is_animated:false}}
 pub fn is_supported(&self,_ctx:Option<&HierarchyContext>)->bool{true}
 pub fn usd_path(&self)->&str{&self.ctx.usd_path}
 pub fn get_export_file_path(&self)->&str{&self.ctx.export_file_path}
 pub fn get_export_time_code(&self)->Option<f64>{if self.is_animated{Some(self.ctx.time_code)}else{None}}
 pub fn get_material_library_path(&self)->String{format!("{}/_materials",self.ctx.params.root_prim_path)}
 pub fn get_proto_material_root_path(&self,ctx:&HierarchyContext)->String{
  format!("{}{}/_materials",self.ctx.params.root_prim_path,ctx.higher_up_export_path)}
}
#[cfg(test)] mod tests{use super::*;#[test] fn paths(){let mut ctx=ExporterContext::default();ctx.params.root_prim_path="/root".into();
 let w=UsdAbstractWriter::new(ctx);assert_eq!(w.get_material_library_path(),"/root/_materials");
 assert_eq!(w.get_export_time_code(),None);}}
