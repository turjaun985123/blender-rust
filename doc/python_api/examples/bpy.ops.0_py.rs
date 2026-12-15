//! Calling operators, return sets, poll and error reports.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.ops.0.py";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written-partial: bpy.ops operator execution (call/poll/result logic over stand-ins)";
#[derive(Clone,Copy,Debug,PartialEq,Eq)] pub enum OpResult{ RunningModal, Cancelled, Finished, PassThrough }
pub const RESULT_NAMES:[&str;4]=["RUNNING_MODAL","CANCELLED","FINISHED","PASS_THROUGH"];
#[derive(Clone,Debug,PartialEq)] pub struct OpCall{ pub idname:String, pub kwargs:Vec<(String,String)> }
pub fn subdivide_call()->OpCall{ OpCall{idname:"mesh.subdivide".into(),
    kwargs:vec![("number_cuts".into(),"3".into()),("smoothness".into(),"0.5".into())]} }
/// Error reports raise even on FINISHED; cancelled without errors is silent.
pub fn outcome(result:OpResult,error_reports:&[&str])->Result<OpResult,String>{
    if error_reports.is_empty(){Ok(result)}else{Err(error_reports.join("\n"))} }
pub fn mode_set_if_poll(poll_ok:bool)->Option<OpCall>{
    if poll_ok{Some(OpCall{idname:"object.mode_set".into(),
        kwargs:vec![("mode".into(),"EDIT".into())]})}else{None} }
pub const POSITIONAL_ARGS:[(&str,&str);2]=[("execution_context","str enum"),("undo","bool")];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn calls_and_outcomes(){ assert_eq!(subdivide_call().kwargs.len(),2);
        assert!(mode_set_if_poll(false).is_none());
        assert_eq!(outcome(OpResult::Cancelled,&[]),Ok(OpResult::Cancelled));
        assert!(outcome(OpResult::Finished,&["boom"]).is_err()); } }
