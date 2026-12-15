//! Accumulate Field: grouped prefix/suffix/total accumulation.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_accumulate_field.cc";
pub const ORIGINAL_LINES: u32 = 453;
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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "Value" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Group ID" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Leading" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Trailing" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Total" },
];


pub const NODE_IDNAME:&str="GeometryNodeAccumulateField";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DataType{ Float, Int, Vector, Transform }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Domain{ Point, Edge, Face, Corner, Curve, Instance }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub data_type:DataType, pub domain:Domain }
impl Default for Properties{ fn default()->Self{Self{data_type:DataType::Float,domain:Domain::Point}} }
pub fn data_type_from_socket(t:SocketType)->Option<DataType>{
    match t{SocketType::Float=>Some(DataType::Float),SocketType::Int=>Some(DataType::Int),
        SocketType::Vector=>Some(DataType::Vector),SocketType::Matrix=>Some(DataType::Transform),
        _=>None} }
/// Leading = exclusive prefix within each group (in input order),
/// Trailing = inclusive suffix, Total = per-element group total.
/// Elements are visited in index order within their group.
pub fn accumulate(values:&[f64], group_id:&[i32])->(Vec<f64>,Vec<f64>,Vec<f64>){
    let n=values.len(); let mut leading=vec![0.0;n]; let mut trailing=vec![0.0;n];
    let mut total=vec![0.0;n];
    let mut groups:Vec<i32>=Vec::new();
    for &g in group_id.iter().take(n){ if !groups.contains(&g){groups.push(g);} }
    for g in groups{
        let idx:Vec<usize>=(0..n).filter(|&i|group_id.get(i)==Some(&g)).collect();
        let sum:f64=idx.iter().map(|&i|values[i]).sum();
        let mut run=0.0;
        for &i in &idx{ leading[i]=run; run+=values[i]; total[i]=sum; }
        let mut run=0.0;
        for &i in idx.iter().rev(){ run+=values[i]; trailing[i]=run; }
    }
    (leading,trailing,total) }
pub fn accumulate_vec(values:&[Vec3], group_id:&[i32])->(Vec<Vec3>,Vec<Vec3>,Vec<Vec3>){
    let mut cols=[Vec::new(),Vec::new(),Vec::new()];
    for c in 0..3{ let v:Vec<f64>=values.iter().map(|x|x[c] as f64).collect();
        let r=accumulate(&v,group_id); cols[0].push(r.0); cols[1].push(r.1); cols[2].push(r.2); }
    let zip=|k:usize| (0..values.len()).map(|i|
        [cols[k][0][i] as f32,cols[k][1][i] as f32,cols[k][2][i] as f32]).collect();
    (zip(0),zip(1),zip(2)) }
/// 4x4 transform accumulation is matrix multiplication in group order;
/// leading uses identity before the first element.
pub type Mat4=[[f64;4];4];
pub fn mat_mul(a:&Mat4,b:&Mat4)->Mat4{ let mut r=[[0.0;4];4];
    for i in 0..4{for j in 0..4{for k in 0..4{r[i][j]+=a[i][k]*b[k][j];}}} r }
pub fn accumulate_transform(mats:&[Mat4],group_id:&[i32])->(Vec<Mat4>,Vec<Mat4>){
    let ident=[[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]];
    let mut leading=vec![ident;mats.len()]; let mut total=vec![ident;mats.len()];
    let mut groups:Vec<i32>=Vec::new();
    for &g in group_id{ if !groups.contains(&g){groups.push(g);} }
    for g in groups{ let mut run=ident;
        for i in 0..mats.len(){ if group_id.get(i)==Some(&g){
            leading[i]=run; run=mat_mul(&run,&mats[i]); } }
        for i in 0..mats.len(){ if group_id.get(i)==Some(&g){ total[i]=run; } } }
    (leading,total) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn acc(){ let (l,t,tot)=accumulate(&[1.0,2.0,10.0,3.0],&[0,0,1,0]);
        assert_eq!(l,vec![0.0,1.0,0.0,3.0]); assert_eq!(t,vec![6.0,5.0,10.0,3.0]);
        assert_eq!(tot,vec![6.0,6.0,10.0,6.0]); }
}
