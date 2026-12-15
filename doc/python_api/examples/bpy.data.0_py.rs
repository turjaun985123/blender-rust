//! Iterate/remove data-blocks and list image sizes.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.data.0.py";
pub const ORIGINAL_LINES: u32 = 24;
pub const STATUS: &str = "written-partial: bpy.data collections and file writing (collection logic over stand-ins)";
#[derive(Clone,Debug,PartialEq)] pub struct Image{ pub filepath:String, pub size:(u32,u32) }
#[derive(Clone,Debug,Default,PartialEq)] pub struct Data{ pub objects:Vec<String>,
    pub scenes:Vec<String>, pub meshes:Vec<String>, pub images:Vec<Image>, pub filepath:String }
impl Data{
    pub fn object_names(&self)->Vec<&str>{ self.objects.iter().map(|s|s.as_str()).collect() }
    pub fn scene_keys(&self)->Vec<&str>{ self.scenes.iter().map(|s|s.as_str()).collect() }
    pub fn remove_cube_mesh(&mut self)->Option<String>{
        let i=self.meshes.iter().position(|m|m=="Cube")?;
        Some(format!("removing mesh {}",self.meshes.remove(i))) }
    pub fn image_report_path(&self)->String{
        let stem=self.filepath.rsplit_once('.').map(|(a,_)|a).unwrap_or(&self.filepath);
        format!("{stem}.txt") }
    pub fn image_report(&self)->String{ self.images.iter()
        .map(|im|format!("{} {} x {}\n",im.filepath,im.size.0,im.size.1)).collect() } }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn data_ops(){ let mut d=Data{objects:vec!["Cube".into()],scenes:vec!["Scene".into()],
        meshes:vec!["Cube".into()],images:vec![Image{filepath:"a.png".into(),size:(4,2)}],
        filepath:"/tmp/x.blend".into()};
        assert_eq!(d.remove_cube_mesh().unwrap(),"removing mesh Cube");
        assert_eq!(d.image_report_path(),"/tmp/x.txt");
        assert_eq!(d.image_report(),"a.png 4 x 2\n"); } }
