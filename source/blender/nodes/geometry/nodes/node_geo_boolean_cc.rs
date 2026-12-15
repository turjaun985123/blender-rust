//! Mesh Boolean: operation/solver properties and box-stand-in semantics.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_boolean.cc";
pub const ORIGINAL_LINES: u32 = 353;
pub const STATUS: &str = "written-partial: exact/manifold mesh boolean solver and material/attribute transfer omitted; operation semantics over box stand-ins modeled";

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
    SocketDef { direction: Direction::Input, socket_type: SocketType::Geometry, name: "Mesh 1" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Geometry, name: "Mesh" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Geometry, name: "Mesh 2" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Self Intersection" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Bool, name: "Hole Tolerant" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Geometry, name: "Mesh" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Bool, name: "Intersecting Edges" },
];


pub const NODE_IDNAME:&str="GeometryNodeMeshBoolean";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Operation{ Intersect, Union, Difference }
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Solver{ Exact, Float, Manifold }
#[derive(Clone,Debug,PartialEq)]
pub struct Properties{ pub operation:Operation, pub solver:Solver }
impl Default for Properties{fn default()->Self{Self{operation:Operation::Intersect,solver:Solver::Exact}}}
/// Axis-aligned box stand-in for a mesh volume.
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct Box3{ pub min:Vec3, pub max:Vec3 }
impl Box3{
    pub fn volume(&self)->f32{ let d=v_sub(self.max,self.min);
        d[0].max(0.0)*d[1].max(0.0)*d[2].max(0.0) }
    pub fn is_empty(&self)->bool{ self.volume()<=0.0 }
    pub fn intersect(&self,o:&Box3)->Box3{ Box3{
        min:[self.min[0].max(o.min[0]),self.min[1].max(o.min[1]),self.min[2].max(o.min[2])],
        max:[self.max[0].min(o.max[0]),self.max[1].min(o.max[1]),self.max[2].min(o.max[2])]} }
    pub fn overlaps(&self,o:&Box3)->bool{ !self.intersect(o).is_empty() }
    pub fn union_bounds(&self,o:&Box3)->Box3{ Box3{
        min:[self.min[0].min(o.min[0]),self.min[1].min(o.min[1]),self.min[2].min(o.min[2])],
        max:[self.max[0].max(o.max[0]),self.max[1].max(o.max[1]),self.max[2].max(o.max[2])]} }
}
#[derive(Clone,Debug,PartialEq)]
pub struct BooleanResult{ pub bounds:Option<Box3>, pub volume:f32,
    pub intersecting_edges:bool, pub error:Option<&'static str> }
/// Volume/bounds semantics per operation. Difference volume subtracts the
/// overlap; union adds volumes minus overlap. Non-manifold input is an
/// error only for the manifold solver.
pub fn node_geo_exec(op:Operation, solver:Solver, a:&Box3, others:&[Box3],
    self_intersection:bool, hole_tolerant:bool, manifold:&[bool])->BooleanResult{
    let _=(self_intersection,hole_tolerant);
    if solver==Solver::Manifold && manifold.iter().any(|m|!m){
        return BooleanResult{bounds:None,volume:0.0,intersecting_edges:false,
            error:Some("An input was not manifold")}; }
    let intersecting=others.iter().any(|o|a.overlaps(o));
    let (bounds,volume)=match op{
        Operation::Intersect=>{
            let mut cur=*a; for o in others{cur=cur.intersect(o);}
            (if cur.is_empty(){None}else{Some(cur)},cur.volume()) }
        Operation::Union=>{
            let mut bounds=*a; let mut vol=a.volume();
            for o in others{ vol+=o.volume()-a.intersect(o).volume();
                bounds=bounds.union_bounds(o); }
            (Some(bounds),vol) }
        Operation::Difference=>{
            let mut vol=a.volume();
            for o in others{ vol-=a.intersect(o).volume(); }
            (if vol>0.0{Some(*a)}else{None},vol.max(0.0)) }
    };
    BooleanResult{bounds,volume,intersecting_edges:intersecting,error:None} }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn boolean(){ let a=Box3{min:[0.0;3],max:[2.0;3]};
        let b=Box3{min:[1.0;3],max:[3.0;3]};
        assert_eq!(node_geo_exec(Operation::Intersect,Solver::Exact,&a,&[b],false,false,&[]).volume,1.0);
        assert_eq!(node_geo_exec(Operation::Union,Solver::Exact,&a,&[b],false,false,&[]).volume,15.0);
        assert_eq!(node_geo_exec(Operation::Difference,Solver::Exact,&a,&[b],false,false,&[]).volume,7.0);
        assert!(node_geo_exec(Operation::Union,Solver::Manifold,&a,&[b],false,false,&[false]).error.is_some()); }
}
