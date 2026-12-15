//! FileHandler importing multiple .txt as shader script nodes.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.FileHandler.2.py";
pub const ORIGINAL_LINES: u32 = 109;
pub const STATUS: &str = "written-partial: bpy Operator/ImportHelper/FileHandler and node creation (poll/execute layout logic)";
#[derive(Clone,Debug,Default,PartialEq)] pub struct ShaderScriptImport{
    pub directory:String, pub files:Vec<String>, pub set_label:bool }
pub const BL_IDNAME:&str="shader.script_import";
#[derive(Clone,Copy,Debug,PartialEq)] pub struct Context{ pub region_type:Option<&'static str>,
    pub area_ui_type:Option<&'static str>, pub object_type:Option<&'static str>,
    pub has_material:bool }
impl ShaderScriptImport{
    pub fn poll(ctx:&Context)->bool{
        ctx.region_type==Some("WINDOW") && ctx.area_ui_type==Some("ShaderNodeTree")
            && ctx.object_type==Some("MESH") && ctx.has_material }
    pub fn execute(&self)->(&'static str,Vec<ScriptNode>){
        if self.directory.is_empty(){ return ("CANCELLED",vec![]); }
        let (mut x,mut y)=(0.0f64,0.0f64); let mut nodes=Vec::new();
        for name in &self.files{
            if name.ends_with(".txt"){
                nodes.push(ScriptNode{filepath:format!("{}/{}",self.directory,name),
                    mode:"EXTERNAL",location:(x,y),
                    label:if self.set_label{Some(name.clone())}else{None}});
                x+=20.0; y-=20.0; } }
        ("FINISHED",nodes) }
    pub fn invoke(&self)->&'static str{ "invoke_popup" } }
#[derive(Clone,Debug,PartialEq)] pub struct ScriptNode{ pub filepath:String,
    pub mode:&'static str, pub location:(f64,f64), pub label:Option<String> }
pub const HANDLER:(&str,&str,&str)=("SHADER_FH_script_import","shader.script_import",".txt");
pub fn poll_drop(ctx:&Context)->bool{
    ctx.region_type==Some("WINDOW") && ctx.area_ui_type==Some("ShaderNodeTree") }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn multi_import(){ let op=ShaderScriptImport{directory:"/tmp".into(),
        files:vec!["a.txt".into(),"b.png".into(),"c.txt".into()],set_label:true};
        let (result,nodes)=op.execute(); assert_eq!(result,"FINISHED");
        assert_eq!(nodes.len(),2); assert_eq!(nodes[1].location,(20.0,-20.0));
        assert_eq!(nodes[0].label.as_deref(),Some("a.txt"));
        assert_eq!(ShaderScriptImport::default().execute().0,"CANCELLED"); } }
