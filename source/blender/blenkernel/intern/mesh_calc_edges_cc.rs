//! Mesh edge calculation: derive the deduplicated edge list from faces
//! (and optionally pre-existing loose edges) and rewrite per-corner edge
//! indices. Upstream parallelises hash maps keyed by an ordered-edge hash;
//! the same partitioning is kept here, executed sequentially, with a
//! deterministic serialisation order (existing edges first, then new face
//! edges in first-seen order).

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_calc_edges.cc";
pub const ORIGINAL_LINES: usize = 584;
pub const STATUS: &str = "written-partial: Mesh DNA storage, attribute propagation \
    (sharp_edge etc.) and multi-threaded parallel hash maps omitted; sequential equivalent implemented";

/// Undirected edge, smaller vertex first, so both orientations match.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OrderedEdge {
    pub v0: i32,
    pub v1: i32,
}
impl OrderedEdge {
    pub fn new(a: i32, b: i32) -> Self {
        if a <= b { Self { v0: a, v1: b } } else { Self { v0: b, v1: a } }
    }
    pub fn is_degenerate(&self) -> bool { self.v0 == self.v1 }
    pub fn as_array(&self) -> [i32; 2] { [self.v0, self.v1] }
}

#[derive(Clone, Debug, Default)]
pub struct MeshTopology {
    pub vert_count: usize,
    pub face_offsets: Vec<usize>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub edges: Vec<[i32; 2]>,
    pub edge_selected: Vec<bool>,
}
impl MeshTopology {
    pub fn face_count(&self) -> usize { self.face_offsets.len().saturating_sub(1) }
    pub fn face_corners(&self, face: usize) -> std::ops::Range<usize> {
        self.face_offsets[face]..self.face_offsets[face + 1]
    }
}

/// Mixing hash of an ordered edge, spreading consecutive edges over maps.
pub fn edge_hash_2(edge: OrderedEdge) -> u64 {
    let mut h = (edge.v0 as u32 as u64).wrapping_mul(0x9E37_79B1_85EB_CA87);
    h ^= (edge.v1 as u32 as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    h ^= h >> 29;
    h = h.wrapping_mul(0x1656_6679_19E3_779F);
    h ^ (h >> 32)
}

pub fn edge_to_hash_map_i(edge: OrderedEdge, parallel_mask: u32) -> usize {
    (edge_hash_2(edge) as u32 & parallel_mask) as usize
}

/// Power-of-two map count growing with mesh size; small meshes stay serial.
pub fn get_parallel_maps_count(corner_count: usize) -> usize {
    if corner_count < 4096 { 1 } else if corner_count < 65536 { 8 } else { 32 }
}

type EdgeMap = HashMap<OrderedEdge, i32>;

fn insert_edge(maps: &mut [EdgeMap], mask: u32, edge: OrderedEdge,
               keep: &mut Vec<Option<usize>>, source: Option<usize>) {
    let map = &mut maps[edge_to_hash_map_i(edge, mask)];
    if !map.contains_key(&edge) {
        map.insert(edge, keep.len() as i32);
        keep.push(source);
    }
}

fn add_existing_edges_to_hash_maps(mesh: &MeshTopology, maps: &mut [EdgeMap],
                                   mask: u32, keep: &mut Vec<Option<usize>>) {
    for (i, e) in mesh.edges.iter().enumerate() {
        insert_edge(maps, mask, OrderedEdge::new(e[0], e[1]), keep, Some(i));
    }
}

fn add_face_edges_to_hash_maps(mesh: &MeshTopology, maps: &mut [EdgeMap],
                               mask: u32, keep: &mut Vec<Option<usize>>) {
    for face in 0..mesh.face_count() {
        let r = mesh.face_corners(face);
        let n = r.len();
        if n < 2 { continue; }
        for k in 0..n {
            let edge = OrderedEdge::new(mesh.corner_verts[r.start + k],
                                        mesh.corner_verts[r.start + (k + 1) % n]);
            if !edge.is_degenerate() {
                insert_edge(maps, mask, edge, keep, None);
            }
        }
    }
}

/// Flatten maps into the final list sorted by discovery placeholder and
/// rewrite map values to final indices.
fn serialize_and_initialize_deduplicated_edges(
    maps: &mut [EdgeMap], keep: &[Option<usize>],
) -> (Vec<[i32; 2]>, Vec<Option<usize>>) {
    let mut entries: Vec<(i32, OrderedEdge)> =
        maps.iter().flat_map(|m| m.iter().map(|(e, &p)| (p, *e))).collect();
    entries.sort_by_key(|(p, _)| *p);
    let mask = (maps.len() - 1) as u32;
    let mut edges = Vec::with_capacity(entries.len());
    let mut sources = Vec::with_capacity(entries.len());
    for (final_index, (placeholder, edge)) in entries.iter().enumerate() {
        edges.push(edge.as_array());
        sources.push(keep[*placeholder as usize]);
        maps[edge_to_hash_map_i(*edge, mask)].insert(*edge, final_index as i32);
    }
    (edges, sources)
}

fn update_edge_indices_in_face_loops(mesh: &mut MeshTopology, maps: &[EdgeMap], mask: u32) {
    mesh.corner_edges = vec![-1; mesh.corner_verts.len()];
    for face in 0..mesh.face_count() {
        let r = mesh.face_corners(face);
        let n = r.len();
        if n < 2 { continue; }
        for k in 0..n {
            let edge = OrderedEdge::new(mesh.corner_verts[r.start + k],
                                        mesh.corner_verts[r.start + (k + 1) % n]);
            if edge.is_degenerate() { continue; }
            if let Some(&index) = maps[edge_to_hash_map_i(edge, mask)].get(&edge) {
                mesh.corner_edges[r.start + k] = index;
            }
        }
    }
}

/// True only at the first occurrence of each distinct (undirected) edge.
pub fn mask_first_distinct_edges(edges: &[[i32; 2]]) -> Vec<bool> {
    let mut seen: HashMap<OrderedEdge, ()> = HashMap::with_capacity(edges.len());
    edges.iter().map(|e| seen.insert(OrderedEdge::new(e[0], e[1]), ()).is_none()).collect()
}

/// Index of the first occurrence of each edge.
pub fn map_edge_to_span_index(edges: &[[i32; 2]]) -> Vec<i32> {
    let mut first: HashMap<OrderedEdge, i32> = HashMap::with_capacity(edges.len());
    edges.iter().enumerate()
        .map(|(i, e)| *first.entry(OrderedEdge::new(e[0], e[1])).or_insert(i as i32))
        .collect()
}

/// Recompute edges + corner edge indices. Kept edges preserve selection;
/// new edges get `select_new_edges`. Returns count of newly created edges.
pub fn mesh_calc_edges(mesh: &mut MeshTopology, keep_existing_edges: bool,
                       select_new_edges: bool) -> usize {
    let maps_count = get_parallel_maps_count(mesh.corner_verts.len());
    let mask = (maps_count - 1) as u32;
    let mut maps: Vec<EdgeMap> = (0..maps_count).map(|_| EdgeMap::new()).collect();
    let per_map = (mesh.corner_verts.len() / 2 + mesh.edges.len()) / maps_count + 16;
    for map in &mut maps { map.reserve(per_map); }

    let mut keep: Vec<Option<usize>> = Vec::new();
    if keep_existing_edges {
        add_existing_edges_to_hash_maps(mesh, &mut maps, mask, &mut keep);
    }
    add_face_edges_to_hash_maps(mesh, &mut maps, mask, &mut keep);

    let old_selected = std::mem::take(&mut mesh.edge_selected);
    let (edges, sources) = serialize_and_initialize_deduplicated_edges(&mut maps, &keep);
    let mut new_count = 0usize;
    mesh.edge_selected = sources.iter().map(|source| match source {
        Some(old) => old_selected.get(*old).copied().unwrap_or(false),
        None => { new_count += 1; select_new_edges }
    }).collect();
    mesh.edges = edges;
    update_edge_indices_in_face_loops(mesh, &maps, mask);
    new_count
}

/// Every corner edge must connect that corner's vertex to the next one's.
pub fn validate_corner_edges(mesh: &MeshTopology) -> bool {
    if mesh.corner_edges.len() != mesh.corner_verts.len() { return false; }
    for face in 0..mesh.face_count() {
        let r = mesh.face_corners(face);
        let n = r.len();
        if n < 2 { continue; }
        for k in 0..n {
            let a = mesh.corner_verts[r.start + k];
            let b = mesh.corner_verts[r.start + (k + 1) % n];
            let ei = mesh.corner_edges[r.start + k];
            if a == b {
                if ei != -1 { return false; }
                continue;
            }
            if ei < 0 || ei as usize >= mesh.edges.len() { return false; }
            let e = mesh.edges[ei as usize];
            if OrderedEdge::new(e[0], e[1]) != OrderedEdge::new(a, b) { return false; }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn quad_mesh() -> MeshTopology {
        MeshTopology {
            vert_count: 6,
            face_offsets: vec![0, 4, 8],
            corner_verts: vec![0, 1, 2, 3, 1, 4, 5, 2],
            ..Default::default()
        }
    }
    #[test]
    fn shared_edge_deduplicated() {
        let mut mesh = quad_mesh();
        assert_eq!(mesh_calc_edges(&mut mesh, false, false), 7);
        assert_eq!(mesh.edges.len(), 7);
        assert!(validate_corner_edges(&mesh));
        assert_eq!(mesh.corner_edges[1], mesh.corner_edges[7]);
    }
    #[test]
    fn loose_edges_kept_or_dropped() {
        let mut mesh = quad_mesh();
        mesh.edges = vec![[0, 5], [1, 2]];
        mesh.edge_selected = vec![true, false];
        mesh_calc_edges(&mut mesh, true, true);
        assert_eq!(mesh.edges.len(), 8);
        assert_eq!(mesh.edges[0], [0, 5]);
        assert!(mesh.edge_selected[0] && !mesh.edge_selected[1]);

        let mut mesh = quad_mesh();
        mesh.edges = vec![[0, 5]];
        mesh.edge_selected = vec![true];
        mesh_calc_edges(&mut mesh, false, false);
        assert_eq!(mesh.edges.len(), 7);
        assert!(!mesh.edges.contains(&[0, 5]));
    }
    #[test]
    fn degenerate_skipped_and_masks() {
        let mut mesh = MeshTopology {
            vert_count: 3, face_offsets: vec![0, 3],
            corner_verts: vec![0, 0, 1], ..Default::default()
        };
        mesh_calc_edges(&mut mesh, false, false);
        assert_eq!(mesh.corner_edges[0], -1);
        assert!(validate_corner_edges(&mesh));
        let edges = [[0, 1], [1, 0], [1, 2], [0, 1]];
        assert_eq!(mask_first_distinct_edges(&edges), vec![true, false, true, false]);
        assert_eq!(map_edge_to_span_index(&edges), vec![0, 0, 2, 0]);
    }
    #[test]
    fn hash_partition_range() {
        for v in 0..1000 {
            assert!(edge_to_hash_map_i(OrderedEdge::new(v, v + 1), 31) < 32);
        }
        assert_eq!(get_parallel_maps_count(10), 1);
        assert_eq!(get_parallel_maps_count(100_000), 32);
    }
}
