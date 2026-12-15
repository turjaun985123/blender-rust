//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_proximity.cc` (upstream 7d892b4e).
//! Geometry Proximity: closest point on target points/edges/faces per group.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_proximity.cc";
pub const ORIGINAL_LINES: u32 = 413;
pub const STATUS: &str = "written-partial: BVH acceleration replaced by brute-force closest search";

pub const UI_NAMES: &[&str] = &["Geometry Proximity"];
pub const UI_DESCRIPTION: &str = "Compute the closest location on the target geometry";
pub const IDNAMES: &[&str] = &["GeometryNodeProximity", "GeometryNodeProximity"];
pub const ENUM_NAME_LEGACY: &[&str] = &["PROXIMITY"];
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
    PropertyDef { name: "target_element", kind: "enum", default_value: "FACES", items: "POINTS,EDGES,FACES" },
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Geometry", identifier: "Target", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "only_realized_data", description: "Geometry to find the closest point on" },
    SocketDef { name: "Group ID", identifier: "Group ID", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "Splits the elements of the input geometry into groups which can be sampled individually" },
    SocketDef { name: "Sample Position", identifier: "Source Position", socket_type: "Vector", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Sample Group ID", identifier: "Sample Group ID", socket_type: "Int", structure_type: "Dynamic", default_value: "", min: "", max: "", flags: "hide_value", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Position", identifier: "Position", socket_type: "Vector", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Distance", identifier: "Distance", socket_type: "Float", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "" },
    SocketDef { name: "Is Valid", identifier: "Is Valid", socket_type: "Bool", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Whether the sampling was successful. It can fail when the sampled group is empty" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum TargetElement { Points, Edges, Faces }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Target { pub positions: Vec<[f32;3]>, pub edges: Vec<[usize;2]>,
                    pub faces: Vec<Vec<usize>>, pub group_ids: Vec<i32> }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample { pub position: [f32;3], pub distance: f32, pub is_valid: bool }
fn sub(a:[f32;3],b:[f32;3])->[f32;3]{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn dot(a:[f32;3],b:[f32;3])->f32{a[0]*b[0]+a[1]*b[1]+a[2]*b[2]}
fn closest_segment(p:[f32;3],a:[f32;3],b:[f32;3])->[f32;3]{
    let ab=sub(b,a); let t=(dot(sub(p,a),ab)/dot(ab,ab).max(1e-12)).clamp(0.0,1.0);
    [a[0]+ab[0]*t,a[1]+ab[1]*t,a[2]+ab[2]*t] }
fn closest_triangle(p:[f32;3],t:[[f32;3];3])->[f32;3]{
    let (a,b,c)=(t[0],t[1],t[2]); let (ab,ac,ap)=(sub(b,a),sub(c,a),sub(p,a));
    let (d1,d2,d3,d4,d5)=(dot(ab,ap),dot(ac,ap),dot(ab,ab),dot(ab,ac),dot(ac,ac));
    let den=d3*d5-d4*d4;
    if den.abs()>1e-12 { let v=(d5*d1-d4*d2)/den; let w=(d3*d2-d4*d1)/den;
        if v>=0.0 && w>=0.0 && v+w<=1.0 {
            return [a[0]+ab[0]*v+ac[0]*w,a[1]+ab[1]*v+ac[1]*w,a[2]+ab[2]*v+ac[2]*w]; } }
    [closest_segment(p,a,b),closest_segment(p,b,c),closest_segment(p,c,a)]
        .into_iter().min_by(|x,y| dot(sub(p,*x),sub(p,*x))
            .partial_cmp(&dot(sub(p,*y),sub(p,*y))).unwrap_or(std::cmp::Ordering::Equal))
        .unwrap_or(a)
}
/// Group IDs restrict the target elements considered (element group for
/// points; first-vertex group stand-in for edges/faces). Empty group
/// yields Is Valid = false, position = sample position, distance 0.
pub fn execute(target: &Target, element: TargetElement,
               sample_positions: &[[f32;3]], sample_group_ids: &[i32]) -> Vec<Sample> {
    let group_of = |elem: usize, vert: usize| -> i32 {
        target.group_ids.get(match element { TargetElement::Points => elem, _ => vert })
            .copied().unwrap_or(0) };
    sample_positions.iter().enumerate().map(|(i, &p)| {
        let gid = sample_group_ids.get(i).copied().unwrap_or(0);
        let mut best: Option<[f32;3]> = None; let mut best_d2 = f32::MAX;
        let mut consider = |q: [f32;3]| { let d2 = dot(sub(p,q),sub(p,q));
            if d2 < best_d2 { best_d2 = d2; best = Some(q); } };
        match element {
            TargetElement::Points => for (ei, &q) in target.positions.iter().enumerate() {
                if group_of(ei, ei) == gid { consider(q); } },
            TargetElement::Edges => for (ei, e) in target.edges.iter().enumerate() {
                if group_of(ei, e[0]) == gid {
                    consider(closest_segment(p, target.positions[e[0]], target.positions[e[1]])); } },
            TargetElement::Faces => for (ei, f) in target.faces.iter().enumerate() {
                if !f.is_empty() && group_of(ei, f[0]) == gid {
                    // Fan-triangulate the face.
                    for t in 1..f.len().saturating_sub(1) {
                        consider(closest_triangle(p, [target.positions[f[0]],
                            target.positions[f[t]], target.positions[f[t+1]]])); } } },
        }
        match best { Some(q) => Sample { position: q, distance: best_d2.sqrt(), is_valid: true },
                     None => Sample { position: p, distance: 0.0, is_valid: false } }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
fn target() -> Target { Target { positions: vec![[0.0,0.0,0.0],[2.0,0.0,0.0],[2.0,2.0,0.0],[0.0,2.0,0.0]],
        edges: vec![[0,1]], faces: vec![vec![0,1,2,3]], group_ids: vec![] } }
    #[test] fn closest_face_point() { let s=execute(&target(),TargetElement::Faces,
        &[[1.0,1.0,3.0]],&[0]); assert!(s[0].is_valid);
        assert_eq!(s[0].position,[1.0,1.0,0.0]); assert_eq!(s[0].distance,3.0); }
    #[test] fn empty_group_invalid() { let mut t=target(); t.group_ids=vec![1,1,1,1];
        let s=execute(&t,TargetElement::Points,&[[0.0;3]],&[0]); assert!(!s[0].is_valid); }
    #[test] fn closest_edge() { let s=execute(&target(),TargetElement::Edges,
        &[[1.0,1.0,0.0]],&[0]); assert_eq!(s[0].position,[1.0,0.0,0.0]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 4);
        assert_eq!(OUTPUTS.len(), 3);
        assert!(!UI_NAMES.is_empty());
    }
}
