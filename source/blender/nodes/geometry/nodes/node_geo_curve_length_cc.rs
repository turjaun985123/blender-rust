//! Curve Length: total spline length.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_curve_length.cc";
pub const ORIGINAL_LINES: u32 = 78;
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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Geometry, name: "Curve" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Float, name: "Length" },
];


pub const NODE_IDNAME:&str="GeometryNodeCurveLength";
pub fn spline_length(points:&[Vec3], cyclic:bool)->f32{
    let mut total=0.0;
    for w in points.windows(2){ total+=v_len(v_sub(w[1],w[0])); }
    if cyclic&&points.len()>2{
        total+=v_len(v_sub(points[0],points[points.len()-1])); }
    total }
/// Sum over all splines; empty geometry has length zero.
pub fn curves_total_length(splines:&[Vec<Vec3>], cyclic:&[bool])->f32{
    splines.iter().enumerate().map(|(i,s)|
        spline_length(s,cyclic.get(i).copied().unwrap_or(false))).sum() }
pub fn node_geo_exec(splines:&[Vec<Vec3>], cyclic:&[bool])->f32{
    curves_total_length(splines,cyclic) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn length(){ let s=vec![vec![[0.0;3],[3.0,0.0,0.0],[3.0,4.0,0.0]]];
        assert_eq!(node_geo_exec(&s,&[false]),7.0);
        assert_eq!(node_geo_exec(&s,&[true]),12.0);
        assert_eq!(node_geo_exec(&[],&[]),0.0); }
}
