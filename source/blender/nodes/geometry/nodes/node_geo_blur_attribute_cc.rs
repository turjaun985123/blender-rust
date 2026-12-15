//! Blur Attribute: iterative neighbor averaging with weight.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_blur_attribute.cc";
pub const ORIGINAL_LINES: u32 = 560;
pub const STATUS: &str = "written-partial: mesh/curve topology maps from real geometry omitted; neighbor-averaging blur modeled";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Iterations" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Float, name: "Weight" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Dynamic, name: "Value" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Value" },
];


pub const NODE_IDNAME:&str="GeometryNodeBlurAttribute";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DataType{ Float, Int, Vector, Color }
/// One blur pass: out = mix(value, neighbor_mean, weight). Isolated
/// elements (no neighbors) keep their value.
pub fn blur_pass(values:&[f64], neighbors:&[Vec<usize>], weight:f32)->Vec<f64>{
    let w=(weight as f64).clamp(0.0,1.0);
    values.iter().enumerate().map(|(i,&v)|{
        let nb=neighbors.get(i).map(|n|n.as_slice()).unwrap_or(&[]);
        let valid:Vec<f64>=nb.iter().filter_map(|&j|values.get(j).copied()).collect();
        if valid.is_empty(){v}else{
            let mean=valid.iter().sum::<f64>()/valid.len() as f64;
            v*(1.0-w)+mean*w } }).collect() }
/// Iterations are clamped at zero; each pass reads the previous result.
pub fn blur_on_mesh_exec(values:&[f64], neighbors:&[Vec<usize>],
    iterations:i32, weight:f32)->Vec<f64>{
    let mut cur=values.to_vec();
    for _ in 0..iterations.max(0){ cur=blur_pass(&cur,neighbors,weight); }
    cur }
/// Curve blur: neighbors are the previous/next point on the same spline;
/// cyclic splines wrap, open splines clamp at the ends.
pub fn curve_neighbors(spline_sizes:&[usize], cyclic:&[bool])->Vec<Vec<usize>>{
    let mut out=Vec::new(); let mut offset=0usize;
    for (s,&size) in spline_sizes.iter().enumerate(){
        let wrap=cyclic.get(s).copied().unwrap_or(false);
        for i in 0..size{
            let mut nb=Vec::new();
            if i>0{nb.push(offset+i-1);}else if wrap&&size>1{nb.push(offset+size-1);}
            if i+1<size{nb.push(offset+i+1);}else if wrap&&size>1{nb.push(offset);}
            out.push(nb); }
        offset+=size; }
    out }
pub fn blur_on_curve_exec(values:&[f64], spline_sizes:&[usize], cyclic:&[bool],
    iterations:i32, weight:f32)->Vec<f64>{
    blur_on_mesh_exec(values,&curve_neighbors(spline_sizes,cyclic),iterations,weight) }
/// Edge adjacency from a vertex-to-vertex edge map (stand-in topology map).
pub fn build_vert_to_vert_by_edge_map(edges:&[(usize,usize)], vert_count:usize)->Vec<Vec<usize>>{
    let mut map=vec![Vec::new();vert_count];
    for &(a,b) in edges{ if a<vert_count&&b<vert_count&&a!=b{
        if !map[a].contains(&b){map[a].push(b);}
        if !map[b].contains(&a){map[b].push(a);} } }
    map }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn blur(){ let nb=build_vert_to_vert_by_edge_map(&[(0,1),(1,2)],3);
        let out=blur_on_mesh_exec(&[0.0,0.0,3.0],&nb,1,1.0);
        assert_eq!(out,vec![0.0,1.5,0.0]);
        assert_eq!(blur_on_mesh_exec(&[1.0],&[vec![]],-3,1.0),vec![1.0]);
        let c=blur_on_curve_exec(&[0.0,3.0,0.0],&[3],&[false],1,1.0);
        assert_eq!(c,vec![3.0,0.0,3.0]); }
}
