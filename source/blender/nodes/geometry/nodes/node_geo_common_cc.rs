//! Group node type registration shared by geometry nodes.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_common.cc";
pub const ORIGINAL_LINES: u32 = 57;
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
];


pub const GROUP_IDNAME:&str="GeometryNodeGroup";
pub const GROUP_NAME:&str="Group";
pub const GROUP_LEGACY_ID:&str="GROUP";
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct NodeTypeRegistration{ pub idname:&'static str, pub name:&'static str,
    pub is_group:bool, pub custom:bool }
pub fn register_node_type_geo_group()->NodeTypeRegistration{
    NodeTypeRegistration{idname:GROUP_IDNAME,name:GROUP_NAME,is_group:true,custom:false} }
pub fn register_node_type_geo_custom_group(idname:&'static str)->NodeTypeRegistration{
    NodeTypeRegistration{idname,name:GROUP_NAME,is_group:true,custom:true} }
/// A group node is usable only when its referenced tree exists and is not
/// the tree that contains the node (no recursive groups).
pub fn group_is_usable(referenced:Option<&str>, containing_tree:&str)->bool{
    matches!(referenced,Some(t) if t!=containing_tree && !t.is_empty()) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn group(){ assert!(register_node_type_geo_group().is_group);
        assert!(group_is_usable(Some("Other"),"Main"));
        assert!(!group_is_usable(Some("Main"),"Main")); assert!(!group_is_usable(None,"Main")); }
}
