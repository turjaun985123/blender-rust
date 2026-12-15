//! Rust conversion of upstream Blender file `source/blender/nodes/NOD_node_extra_info.hh`.
//!
//! Extra-info row types modelled over local stand-ins; no upstream code copied. Self-contained: this file does not depend on sibling
//! conversions; external systems are modelled with local stand-ins.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_node_extra_info.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 37;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: UI button/tooltip callbacks modelled as data, not executed";

/// One row of extra information shown in a node.
#[derive(Clone,Debug,PartialEq)]
pub struct NodeExtraInfoRow{
 pub text:String,pub icon:i32,pub tooltip:String,
 pub execute_action:Option<String>,
}
impl NodeExtraInfoRow{
 pub fn new(text:&str)->Self{Self{text:text.to_string(),icon:0,
  tooltip:String::new(),execute_action:None}}
 pub fn with_icon(mut self,icon:i32)->Self{self.icon=icon;self}
 pub fn with_tooltip(mut self,tooltip:&str)->Self{self.tooltip=tooltip.to_string();self}
 pub fn with_action(mut self,action:&str)->Self{self.execute_action=Some(action.to_string());self}
 pub fn is_clickable(&self)->bool{self.execute_action.is_some()}
}
/// Parameters handed to a node's extra-info callback.
#[derive(Clone,Debug,Default)]
pub struct NodeExtraInfoParams{
 pub rows:Vec<NodeExtraInfoRow>,
 pub tree_name:String,pub node_name:String,
}
impl NodeExtraInfoParams{
 pub fn new(tree_name:&str,node_name:&str)->Self{Self{rows:Vec::new(),
  tree_name:tree_name.to_string(),node_name:node_name.to_string()}}
 pub fn add_row(&mut self,row:NodeExtraInfoRow){self.rows.push(row);}
 pub fn add_text(&mut self,text:&str){self.rows.push(NodeExtraInfoRow::new(text));}
}
#[cfg(test)]
mod tests{use super::*;
 #[test]fn rows_accumulate(){
  let mut p=NodeExtraInfoParams::new("Geometry Nodes","Group Input");
  p.add_text("3 inputs");
  p.add_row(NodeExtraInfoRow::new("Open").with_action("open_group"));
  assert_eq!(p.rows.len(),2);
  assert!(!p.rows[0].is_clickable());assert!(p.rows[1].is_clickable());}
 #[test]fn defaults(){let r=NodeExtraInfoRow::new("x");
  assert_eq!(r.icon,0);assert!(r.tooltip.is_empty());}
}
