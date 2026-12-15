//! Rust port of `source/blender/nodes/geometry/nodes/node_geo_points_to_sdf_grid.cc` (upstream 7d892b4e).
//! Points to SDF Grid: signed distance to point spheres.
//! Node/socket/property definition tables plus execution logic over
//! stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_points_to_sdf_grid.cc";
pub const ORIGINAL_LINES: u32 = 127;
pub const STATUS: &str = "written-partial: OpenVDB SDF replaced by analytic sphere distance on stand-in grid";

pub const UI_NAMES: &[&str] = &["Points to SDF Grid"];
pub const UI_DESCRIPTION: &str = "Create a signed distance volume grid from points";
pub const IDNAMES: &[&str] = &["GeometryNodePointsToSDFGrid", "GeometryNodePointsToSDFGrid"];
pub const ENUM_NAME_LEGACY: &[&str] = &["POINTS_TO_SDF_GRID"];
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
    SocketDef { name: "Points", identifier: "Points", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Points whose volume is converted to a signed distance field grid" },
    SocketDef { name: "Radius", identifier: "Radius", socket_type: "Float", structure_type: "Field", default_value: "0.5f", min: "0.0f", max: "", flags: "evaluated_geometry_field", description: "" },
    SocketDef { name: "Voxel Size", identifier: "Voxel Size", socket_type: "Float", structure_type: "Single", default_value: "0.3f", min: "0.01f", max: "", flags: "", description: "" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "SDF Grid", identifier: "SDF Grid", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SdfGrid { pub dims: [usize;3], pub origin: [f32;3], pub voxel_size: f32, pub values: Vec<f32> }
/// SDF at a point = min over spheres of (distance to centre - radius).
pub fn sdf_at(p: [f32;3], centres: &[[f32;3]], radii: &[f32]) -> f32 {
    centres.iter().enumerate().map(|(i, c)| {
        let d = ((p[0]-c[0]).powi(2) + (p[1]-c[1]).powi(2) + (p[2]-c[2]).powi(2)).sqrt();
        d - radii.get(i).copied().unwrap_or(0.05)
    }).fold(f32::MAX, f32::min)
}
pub fn execute(centres: &[[f32;3]], radii: &[f32], voxel_size: f32) -> SdfGrid {
    if centres.is_empty() || voxel_size <= 0.0 { return SdfGrid::default(); }
    let (mut lo, mut hi) = ([f32::MAX;3], [f32::MIN;3]);
    for (i, c) in centres.iter().enumerate() {
        let r = radii.get(i).copied().unwrap_or(0.05);
        for k in 0..3 { lo[k] = lo[k].min(c[k]-r); hi[k] = hi[k].max(c[k]+r); }
    }
    let dims = [0,1,2].map(|k| (((hi[k]-lo[k])/voxel_size).ceil() as usize).max(1));
    let mut values = vec![0.0; dims[0]*dims[1]*dims[2]];
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let c = [lo[0]+(x as f32+0.5)*voxel_size, lo[1]+(y as f32+0.5)*voxel_size,
                 lo[2]+(z as f32+0.5)*voxel_size];
        values[(z*dims[1]+y)*dims[0]+x] = sdf_at(c, centres, radii);
    } } }
    SdfGrid { dims, origin: lo, voxel_size, values }
}

#[cfg(test)]
mod tests {
    use super::*;
#[test] fn sphere_sdf() { assert!((sdf_at([2.0,0.0,0.0],&[[0.0;3]],&[1.0])-1.0).abs()<1e-6);
        assert!(sdf_at([0.0;3],&[[0.0;3]],&[1.0]) < 0.0);
        let g=execute(&[[0.0;3]],&[1.0],0.5); assert_eq!(g.dims,[4,4,4]); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 3);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
