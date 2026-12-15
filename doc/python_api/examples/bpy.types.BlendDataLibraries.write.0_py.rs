//! Write data-blocks to a library blend file.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.BlendDataLibraries.write.0.py";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial: bpy.data.libraries.write (selection logic over stand-ins)";
pub const FILEPATH:&str="//new_library.blend";
#[derive(Clone,Debug,PartialEq)] pub struct WriteCall{ pub filepath:&'static str,
    pub blocks:Vec<String>, pub fake_user:bool }
pub fn write_selected(selected:&[String])->WriteCall{
    WriteCall{filepath:FILEPATH,blocks:selected.to_vec(),fake_user:false} }
pub fn write_capital_meshes(meshes:&[String])->WriteCall{
    WriteCall{filepath:FILEPATH,fake_user:true,blocks:meshes.iter()
        .filter(|m|m.chars().next().map(|c|c.is_uppercase()).unwrap_or(false))
        .cloned().collect()} }
pub fn write_materials_textures_node_groups(m:&[String],t:&[String],n:&[String])->WriteCall{
    let mut blocks=m.to_vec(); blocks.extend(t.iter().cloned());
    blocks.extend(n.iter().cloned());
    WriteCall{filepath:FILEPATH,blocks,fake_user:false} }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn selections(){ let meshes=vec!["Cube".to_string(),"lamp".to_string()];
        let call=write_capital_meshes(&meshes);
        assert_eq!(call.blocks,vec!["Cube".to_string()]); assert!(call.fake_user); } }
