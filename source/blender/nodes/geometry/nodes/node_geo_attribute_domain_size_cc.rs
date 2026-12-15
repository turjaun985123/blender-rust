//! Attribute Domain Size: element counts per component/domain.
//!
//! Self-contained Rust model over stand-in geometry/value types: socket and
//! property tables plus execution logic not needing real BKE/DNA/depsgraph/UI.
//! No upstream code is copied.

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_attribute_domain_size.cc";
pub const ORIGINAL_LINES: u32 = 216;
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
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Point Count" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Edge Count" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Face Count" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Face Corner Count" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Spline Count" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Instance Count" },
    SocketDef { direction: Direction::Output, socket_type: SocketType::Int, name: "Layer Count" },
];


pub const NODE_IDNAME:&str="GeometryNodeAttributeDomainSize";
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Component{ Mesh, Curve, PointCloud, Instance, GreasePencil }
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct GeometryCounts{ pub points:usize, pub edges:usize, pub faces:usize,
    pub corners:usize, pub splines:usize, pub instances:usize, pub layers:usize }
#[derive(Clone,Debug,Default,PartialEq,Eq)]
pub struct DomainSizes{ pub point_count:i32, pub edge_count:i32, pub face_count:i32,
    pub face_corner_count:i32, pub spline_count:i32, pub instance_count:i32,
    pub layer_count:i32 }
/// Counts for the chosen component; domains the component does not have
/// report zero (e.g. a point cloud has no edges/faces).
pub fn node_geo_exec(component:Component, c:&GeometryCounts)->DomainSizes{
    let z=DomainSizes::default();
    match component{
        Component::Mesh=>DomainSizes{point_count:c.points as i32,edge_count:c.edges as i32,
            face_count:c.faces as i32,face_corner_count:c.corners as i32,..z},
        Component::Curve=>DomainSizes{point_count:c.points as i32,
            spline_count:c.splines as i32,..z},
        Component::PointCloud=>DomainSizes{point_count:c.points as i32,..z},
        Component::Instance=>DomainSizes{instance_count:c.instances as i32,..z},
        Component::GreasePencil=>DomainSizes{point_count:c.points as i32,
            spline_count:c.splines as i32,layer_count:c.layers as i32,..z},
    } }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn original_path_is_recorded() {
        assert!(ORIGINAL_PATH.starts_with("source/blender/nodes/geometry/"));
        assert!(ORIGINAL_LINES > 0);
    }

    #[test] fn sizes(){ let c=GeometryCounts{points:8,edges:12,faces:6,corners:24,..Default::default()};
        let s=node_geo_exec(Component::Mesh,&c);
        assert_eq!((s.point_count,s.face_count,s.spline_count),(8,6,0)); }
}
