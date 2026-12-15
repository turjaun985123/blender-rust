//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_sample_nearest.cc` (upstream 7d892b4e).
//! Sample Nearest: index of nearest element in a domain.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_sample_nearest.cc";
pub const ORIGINAL_LINES: u32 = 318;
pub const STATUS: &str = "written-partial: BVH replaced by brute-force nearest search";

pub const UI_NAMES: &[&str] = &["Sample Nearest"];
pub const UI_DESCRIPTION: &str = "Find the element of a geometry closest to a position. Similar to the \\";
pub const IDNAMES: &[&str] = &["GeometryNodeSampleNearest", "GeometryNodeSampleNearest"];
pub const ENUM_NAME_LEGACY: &[&str] = &["SAMPLE_NEAREST"];
pub const NODE_CLASSES: &[&str] = &["NODE_CLASS_GEOMETRY"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SocketDef {
    pub name: &'static str,
    pub identifier: &'static str,
    pub socket_type: &'static str,
    pub structure_type: &'static str,
    pub default_value: &'static str,
    pub min: &'static str,
    pub max: &'static str,
    pub flags: &'static str,
    pub description: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropertyDef {
    pub name: &'static str,
    pub kind: &'static str,
    pub default_value: &'static str,
    pub items: &'static str,
}

pub const PROPERTIES: &[PropertyDef] = &[
    PropertyDef { name: "domain", kind: "enum", default_value: "POINT", items: "POINT,EDGE,FACE,CORNER" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Geometry", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh or point cloud to find the nearest point on" },
    SocketDef { name: "Sample Position", identifier: "Sample Position", socket_type: "Vector", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Index", identifier: "Index", socket_type: "Int", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Domain { Point, Edge, Face, Corner }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Geometry { pub positions: Vec<[f32;3]>, pub edges: Vec<[usize;2]>,
                      pub faces: Vec<Vec<usize>>, pub is_pointcloud: bool }
fn dist2(a:[f32;3],b:[f32;3])->f32{(a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)}
fn centroid(g:&Geometry, verts:&[usize])->[f32;3]{
    let mut s=[0.0;3]; for &v in verts { for k in 0..3 { s[k]+=g.positions[v][k]; } }
    let n=verts.len().max(1) as f32; [s[0]/n,s[1]/n,s[2]/n] }
/// Element representative positions per domain (point/edge-mid/face-centre/
/// corner-vertex). Point clouds only support the point domain upstream;
/// missing component is an error. Empty domain yields index 0 upstream
/// default... here -1 marks no element.
pub fn execute(geo: &Geometry, domain: Domain, sample_positions: &[[f32;3]])
    -> Result<Vec<i32>, &'static str> {
    if geo.positions.is_empty() {
        return Err("The source geometry must contain a mesh or a point cloud"); }
    let reps: Vec<[f32;3]> = match domain {
        Domain::Point => geo.positions.clone(),
        Domain::Edge => geo.edges.iter().map(|e| centroid(geo, e)).collect(),
        Domain::Face => geo.faces.iter().map(|f| centroid(geo, f)).collect(),
        Domain::Corner => geo.faces.iter().flat_map(|f| f.iter())
            .map(|&v| geo.positions[v]).collect(),
    };
    Ok(sample_positions.iter().map(|&p| {
        reps.iter().enumerate().min_by(|(_,a),(_,b)|
            dist2(p,**a).partial_cmp(&dist2(p,**b)).unwrap_or(std::cmp::Ordering::Equal))
            .map(|(i,_)| i as i32).unwrap_or(-1)
    }).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
fn geo() -> Geometry { Geometry { positions: vec![[0.0,0.0,0.0],[2.0,0.0,0.0],
        [2.0,2.0,0.0],[0.0,2.0,0.0]], edges: vec![[0,1],[1,2]],
        faces: vec![vec![0,1,2,3]], is_pointcloud: false } }
    #[test] fn nearest_domains() {
        assert_eq!(execute(&geo(),Domain::Point,&[[1.9,0.1,0.0]]).unwrap(),vec![1]);
        assert_eq!(execute(&geo(),Domain::Edge,&[[2.0,1.0,0.0]]).unwrap(),vec![1]);
        assert_eq!(execute(&geo(),Domain::Face,&[[0.0,0.0,5.0]]).unwrap(),vec![0]);
        assert_eq!(execute(&geo(),Domain::Corner,&[[0.1,1.9,0.0]]).unwrap(),vec![3]); }
    #[test] fn empty_errors() { assert!(execute(&Geometry::default(),Domain::Point,
        &[[0.0;3]]).is_err()); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 2);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
