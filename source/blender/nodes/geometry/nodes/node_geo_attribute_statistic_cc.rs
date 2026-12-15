//! Attribute Statistic: mean/median/sum/min/max/range/stddev/variance.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_attribute_statistic.cc";
pub const ORIGINAL_LINES: u32 = 390;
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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Geometry, name: "Geometry" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Selection" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Dynamic, name: "Attribute" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Mean" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Sum" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Min" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Max" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Range" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Standard Deviation" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Dynamic, name: "Variance" },
];


pub const NODE_IDNAME:&str="GeometryNodeAttributeStatistic";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum DataType{ Float, Int, Vector }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Domain{ Point, Edge, Face, Corner, Curve, Instance }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub data_type:DataType, pub domain:Domain }
impl Default for Properties{fn default()->Self{Self{data_type:DataType::Float,domain:Domain::Point}}}
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Statistics{ pub mean:f64, pub median:f64, pub sum:f64, pub min:f64,
    pub max:f64, pub range:f64, pub standard_deviation:f64, pub variance:f64 }
pub fn median_of_sorted_span(sorted:&[f64])->f64{
    let n=sorted.len(); if n==0{return 0.0;}
    if n%2==1{sorted[n/2]}else{(sorted[n/2-1]+sorted[n/2])*0.5} }
/// Statistics over selected elements only; empty selection yields zeros.
pub fn node_geo_exec(values:&[f64], selection:&[bool])->Statistics{
    let mut v:Vec<f64>=values.iter().enumerate()
        .filter(|(i,_)|selection.get(*i).copied().unwrap_or(true)).map(|(_,x)|*x).collect();
    if v.is_empty(){ return Statistics::default(); }
    let sum:f64=v.iter().sum(); let mean=sum/v.len() as f64;
    let variance=v.iter().map(|x|(x-mean)*(x-mean)).sum::<f64>()/v.len() as f64;
    v.sort_by(|a,b|a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let (min,max)=(v[0],v[v.len()-1]);
    Statistics{mean,median:median_of_sorted_span(&v),sum,min,max,range:max-min,
        standard_deviation:variance.sqrt(),variance} }
pub fn statistics_vec(values:&[Vec3],selection:&[bool])->[Statistics;3]{
    [0,1,2].map(|c|node_geo_exec(&values.iter().map(|x|x[c] as f64).collect::<Vec<_>>(),selection)) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn stats(){ let s=node_geo_exec(&[1.0,2.0,3.0,100.0],&[true,true,true,false]);
        assert_eq!(s.sum,6.0); assert_eq!(s.mean,2.0); assert_eq!(s.median,2.0);
        assert_eq!(s.range,2.0); assert!((s.variance-2.0/3.0).abs()<1e-9);
        assert_eq!(node_geo_exec(&[],&[]),Statistics::default()); }
}
