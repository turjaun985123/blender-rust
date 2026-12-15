//! Rust mirror of upstream `intern/cycles/kernel/util/nanovdb.h`.

pub const ORIGINAL_PATH: &str = "intern/cycles/kernel/util/nanovdb.h";
pub const ORIGINAL_LINES: u32 = 436;
pub const STATUS: &str = "written-partial: binary NanoVDB layout and pointer-chasing omitted; records and accessor over stand-in tiles";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn splat(v: f32) -> Self { Self::new(v, v, v) }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn mul(self, o: Self) -> Self { Self::new(self.x*o.x, self.y*o.y, self.z*o.z) }
    pub fn dot(self, o: Self) -> f32 { self.x*o.x + self.y*o.y + self.z*o.z }
    pub fn cross(self, o: Self) -> Self { Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn normalize(self) -> Self { let l=self.len(); if l>0.0 { self.scale(1.0/l) } else { self } }
    pub fn max(self, o: Self) -> Self { Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z)) }
    pub fn lerp(self, o: Self, t: f32) -> Self { self.scale(1.0-t).add(o.scale(t)) }
    pub fn floor(self) -> Self { Self::new(self.x.floor(), self.y.floor(), self.z.floor()) }
}

use std::collections::HashMap;
pub const NANOVDB_DATA_ALIGNMENT: usize = 32;
pub const NANOVDB_USE_SINGLE_ROOT_KEY: bool = true;
pub type Coord = [i32; 3];
pub fn ptr_add_offset(base: usize, offset: i64) -> usize {
    (base as i64 + offset).max(0) as usize
}
#[derive(Clone, Debug, PartialEq)]
pub struct Mask<const LOG2DIM: u32> { pub words: Vec<u64> }
impl<const LOG2DIM: u32> Mask<LOG2DIM> {
    pub const SIZE: u32 = 1 << (3 * LOG2DIM);
    pub const WORD_COUNT: u32 = Self::SIZE >> 6;
    pub fn new() -> Self { Self { words: vec![0; Self::WORD_COUNT.max(1) as usize] } }
    pub fn is_off(&self, n: u32) -> bool {
        self.words.get((n >> 6) as usize).map(|w| w & (1u64 << (n & 63)) == 0).unwrap_or(true)
    }
    pub fn set_on(&mut self, n: u32) {
        if let Some(w) = self.words.get_mut((n >> 6) as usize) { *w |= 1u64 << (n & 63); }
    }
    pub fn count_on(&self) -> u32 { self.words.iter().map(|w| w.count_ones()).sum() }
}
impl<const LOG2DIM: u32> Default for Mask<LOG2DIM> { fn default() -> Self { Self::new() } }
pub const GRID_MAX_NAME_SIZE: usize = 256;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid {
    pub magic: u64, pub checksum: u64, pub version: u32, pub flags: u32,
    pub grid_index: u32, pub grid_count: u32, pub grid_size: u64, pub grid_name: String,
    pub map: [u8; 264], pub world_bbox: [u8; 48], pub voxel_size: [u8; 24],
    pub grid_class: u32, pub grid_type: u32, pub data0: u32, pub data1: u64, pub data2: u64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tree {
    pub node_offset: [i64; 4], pub node_count: [u32; 3], pub tile_count: [u32; 3],
    pub voxel_count: u64,
}
pub fn coord_to_key(ijk: Coord, total: u32) -> u64 {
    ((ijk[2] as u32 >> total) as u64)
        | (((ijk[1] as u32 >> total) as u64) << 21)
        | (((ijk[0] as u32 >> total) as u64) << 42)
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RootTile<V> { pub child: i64, pub state: u32, pub value: V }
#[derive(Clone, Debug, PartialEq)]
pub struct RootNode<V> {
    pub bbox: [Coord; 2], pub table_size: u32, pub background: V,
    pub minimum: V, pub maximum: V, pub average: f32, pub std_devi: f32,
    pub tiles: HashMap<u64, RootTile<V>>,
}
impl<V: Copy> RootNode<V> {
    pub fn probe_tile(&self, ijk: Coord, total: u32) -> Option<&RootTile<V>> {
        self.tiles.get(&coord_to_key(ijk, total))
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct InternalNode<V, const LOG2DIM: u32> {
    pub bbox: [Coord; 2], pub flags: u64, pub minimum: V, pub maximum: V,
    pub average: f32, pub std_devi: f32, pub values: HashMap<u32, V>,
    pub children: HashMap<u32, i64>,
}
impl<V, const LOG2DIM: u32> InternalNode<V, LOG2DIM> {
    pub const TOTAL: u32 = LOG2DIM; // plus child total in the full tree (see level dims below)
    pub const SIZE: u32 = 1 << (3 * LOG2DIM);
    pub fn coord_to_offset(ijk: Coord, total: u32) -> u32 {
        let m = (1u32 << total) - 1;
        let (x, y, z) = ((ijk[0] as u32 & m) >> (total - LOG2DIM),
                         (ijk[1] as u32 & m) >> (total - LOG2DIM),
                         (ijk[2] as u32 & m) >> (total - LOG2DIM));
        (x << (2 * LOG2DIM)) | (y << LOG2DIM) | z
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct LeafData<V, const LOG2DIM: u32> {
    pub bbox_min: Coord, pub bbox_dif: [u8; 3], pub flags: u8,
    pub minimum: V, pub maximum: V, pub average: f32, pub std_devi: f32,
    pub values: Vec<V>,
}
impl<V: Copy + Default, const LOG2DIM: u32> LeafData<V, LOG2DIM> {
    pub const SIZE: u32 = 1 << (3 * LOG2DIM);
    pub fn get_value(&self, i: u32) -> V {
        self.values.get(i as usize).copied().unwrap_or_default()
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LeafFnBase {
    pub bbox_min: Coord, pub bbox_dif: [u8; 3], pub flags: u8,
    pub minimum: f32, pub quantum: f32, pub min: u16, pub max: u16, pub avg: u16, pub dev: u16,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Fp16;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FpN;
pub fn fp16_leaf_value(base: &LeafFnBase, code: u16) -> f32 {
    code as f32 * base.quantum + base.minimum
}
pub fn fpn_leaf_value(base: &LeafFnBase, packed: &[u32], i: u32) -> f32 {
    let b = (base.flags >> 5) as u32;
    let word = packed.get((i >> (5 - b.min(5))) as usize).copied().unwrap_or(0);
    let bits = 1u32 << b;
    let mask = if bits >= 32 { u32::MAX } else { (1u32 << bits) - 1 };
    let shift = (i & ((1u32 << (5 - b.min(5))) - 1)) * bits;
    ((word >> shift) & mask) as f32 * base.quantum + base.minimum
}
pub const LEAF_LOG2DIM: u32 = 3;
pub const LOWER_LOG2DIM: u32 = 4;
pub const UPPER_LOG2DIM: u32 = 5;
pub const LEAF_TOTAL: u32 = 3;
pub const LOWER_TOTAL: u32 = 7;
pub const UPPER_TOTAL: u32 = 12;
pub fn leaf_coord_to_offset(ijk: Coord) -> u32 {
    let m = (1u32 << LEAF_LOG2DIM) - 1;
    (((ijk[0] as u32 & m) << (2 * LEAF_LOG2DIM))
     | ((ijk[1] as u32 & m) << LEAF_LOG2DIM) | (ijk[2] as u32 & m))
}
/// Stand-in accessor: sparse voxel map plus background value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReadAccessor {
    pub background: f32, pub voxels: HashMap<Coord, f32>,
    pub cached_leaf_origin: Option<Coord>,
}
impl ReadAccessor {
    pub fn new(background: f32) -> Self { Self { background, ..Default::default() } }
    pub fn get_value(&mut self, ijk: Coord) -> f32 {
        self.cached_leaf_origin = Some([ijk[0] & !7, ijk[1] & !7, ijk[2] & !7]);
        self.voxels.get(&ijk).copied().unwrap_or(self.background)
    }
    pub fn is_active(&self, ijk: Coord) -> bool { self.voxels.contains_key(&ijk) }
}
pub type CachedReadAccessor = ReadAccessor;
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn mask_and_accessor() {
        let mut m = Mask::<3>::new();
        assert!(m.is_off(5));
        m.set_on(5);
        assert!(!m.is_off(5) && m.count_on() == 1);
        assert_eq!(leaf_coord_to_offset([1, 2, 3]), (1 << 6) | (2 << 3) | 3);
        let mut acc = ReadAccessor::new(0.25);
        acc.voxels.insert([1, 2, 3], 9.0);
        assert_eq!(acc.get_value([1, 2, 3]), 9.0);
        assert_eq!(acc.get_value([0, 0, 0]), 0.25);
        assert_eq!(coord_to_key([4096, 0, 0], UPPER_TOTAL), 1u64 << 42);
    }
}
