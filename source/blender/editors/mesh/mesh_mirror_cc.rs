//! Mesh mirror tables: spatial-hash lookup of X-mirrored verts and
//! topological mirror ordering (hash/sort of vert neighborhoods),
//! over stand-in positions and edge lists.
pub const ORIGINAL_PATH: &str = "source/blender/editors/mesh/mesh_mirror.cc";
pub const ORIGINAL_LINES: u32 = 366;
pub const STATUS: &str = "written-partial: BMesh/DNA mesh access and global table lifetime management omitted; spatial and topological mirror table logic implemented over stand-ins";

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct MirrorSpatialTable {
    cell_size: f32,
    axis: usize,
    cells: HashMap<(i32, i32, i32), Vec<usize>>,
    positions: Vec<[f32; 3]>,
}
impl MirrorSpatialTable {
    /// ED_mesh_mirror_spatial_table_begin.
    pub fn begin(positions: &[[f32; 3]], axis: usize, tolerance: f32) -> Self {
        let cell_size = tolerance.max(1e-6);
        let mut cells: HashMap<(i32, i32, i32), Vec<usize>> = HashMap::new();
        for (i, p) in positions.iter().enumerate() {
            cells.entry(Self::cell_of(*p, cell_size)).or_default().push(i);
        }
        Self { cell_size, axis, cells, positions: positions.to_vec() }
    }
    fn cell_of(p: [f32; 3], cell: f32) -> (i32, i32, i32) {
        ((p[0] / cell).floor() as i32, (p[1] / cell).floor() as i32, (p[2] / cell).floor() as i32)
    }
    /// ED_mesh_mirror_spatial_table_lookup: nearest vert to the mirror
    /// of `co` across the axis, within tolerance; -1 when none.
    pub fn lookup(&self, co: [f32; 3], tolerance: f32) -> i32 {
        let mut want = co; want[self.axis] = -want[self.axis];
        let center = Self::cell_of(want, self.cell_size);
        let mut best: Option<(usize, f32)> = None;
        for dx in -1..=1 { for dy in -1..=1 { for dz in -1..=1 {
            if let Some(list) = self.cells.get(&(center.0 + dx, center.1 + dy, center.2 + dz)) {
                for &i in list {
                    let c = self.positions[i];
                    let d = (c[0]-want[0]).powi(2) + (c[1]-want[1]).powi(2) + (c[2]-want[2]).powi(2);
                    if d <= tolerance * tolerance && best.map(|(_, bd)| d < bd).unwrap_or(true) {
                        best = Some((i, d));
                    }
                }
            }
        } } }
        best.map(|(i, _)| i as i32).unwrap_or(-1)
    }
    /// Partner index for every vert.
    pub fn all_partners(&self, tolerance: f32) -> Vec<i32> {
        self.positions.iter().map(|p| self.lookup(*p, tolerance)).collect()
    }
}

/// Topological mirror entry: a vert plus a hash of its neighborhood
/// (sorted neighbor valences / edge lengths), used to match mirrored
/// verts by topology rather than position.
#[derive(Clone, Debug, PartialEq)]
pub struct MirrTopoVert {
    pub index: usize,
    pub hash: u64,
    pub valence: usize,
}
fn topo_hash(neighbors: &[usize], positions: &[[f32; 3]], index: usize) -> u64 {
    // Order-independent hash over neighbor distances (quantized) so
    // mirrored neighborhoods hash alike.
    let mut acc: u64 = 0x9e3779b97f4a7c15 ^ (neighbors.len() as u64).wrapping_mul(0x100000001b3);
    for &j in neighbors {
        let a = positions[index]; let b = positions[j];
        let d = ((a[0]-b[0]).powi(2) + (a[1]-b[1]).powi(2) + (a[2]-b[2]).powi(2)).sqrt();
        let q = (d * 10000.0).round() as u64;
        acc ^= q.wrapping_mul(0x9e3779b97f4a7c15).rotate_left(23);
    }
    acc
}
#[derive(Clone, Debug, Default)]
pub struct MirrorTopoTable {
    pub verts: Vec<MirrTopoVert>,
    /// Partner per vert index, -1 when unmatched.
    pub partner: Vec<i32>,
    pub vert_count_at_build: usize,
    pub edge_count_at_build: usize,
}
impl MirrorTopoTable {
    /// ED_mesh_mirrtopo_init: build entries, sort by hash, then pair
    /// verts whose hashes match and whose positions mirror.
    pub fn init(positions: &[[f32; 3]], edges: &[[usize; 2]], axis: usize, tolerance: f32) -> Self {
        let mut neighbors: Vec<Vec<usize>> = vec![Vec::new(); positions.len()];
        for e in edges { neighbors[e[0]].push(e[1]); neighbors[e[1]].push(e[0]); }
        let mut verts: Vec<MirrTopoVert> = (0..positions.len()).map(|i| MirrTopoVert {
            index: i, hash: topo_hash(&neighbors[i], positions, i), valence: neighbors[i].len(),
        }).collect();
        verts.sort_by(|a, b| a.hash.cmp(&b.hash).then(a.index.cmp(&b.index)));
        let spatial = MirrorSpatialTable::begin(positions, axis, tolerance);
        let mut partner = vec![-1i32; positions.len()];
        for v in &verts {
            let p = spatial.lookup(positions[v.index], tolerance);
            if p >= 0 {
                // Accept only when topology also matches (same hash),
                // unless it is the vert itself on the mirror plane.
                let ph = verts.iter().find(|x| x.index == p as usize).map(|x| x.hash);
                if ph == Some(v.hash) || p as usize == v.index {
                    partner[v.index] = p;
                }
            }
        }
        Self { verts, partner, vert_count_at_build: positions.len(), edge_count_at_build: edges.len() }
    }
    /// ED_mesh_mirrtopo_recalc_check: topology changed since build.
    pub fn recalc_needed(&self, vert_count: usize, edge_count: usize) -> bool {
        vert_count != self.vert_count_at_build || edge_count != self.edge_count_at_build
    }
    pub fn lookup(&self, index: usize) -> i32 { self.partner.get(index).copied().unwrap_or(-1) }
    pub fn free(&mut self) { *self = Self::default(); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad() -> (Vec<[f32; 3]>, Vec<[usize; 2]>) {
        (vec![[-1.0,0.0,0.0],[1.0,0.0,0.0],[1.0,1.0,0.0],[-1.0,1.0,0.0]],
         vec![[0,1],[1,2],[2,3],[3,0]])
    }
    #[test] fn spatial_lookup() {
        let (pos, _) = quad();
        let table = MirrorSpatialTable::begin(&pos, 0, 0.001);
        assert_eq!(table.lookup(pos[0], 0.001), 1);
        assert_eq!(table.lookup([5.0, 5.0, 5.0], 0.001), -1);
        assert_eq!(table.all_partners(0.001), vec![1, 0, 3, 2]);
    }
    #[test] fn topo_table() {
        let (pos, edges) = quad();
        let mut table = MirrorTopoTable::init(&pos, &edges, 0, 0.001);
        assert_eq!(table.lookup(0), 1);
        assert!(!table.recalc_needed(4, 4));
        assert!(table.recalc_needed(5, 4));
        table.free();
        assert_eq!(table.lookup(0), -1);
    }
}
