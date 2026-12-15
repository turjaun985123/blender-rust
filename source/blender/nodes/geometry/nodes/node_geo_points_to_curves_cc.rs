//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_points_to_curves.cc` (upstream 7d892b4e).
//! Points to Curves: group points into poly splines ordered by weight.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_points_to_curves.cc";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written";

pub const UI_NAMES: &[&str] = &["Points to Curves"];
pub const UI_DESCRIPTION: &str = "Split all points to curve by its group ID and reorder by weight";
pub const IDNAMES: &[&str] = &["GeometryNodePointsToCurves", "GeometryNodePointsToCurves"];
pub const ENUM_NAME_LEGACY: &[&str] = &["POINTS_TO_CURVES"];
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
];

pub const INPUTS: &[SocketDef] = &[
    SocketDef { name: "Points", identifier: "Points", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Points to generate curves from" },
    SocketDef { name: "Curve Group ID", identifier: "Curve Group ID", socket_type: "Int", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "A curve is created for every distinct group ID. All points with the same ID are put into the same curve" },
    SocketDef { name: "Weight", identifier: "Weight", socket_type: "Float", structure_type: "Field", default_value: "", min: "", max: "", flags: "hide_value,evaluated_geometry_field", description: "Determines the order of points in each curve" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Curves", identifier: "Curves", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "propagate_all_geometry", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spline { pub group_id: i32, pub points: Vec<[f32;3]> }
/// Points are grouped by Curve Group ID (first-seen group order), each
/// group sorted by Weight ascending (stable for equal weights).
pub fn execute(positions: &[[f32;3]], group_ids: &[i32], weights: &[f32]) -> Vec<Spline> {
    let mut groups: Vec<i32> = Vec::new();
    for i in 0..positions.len() {
        let g = group_ids.get(i).copied().unwrap_or(0);
        if !groups.contains(&g) { groups.push(g); }
    }
    groups.iter().map(|&g| {
        let mut idx: Vec<usize> = (0..positions.len())
            .filter(|&i| group_ids.get(i).copied().unwrap_or(0) == g).collect();
        idx.sort_by(|&a, &b| weights.get(a).copied().unwrap_or(0.0)
            .partial_cmp(&weights.get(b).copied().unwrap_or(0.0))
            .unwrap_or(std::cmp::Ordering::Equal));
        Spline { group_id: g, points: idx.iter().map(|&i| positions[i]).collect() }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn grouping_and_order() {
        let pos=[[0.0,0.0,0.0],[1.0,0.0,0.0],[2.0,0.0,0.0],[3.0,0.0,0.0]];
        let s=execute(&pos,&[1,0,1,0],&[2.0,1.0,1.0,0.0]);
        assert_eq!(s.len(),2); assert_eq!(s[0].group_id,1);
        assert_eq!(s[0].points,vec![[2.0,0.0,0.0],[0.0,0.0,0.0]]);
        assert_eq!(s[1].points,vec![[3.0,0.0,0.0],[1.0,0.0,0.0]]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
