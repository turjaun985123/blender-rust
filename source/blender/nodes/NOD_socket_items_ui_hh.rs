//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_socket_items_ui.hh`.
//!
//! Socket-items UI list modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_socket_items_ui.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 140;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: uiList/layout drawing modelled as a row/operator description, not rendered";

/// One drawn row of the items list.
#[derive(Clone,Debug,PartialEq)]
pub struct ItemRow{pub index:usize,pub name:String,
 pub color:Option<[f32;4]>,pub is_active:bool}
/// Draw one item in the list: optional type color swatch plus the
/// name property (emboss none in the original).
pub fn draw_item_in_list(index:usize,name:&str,has_type:bool,
 color:[f32;4],active_index:i32)->ItemRow{
 ItemRow{index,name:name.to_string(),
  color:if has_type{Some(color)}else{None},
  is_active:index as i32==active_index}}
/// The operators column next to the list: add/remove and move
/// up/down (direction 0/1) with their icons.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct OperatorButton{pub idname:String,pub icon:&'static str,
 pub direction:Option<i32>}
pub fn operator_buttons(add_idname:&str,remove_idname:&str,
 move_idname:&str)->Vec<OperatorButton>{
 vec![
  OperatorButton{idname:add_idname.to_string(),icon:"ADD",direction:None},
  OperatorButton{idname:remove_idname.to_string(),icon:"REMOVE",direction:None},
  OperatorButton{idname:move_idname.to_string(),icon:"TRIA_UP",direction:Some(0)},
  OperatorButton{idname:move_idname.to_string(),icon:"TRIA_DOWN",direction:Some(1)}]}
/// Full list description: rows plus operator column. The original
/// shows 3 rows minimum, 5 maximum.
#[derive(Clone,Debug,PartialEq)]
pub struct ItemsListUi{pub list_idname:String,pub rows:Vec<ItemRow>,
 pub operators:Vec<OperatorButton>,pub min_rows:i32,pub max_rows:i32}
pub fn draw_items_list(list_idname:&str,items:&[(String,[f32;4])],
 has_type:bool,active_index:i32,add_idname:&str,remove_idname:&str,
 move_idname:&str)->ItemsListUi{
 ItemsListUi{list_idname:list_idname.to_string(),
  rows:items.iter().enumerate()
   .map(|(i,(name,color))|draw_item_in_list(i,name,has_type,*color,active_index))
   .collect(),
  operators:operator_buttons(add_idname,remove_idname,move_idname),
  min_rows:3,max_rows:5}}
/// Whether active-item properties are drawn (an item is active).
pub fn draw_active_item_props(active_index:i32,item_count:usize)->bool{
 active_index>=0&&(active_index as usize)<item_count}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn list_rows_and_operators(){
  let items=vec![("A".to_string(),[1.0,0.0,0.0,1.0]),
                 ("B".to_string(),[0.0,1.0,0.0,1.0])];
  let ui=draw_items_list("DATA_UL_items",&items,true,1,
   "NODE_OT_item_add","NODE_OT_item_remove","NODE_OT_item_move");
  assert_eq!(ui.rows.len(),2);
  assert!(ui.rows[1].is_active);
  assert_eq!(ui.operators.len(),4);
  assert_eq!(ui.operators[2].direction,Some(0));
  assert_eq!((ui.min_rows,ui.max_rows),(3,5));}
 #[test]fn no_type_no_swatch(){
  let row=draw_item_in_list(0,"A",false,[1.0;4],-1);
  assert!(row.color.is_none());assert!(!row.is_active);
  assert!(!draw_active_item_props(-1,3));
  assert!(draw_active_item_props(0,3));}
}
