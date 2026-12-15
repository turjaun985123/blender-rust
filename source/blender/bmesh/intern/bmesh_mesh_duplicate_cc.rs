//! Rust port of upstream Blender file
//! `source/blender/bmesh/intern/bmesh_mesh_duplicate.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//!
//! Duplicate geometry from one mesh into another (or within the same mesh).
//! Upstream elements are mempool pointers and the caller passes arrays of
//! source element pointers; here elements are index-addressed entries in
//! `Vec`s and the caller passes source indices. The copied geometry must
//! be completely isolated: every edge endpoint must be in the vertex list
//! and every face loop's vertex/edge in the vertex/edge lists.
//!
//! Custom data: each domain has named layers and each element carries one
//! value per layer. When source and destination differ, a copy map matches
//! destination layers to source layers by name and value kind (upstream
//! `CustomData_bmesh_copy_map_calc`); unmatched destination layers get
//! their default. Within one mesh values copy layer-for-layer.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_mesh_duplicate.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 166;
/// Conversion status of this file.
pub const STATUS: &str = "written";

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;

/// A single custom-data value. The kind tag stands in for the upstream
/// `eCustomDataType` when matching layers for the copy map.
#[derive(Clone, Debug, PartialEq)]
pub enum AttrValue {
    Bool(bool),
    Int(i32),
    Float(f32),
    Float2([f32; 2]),
    Float3([f32; 3]),
    /// Opaque block (e.g. multires displacements); copied byte-for-byte.
    Bytes(Vec<u8>),
}

impl AttrValue {
    fn same_kind(&self, other: &AttrValue) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

/// One custom-data layer: name plus the default value for new elements.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomDataLayer {
    pub name: String,
    pub default: AttrValue,
}

/// Element header (`BMHeader`), reduced to the fields this file touches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BMHeader {
    pub index: i32,
    pub htype: u8,
    pub hflag: u8,
}

#[derive(Clone, Debug)]
pub struct BMVert {
    pub head: BMHeader,
    pub co: [f32; 3],
    pub no: [f32; 3],
    pub data: Vec<AttrValue>,
}

#[derive(Clone, Debug)]
pub struct BMEdge {
    pub head: BMHeader,
    pub v1: usize,
    pub v2: usize,
    pub data: Vec<AttrValue>,
}

#[derive(Clone, Debug)]
pub struct BMLoop {
    pub head: BMHeader,
    pub v: usize,
    pub e: usize,
    pub f: usize,
    pub data: Vec<AttrValue>,
}

#[derive(Clone, Debug)]
pub struct BMFace {
    pub head: BMHeader,
    /// Loop indices in winding order; length is the face's `len`.
    pub loops: Vec<usize>,
    pub no: [f32; 3],
    pub mat_nr: i16,
    pub data: Vec<AttrValue>,
}

impl BMFace {
    pub fn len(&self) -> usize {
        self.loops.len()
    }
    pub fn is_empty(&self) -> bool {
        self.loops.is_empty()
    }
}

/// Minimal local `BMesh` with the storage this file needs.
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<BMVert>,
    pub edges: Vec<BMEdge>,
    pub loops: Vec<BMLoop>,
    pub faces: Vec<BMFace>,
    pub vdata: Vec<CustomDataLayer>,
    pub edata: Vec<CustomDataLayer>,
    pub ldata: Vec<CustomDataLayer>,
    pub pdata: Vec<CustomDataLayer>,
    pub elem_index_dirty: u8,
}

impl BMesh {
    fn default_block(layers: &[CustomDataLayer]) -> Vec<AttrValue> {
        layers.iter().map(|layer| layer.default.clone()).collect()
    }

    /// Append a vertex (`BM_vert_create` with `BM_CREATE_SKIP_CD`: the
    /// caller fills custom data afterwards).
    pub fn vert_create(&mut self, co: [f32; 3]) -> usize {
        let index = self.verts.len();
        self.verts.push(BMVert {
            head: BMHeader {
                index: -1,
                htype: BM_VERT,
                hflag: 0,
            },
            co,
            no: [0.0; 3],
            data: Self::default_block(&self.vdata),
        });
        index
    }

    /// Append an edge (`BM_edge_create`, `BM_CREATE_SKIP_CD`).
    pub fn edge_create(&mut self, v1: usize, v2: usize) -> usize {
        let index = self.edges.len();
        self.edges.push(BMEdge {
            head: BMHeader {
                index: -1,
                htype: BM_EDGE,
                hflag: 0,
            },
            v1,
            v2,
            data: Self::default_block(&self.edata),
        });
        index
    }

    /// Append a face from ordered vertex/edge index arrays
    /// (`BM_face_create`, `BM_CREATE_SKIP_CD`), creating its loops.
    pub fn face_create(&mut self, verts: &[usize], edges: &[usize]) -> usize {
        assert_eq!(verts.len(), edges.len());
        let face_index = self.faces.len();
        let loop_start = self.loops.len();
        let mut loop_indices = Vec::with_capacity(verts.len());
        for (i, (&v, &e)) in verts.iter().zip(edges).enumerate() {
            let _ = i;
            loop_indices.push(self.loops.len());
            self.loops.push(BMLoop {
                head: BMHeader {
                    index: -1,
                    htype: BM_LOOP,
                    hflag: 0,
                },
                v,
                e,
                f: face_index,
                data: Self::default_block(&self.ldata),
            });
        }
        let _ = loop_start;
        self.faces.push(BMFace {
            head: BMHeader {
                index: -1,
                htype: BM_FACE,
                hflag: 0,
            },
            loops: loop_indices,
            no: [0.0; 3],
            mat_nr: 0,
            data: Self::default_block(&self.pdata),
        });
        face_index
    }
}

/// `BMCustomDataCopyMap`: for each destination layer, the source layer to
/// copy from, or `None` to leave the destination default.
#[derive(Clone, Debug)]
pub struct BMCustomDataCopyMap {
    pub dst_to_src: Vec<Option<usize>>,
}

/// `CustomData_bmesh_copy_map_calc`: match destination layers to source
/// layers with the same name and value kind; first match wins.
pub fn custom_data_bmesh_copy_map_calc(
    src_layers: &[CustomDataLayer],
    dst_layers: &[CustomDataLayer],
) -> BMCustomDataCopyMap {
    let dst_to_src = dst_layers
        .iter()
        .map(|dst| {
            src_layers.iter().position(|src| {
                src.name == dst.name && src.default.same_kind(&dst.default)
            })
        })
        .collect();
    BMCustomDataCopyMap { dst_to_src }
}

/// `BM_elem_attrs_copy`: copy one element's custom-data block, either
/// through a copy map or layer-for-layer (same mesh).
fn elem_attrs_copy(
    dst_data: &mut [AttrValue],
    src_data: &[AttrValue],
    cd_map: Option<&BMCustomDataCopyMap>,
) {
    match cd_map {
        Some(map) => {
            for (dst_i, src_i) in map.dst_to_src.iter().enumerate() {
                if let (Some(src_i), Some(dst)) = (src_i, dst_data.get_mut(dst_i)) {
                    if let Some(src) = src_data.get(*src_i) {
                        *dst = src.clone();
                    }
                }
            }
        }
        None => {
            for (dst, src) in dst_data.iter_mut().zip(src_data) {
                *dst = src.clone();
            }
        }
    }
}

/// `bm_vert_copy`.
fn bm_vert_copy(
    bm_dst: &mut BMesh,
    cd_vert_map: Option<&BMCustomDataCopyMap>,
    v_src: &BMVert,
) -> usize {
    let v_dst = bm_dst.vert_create(v_src.co);
    let dst = &mut bm_dst.verts[v_dst];
    dst.head.hflag = v_src.head.hflag;
    dst.no = v_src.no;
    elem_attrs_copy(&mut dst.data, &v_src.data, cd_vert_map);
    v_dst
}

/// `bm_edge_copy_with_arrays`: endpoints are looked up in the array of
/// already-copied vertices, addressed by the source vertex index field
/// upstream (here: by position in the caller's source list, resolved by
/// the caller into `verts_dst` keyed the same way).
fn bm_edge_copy_with_arrays(
    bm_dst: &mut BMesh,
    cd_edge_map: Option<&BMCustomDataCopyMap>,
    e_src: &BMEdge,
    verts_dst: &[usize],
    vert_pos: &dyn Fn(usize) -> usize,
) -> usize {
    let e_dst_v1 = verts_dst[vert_pos(e_src.v1)];
    let e_dst_v2 = verts_dst[vert_pos(e_src.v2)];
    let e_dst = bm_dst.edge_create(e_dst_v1, e_dst_v2);
    let dst = &mut bm_dst.edges[e_dst];
    dst.head.hflag = e_src.head.hflag;
    elem_attrs_copy(&mut dst.data, &e_src.data, cd_edge_map);
    e_dst
}

/// `bm_face_copy_with_arrays`.
#[allow(clippy::too_many_arguments)]
fn bm_face_copy_with_arrays(
    bm_src: &BMesh,
    bm_dst: &mut BMesh,
    cd_face_map: Option<&BMCustomDataCopyMap>,
    cd_loop_map: Option<&BMCustomDataCopyMap>,
    f_src_index: usize,
    verts_dst: &[usize],
    edges_dst: &[usize],
    vert_pos: &dyn Fn(usize) -> usize,
    edge_pos: &dyn Fn(usize) -> usize,
) -> usize {
    let f_src = &bm_src.faces[f_src_index];
    // Lookup verts & edges in loop order.
    let mut vtar = Vec::with_capacity(f_src.len());
    let mut edar = Vec::with_capacity(f_src.len());
    for &l in &f_src.loops {
        let l_src = &bm_src.loops[l];
        vtar.push(verts_dst[vert_pos(l_src.v)]);
        edar.push(edges_dst[edge_pos(l_src.e)]);
    }
    let f_dst = bm_dst.face_create(&vtar, &edar);
    {
        let dst = &mut bm_dst.faces[f_dst];
        dst.head.hflag = f_src.head.hflag;
        dst.no = f_src.no;
        dst.mat_nr = f_src.mat_nr;
        elem_attrs_copy(&mut dst.data, &f_src.data, cd_face_map);
    }
    // Copy per-loop custom data in matching loop order.
    let dst_loops = bm_dst.faces[f_dst].loops.clone();
    for (src_loop, dst_loop) in f_src.loops.iter().zip(dst_loops) {
        let src_data = bm_src.loops[*src_loop].data.clone();
        let dst = &mut bm_dst.loops[dst_loop];
        dst.head.hflag = bm_src.loops[*src_loop].head.hflag;
        elem_attrs_copy(&mut dst.data, &src_data, cd_loop_map);
    }
    f_dst
}

/// Result of [`bm_mesh_copy_arrays`]: destination indices in the same
/// order as the source lists (upstream discards them; returning them is
/// the one deliberate API deviation, noted here).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CopiedArrays {
    pub verts_dst: Vec<usize>,
    pub edges_dst: Vec<usize>,
    pub faces_dst: Vec<usize>,
}

/// `BM_mesh_copy_arrays`: duplicate the listed verts/edges/faces from
/// `bm_src` into `bm_dst`. Geometry must be completely isolated.
/// `same_mesh` must be true when source and destination are the same
/// mesh; then `bm_dst` is ignored and copies are appended to `bm_src`
/// (upstream passes the same pointer twice, which Rust cannot alias).
pub fn bm_mesh_copy_arrays(
    bm_src: &mut BMesh,
    bm_dst: &mut BMesh,
    same_mesh: bool,
    verts_src: &[usize],
    edges_src: &[usize],
    faces_src: &[usize],
) -> CopiedArrays {
    // Position of each source element within the caller's lists; upstream
    // stores this in the element index field, which we also maintain.
    let vert_pos = |v: usize| {
        verts_src
            .iter()
            .position(|&x| x == v)
            .expect("isolated geometry: edge/loop vert not in verts_src")
    };
    let edge_pos = |e: usize| {
        edges_src
            .iter()
            .position(|&x| x == e)
            .expect("isolated geometry: loop edge not in edges_src")
    };

    let (cd_vert_map, cd_edge_map, cd_face_map, cd_loop_map) = if same_mesh {
        (None, None, None, None)
    } else {
        (
            Some(custom_data_bmesh_copy_map_calc(&bm_src.vdata, &bm_dst.vdata)),
            Some(custom_data_bmesh_copy_map_calc(&bm_src.edata, &bm_dst.edata)),
            Some(custom_data_bmesh_copy_map_calc(&bm_src.pdata, &bm_dst.pdata)),
            Some(custom_data_bmesh_copy_map_calc(&bm_src.ldata, &bm_dst.ldata)),
        )
    };

    // Snapshot sources up front: appending to the same mesh must not
    // disturb the elements being copied (upstream relies on pointers).
    let src_verts: Vec<BMVert> = verts_src.iter().map(|&v| bm_src.verts[v].clone()).collect();
    let src_edges: Vec<BMEdge> = edges_src.iter().map(|&e| bm_src.edges[e].clone()).collect();
    let src_faces: Vec<usize> = faces_src.to_vec();
    // Owned snapshot so face copying never aliases the destination when
    // duplicating within one mesh (upstream relies on stable pointers).
    let src_snapshot = bm_src.clone();
    let src_ref: &BMesh = &src_snapshot;

    // Index bookkeeping, mirroring upstream: source indices are used as
    // scratch (dirty), destination indices are valid for the copies.
    for (i, &v) in verts_src.iter().enumerate() {
        bm_src.verts[v].head.index = i as i32;
    }
    for (i, &e) in edges_src.iter().enumerate() {
        bm_src.edges[e].head.index = i as i32;
    }
    if same_mesh {
        bm_src.elem_index_dirty |= BM_VERT | BM_EDGE;
        bm_src.elem_index_dirty &= !BM_FACE;
    } else {
        bm_src.elem_index_dirty |= BM_VERT | BM_EDGE;
        bm_dst.elem_index_dirty &= !(BM_VERT | BM_EDGE | BM_FACE);
    }

    let dst: &mut BMesh = if same_mesh { bm_src } else { bm_dst };

    // Vertices.
    let mut verts_dst = Vec::with_capacity(verts_src.len());
    for (i, v_src) in src_verts.iter().enumerate() {
        let v_dst = bm_vert_copy(dst, cd_vert_map.as_ref(), v_src);
        dst.verts[v_dst].head.index = i as i32; // set_ok
        verts_dst.push(v_dst);
    }
    // Edges.
    let mut edges_dst = Vec::with_capacity(edges_src.len());
    for (i, e_src) in src_edges.iter().enumerate() {
        let e_dst = bm_edge_copy_with_arrays(dst, cd_edge_map.as_ref(), e_src, &verts_dst, &vert_pos);
        dst.edges[e_dst].head.index = i as i32;
        edges_dst.push(e_dst);
    }
    // Faces.
    let mut faces_dst = Vec::with_capacity(faces_src.len());
    for (i, &f_src) in src_faces.iter().enumerate() {
        let f_dst = bm_face_copy_with_arrays(
            src_ref,
            dst,
            cd_face_map.as_ref(),
            cd_loop_map.as_ref(),
            f_src,
            &verts_dst,
            &edges_dst,
            &vert_pos,
            &edge_pos,
        );
        dst.faces[f_dst].head.index = i as i32;
        faces_dst.push(f_dst);
    }

    CopiedArrays {
        verts_dst,
        edges_dst,
        faces_dst,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn triangle_mesh() -> BMesh {
        let mut bm = BMesh {
            vdata: vec![CustomDataLayer {
                name: "mask".into(),
                default: AttrValue::Float(0.0),
            }],
            ldata: vec![CustomDataLayer {
                name: "uv".into(),
                default: AttrValue::Float2([0.0, 0.0]),
            }],
            ..Default::default()
        };
        let a = bm.vert_create([0.0, 0.0, 0.0]);
        let b = bm.vert_create([1.0, 0.0, 0.0]);
        let c = bm.vert_create([0.0, 1.0, 0.0]);
        bm.verts[a].data[0] = AttrValue::Float(0.5);
        let ab = bm.edge_create(a, b);
        let bc = bm.edge_create(b, c);
        let ca = bm.edge_create(c, a);
        let f = bm.face_create(&[a, b, c], &[ab, bc, ca]);
        bm.faces[f].mat_nr = 2;
        let l0 = bm.faces[f].loops[0];
        bm.loops[l0].data[0] = AttrValue::Float2([0.25, 0.75]);
        bm
    }

    #[test]
    fn copy_to_other_mesh_with_layer_matching() {
        let mut src = triangle_mesh();
        let mut dst = BMesh {
            // Same "mask" layer plus an unmatched one that keeps its default.
            vdata: vec![
                CustomDataLayer {
                    name: "other".into(),
                    default: AttrValue::Int(7),
                },
                CustomDataLayer {
                    name: "mask".into(),
                    default: AttrValue::Float(0.0),
                },
            ],
            ldata: vec![CustomDataLayer {
                name: "uv".into(),
                default: AttrValue::Float2([0.0, 0.0]),
            }],
            ..Default::default()
        };
        let copied = bm_mesh_copy_arrays(
            &mut src,
            &mut dst,
            false,
            &[0, 1, 2],
            &[0, 1, 2],
            &[0],
        );
        assert_eq!(copied.verts_dst, vec![0, 1, 2]);
        assert_eq!(dst.verts[0].data[0], AttrValue::Int(7));
        assert_eq!(dst.verts[0].data[1], AttrValue::Float(0.5));
        assert_eq!(dst.faces[0].mat_nr, 2);
        let l0 = dst.faces[0].loops[0];
        assert_eq!(dst.loops[l0].data[0], AttrValue::Float2([0.25, 0.75]));
        assert_eq!(dst.edges[1].v1, 1);
        assert_eq!(dst.edges[1].v2, 2);
        assert!(src.elem_index_dirty & BM_VERT != 0);
    }

    #[test]
    fn copy_within_same_mesh_appends() {
        let mut bm = triangle_mesh();
        let mut unused = BMesh::default();
        let copied = bm_mesh_copy_arrays(&mut bm, &mut unused, true, &[0, 1, 2], &[0, 1, 2], &[0]);
        assert_eq!(bm.verts.len(), 6);
        assert_eq!(bm.faces.len(), 2);
        assert_eq!(copied.faces_dst, vec![1]);
        let new_face = &bm.faces[1];
        let loop_verts: Vec<usize> = new_face.loops.iter().map(|&l| bm.loops[l].v).collect();
        assert_eq!(loop_verts, vec![3, 4, 5]);
        assert_eq!(bm.verts[3].data[0], AttrValue::Float(0.5));
    }
}
