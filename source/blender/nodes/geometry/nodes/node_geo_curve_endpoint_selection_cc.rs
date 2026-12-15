//! Curve Endpoint Selection field.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_curve_endpoint_selection.cc";
pub const ORIGINAL_LINES: u32 = 129;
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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Start Size" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "End Size" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Bool, name: "Selection" },
];


pub const NODE_IDNAME:&str="GeometryNodeCurveEndpointSelection";
/// Select the first `start_size` and last `end_size` points of each spline.
/// Negative sizes clamp to zero; overlapping selections simply union.
/// Cyclic splines have no endpoints and select nothing.
pub fn node_geo_exec(spline_sizes:&[usize], cyclic:&[bool],
    start_size:i32, end_size:i32)->Vec<bool>{
    let start=start_size.max(0) as usize; let end=end_size.max(0) as usize;
    let mut out=Vec::new();
    for (s,&size) in spline_sizes.iter().enumerate(){
        let is_cyclic=cyclic.get(s).copied().unwrap_or(false);
        for i in 0..size{
            out.push(!is_cyclic&&(i<start||i+end>=size)); } }
    out }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn endpoints(){ assert_eq!(node_geo_exec(&[5],&[false],1,2),
            vec![true,false,false,true,true]);
        assert_eq!(node_geo_exec(&[3],&[true],1,1),vec![false;3]);
        assert_eq!(node_geo_exec(&[2],&[false],5,0),vec![true,true]); }
}
