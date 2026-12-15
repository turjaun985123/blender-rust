//! Shell console for Blender's console space.
//! Stand-ins replace bpy/Python runtime objects where noted; logic and data tables are ported.

pub const ORIGINAL_PATH: &str = "scripts/modules/_console_shell.py";
pub const ORIGINAL_LINES: u32 = 73;
pub const STATUS: &str = "written-partial: bpy console operators and subprocess omitted (command runner is a stand-in); prompt/scrollback logic ported";

pub const ALL_EXPORTS:&[&str]=&["autocomplete","banner","execute","language_id"];
pub const LANGUAGE_ID:&str="shell";
pub const PROMPT:&str="$ ";
#[derive(Clone,Debug,PartialEq)] pub struct ScrollbackLine{pub text:String,pub text_type:String}
pub fn add_scrollback(text:&str,text_type:&str)->Vec<ScrollbackLine>{
 text.split('\n').map(|line|ScrollbackLine{
  text:line.replace('\t',"    "),text_type:text_type.into()}).collect()}
/// Returns (status, scrollback); OUTPUT on zero exit, ERROR otherwise.
pub fn shell_run<F:Fn(&str)->(i32,String)>(text:&str,run:F)->Vec<ScrollbackLine>{
 let (val,output)=run(text);
 add_scrollback(&output,if val==0{"OUTPUT"}else{"ERROR"})}
#[derive(Clone,Debug,PartialEq)] pub struct ExecuteOutcome{pub status:&'static str,
 pub prompt:String,pub scrollback:Vec<ScrollbackLine>}
pub fn execute<F:Fn(&str)->(i32,String)>(history_last:Option<&str>,current_prompt:&str,
 cwd:&str,run:F)->ExecuteOutcome{
 let Some(line)=history_last else{
  return ExecuteOutcome{status:"CANCELLED",prompt:current_prompt.into(),scrollback:Vec::new()};};
 let mut scrollback=vec![ScrollbackLine{
  text:format!("{current_prompt}{line}"),text_type:"INPUT".into()}];
 scrollback.extend(shell_run(line,run));
 ExecuteOutcome{status:"FINISHED",prompt:format!("{cwd}{PROMPT}"),scrollback}}
pub fn autocomplete()->&'static str{"CANCELLED"} // TODO in original
pub fn banner<F:Fn(&str)->(i32,String)>(cwd:&str,run:F)->ExecuteOutcome{
 ExecuteOutcome{status:"FINISHED",prompt:format!("{cwd}{PROMPT}"),
  scrollback:shell_run("bash --version",run)}}
#[cfg(test)] mod tests{use super::*;
 #[test] fn shell(){let o=execute(Some("ls"),"$ ","/home",|_|(0,"a\tb".into()));
  assert_eq!(o.status,"FINISHED");assert_eq!(o.prompt,"/home$ ");
  assert_eq!(o.scrollback[1].text,"a    b");
  assert_eq!(autocomplete(),"CANCELLED");}}
