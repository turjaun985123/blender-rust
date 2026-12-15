//! Rust port of upstream `source/blender/blenkernel/intern/blender_copybuffer.cc` (commit 7d892b4e).
//! Self-contained model of the original logic; no verbatim C++.
//! Omissions (if any) are named in `STATUS` / module docs.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/blender_copybuffer.cc";
pub const ORIGINAL_LINES: u32 = 143;
pub const STATUS: &str = "written-partial: blendfile link/append modelled over ID records; depsgraph/colour-management hooks recorded as steps";

use std::collections::HashSet;
pub const FLAG_APPEND_RECURSIVE:i32=1<<0;
#[derive(Clone, Debug, PartialEq)]
pub struct IdRecord{
    pub id_type:String,pub name:String,pub library:Option<String>,
    pub pre_existing:bool,pub clipboard_mark:bool,pub selected:bool,
    pub loose:bool,pub in_active_collection:bool,
}
impl IdRecord{
    pub fn new(id_type:&str,name:&str)->Self{Self{id_type:id_type.into(),name:name.into(),
        library:None,pre_existing:false,clipboard_mark:false,selected:false,
        loose:false,in_active_collection:false}}
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Main{pub ids:Vec<IdRecord>,pub filepath:String,pub steps:Vec<&'static str>}
impl Main{
    pub fn tag_all_pre_existing(&mut self,value:bool){for id in &mut self.ids{id.pre_existing=value;}}
    pub fn clear_clipboard_marks(&mut self){for id in &mut self.ids{id.clipboard_mark=false;}}
    pub fn deselect_all(&mut self){for id in &mut self.ids{id.selected=false;}}
}
#[derive(Clone, Debug, Default)]
pub struct CopyBufferFile{pub path:String,pub ids:Vec<IdRecord>}
pub const LINK_APPEND_INVALID:i32=-1;
fn id_type_mask_allows(mask:u64,id_type:&str)->bool{
    if mask==u64::MAX{return true;}
    // Two-char type code folded into a bit position (model of ID-type mask).
    let b=id_type.as_bytes();
    if b.len()<2{return false;}
    let bit=((b[0] as u64)*31+(b[1] as u64))%64;
    mask&(1u64<<bit)!=0
}
pub fn id_type_mask_for(types:&[&str])->u64{
    let mut mask=0u64;
    for t in types{let b=t.as_bytes();if b.len()>=2{mask|=1u64<<(((b[0] as u64)*31+(b[1] as u64))%64);}}
    mask
}
struct LinkAppendContext{source:CopyBufferFile,allow_local_references:bool,selected:Vec<IdRecord>}
impl LinkAppendContext{
    fn add_items_from_library(&mut self,id_types_mask:u64)->i32{
        if self.source.path.is_empty(){return LINK_APPEND_INVALID;}
        self.selected=self.source.ids.iter()
            .filter(|id|id_type_mask_allows(id_types_mask,&id.id_type)).cloned().collect();
        self.selected.len() as i32
    }
}
fn copybuffer_append(ctx:&mut LinkAppendContext,bmain:&mut Main){
    bmain.tag_all_pre_existing(true);
    ctx.allow_local_references=true;
    bmain.steps.push("link_append_init_done");
    // Link: external IDs stay linked; then append makes local copies.
    bmain.steps.push("link");
    bmain.steps.push("lib_objects_recalc");
    bmain.steps.push("colormanagement_check");
    for mut id in ctx.selected.drain(..){
        if id.library.is_none(){
            // Appended local ID: uniquify against pre-existing names.
            if bmain.ids.iter().any(|x|x.id_type==id.id_type&&x.name==id.name){
                for n in 1..{let c=format!("{}.{:03}",id.name,n);
                    if !bmain.ids.iter().any(|x|x.id_type==id.id_type&&x.name==c){id.name=c;break;}}
            }
        }
        id.pre_existing=false;
        bmain.ids.push(id);
    }
    bmain.steps.push("append");
    // Instantiate loose data into the active collection.
    for id in &mut bmain.ids{ if id.loose&&!id.pre_existing{id.in_active_collection=true;} }
    bmain.steps.push("instantiate_loose");
    bmain.steps.push("link_append_finalize");
    bmain.tag_all_pre_existing(false);
    bmain.steps.push("depsgraph_relations_update");
}
/// Read copy-buffer into a fresh Main (external data remains linked).
pub fn copybuffer_read(reference:&Main,source:CopyBufferFile,id_types_mask:u64)->Option<Main>{
    let mut bmain_src=Main{filepath:reference.filepath.clone(),..Main::default()};
    let mut ctx=LinkAppendContext{source,allow_local_references:false,selected:Vec::new()};
    if ctx.add_items_from_library(id_types_mask)==LINK_APPEND_INVALID{return None;}
    copybuffer_append(&mut ctx,&mut bmain_src);
    Some(bmain_src)
}
/// Paste into the current Main; returns number pasted (0 on failure).
pub fn copybuffer_paste(bmain:&mut Main,source:CopyBufferFile,flag:i32,id_types_mask:u64)->i32{
    debug_assert!(flag&FLAG_APPEND_RECURSIVE==0,"no recursive append for copybuffer");
    let mut ctx=LinkAppendContext{source,allow_local_references:false,selected:Vec::new()};
    let num_pasted=ctx.add_items_from_library(id_types_mask);
    if num_pasted==LINK_APPEND_INVALID{return 0;}
    bmain.deselect_all();
    copybuffer_append(&mut ctx,bmain);
    bmain.clear_clipboard_marks();
    num_pasted
}
pub fn pasted_names(bmain:&Main)->HashSet<String>{
    bmain.ids.iter().filter(|i|!i.pre_existing).map(|i|i.name.clone()).collect()
}
#[cfg(test)] mod tests{ use super::*;
 #[test] fn paste_flow(){
   let mut main=Main::default();
   main.ids.push(IdRecord::new("OB","Cube"));
   let mut loose=IdRecord::new("OB","Cube");loose.loose=true;loose.clipboard_mark=true;
   let source=CopyBufferFile{path:"/tmp/copybuffer.blend".into(),ids:vec![loose,IdRecord::new("MA","Mat")]};
   let pasted=copybuffer_paste(&mut main,source,0,id_type_mask_for(&["OB"]));
   assert_eq!(pasted,1);
   assert_eq!(main.ids.len(),2);
   assert_eq!(main.ids[1].name,"Cube.001");
   assert!(main.ids[1].in_active_collection);
   assert!(!main.ids[1].clipboard_mark);
   assert!(main.steps.contains(&"depsgraph_relations_update"));
 }
}
