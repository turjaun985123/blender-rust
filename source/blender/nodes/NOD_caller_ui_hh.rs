//! Rust mirror of `source/blender/nodes/NOD_caller_ui.hh` (upstream 7d892b4e).
//! Node definitions / execution logic over local stand-in types; no copied C++.
pub const ORIGINAL_PATH: &str = "source/blender/nodes/NOD_caller_ui.hh";
pub const ORIGINAL_LINES: u32 = 75;
pub const STATUS: &str = "written-partial: actual UI layout drawing omitted, visibility/active/draw-plan logic kept";

#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum ClosureSocketValueType{Float,Vector,Color}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct InterfaceSocket{pub name:String,pub identifier:String,pub panel:Option<String>}
#[derive(Clone,Debug,PartialEq,Eq)] pub struct InterfacePanel{pub name:String,pub sockets:Vec<InterfaceSocket>,pub children:Vec<InterfacePanel>}
#[derive(Clone,Debug,PartialEq,Eq)] pub enum DrawCmd{Panel(String),Property{identifier:String,parent:Option<String>},ClosureValue{prop:String,preview:bool},ClosurePanel{label:String,expanded:bool}}
pub fn draw_interface_panel_content(panel:&InterfacePanel,visible:&dyn Fn(&InterfaceSocket)->bool,
 active:&dyn Fn(&InterfaceSocket)->bool,skip_first:bool,parent:Option<&str>)->Vec<DrawCmd>{
 let mut out=vec![];
 for (i,s) in panel.sockets.iter().enumerate(){
  if skip_first&&i==0{continue;} if !visible(s){continue;}
  let _=active(s); out.push(DrawCmd::Property{identifier:s.identifier.clone(),parent:parent.map(str::to_string)}); }
 for c in &panel.children{out.push(DrawCmd::Panel(c.name.clone()));
  out.extend(draw_interface_panel_content(c,visible,active,false,Some(&panel.name)));} out }
pub fn draw_interface_panel_as_panel(panel:&InterfacePanel,visible:&dyn Fn(&InterfaceSocket)->bool,
 active:&dyn Fn(&InterfaceSocket)->bool)->Vec<DrawCmd>{
 let mut v=vec![DrawCmd::Panel(panel.name.clone())];
 v.extend(draw_interface_panel_content(panel,visible,active,false,None));v }
pub fn draw_builtin_closure_value(_t:ClosureSocketValueType,preview:bool,expanded_prop:&str)->DrawCmd{
 DrawCmd::ClosureValue{prop:expanded_prop.into(),preview} }
pub fn draw_builtin_closure_value_panel(label:&str,always_expanded:bool,optional_label:bool)->DrawCmd{
 DrawCmd::ClosurePanel{label:if optional_label&&label.is_empty(){"Closure".into()}else{label.into()},expanded:always_expanded} }
pub const DEFAULT_CURVE_MAPPING_NAME:&str="curve_mapping"; pub const DEFAULT_COLOR_RAMP_NAME:&str="color_ramp";
#[cfg(test)] mod tests{use super::*;#[test]fn plan(){
 let p=InterfacePanel{name:"P".into(),sockets:vec![InterfaceSocket{name:"A".into(),identifier:"a".into(),panel:None}],children:vec![]};
 assert_eq!(draw_interface_panel_as_panel(&p,&|_|true,&|_|true).len(),2);
 assert_eq!(draw_interface_panel_content(&p,&|_|true,&|_|true,true,None).len(),0);}}
