//! Rust equivalent of `source/blender/editors/space_info/info_report.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/info_report.cc";

pub const ORIGINAL_LINES: u32 = 405;

pub const STATUS: &str = "written-partial: clipboard and operator replay execution omitted; operator table and selection logic modelled";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef {
pub idname: &'static str, pub name: &'static str, pub description: &'static str, pub flag: u32, pub poll: &'static str, pub properties: &'static [&'static str]
}

pub const OPTYPE_REGISTER: u32 = 1 << 0;

pub const OPTYPE_UNDO: u32 = 1 << 1;

pub const REG_UNDO: u32 = OPTYPE_REGISTER | OPTYPE_UNDO;

pub fn find_operator<'a>(ops: &'a [OperatorDef], idname: &str) -> Option<&'a OperatorDef> {
ops.iter().find(|o| o.idname == idname)
}

pub const RPT_DEBUG: i32 = 1<<0;
pub const RPT_INFO: i32 = 1<<1;
pub const RPT_OPERATOR: i32 = 1<<2;

pub const RPT_PROPERTY: i32 = 1<<3;
pub const RPT_WARNING: i32 = 1<<4;
pub const RPT_ERROR: i32 = 1<<5;

pub const RPT_ERROR_INVALID_INPUT: i32 = 1<<6;
pub const RPT_ERROR_INVALID_CONTEXT: i32 = 1<<7;
pub const RPT_ERROR_OUT_OF_MEMORY: i32 = 1<<8;

pub const RPT_ERROR_ALL: i32 = RPT_ERROR|RPT_ERROR_INVALID_INPUT|RPT_ERROR_INVALID_CONTEXT|RPT_ERROR_OUT_OF_MEMORY;

#[derive(Clone, Debug, PartialEq)]
pub struct Report {
pub kind: i32, pub message: String, pub selected: bool, pub operator_idname: Option<String>
}

impl Report {
pub fn new(kind:i32,message:&str)->Self{
Self{
kind,message:message.to_string(),selected:false,operator_idname:None
}

}

}

pub fn report_mask(rpt_mask: i8) -> i32 {
if rpt_mask==0 {
RPT_INFO|RPT_OPERATOR|RPT_PROPERTY|RPT_WARNING|RPT_ERROR_ALL
}
else {
i32::from(rpt_mask)
}

}

pub fn visible_reports<'a>(reports:&'a [Report],mask:i32)->Vec<&'a Report>{
reports.iter().filter(|r| r.kind & mask != 0).collect()
}

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
idname: "INFO_OT_report_replay", name: "Replay Operators", description: "Replay selected reports", flag: 0, poll: "ED_operator_info_active", properties: &[]
}
,
    OperatorDef {
idname: "INFO_OT_select_pick", name: "Select Report", description: "Select reports by index", flag: 0, poll: "ED_operator_region_info_active", properties: &["report_index", "extend"]
}
,
    OperatorDef {
idname: "INFO_OT_select_all", name: "(De)select All", description: "Change selection of all visible reports", flag: 0, poll: "ED_operator_info_active", properties: &["action"]
}
,
    OperatorDef {
idname: "INFO_OT_select_box", name: "Box Select", description: "Toggle box selection", flag: 0, poll: "ED_operator_region_info_active", properties: &["xmin", "xmax", "ymin", "ymax", "mode"]
}
,
    OperatorDef {
idname: "INFO_OT_report_delete", name: "Delete Reports", description: "Delete selected reports", flag: 0, poll: "ED_operator_info_active", properties: &["confirm"]
}
,
    OperatorDef {
idname: "INFO_OT_report_copy", name: "Copy Reports to Clipboard", description: "Copy selected reports to clipboard", flag: 0, poll: "ED_operator_info_active", properties: &[]
}
,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum SelectAction {
Select, Deselect, Toggle, Invert
}

pub fn reports_select_all(reports:&mut [Report],mask:i32,action:SelectAction){

    let any_unselected=reports.iter().any(|r| r.kind & mask!=0 && !r.selected);

    for r in reports.iter_mut(){
if r.kind & mask==0 {
continue;

}
r.selected=match action{
SelectAction::Select=>true,SelectAction::Deselect=>false,SelectAction::Toggle=>any_unselected,SelectAction::Invert=>!r.selected
}
;

}

}

pub fn select_pick(reports:&mut [Report],index:usize,extend:bool)->bool{
if index>=reports.len(){
return false;

}
if !extend{
for r in reports.iter_mut(){
r.selected=false;

}

}
reports[index].selected=true;
true
}

pub fn box_select(reports:&mut [Report],mask:i32,first:usize,last:usize,subtract:bool)->usize{
let (a,b)=(first.min(last),first.max(last));
let mut n=0;
for (i,r) in reports.iter_mut().enumerate(){
if i>=a&&i<=b&&r.kind&mask!=0{
r.selected=!subtract;
n+=1;

}

}
n
}

pub fn delete_selected(reports:&mut Vec<Report>)->usize{
let before=reports.len();
reports.retain(|r|!r.selected);
before-reports.len()
}

pub fn copy_selected(reports:&[Report])->String{
reports.iter().filter(|r|r.selected).map(|r|r.message.as_str()).collect::<Vec<_>>().join("\n")
}

pub fn replayable(reports:&[Report])->Vec<String>{
reports.iter().filter(|r|r.selected).filter_map(|r|r.operator_idname.clone()).collect()
}

#[cfg(test)] mod tests{
use super::*;
#[test]fn selection(){
let mut r=vec![Report::new(RPT_INFO,"a"),Report::new(RPT_ERROR,"b")];
reports_select_all(&mut r,report_mask(0),SelectAction::Toggle);
assert!(r.iter().all(|x|x.selected));
assert_eq!(copy_selected(&r),"a\nb");
assert_eq!(delete_selected(&mut r),2);
assert_eq!(OPERATORS.len(),6);

}

}
