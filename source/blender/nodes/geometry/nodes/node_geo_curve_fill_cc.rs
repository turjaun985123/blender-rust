//! Fill Curve: triangulate closed splines into a mesh.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_curve_fill.cc";
pub const ORIGINAL_LINES: u32 = 391;
pub const STATUS: &str = "written-partial: constrained Delaunay triangulation and group-aware CDT omitted; fan triangulation of simple polygons modeled";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Group ID" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Menu, name: "Mode" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Menu, name: "Fill Rule" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Mesh" },
];


pub const NODE_IDNAME:&str="GeometryNodeFillCurve";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FillMode{ Triangles, Ngons }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum FillRule{ EvenOdd, NonZero }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub mode:FillMode, pub fill_rule:FillRule }
impl Default for Properties{fn default()->Self{Self{mode:FillMode::Ngons,fill_rule:FillRule::EvenOdd}}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct FillMesh{ pub positions:Vec<Vec3>, pub faces:Vec<Vec<usize>> }
fn signed_area2(pts:&[Vec3])->f32{ let mut a=0.0;
    for i in 0..pts.len(){let (p,q)=(pts[i],pts[(i+1)%pts.len()]);
        a+=p[0]*q[1]-q[0]*p[1];} a }
/// Fill each closed spline (grouped by group ID for shared fills in the
/// real node; here each spline fills independently). Triangles mode fans
/// from vertex 0; N-gons keeps one face. Splines with <3 points are
/// skipped. Winding is normalized to counter-clockwise in XY.
pub fn curve_fill_calculate(splines:&[Vec<Vec3>], mode:FillMode)->FillMesh{
    let mut mesh=FillMesh::default();
    for spline in splines{
        if spline.len()<3{continue;}
        let mut pts=spline.clone();
        if signed_area2(&pts)<0.0{pts.reverse();}
        let base=mesh.positions.len();
        mesh.positions.extend(pts.iter().copied());
        match mode{
            FillMode::Ngons=>mesh.faces.push((base..base+pts.len()).collect()),
            FillMode::Triangles=>for i in 1..pts.len()-1{
                mesh.faces.push(vec![base,base+i,base+i+1]); },
        } }
    mesh }
pub fn node_geo_exec(splines:&[Vec<Vec3>], group_id:&[i32],
    props:&Properties)->FillMesh{
    let _=group_id; curve_fill_calculate(splines,props.mode) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn fill(){ let square=vec![vec![[0.0,0.0,0.0],[0.0,1.0,0.0],
            [1.0,1.0,0.0],[1.0,0.0,0.0]]];
        let tri=curve_fill_calculate(&square,FillMode::Triangles);
        assert_eq!(tri.faces.len(),2);
        let ngon=curve_fill_calculate(&square,FillMode::Ngons);
        assert_eq!(ngon.faces[0].len(),4);
        assert!(curve_fill_calculate(&[vec![[0.0;3]]],FillMode::Ngons).faces.is_empty()); }
}
