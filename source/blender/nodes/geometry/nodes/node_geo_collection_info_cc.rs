//! Collection Info: instances from collection children.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_collection_info.cc";
pub const ORIGINAL_LINES: u32 = 215;
pub const STATUS: &str = "written-partial: depsgraph collection evaluation/instancing omitted; instance list construction modeled";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketType { Float, Int, Bool, Vector, Color, Geometry, String, Object,
    Collection, Material, Image, Rotation, Matrix, Bundle, Closure, List, Grid, Menu, Dynamic }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction { Input, Output }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef { pub direction: Direction, pub socket_type: SocketType, pub name: &'static str }
pub type Vec3 = [f32; 3];
pub fn v_add(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn v_sub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn v_scale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn v_dot(a: Vec3, b: Vec3) -> f32 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
pub fn v_cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]] }
pub fn v_len(a: Vec3) -> f32 { v_dot(a, a).sqrt() }
pub fn v_norm(a: Vec3) -> Vec3 { let l=v_len(a); if l>1e-8 { v_scale(a,1.0/l) } else { [0.0;3] } }
pub fn socket_named(name: &str, direction: Direction) -> Option<&'static SocketDef> {
    SOCKETS.iter().find(|s| s.name==name && s.direction==direction) }

pub const SOCKETS: &[SocketDef] = &[
    SocketDef { direction: Direction::Input, socket_type: SocketType::Collection, name: "Collection" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Separate Children" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Reset Children" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Instances" },
];


pub const NODE_IDNAME:&str="GeometryNodeCollectionInfo";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TransformSpace{ Original, Relative }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub transform_space:TransformSpace }
impl Default for Properties{fn default()->Self{Self{transform_space:TransformSpace::Original}}}
#[derive(Clone,Debug,PartialEq)]
pub struct InstanceListEntry{ pub object_name:String, pub translation:Vec3,
    pub is_collection_instance:bool }
#[derive(Clone,Debug,PartialEq)]
pub struct CollectionObject{ pub name:String, pub translation:Vec3,
    pub children:Vec<CollectionObject> }
/// Separate Children: one instance per child object (flattened);
/// otherwise a single collection instance. Reset Children zeroes child
/// translations; relative space subtracts the collection origin.
pub fn node_geo_exec(collection:Option<&[CollectionObject]>, separate_children:bool,
    reset_children:bool, space:TransformSpace, origin:Vec3,
    contains_current_object:bool)->Result<Vec<InstanceListEntry>,&'static str>{
    if contains_current_object{
        return Err("Collection contains current object"); }
    let objects=match collection{Some(o)=>o,None=>return Ok(Vec::new())};
    let adjust=|t:Vec3|{
        let t=if reset_children{[0.0;3]}else{t};
        if space==TransformSpace::Relative{v_sub(t,origin)}else{t} };
    if !separate_children{
        return Ok(vec![InstanceListEntry{object_name:"Collection".into(),
            translation:adjust(origin),is_collection_instance:true}]); }
    let mut out=Vec::new();
    fn walk(objs:&[CollectionObject], out:&mut Vec<InstanceListEntry>,
        adjust:&dyn Fn(Vec3)->Vec3){
        for o in objs{ out.push(InstanceListEntry{object_name:o.name.clone(),
            translation:adjust(o.translation),is_collection_instance:false});
            walk(&o.children,out,adjust); } }
    walk(objects,&mut out,&adjust);
    out.sort_by(|a,b|a.object_name.cmp(&b.object_name));
    Ok(out) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn info(){ let objs=vec![CollectionObject{name:"b".into(),
            translation:[1.0,0.0,0.0],children:vec![]},
            CollectionObject{name:"a".into(),translation:[2.0,0.0,0.0],children:vec![]}];
        let out=node_geo_exec(Some(&objs),true,false,TransformSpace::Relative,
            [1.0,0.0,0.0],false).unwrap();
        assert_eq!(out[0].object_name,"a"); assert_eq!(out[0].translation,[1.0,0.0,0.0]);
        assert_eq!(node_geo_exec(Some(&objs),false,false,TransformSpace::Original,
            [0.0;3],false).unwrap().len(),1);
        assert!(node_geo_exec(Some(&objs),true,false,TransformSpace::Original,
            [0.0;3],true).is_err()); }
}
