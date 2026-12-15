//! Geometry node tree type: categories, link validation, socket validity.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/node_geometry_tree.cc";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written-partial: node-class registration and editor context omitted; tree/link validation modeled";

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
];


pub const TREE_IDNAME:&str="GeometryNodeTree";
pub const GROUP_IDNAME:&str="GeometryNodeGroup";
pub const EDITOR_NAME:&str="Geometry Node Editor";
pub const CATEGORIES:&[&str]=&["Input","Geometry","Attribute","Color","Vector","Converter","Layout"];
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TreeKind{ Geometry, Compositor, Shader, Texture, Other }
/// Which socket types a geometry tree may contain at all.
pub fn geometry_node_tree_socket_type_valid(t:SocketType)->bool{
    !matches!(t, SocketType::Menu) }
/// Link validity: same type, or a documented implicit conversion
/// (int->float/vector, float->vector, bool->float/int, geometry pass-through).
pub fn geometry_node_tree_validate_link(from:SocketType,to:SocketType)->bool{
    if from==to { return geometry_node_tree_socket_type_valid(from); }
    matches!((from,to),
        (SocketType::Int,SocketType::Float)|(SocketType::Int,SocketType::Vector)|
        (SocketType::Float,SocketType::Vector)|(SocketType::Bool,SocketType::Float)|
        (SocketType::Bool,SocketType::Int)|(SocketType::Vector,SocketType::Color)|
        (SocketType::Color,SocketType::Vector)|(SocketType::Dynamic,_)|(_,SocketType::Dynamic))
}
/// Updating a tree revalidates every link; returns indices of broken links.
pub fn geometry_node_tree_update(links:&[(SocketType,SocketType)])->Vec<usize>{
    links.iter().enumerate().filter(|(_,l)|!geometry_node_tree_validate_link(l.0,l.1))
        .map(|(i,_)|i).collect() }
pub fn geometry_node_tree_get_from_context(kind:TreeKind)->Option<&'static str>{
    if kind==TreeKind::Geometry { Some(TREE_IDNAME) } else { None } }
/// Layer-selection fields are the bool fields tagged for grease-pencil layers.
pub fn is_layer_selection_field(socket_type:SocketType, name:&str)->bool{
    socket_type==SocketType::Bool && name.to_ascii_lowercase().contains("layer") }
pub fn register_node_tree_type_geo()->(&'static str,&'static [&'static str]){ (TREE_IDNAME,CATEGORIES) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn links(){ assert!(geometry_node_tree_validate_link(SocketType::Int,SocketType::Float));
        assert!(!geometry_node_tree_validate_link(SocketType::Geometry,SocketType::Float));
        assert_eq!(geometry_node_tree_update(&[(SocketType::Float,SocketType::Float),
            (SocketType::String,SocketType::Geometry)]),vec![1]); }
}
