//! Rust port of upstream Blender file
//! `source/blender/bmesh/intern/bmesh_mesh_duplicate.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Upstream this header declares only `BM_mesh_copy_arrays`. The element
//! types come from `bmesh_class.hh`; minimal local copies keep this file
//! self-contained, with a miniature implementation (full port, including
//! custom-data copy maps: `bmesh_mesh_duplicate_cc.rs`).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_duplicate.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 27;
/// Conversion status of this file.
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct BMVert {
    pub co: [f32; 3],
    pub no: [f32; 3],
    pub hflag: u8,
    /// Custom-data block, one value per layer of the owning mesh.
    pub data: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct BMEdge {
    pub v1: usize,
    pub v2: usize,
    pub hflag: u8,
    pub data: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct BMLoop {
    pub v: usize,
    pub e: usize,
    pub f: usize,
    pub hflag: u8,
    pub data: Vec<f32>,
}

#[derive(Clone, Debug, Default)]
pub struct BMFace {
    pub loops: Vec<usize>,
    pub no: [f32; 3],
    pub mat_nr: i16,
    pub hflag: u8,
    pub data: Vec<f32>,
}

/// Minimal local `BMesh`: index-addressed element storage.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub edges: Vec<BMEdge>,
    pub loops: Vec<BMLoop>,
    pub faces: Vec<BMFace>,
}

/// `BM_mesh_copy_arrays`: duplicate the listed verts/edges/faces from
/// `bm_src` into `bm_dst`, remapping connectivity through the copies.
/// Geometry must be completely isolated (edge endpoints and face loop
/// verts/edges must appear in the lists). Custom-data blocks copy
/// verbatim, so source and destination layouts must agree in this
/// miniature; the `.cc` port matches layers by name instead.
/// Returns the destination indices in source-list order.
pub fn bm_mesh_copy_arrays(
    bm_src: &BMesh,
    bm_dst: &mut BMesh,
    verts_src: &[usize],
    edges_src: &[usize],
    faces_src: &[usize],
) -> (Vec<usize>, Vec<usize>, Vec<usize>) {
    let vert_pos = |v: usize| {
        verts_src
            .iter()
            .position(|&x| x == v)
            .expect("isolated geometry: vert not in verts_src")
    };
    let edge_pos = |e: usize| {
        edges_src
            .iter()
            .position(|&x| x == e)
            .expect("isolated geometry: edge not in edges_src")
    };

    let mut verts_dst = Vec::with_capacity(verts_src.len());
    for &v in verts_src {
        verts_dst.push(bm_dst.verts.len());
        bm_dst.verts.push(bm_src.verts[v].clone());
    }
    let mut edges_dst = Vec::with_capacity(edges_src.len());
    for &e in edges_src {
        let src = &bm_src.edges[e];
        edges_dst.push(bm_dst.edges.len());
        bm_dst.edges.push(BMEdge {
            v1: verts_dst[vert_pos(src.v1)],
            v2: verts_dst[vert_pos(src.v2)],
            hflag: src.hflag,
            data: src.data.clone(),
        });
    }
    let mut faces_dst = Vec::with_capacity(faces_src.len());
    for &f in faces_src {
        let src = &bm_src.faces[f];
        let face_index = bm_dst.faces.len();
        let mut loops = Vec::with_capacity(src.loops.len());
        for &l in &src.loops {
            let l_src = &bm_src.loops[l];
            loops.push(bm_dst.loops.len());
            bm_dst.loops.push(BMLoop {
                v: verts_dst[vert_pos(l_src.v)],
                e: edges_dst[edge_pos(l_src.e)],
                f: face_index,
                hflag: l_src.hflag,
                data: l_src.data.clone(),
            });
        }
        faces_dst.push(face_index);
        bm_dst.faces.push(BMFace {
            loops,
            no: src.no,
            mat_nr: src.mat_nr,
            hflag: src.hflag,
            data: src.data.clone(),
        });
    }
    (verts_dst, edges_dst, faces_dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_triangle_with_remapped_connectivity() {
        let mut src = BMesh::default();
        for co in [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
            src.verts.push(BMVert {
                co,
                ..Default::default()
            });
        }
        for (v1, v2) in [(0, 1), (1, 2), (2, 0)] {
            src.edges.push(BMEdge {
                v1,
                v2,
                ..Default::default()
            });
        }
        for (i, (v, e)) in [(0, 0), (1, 1), (2, 2)].into_iter().enumerate() {
            let _ = i;
            src.loops.push(BMLoop {
                v,
                e,
                f: 0,
                ..Default::default()
            });
        }
        src.faces.push(BMFace {
            loops: vec![0, 1, 2],
            mat_nr: 3,
            ..Default::default()
        });

        let mut dst = BMesh::default();
        dst.verts.push(BMVert::default()); // pre-existing element shifts indices
        let (verts, edges, faces) =
            bm_mesh_copy_arrays(&src, &mut dst, &[0, 1, 2], &[0, 1, 2], &[0]);
        assert_eq!(verts, vec![1, 2, 3]);
        assert_eq!(edges, vec![0, 1, 2]);
        assert_eq!(faces, vec![0]);
        assert_eq!(dst.edges[1].v1, 2);
        assert_eq!(dst.faces[0].mat_nr, 3);
        let loop_verts: Vec<usize> = dst.faces[0].loops.iter().map(|&l| dst.loops[l].v).collect();
        assert_eq!(loop_verts, vec![1, 2, 3]);
    }
}
