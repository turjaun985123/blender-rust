//! Access evaluated geometry components and instances.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.GeometrySet.0.py";
pub const ORIGINAL_LINES: u32 = 53;
pub const STATUS: &str = "written-partial: bpy depsgraph evaluated_geometry and instance attributes (component access over stand-ins)";
#[derive(Clone,Debug,Default,PartialEq)] pub struct GeometrySet{ pub name:String,
    pub mesh:Option<String>, pub pointcloud:Option<String>, pub curves:Option<String>,
    pub volume:Option<String>, pub grease_pencil:Option<String>, pub mesh_base:Option<String>,
    pub instances_pointcloud:Option<Instances> }
#[derive(Clone,Debug,PartialEq)] pub struct Instances{ pub references:Vec<Option<String>>,
    pub instance_transform_attr:&'static str, pub reference_index_attr:&'static str }
impl GeometrySet{
    pub fn component_lines(&self)->Vec<String>{ vec![
        format!("{:?}",self),self.name.clone(),
        format!("{:?}",self.mesh),format!("{:?}",self.pointcloud),
        format!("{:?}",self.curves),format!("{:?}",self.volume),
        format!("{:?}",self.grease_pencil),format!("{:?}",self.mesh_base)] }
    pub fn instance_references(&self)->Vec<Option<String>>{
        self.instances_pointcloud.as_ref().map(|i|i.references.clone()).unwrap_or_default() } }
pub const INSTANCE_ATTRS:[&str;2]=["instance_transform",".reference_index"];
#[cfg(test)] mod tests{ use super::*;
    #[test] fn components(){ let g=GeometrySet{name:"Geo".into(),
        mesh:Some("Mesh".into()),instances_pointcloud:Some(Instances{
            references:vec![Some("Cube".into()),None],
            instance_transform_attr:INSTANCE_ATTRS[0],
            reference_index_attr:INSTANCE_ATTRS[1]}),..Default::default()};
        assert_eq!(g.component_lines().len(),8);
        assert_eq!(g.instance_references().len(),2); } }
