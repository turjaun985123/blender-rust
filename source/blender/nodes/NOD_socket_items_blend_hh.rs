//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_items_blend.hh`.
//!
//! Socket-items blend write/read modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_items_blend.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 38;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: DNA/SDNA blend file IO modelled as an in-memory record stream";

/// One serialized socket item record in the blend stream stand-in.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct BlendItemRecord{pub struct_id:u32,pub name:String,pub socket_type:String}
/// Writer stand-in collecting item arrays by struct id.
#[derive(Clone,Debug,Default)]
pub struct BlendWriter{pub records:Vec<BlendItemRecord>}
impl BlendWriter{
 pub fn write_struct_array_by_id(&mut self,struct_id:u32,
  items:&[(String,String)]){
  for (name,socket_type) in items{
   self.records.push(BlendItemRecord{struct_id,
    name:name.clone(),socket_type:socket_type.clone()});}}
}
/// Write all socket items of a node (blend_write): the array first,
/// then per-item data (here folded into the same records).
pub fn blend_write(writer:&mut BlendWriter,struct_id:u32,
 items:&[(String,String)]){
 writer.write_struct_array_by_id(struct_id,items);}
/// Read socket items back (blend_read_data), validating the count
/// against the stored array size.
pub fn blend_read_data(records:&[BlendItemRecord],struct_id:u32,
 expected_count:usize)->Option<Vec<(String,String)>>{
 let items:Vec<(String,String)>=records.iter()
  .filter(|r|r.struct_id==struct_id)
  .map(|r|(r.name.clone(),r.socket_type.clone())).collect();
 if items.len()!=expected_count{return None;}
 Some(items)}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn write_read_round_trip(){
  let items=vec![("Image".to_string(),"NodeSocketColor".to_string()),
                 ("Mask".to_string(),"NodeSocketFloat".to_string())];
  let mut writer=BlendWriter::default();
  blend_write(&mut writer,42,&items);
  assert_eq!(blend_read_data(&writer.records,42,2),Some(items));}
 #[test]fn count_mismatch_rejected(){
  let mut writer=BlendWriter::default();
  blend_write(&mut writer,1,&[("A".into(),"NodeSocketFloat".into())]);
  assert!(blend_read_data(&writer.records,1,2).is_none());
  assert!(blend_read_data(&writer.records,2,0).is_some());}
}
