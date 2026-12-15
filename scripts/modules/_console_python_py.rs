//! Python console for Blender's console space.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_console_python.py";
pub const ORIGINAL_LINES: u32 = 368;
pub const STATUS: &str = "written-partial: bpy console operators, InteractiveConsole and intellisense omitted; prompts, scrollback/copy-as-script/banner logic and console registry semantics ported over stand-ins";

use std::collections::HashMap;
pub const ALL_EXPORTS:&[&str]=&["autocomplete","banner","execute","language_id"];
pub const LANGUAGE_ID:&str="python";
pub const PROMPT:&str=">>> ";
pub const PROMPT_MULTI:&str="... ";
pub const NAMESPACE_SEED:&[&str]=&["__builtins__","bpy","C = bpy.context","D = bpy.data",
 "from mathutils import *","from math import *"];
#[derive(Clone,Debug,PartialEq)] pub struct ScrollbackLine{pub text:String,pub text_type:String}
pub fn add_scrollback(text:&str,text_type:&str)->Vec<ScrollbackLine>{
 text.split('\n').map(|line|ScrollbackLine{text:line.into(),text_type:text_type.into()}).collect()}
pub fn replace_help(namespace:&mut HashMap<String,String>){
 namespace.insert("help".into(),"plainpager help (no bold, no getline)".into());}
#[derive(Clone,Debug,Default)] pub struct ConsoleState{pub namespace:HashMap<String,String>,
 pub buffer:Vec<String>}
#[derive(Default)] pub struct ConsoleRegistry{consoles:HashMap<u64,ConsoleState>,
 namespace_hash:u64}
impl ConsoleRegistry{
 pub fn new()->Self{Self::default()}
 /// Per-console state; cleared when the window-manager hash changes (new file).
 pub fn get_console(&mut self,console_id:u64,window_manager_hash:u64)->&mut ConsoleState{
  if self.namespace_hash!=window_manager_hash{
   self.namespace_hash=window_manager_hash;self.consoles.clear();}
  self.consoles.entry(console_id).or_insert_with(||{
   let mut ns=HashMap::new();replace_help(&mut ns);
   ConsoleState{namespace:ns,buffer:Vec::new()}})}
 pub fn len(&self)->usize{self.consoles.len()}}
#[derive(Clone,Debug,PartialEq)] pub struct ExecuteOutcome{pub status:&'static str,
 pub prompt:String,pub indent:String,pub scrollback:Vec<ScrollbackLine>}
/// `push` stand-in returns whether more input is needed (multiline).
pub fn execute<F:FnMut(&str)->bool>(history_last:Option<&str>,is_interactive:bool,
 mut push:F,stdout:&str,stderr:&str)->ExecuteOutcome{
 let Some(line)=history_last else{
  return ExecuteOutcome{status:"CANCELLED",prompt:PROMPT.into(),indent:String::new(),
   scrollback:Vec::new()};};
 let line_exec=if line.trim().is_empty(){"\n"}else{line};
 let is_multiline=push(line_exec);
 let mut scrollback=vec![ScrollbackLine{text:format!("{PROMPT}{line}"),text_type:"INPUT".into()}];
 let (prompt,indent)=if is_multiline{
   let indent=if is_interactive{
     let mut ind=line[..line.len()-line.trim_start().len()].to_string();
     if line.trim_end().ends_with(':'){ind.push_str("    ");}
     ind}else{String::new()};
   (PROMPT_MULTI.to_string(),indent)}
  else{(PROMPT.to_string(),String::new())};
 if !stdout.is_empty(){scrollback.extend(add_scrollback(stdout,"OUTPUT"));}
 if !stderr.is_empty(){scrollback.extend(add_scrollback(stderr,"ERROR"));}
 ExecuteOutcome{status:"FINISHED",prompt,indent,scrollback}}
#[derive(Clone,Debug,PartialEq)] pub struct AutocompleteOutcome{pub status:&'static str,
 pub body:String,pub cursor:usize,pub scrollback:Vec<ScrollbackLine>}
pub fn autocomplete<F:Fn(&str,usize)->(String,usize,String)>(
 history_last:Option<(&str,usize)>,expand:F)->AutocompleteOutcome{
 let Some((line,cursor))=history_last else{
  return AutocompleteOutcome{status:"CANCELLED",body:String::new(),cursor:0,scrollback:Vec::new()};};
 let (body,new_cursor,scrollback_text)=expand(line,cursor);
 let mut scrollback=Vec::new();
 if !scrollback_text.is_empty(){
  scrollback.push(ScrollbackLine{text:format!("{PROMPT}{body}"),text_type:"INPUT".into()});
  scrollback.extend(add_scrollback(&scrollback_text,"INFO"));}
 AutocompleteOutcome{status:"FINISHED",body,cursor:new_cursor,scrollback}}
pub const COPY_AS_SCRIPT_HEADER:&[&str]=&["import bpy","from bpy import data as D",
 "from bpy import context as C","from mathutils import *","from math import *",""];
pub fn copy_as_script(scrollback:&[ScrollbackLine])->String{
 let mut lines:Vec<String>=COPY_AS_SCRIPT_HEADER.iter().map(|s|s.to_string()).collect();
 for line in scrollback{
  let text=match line.text_type.as_str(){
   "INFO"=>continue, // ignore auto-completion
   "INPUT"=>line.text.strip_prefix(PROMPT)
     .or_else(||line.text.strip_prefix(PROMPT_MULTI))
     .unwrap_or(&line.text).to_string(),
   "OUTPUT"=>format!("#~ {}",line.text),
   "ERROR"=>format!("#! {}",line.text),
   _=>line.text.clone()};
  lines.push(text);}
 lines.join("\n")}
pub fn banner(python_version:&str)->Vec<ScrollbackLine>{
 let version=python_version.trim().replace('\n'," ");
 let message=[format!("PYTHON INTERACTIVE CONSOLE {version}"),String::new(),
  "Builtin Modules:       bpy, bpy.data, bpy.ops, bpy.props, bpy.types, bpy.context, bpy.utils, gpu, blf, mathutils".into(),
  "Convenience Imports:   from mathutils import *; from math import *".into(),
  "Convenience Variables: C = bpy.context, D = bpy.data".into(),String::new()];
 message.iter().flat_map(|l|add_scrollback(l,"INFO")).collect()}
#[cfg(test)] mod tests{use super::*;
 #[test] fn execute_multiline(){let o=execute(Some("if True:"),true,|_|true,"","");
  assert_eq!(o.prompt,PROMPT_MULTI);assert_eq!(o.indent,"    ");
  assert_eq!(execute(None,true,|_|false,"","").status,"CANCELLED");}
 #[test] fn copy_script(){let lines=vec![
   ScrollbackLine{text:">>> x=1".into(),text_type:"INPUT".into()},
   ScrollbackLine{text:"hint".into(),text_type:"INFO".into()},
   ScrollbackLine{text:"2".into(),text_type:"OUTPUT".into()}];
  let s=copy_as_script(&lines);assert!(s.contains("x=1"));assert!(s.contains("#~ 2"));
  assert!(!s.contains("hint"));}}
