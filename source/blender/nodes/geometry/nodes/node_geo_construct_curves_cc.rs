//! Construct Curves from positions and curve offsets.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_construct_curves.cc";
pub const ORIGINAL_LINES: u32 = 187;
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
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Curves" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "Positions" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Curve Offsets" },
];


pub const NODE_IDNAME:&str="GeometryNodeConstructCurves";
#[derive(Clone,Debug,Default,PartialEq)]
pub struct Curves{ pub positions:Vec<Vec3>, pub offsets:Vec<usize> }
impl Curves{
    pub fn curve_count(&self)->usize{ self.offsets.len().saturating_sub(1) }
    pub fn curve_points(&self,index:usize)->&[Vec3]{
        match (self.offsets.get(index),self.offsets.get(index+1)){
            (Some(&a),Some(&b)) if a<=b&&b<=self.positions.len()=>&self.positions[a..b],
            _=>&[] } }
}
pub fn validate_inputs(positions:&[Vec3], offsets:&[i32])->Result<(),&'static str>{
    if offsets.is_empty(){ return Ok(()); }
    if offsets[0]!=0{ return Err("First curve offset must be 0"); }
    for w in offsets.windows(2){
        if w[1]<=w[0]{ return Err("Curve sizes must be greater than zero"); } }
    if *offsets.last().unwrap() as usize>positions.len(){
        return Err("Curve offsets exceed positions"); }
    Ok(()) }
/// Build curves; trailing positions beyond the last offset form no curve
/// and are dropped, matching offset-defined topology.
pub fn node_geo_exec(positions:&[Vec3], offsets:&[i32])->Result<Curves,&'static str>{
    validate_inputs(positions,offsets)?;
    if offsets.is_empty(){ return Ok(Curves::default()); }
    let end=*offsets.last().unwrap() as usize;
    Ok(Curves{positions:positions[..end].to_vec(),
        offsets:offsets.iter().map(|o|*o as usize).collect()}) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn construct(){ let p=[[0.0;3],[1.0,0.0,0.0],[2.0,0.0,0.0],[3.0,0.0,0.0]];
        let c=node_geo_exec(&p,&[0,2,4]).unwrap();
        assert_eq!(c.curve_count(),2); assert_eq!(c.curve_points(1).len(),2);
        assert!(node_geo_exec(&p,&[1,2]).is_err());
        assert!(node_geo_exec(&p,&[0,2,2]).is_err()); }
}
