//! Simple exporter over selected depsgraph instances.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Depsgraph.6.py";
pub const ORIGINAL_LINES: u32 = 68;
pub const STATUS: &str = "written-partial: bpy depsgraph instances/to_mesh (exporter logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Instance{ pub name:String,
    pub parent_selected:Option<bool>, pub object_selected:bool,
    pub verts_evaluated:Option<usize>, pub verts_original:Option<usize>,
    pub matrix_world:String }
pub const BL_IDNAME:&str="object.simple_exporter";
pub fn is_from_selected(inst:&Instance)->bool{
    inst.parent_selected.unwrap_or(inst.object_selected) }
pub fn create_mesh(inst:&Instance,apply_modifiers:bool)->Option<usize>{
    if apply_modifiers{inst.verts_evaluated}else{inst.verts_original} }
pub fn execute(instances:&[Instance],apply_modifiers:bool)->(&'static str,Vec<String>){
    let mut lines=Vec::new();
    for inst in instances{
        if !is_from_selected(inst){ continue; }
        if let Some(verts)=create_mesh(inst,apply_modifiers){
            lines.push(format!("Exporting mesh with {verts} vertices at {}",inst.matrix_world));
            lines.push("to_mesh_clear".into()); } }
    ("FINISHED",lines) }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn exporter(){ let inst=vec![
        Instance{name:"A".into(),parent_selected:Some(true),object_selected:false,
            verts_evaluated:Some(8),verts_original:Some(4),matrix_world:"I".into()},
        Instance{name:"B".into(),parent_selected:None,object_selected:false,
            verts_evaluated:Some(8),verts_original:Some(4),matrix_world:"I".into()},
        Instance{name:"C".into(),parent_selected:None,object_selected:true,
            verts_evaluated:None,verts_original:None,matrix_world:"I".into()}];
        let lines=execute(&inst,true).1; assert_eq!(lines.len(),2);
        assert!(lines[0].contains("8 vertices")); } }
