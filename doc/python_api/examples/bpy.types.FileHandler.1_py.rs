//! FileHandler importing a single .txt as text object.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.FileHandler.1.py";
pub const ORIGINAL_LINES: u32 = 81;
pub const STATUS: &str = "written-partial: bpy Operator/FileHandler registration, file reading and scene linking (poll/execute/invoke logic)";
#[derive(Clone,Debug,Default,PartialEq)] pub struct CurveTextImport{ pub filepath:String }
pub const BL_IDNAME:&str="curve.text_import";
pub const FILEPATH_PROP:&str="StringProperty(subtype=FILE_PATH, options={SKIP_SAVE})";
impl CurveTextImport{
    pub fn poll(area_type:Option<&str>)->bool{ area_type==Some("VIEW_3D") }
    pub fn execute(&self,file_contents:Option<&str>)->(&'static str,Option<String>){
        if self.filepath.is_empty() || !self.filepath.ends_with(".txt"){
            return ("CANCELLED",None); }
        match file_contents{ Some(text)=>("FINISHED",Some(text.to_string())),
            None=>("CANCELLED",None) } }
    pub fn invoke(&self)->&'static str{
        if self.filepath.is_empty(){"RUNNING_MODAL"}else{"EXECUTE"} } }
#[derive(Clone,Copy,Debug,PartialEq)] pub struct FileHandler{ pub bl_idname:&'static str,
    pub bl_import_operator:&'static str, pub bl_file_extensions:&'static str }
pub const HANDLER:FileHandler=FileHandler{bl_idname:"CURVE_FH_text_import",
    bl_import_operator:"curve.text_import",bl_file_extensions:".txt"};
pub fn poll_drop(area_type:Option<&str>)->bool{ CurveTextImport::poll(area_type) }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn import_logic(){ assert!(poll_drop(Some("VIEW_3D")));
        let op=CurveTextImport{filepath:"a.txt".into()};
        assert_eq!(op.execute(Some("hi")),("FINISHED",Some("hi".to_string())));
        assert_eq!(CurveTextImport::default().invoke(),"RUNNING_MODAL");
        assert_eq!(CurveTextImport{filepath:"a.png".into()}.execute(Some("x")).0,"CANCELLED"); } }
