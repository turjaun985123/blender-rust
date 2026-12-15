//! Curve Handle Type Selection field.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_curve_handle_type_selection.cc";
pub const ORIGINAL_LINES: u32 = 149;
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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Menu, name: "Handle Type" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Menu, name: "Side" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Bool, name: "Selection" },
];


pub const NODE_IDNAME:&str="GeometryNodeCurveHandleTypeSelection";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HandleType{ Free, Vector, Aligned, Auto }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum HandleSide{ Left, Right }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub handle_type:HandleType, pub side:HandleSide }
impl Default for Properties{fn default()->Self{Self{handle_type:HandleType::Auto,side:HandleSide::Left}}}
/// Select points whose handle on the chosen side has the chosen type.
/// Free/Vector are per-side; Aligned/Auto are stored on both sides.
pub fn select_by_handle_type(left:&[HandleType], right:&[HandleType],
    wanted:HandleType, side:HandleSide)->Vec<bool>{
    let handles=match side{HandleSide::Left=>left,HandleSide::Right=>right};
    handles.iter().map(|h|*h==wanted).collect() }
pub fn node_geo_exec(left:&[HandleType], right:&[HandleType],
    props:&Properties)->Vec<bool>{
    select_by_handle_type(left,right,props.handle_type,props.side) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn handles(){ let l=[HandleType::Auto,HandleType::Free];
        let r=[HandleType::Vector,HandleType::Free];
        assert_eq!(select_by_handle_type(&l,&r,HandleType::Auto,HandleSide::Left),
            vec![true,false]);
        assert_eq!(select_by_handle_type(&l,&r,HandleType::Free,HandleSide::Right),
            vec![false,true]); }
}
