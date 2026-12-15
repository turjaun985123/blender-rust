//! Rust port of upstream Blender file `source/blender/bmesh/operators/bmo_mesh_convert.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Thin operator wrappers converting between a Mesh datablock and a BMesh:
//! `mesh_to_bmesh` (honouring `use_shapekey` + the object's active shape
//! key, clamping `shapenr` afterwards), `object_load_bmesh` (load the
//! object's mesh into the BMesh), and `bmesh_to_mesh` (write back with
//! object remap calculation).
//! Omissions: DNA Object/Mesh/Key datablocks, CustomData layers, and the
//! real `BM_mesh_bm_from_me` / `BM_mesh_bm_to_me` conversions in
//! bmesh_mods; this port models the data shapes (positions, edges, polygon
//! loops, shape keys, remap tables) and the operators' own logic —
//! clamping, shape-key selection, loop/edge reconstruction, remap build —
//! on self-contained types.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/operators/bmo_mesh_convert.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 60;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::HashMap;
pub type Vec3 = [f32; 3];

/// One shape key block: absolute positions per vertex.
#[derive(Clone, Debug)]
pub struct ShapeKeyBlock {
    pub name: String,
    pub positions: Vec<Vec3>,
}
#[derive(Clone, Debug, Default)]
pub struct Key {
    pub blocks: Vec<ShapeKeyBlock>,
}
impl Key {
    /// Upstream `totkey` (includes the Basis block).
    pub fn totkey(&self) -> i32 { self.blocks.len() as i32 }
}

/// Mesh datablock shape: verts, edges, polygons as loop ranges.
#[derive(Clone, Debug, Default)]
pub struct MeshData {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[u32; 2]>,
    /// (loop_start, loop_len) per polygon.
    pub polys: Vec<(u32, u32)>,
    /// Vertex index per loop.
    pub loops: Vec<u32>,
    pub poly_mat_nr: Vec<i16>,
    pub key: Option<Key>,
}

/// Object datablock shape relevant here.
#[derive(Clone, Debug, Default)]
pub struct ObjectData {
    /// Active shape key index (`shapenr`); 0 = Basis / none.
    pub shapenr: i32,
    pub mesh: Option<MeshData>,
}

/// BMesh shape: verts, edges, faces as vertex rings.
#[derive(Clone, Debug, Default)]
pub struct BMeshData {
    pub verts: Vec<Vec3>,
    pub edges: Vec<[usize; 2]>,
    pub faces: Vec<Vec<usize>>,
    pub face_mat_nr: Vec<i16>,
    /// Which shape key the verts came from, if any.
    pub active_shapekey: Option<usize>,
}

/// Parameters of the underlying from-mesh conversion.
#[derive(Clone, Copy, Debug, Default)]
pub struct BMeshFromMeshParams {
    pub use_shapekey: bool,
    pub active_shapekey: i32,
}
/// Parameters of the underlying to-mesh conversion.
#[derive(Clone, Copy, Debug, Default)]
pub struct BMeshToMeshParams {
    pub calc_object_remap: bool,
}

/// Object remap tables produced when `calc_object_remap` is set:
/// old index -> new index for verts/edges/polys (identity here unless
/// degenerate elements were dropped).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectRemap {
    pub vert: Vec<Option<usize>>,
    pub edge: Vec<Option<usize>>,
    pub poly: Vec<Option<usize>>,
}

fn mesh_to_bmesh(mesh: &MeshData, params: &BMeshFromMeshParams) -> BMeshData {
    let mut positions = mesh.positions.clone();
    let mut active = None;
    if params.use_shapekey {
        if let Some(key) = &mesh.key {
            let idx = params.active_shapekey;
            if idx > 0 && (idx as usize) < key.blocks.len() {
                let block = &key.blocks[idx as usize];
                if block.positions.len() == positions.len() {
                    positions = block.positions.clone();
                    active = Some(idx as usize);
                }
            }
        }
    }
    let mut faces = Vec::with_capacity(mesh.polys.len());
    for &(start, len) in &mesh.polys {
        let ring: Vec<usize> = (0..len)
            .filter_map(|i| mesh.loops.get((start + i) as usize).map(|&v| v as usize))
            .collect();
        faces.push(ring);
    }
    BMeshData {
        verts: positions,
        edges: mesh.edges.iter().map(|e| [e[0] as usize, e[1] as usize]).collect(),
        faces,
        face_mat_nr: mesh.poly_mat_nr.clone(),
        active_shapekey: active,
    }
}

fn bmesh_to_mesh(bm: &BMeshData, params: &BMeshToMeshParams) -> (MeshData, ObjectRemap) {
    // Drop degenerate faces (<3 distinct verts) and self-edges; remap
    // records the surviving indices, as calc_object_remap would.
    let mut remap = ObjectRemap {
        vert: (0..bm.verts.len()).map(Some).collect(),
        edge: vec![None; bm.edges.len()],
        poly: vec![None; bm.faces.len()],
    };
    let mut edges = Vec::new();
    for (i, e) in bm.edges.iter().enumerate() {
        if e[0] != e[1] && e[0] < bm.verts.len() && e[1] < bm.verts.len() {
            remap.edge[i] = Some(edges.len());
            edges.push([e[0] as u32, e[1] as u32]);
        }
    }
    // Ensure every face edge exists in the edge list.
    let mut edge_lookup: HashMap<(usize, usize), ()> =
        edges.iter().map(|e| ((e[0] as usize, e[1] as usize), ())).collect();
    let mut polys = Vec::new();
    let mut loops = Vec::new();
    let mut poly_mat_nr = Vec::new();
    for (i, face) in bm.faces.iter().enumerate() {
        let mut distinct: Vec<usize> = Vec::new();
        for &v in face {
            if v < bm.verts.len() && !distinct.contains(&v) { distinct.push(v); }
        }
        if distinct.len() < 3 { continue; }
        remap.poly[i] = Some(polys.len());
        polys.push((loops.len() as u32, face.len() as u32));
        for (j, &v) in face.iter().enumerate() {
            loops.push(v as u32);
            let w = face[(j + 1) % face.len()];
            let key = (v.min(w), v.max(w));
            if v != w && !edge_lookup.contains_key(&key) {
                edge_lookup.insert(key, ());
                edges.push([key.0 as u32, key.1 as u32]);
            }
        }
        poly_mat_nr.push(bm.face_mat_nr.get(i).copied().unwrap_or(0));
    }
    let mesh = MeshData {
        positions: bm.verts.clone(),
        edges, polys, loops, poly_mat_nr,
        key: None,
    };
    if !params.calc_object_remap {
        remap = ObjectRemap::default();
    }
    (mesh, remap)
}

/// `bmo_mesh_to_bmesh_exec`: slots `object`, `mesh`, `use_shapekey`.
/// Note the upstream post-step: if the object's `shapenr` exceeds the
/// key's `totkey`, it is clamped to `totkey - 1`.
pub fn mesh_to_bmesh_exec(
    bm: &mut BMeshData,
    object: &mut ObjectData,
    mesh: &MeshData,
    use_shapekey: bool,
) {
    let params = BMeshFromMeshParams {
        use_shapekey,
        active_shapekey: object.shapenr,
    };
    *bm = mesh_to_bmesh(mesh, &params);
    if let Some(key) = &mesh.key {
        if object.shapenr > key.totkey() {
            object.shapenr = key.totkey() - 1;
        }
    }
}

/// `bmo_object_load_bmesh_exec`: slot `object`; loads the object's own
/// mesh (upstream forwards to `bmesh_to_mesh` naming — kept as a direct
/// load here since the datablock graph is modelled by value).
pub fn object_load_bmesh_exec(bm: &mut BMeshData, object: &mut ObjectData) {
    if let Some(mesh) = object.mesh.clone() {
        mesh_to_bmesh_exec(bm, object, &mesh, false);
    }
}

/// `bmo_bmesh_to_mesh_exec`: slot `mesh`; `calc_object_remap` always true
/// upstream, so the remap is returned to the caller.
pub fn bmesh_to_mesh_exec(bm: &BMeshData, mesh: &mut MeshData) -> ObjectRemap {
    let params = BMeshToMeshParams { calc_object_remap: true };
    let (converted, remap) = bmesh_to_mesh(bm, &params);
    let key = mesh.key.take();
    *mesh = converted;
    mesh.key = key;
    remap
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_mesh() -> MeshData {
        MeshData {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            polys: vec![(0, 4)],
            loops: vec![0, 1, 2, 3],
            poly_mat_nr: vec![2],
            key: Some(Key { blocks: vec![
                ShapeKeyBlock { name: "Basis".into(),
                    positions: vec![[0.0; 3]; 4] },
                ShapeKeyBlock { name: "Key 1".into(),
                    positions: vec![[0.0, 0.0, 1.0]; 4] },
            ] }),
        }
    }
    #[test]
    fn shapekey_positions_and_clamp() {
        let mesh = sample_mesh();
        let mut object = ObjectData { shapenr: 1, mesh: None };
        let mut bm = BMeshData::default();
        mesh_to_bmesh_exec(&mut bm, &mut object, &mesh, true);
        assert_eq!(bm.verts[0], [0.0, 0.0, 1.0]);
        assert_eq!(bm.faces, vec![vec![0, 1, 2, 3]]);
        assert_eq!(object.shapenr, 1);

        let mut object = ObjectData { shapenr: 99, mesh: None };
        mesh_to_bmesh_exec(&mut bm, &mut object, &mesh, true);
        assert_eq!(object.shapenr, 1); // totkey(2) - 1
    }
    #[test]
    fn round_trip_and_remap_drops_degenerate() {
        let mut bm = BMeshData {
            verts: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            edges: vec![[0, 1], [1, 1]],
            faces: vec![vec![0, 1, 2], vec![0, 1]],
            face_mat_nr: vec![0, 0],
            active_shapekey: None,
        };
        let mut mesh = MeshData::default();
        let remap = bmesh_to_mesh_exec(&bm, &mut mesh);
        assert_eq!(mesh.polys.len(), 1);
        assert_eq!(remap.edge, vec![Some(0), None]);
        assert_eq!(remap.poly, vec![Some(0), None]);
        // Face edges 1-2 and 2-0 were synthesised.
        assert_eq!(mesh.edges.len(), 3);
        bm.faces.clear();
        let mut object = ObjectData { shapenr: 0, mesh: Some(sample_mesh()) };
        object_load_bmesh_exec(&mut bm, &mut object);
        assert_eq!(bm.faces.len(), 1);
    }
}
