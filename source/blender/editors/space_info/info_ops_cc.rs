//! Rust equivalent of `source/blender/editors/space_info/info_ops.cc` (write-only conversion).

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_info/info_ops.cc";

pub const ORIGINAL_LINES: u32 = 694;

pub const STATUS: &str = "written-partial: real packed-file/filesystem and library data-block mutation omitted; operator table, enums and state logic modelled";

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

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef {
idname: "FILE_OT_pack_libraries", name: "Pack Linked Libraries", description: "Store all data-blocks linked from other .blend files in the current .blend file.", flag: REG_UNDO, poll: "default", properties: &[]
}
,
    OperatorDef {
idname: "FILE_OT_unpack_libraries", name: "Unpack Linked Libraries", description: "Restore all packed linked data-blocks to their original locations", flag: REG_UNDO, poll: "default", properties: &[]
}
,
    OperatorDef {
idname: "FILE_OT_autopack_toggle", name: "Automatically Pack Resources", description: "Automatically pack all external files into the .blend file", flag: REG_UNDO, poll: "default", properties: &["method"]
}
,
    OperatorDef {
idname: "FILE_OT_pack_all", name: "Pack Resources", description: "Pack all used external files into this .blend", flag: REG_UNDO, poll: "default", properties: &[]
}
,
    OperatorDef {
idname: "FILE_OT_unpack_all", name: "Unpack Resources", description: "Unpack all files packed into this .blend to external ones", flag: REG_UNDO, poll: "default", properties: &["method"]
}
,
    OperatorDef {
idname: "FILE_OT_unpack_item", name: "Unpack Item", description: "Unpack this file to an external file", flag: OPTYPE_UNDO, poll: "default", properties: &["method", "id_name", "id_type"]
}
,
    OperatorDef {
idname: "FILE_OT_make_paths_relative", name: "Make Paths Relative", description: "Make all paths to external files relative to current .blend", flag: REG_UNDO, poll: "default", properties: &[]
}
,
    OperatorDef {
idname: "FILE_OT_make_paths_absolute", name: "Make Paths Absolute", description: "Make all paths to external files absolute", flag: REG_UNDO, poll: "default", properties: &[]
}
,
    OperatorDef {
idname: "FILE_OT_report_missing_files", name: "Report Missing Files", description: "Report all missing external files", flag: 0, poll: "default", properties: &[]
}
,
    OperatorDef {
idname: "FILE_OT_find_missing_files", name: "Find Missing Files", description: "Try to find missing external files", flag: REG_UNDO, poll: "default", properties: &["directory", "find_all"]
}
,
    OperatorDef {
idname: "INFO_OT_reports_display_update", name: "Update Reports Display", description: "Update the display of reports in Blender UI (internal use)", flag: 0, poll: "default", properties: &[]
}
,
];

pub const INFO_TIMEOUT: f32 = 5.0;
pub const ERROR_TIMEOUT: f32 = 10.0;
pub const FLASH_TIMEOUT: f32 = 1.0;
pub const COLLAPSE_TIMEOUT: f32 = 0.25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)] pub enum PfFileStatus {
WriteOriginal=3, WriteLocal=4, UseLocal=5, UseOriginal=6, Keep=7, Remove=8, Ask=10
}

impl PfFileStatus {
pub fn identifier(self)->&'static str{
match self{
Self::WriteOriginal=>"WRITE_ORIGINAL",Self::WriteLocal=>"WRITE_LOCAL",Self::UseLocal=>"USE_LOCAL",Self::UseOriginal=>"USE_ORIGINAL",Self::Keep=>"KEEP",Self::Remove=>"REMOVE",Self::Ask=>"ASK"
}

}

}

pub const UNPACK_METHODS: &[(PfFileStatus,&str,&str)] = &[(PfFileStatus::UseLocal,"USE_LOCAL","Use files in current directory (create when necessary)"),(PfFileStatus::WriteLocal,"WRITE_LOCAL","Write files to current directory (overwrite existing files)"),(PfFileStatus::UseOriginal,"USE_ORIGINAL","Use files in original location (create when necessary)"),(PfFileStatus::WriteOriginal,"WRITE_ORIGINAL","Write files to original location (overwrite existing files)"),(PfFileStatus::Keep,"KEEP","Disable auto-pack, keep all packed files"),(PfFileStatus::Remove,"REMOVE","Remove Pack"),(PfFileStatus::Ask,"ASK","Ask for each file")];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PackedState {
pub auto_pack: bool, pub packed_files: Vec<String>, pub linked_libraries_packed: bool, pub paths_relative: bool, pub missing_files: Vec<String>
}

impl PackedState {

    pub fn pack_all(&mut self, external:&[String])->usize{
let mut n=0;
for f in external{
if !self.packed_files.contains(f){
self.packed_files.push(f.clone());
n+=1;

}

}
n
}

    pub fn unpack_all(&mut self, method:PfFileStatus)->usize{
match method{
PfFileStatus::Keep=>0,PfFileStatus::Ask=>self.packed_files.len(),_=>{
let n=self.packed_files.len();
self.packed_files.clear();
self.auto_pack=false;
n
}

}

}

    pub fn autopack_toggle(&mut self, method:PfFileStatus){
if self.auto_pack {
self.unpack_all(method);

}
else {
self.auto_pack=true;

}

}

    pub fn unpack_item(&mut self, id_name:&str, method:PfFileStatus)->bool{
if method==PfFileStatus::Keep {
return false;

}
let before=self.packed_files.len();
self.packed_files.retain(|f| f!=id_name);
self.packed_files.len()!=before
}

    pub fn make_paths(&mut self, relative:bool, blend_saved:bool)->bool{
if relative && !blend_saved {
return false;

}
self.paths_relative=relative;
true
}

    pub fn report_missing(&self)->Vec<String>{
self.missing_files.clone()
}

    pub fn find_missing(&mut self, found:&[String])->usize{
let before=self.missing_files.len();
self.missing_files.retain(|f| !found.contains(f));
before-self.missing_files.len()
}

}

pub fn reports_display_timeout(has_error:bool,elapsed:f32)->bool{
elapsed >= if has_error {
ERROR_TIMEOUT
}
else {
INFO_TIMEOUT
}

}

#[cfg(test)] mod tests{
use super::*;
#[test]fn ops_and_pack(){
assert_eq!(OPERATORS.len(),11);
assert_eq!(find_operator(OPERATORS,"FILE_OT_pack_all").unwrap().flag,REG_UNDO);
let mut s=PackedState::default();
assert_eq!(s.pack_all(&["a.png".into(),"a.png".into()]),1);
assert_eq!(s.unpack_all(PfFileStatus::UseLocal),1);
assert!(!s.make_paths(true,false));

}

}
