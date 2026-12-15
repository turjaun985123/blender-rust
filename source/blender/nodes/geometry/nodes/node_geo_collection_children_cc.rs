//! Collection Children: direct or recursive child collections/objects.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_collection_children.cc";
pub const ORIGINAL_LINES: u32 = 115;
pub const STATUS: &str = "written";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Recursive" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Collection, name: "Collections" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Object, name: "Objects" },
];


pub const NODE_IDNAME:&str="GeometryNodeCollectionChildren";
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct Collection{ pub name:String, pub children:Vec<Collection>,
    pub objects:Vec<String> }
/// Direct children only, or all descendants when recursive. Results are
/// sorted by name; the collection itself is not included. Cycles cannot
/// occur in this owned-tree stand-in.
pub fn collection_children_recursive(root:&Collection, recursive:bool)
    ->(Vec<String>,Vec<String>){
    let mut cols=Vec::new(); let mut objs=Vec::new();
    fn walk(c:&Collection, recursive:bool, cols:&mut Vec<String>, objs:&mut Vec<String>){
        for child in &c.children{
            cols.push(child.name.clone());
            objs.extend(child.objects.iter().cloned());
            if recursive{ walk(child,recursive,cols,objs); } } }
    walk(root,recursive,&mut cols,&mut objs);
    if !recursive{ objs=root.children.iter().flat_map(|c|c.objects.clone()).collect(); }
    cols.sort(); cols.dedup(); objs.sort(); objs.dedup();
    (cols,objs) }
pub fn node_geo_exec(collection:Option<&Collection>, recursive:bool)
    ->(Vec<String>,Vec<String>){
    match collection{Some(c)=>collection_children_recursive(c,recursive),
        None=>(Vec::new(),Vec::new())} }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn children(){ let root=Collection{name:"root".into(),objects:vec![],
            children:vec![Collection{name:"a".into(),objects:vec!["o1".into()],
                children:vec![Collection{name:"b".into(),objects:vec!["o2".into()],children:vec![]}]}]};
        assert_eq!(node_geo_exec(Some(&root),false),(vec!["a".to_string()],vec!["o1".to_string()]));
        assert_eq!(node_geo_exec(Some(&root),true).0.len(),2);
        assert_eq!(node_geo_exec(Some(&root),true).1.len(),2); }
}
