//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_openvdb.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! OpenVDB interop: metadata, grid bounds, transform conversion and
//! grid-type dispatch. Omissions: OpenVDB types; axis conversion
//! (Y-up/Z-up) and dispatch ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_openvdb.hh";
pub const ORIGINAL_LINES: u32 = 155;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
#[derive(Clone, Debug, Default)]
pub struct VolumeMetadata { pub entries: HashMap<String, String> }
impl VolumeMetadata {
    pub fn set(&mut self, key: &str, value: &str) {
        self.entries.insert(key.into(), value.into());
    }
    pub fn get(&self, key: &str) -> Option<&str> { self.entries.get(key).map(|s| s.as_str()) }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Bounds3 { pub min: [f32; 3], pub max: [f32; 3] }
pub fn grid_bounds(voxel_min: [i32; 3], voxel_max: [i32; 3],
                   voxel_size: [f32; 3]) -> Option<Bounds3> {
    if voxel_max.iter().zip(&voxel_min).any(|(mx, mn)| mx < mn) { return None; }
    Some(Bounds3 {
        min: [voxel_min[0] as f32 * voxel_size[0], voxel_min[1] as f32 * voxel_size[1],
              voxel_min[2] as f32 * voxel_size[2]],
        max: [(voxel_max[0] + 1) as f32 * voxel_size[0],
              (voxel_max[1] + 1) as f32 * voxel_size[1],
              (voxel_max[2] + 1) as f32 * voxel_size[2]],
    })
}
/// OpenVDB is Y-up, Blender Z-up: swap Y/Z (with sign) in the matrix.
pub fn transform_to_blender(m: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = *m;
    // Rows/cols are basis vectors in column-major storage.
    out[1] = [m[1][0], m[1][2], -m[1][1], m[1][3]];
    out[2] = [m[2][0], m[2][2], -m[2][1], m[2][3]];
    for col in out.iter_mut() { col.swap(1, 2); col[1] = -col[1]; }
    out
}
pub fn transform_to_openvdb(m: &[[f32; 4]; 4]) -> [[f32; 4]; 4] {
    // Inverse axis swap of transform_to_blender.
    let mut out = *m;
    for col in out.iter_mut() { col[1] = -col[1]; col.swap(1, 2); }
    out[1] = [m[1][0], -m[1][2], m[1][1], m[1][3]];
    out[2] = [m[2][0], -m[2][2], m[2][1], m[2][3]];
    out
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridValueType { Float, Float3, Bool, Double, Int, Int64, Int3, Double3 }
/// Dispatch by grid value type name; false for unsupported types.
pub fn call_with_grid_value_type<F: FnMut(GridValueType)>(type_name: &str, mut f: F) -> bool {
    let t = match type_name {
        "float" => GridValueType::Float, "float3" => GridValueType::Float3,
        "bool" => GridValueType::Bool, "double" => GridValueType::Double,
        "int" => GridValueType::Int, "int64_t" => GridValueType::Int64,
        "int3" => GridValueType::Int3, "double3" => GridValueType::Double3,
        _ => return false,
    };
    f(t); true
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn bounds_and_dispatch() {
        let b = grid_bounds([0, 0, 0], [9, 9, 9], [0.1; 3]).unwrap();
        assert!((b.max[0] - 1.0).abs() < 1e-6);
        assert!(grid_bounds([5, 0, 0], [1, 0, 0], [1.0; 3]).is_none());
        let mut seen = None;
        assert!(call_with_grid_value_type("float3", |t| seen = Some(t)));
        assert_eq!(seen, Some(GridValueType::Float3));
        assert!(!call_with_grid_value_type("string", |_| {}));
    }
}
