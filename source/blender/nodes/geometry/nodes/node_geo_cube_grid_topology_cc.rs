//! Cube Grid Topology: voxel grid bounds/resolution validation.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_cube_grid_topology.cc";
pub const ORIGINAL_LINES: u32 = 133;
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
    SocketDef { direction: Direction::Output, socket_type: SocketType::Bool, name: "Topology" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "Bounds Min" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Vector, name: "Bounds Max" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Resolution X" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Resolution Y" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Resolution Z" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Min X" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Min Y" },
    SocketDef { direction: Direction::Input, socket_type: SocketType::Int, name: "Min Z" },
];


pub const NODE_IDNAME:&str="GeometryNodeCubeGridTopology";
#[derive(Clone,Debug,PartialEq)]
pub struct GridTopology{ pub bounds_min:Vec3, pub bounds_max:Vec3,
    pub resolution:[i32;3], pub min_index:[i32;3] }
impl GridTopology{
    pub fn voxel_count(&self)->i64{
        self.resolution.iter().map(|r|*r as i64).product() }
    pub fn voxel_size(&self)->Vec3{
        std::array::from_fn(|i|(self.bounds_max[i]-self.bounds_min[i])
            /self.resolution[i].max(1) as f32) }
    pub fn voxel_center(&self,index:[i32;3])->Vec3{
        let s=self.voxel_size();
        std::array::from_fn(|i|self.bounds_min[i]
            +((index[i]-self.min_index[i]) as f32+0.5)*s[i]) }
    pub fn contains_index(&self,index:[i32;3])->bool{
        (0..3).all(|i|index[i]>=self.min_index[i]
            &&index[i]<self.min_index[i]+self.resolution[i]) }
}
pub fn node_geo_exec(bounds_min:Vec3,bounds_max:Vec3,resolution:[i32;3],
    min_index:[i32;3])->Result<GridTopology,&'static str>{
    if resolution.iter().any(|r|*r<=0){ return Err("Resolution must be positive"); }
    Ok(GridTopology{bounds_min,bounds_max,resolution,min_index}) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn grid(){ let g=node_geo_exec([0.0;3],[2.0,2.0,2.0],[2,2,2],[0,0,0]).unwrap();
        assert_eq!(g.voxel_count(),8); assert_eq!(g.voxel_size(),[1.0;3]);
        assert_eq!(g.voxel_center([0,0,0]),[0.5;3]);
        assert!(g.contains_index([1,1,1])); assert!(!g.contains_index([2,0,0]));
        assert!(node_geo_exec([0.0;3],[1.0;3],[0,1,1],[0;3]).is_err()); }
}
