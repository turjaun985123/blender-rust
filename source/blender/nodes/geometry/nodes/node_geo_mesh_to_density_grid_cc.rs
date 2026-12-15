// Rust port of `source/blender/nodes/geometry/nodes/node_geo_mesh_to_density_grid.cc` (upstream 7d892b4e).
// Mesh to Density Grid: filled fog grid from mesh interior.
// Node/socket/property definition tables plus execution logic over
// stand-in geometry/value types (no upstream code copied).

pub const ORIGINAL_PATH: &str = "source/blender/nodes/geometry/nodes/node_geo_mesh_to_density_grid.cc";
pub const ORIGINAL_LINES: u32 = 79;
pub const STATUS: &str = "written-partial: OpenVDB meshing replaced by voxel centre inside-test on stand-in grid";

pub const UI_NAMES: &[&str] = &["Mesh to Density Grid"];
pub const UI_DESCRIPTION: &str = "Create a filled volume grid from a mesh";
pub const IDNAMES: &[&str] = &["GeometryNodeMeshToDensityGrid", "GeometryNodeMeshToDensityGrid"];
pub const ENUM_NAME_LEGACY: &[&str] = &["MESH_TO_DENSITY_GRID"];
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
    SocketDef { name: "Mesh", identifier: "Mesh", socket_type: "Geometry", structure_type: "Single", default_value: "", min: "", max: "", flags: "", description: "Mesh whose inner volume is converted to a density grid" },
    SocketDef { name: "Density", identifier: "Density", socket_type: "Float", structure_type: "Single", default_value: "1.0f", min: "0.01f", max: "FLT_MAX", flags: "", description: "" },
    SocketDef { name: "Voxel Size", identifier: "Voxel Size", socket_type: "Float", structure_type: "Single", default_value: "0.3f", min: "0.01f", max: "FLT_MAX", flags: "", description: "" },
    SocketDef { name: "Gradient Width", identifier: "Gradient Width", socket_type: "Float", structure_type: "Single", default_value: "0.2f", min: "0.0001f", max: "FLT_MAX", flags: "", description: "Width of the gradient inside of the mesh" },
];

pub const OUTPUTS: &[SocketDef] = &[
    SocketDef { name: "Density Grid", identifier: "Density Grid", socket_type: "Float", structure_type: "Grid", default_value: "", min: "", max: "", flags: "", description: "" },
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DensityGrid { pub dims: [usize; 3], pub origin: [f32; 3], pub voxel_size: f32,
                         pub values: Vec<f32> }
/// Point-in-mesh test via the generalized winding number: the summed
/// signed solid angles of all triangles as seen from `p`, divided by
/// 4*pi, is +/-1 inside a closed mesh (sign follows triangle
/// orientation) and 0 outside. This replaces a +X ray-parity test,
/// which double-counted crossings where the ray passed exactly through
/// the diagonal shared by two triangles of a quad face (inclusive
/// barycentric tests on both triangles), flipping parity and leaving
/// e.g. the y == z voxel centres of a unit cube classified outside.
/// Upstream fills the interior via OpenVDB meshToVolume/sdfToFogVolume,
/// so every interior voxel centre must classify as inside.
pub fn point_inside(p: [f32;3], tris: &[[[f32;3];3]]) -> bool {
    let sub = |a: [f32;3]| -> [f64;3] {
        [a[0] as f64 - p[0] as f64, a[1] as f64 - p[1] as f64, a[2] as f64 - p[2] as f64]
    };
    let dot = |a: [f64;3], b: [f64;3]| a[0]*b[0] + a[1]*b[1] + a[2]*b[2];
    let mut solid_angle = 0.0f64;
    for t in tris {
        let (a, b, c) = (sub(t[0]), sub(t[1]), sub(t[2]));
        let (la, lb, lc) = (dot(a, a).sqrt(), dot(b, b).sqrt(), dot(c, c).sqrt());
        if la == 0.0 || lb == 0.0 || lc == 0.0 { continue; }
        // Van Oosterom & Strackee signed solid angle of triangle abc.
        let cross_bc = [b[1]*c[2] - b[2]*c[1], b[2]*c[0] - b[0]*c[2], b[0]*c[1] - b[1]*c[0]];
        let num = dot(a, cross_bc);
        let den = la*lb*lc + dot(a, b)*lc + dot(b, c)*la + dot(c, a)*lb;
        solid_angle += 2.0 * num.atan2(den);
    }
    (solid_angle / (4.0 * std::f64::consts::PI)).abs() > 0.5
}
/// Voxels whose centres are inside get `density`, with a linear ramp of
/// `gradient_width` (world units) measured by distance-to-inside steps
/// approximated on the grid. Non-positive voxel size yields empty grid.
pub fn execute(tris: &[[[f32;3];3]], density: f32, voxel_size: f32, gradient_width: f32) -> DensityGrid {
    if tris.is_empty() || voxel_size <= 0.0 { return DensityGrid::default(); }
    let (mut lo, mut hi) = ([f32::MAX;3], [f32::MIN;3]);
    for t in tris { for p in t { for k in 0..3 { lo[k]=lo[k].min(p[k]); hi[k]=hi[k].max(p[k]); } } }
    let dims = [0,1,2].map(|k| (((hi[k]-lo[k]) / voxel_size).ceil() as usize).max(1));
    let mut values = vec![0.0; dims[0]*dims[1]*dims[2]];
    for z in 0..dims[2] { for y in 0..dims[1] { for x in 0..dims[0] {
        let c = [lo[0]+(x as f32+0.5)*voxel_size, lo[1]+(y as f32+0.5)*voxel_size,
                 lo[2]+(z as f32+0.5)*voxel_size];
        if point_inside(c, tris) {
            // Depth proxy: min distance to bounds of the inside region is
            // approximated by distance to the mesh AABB faces.
            let depth = (0..3).map(|k| (c[k]-lo[k]).min(hi[k]-c[k])).fold(f32::MAX, f32::min);
            let ramp = if gradient_width > 0.0 { (depth/gradient_width).clamp(0.0,1.0) } else { 1.0 };
            values[(z*dims[1]+y)*dims[0]+x] = density * ramp;
        }
    } } }
    DensityGrid { dims, origin: lo, voxel_size, values }
}

#[cfg(test)]
mod tests {
    use super::*;
fn cube_tris() -> Vec<[[f32;3];3]> { let v=[[0.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[0.0,1.0,0.0],
        [0.0,0.0,1.0],[1.0,0.0,1.0],[1.0,1.0,1.0],[0.0,1.0,1.0]];
        [[0,2,1],[0,3,2],[4,5,6],[4,6,7],[0,1,5],[0,5,4],[1,2,6],[1,6,5],[2,3,7],[2,7,6],[3,0,4],[3,4,7]]
        .iter().map(|f| [v[f[0]],v[f[1]],v[f[2]]]).collect() }
    #[test] fn filled_cube() { let g = execute(&cube_tris(), 2.0, 0.25, 0.0);
        assert_eq!(g.dims, [4,4,4]); assert!(g.values.iter().all(|&v| v == 2.0)); }
    #[test] fn empty_inputs() { assert_eq!(execute(&[], 1.0, 0.1, 0.0).values.len(), 0);
        assert_eq!(execute(&cube_tris(), 1.0, 0.0, 0.0).values.len(), 0); }
    #[test] fn tables() {
        assert_eq!(INPUTS.len(), 4);
        assert_eq!(OUTPUTS.len(), 1);
        assert!(!UI_NAMES.is_empty());
    }
}
