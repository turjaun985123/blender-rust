//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_volume_grid_process.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Processing volume-grid voxels/tiles/leaves. Omissions: OpenVDB
//! tree iteration; set/prune/background operations over voxel maps and
//! type dispatch are ported.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_volume_grid_process.hh";
pub const ORIGINAL_LINES: u32 = 175;
pub const STATUS: &str = "written-partial";


use std::collections::HashMap;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Coord(pub [i32; 3]);
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CoordBBox { pub min: Coord, pub max: Coord }
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)] #[repr(i8)]
pub enum VolumeGridType { #[default] Unknown = 0, Boolean, Float, Double, Int, Int64,
    Mask, VectorFloat, VectorDouble, VectorInt, Points }
#[derive(Clone, Debug, Default)]
pub struct GridBase {
    pub grid_type: VolumeGridType,
    pub voxels: HashMap<Coord, f64>, pub tiles: HashMap<Coord, f64>,
    pub background: f64,
}
pub fn set_grid_values(grid: &mut GridBase, values: &[f64], voxels: &[Coord]) {
    for (v, c) in values.iter().zip(voxels) { grid.voxels.insert(*c, *v); }
}
pub fn set_tile_values(grid: &mut GridBase, values: &[f64], tiles: &[CoordBBox]) {
    for (v, t) in values.iter().zip(tiles) { grid.tiles.insert(t.min, *v); }
}
pub fn set_grid_background(grid: &mut GridBase, value: f64) { grid.background = value; }
/// Set every inactive (absent) voxel in bounds to `value` as background.
pub fn set_inactive_values(grid: &mut GridBase, value: f64) {
    grid.background = value;
    grid.voxels.retain(|_, v| *v != value);
}
/// Remove voxels/tiles equal to background (prune inactive).
pub fn prune_inactive(grid: &mut GridBase) {
    let bg = grid.background;
    grid.voxels.retain(|_, v| *v != bg);
    grid.tiles.retain(|_, v| *v != bg);
}
pub fn cpp_type_to_grid_type(type_name: &str) -> Option<VolumeGridType> {
    match type_name {
        "bool" => Some(VolumeGridType::Boolean),
        "float" => Some(VolumeGridType::Float),
        "double" => Some(VolumeGridType::Double),
        "int" => Some(VolumeGridType::Int),
        "int64_t" => Some(VolumeGridType::Int64),
        "float3" => Some(VolumeGridType::VectorFloat),
        "double3" => Some(VolumeGridType::VectorDouble),
        "int3" => Some(VolumeGridType::VectorInt),
        _ => None,
    }
}
/// Dispatch on grid type (upstream templated call_with_grid_type).
pub fn call_with_grid_type<R, F: Fn(VolumeGridType) -> R>(grid: &GridBase, f: F) -> R {
    f(grid.grid_type)
}
/// Visit active voxels in deterministic (sorted) order.
pub fn process_voxels<F: FnMut(&[Coord])>(grid: &GridBase, chunk: usize, mut f: F) {
    let mut coords: Vec<Coord> = grid.voxels.keys().copied().collect();
    coords.sort_by_key(|c| c.0);
    for part in coords.chunks(chunk.max(1)) { f(part); }
}
pub fn process_tiles<F: FnMut(&[CoordBBox])>(grid: &GridBase, mut f: F) {
    let tiles: Vec<CoordBBox> = grid.tiles.keys()
        .map(|c| CoordBBox { min: *c, max: *c }).collect();
    f(&tiles);
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn set_and_prune() {
        let mut g = GridBase { grid_type: VolumeGridType::Float, ..Default::default() };
        set_grid_values(&mut g, &[1.0, 0.0], &[Coord([0;3]), Coord([1,0,0])]);
        set_grid_background(&mut g, 0.0);
        prune_inactive(&mut g);
        assert_eq!(g.voxels.len(), 1);
        assert_eq!(cpp_type_to_grid_type("float3"), Some(VolumeGridType::VectorFloat));
        assert_eq!(cpp_type_to_grid_type("string"), None);
    }
}
