//! Lattice draw batch cache over stand-in control points. Edge and
//! overlay extraction follow the upstream grid walk, including the
//! "outside only" filtering that leaves zero-filled index slots.
//! GPU uploads are recorded requests.

pub const ORIGINAL_PATH: &str = "source/blender/draw/intern/draw_cache_impl_lattice.cc";
pub const ORIGINAL_LINES: u32 = 508;
pub const STATUS: &str = "written-partial: counts, edge walk, pos/weight and overlay \
    extraction converted; GPU buffers are recorded requests";

pub type Vec3 = [f32; 3];

pub const SELECT: u8 = 1;
pub const LR_DATATYPE_VERT: i32 = 1 << 0;
pub const LR_DATATYPE_EDGE: i32 = 1 << 1;
pub const LR_DATATYPE_OVERLAY: i32 = 1 << 2;
pub const VFLAG_VERT_ACTIVE: u32 = 1 << 0;
pub const VFLAG_VERT_SELECTED: u32 = 1 << 1;
/// Sentinel weight written when no vertex group is active.
pub const NO_ACTIVE_WEIGHT: f32 = 666.0;
pub const BATCH_DIRTY_ALL: i32 = 0;
pub const BATCH_DIRTY_SELECT: i32 = 1;

#[derive(Clone, Debug, PartialEq)]
pub enum UploadRequest {
    VertBuf { name: &'static str, format: &'static str, vert_count: usize },
    IndexBuf { name: &'static str, prim: &'static str, index_count: usize },
    Discard { name: &'static str },
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Batch {
    pub name: &'static str,
    pub prim: &'static str,
    pub vert_count: usize,
    pub index_count: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BPoint {
    pub vec: Vec3,
    pub f1: u8,
}

/// One deform-vertex weight entry: (group index, weight).
pub type DeformWeight = (i32, f32);

#[derive(Clone, Debug, Default)]
pub struct Lattice {
    pub pntsu: i32,
    pub pntsv: i32,
    pub pntsw: i32,
    pub def: Vec<BPoint>,
    pub dvert: Vec<Vec<DeformWeight>>,
    pub actbp: i32,
    pub show_only_outside: bool,
    pub is_editmode: bool,
    pub cache: Option<LatticeBatchCache>,
}

#[derive(Clone, Debug, Default)]
pub struct LatticeBatchCache {
    pub pos: Option<Vec<(Vec3, Option<f32>)>>,
    pub edges: Option<Vec<[u32; 2]>>,
    pub all_verts: Option<Batch>,
    pub all_edges: Option<Batch>,
    pub overlay_verts: Option<Batch>,
    pub overlay_data: Vec<(Vec3, u32)>,
    pub is_dirty: bool,
    pub dims: [i32; 3],
    pub show_only_outside: bool,
    pub is_editmode: bool,
    pub uploads: Vec<UploadRequest>,
}

pub fn vert_len_calc(u: i32, v: i32, w: i32) -> i32 {
    if u <= 0 || v <= 0 || w <= 0 {
        0
    } else {
        u * v * w
    }
}

pub fn edge_len_calc(u: i32, v: i32, w: i32) -> i32 {
    if u <= 0 || v <= 0 || w <= 0 {
        0
    } else {
        ((u - 1) * v + (v - 1) * u) * w + (w - 1) * (u * v)
    }
}

/// Render-data view: counts are computed for the requested data types
/// only, mirroring the upstream type mask.
#[derive(Clone, Debug)]
pub struct LatticeRenderData {
    pub types: i32,
    pub vert_len: i32,
    pub edge_len: i32,
    pub dims: [i32; 3],
    pub show_only_outside: bool,
    pub actbp: i32,
    pub has_dvert: bool,
}

pub fn lattice_render_data_create(lt: &Lattice, types: i32) -> LatticeRenderData {
    LatticeRenderData {
        types,
        vert_len: if types & LR_DATATYPE_VERT != 0 {
            vert_len_calc(lt.pntsu, lt.pntsv, lt.pntsw)
        } else {
            0
        },
        edge_len: if types & LR_DATATYPE_EDGE != 0 {
            edge_len_calc(lt.pntsu, lt.pntsv, lt.pntsw)
        } else {
            0
        },
        dims: [lt.pntsu, lt.pntsv, lt.pntsw],
        show_only_outside: lt.show_only_outside,
        actbp: lt.actbp,
        has_dvert: lt.is_editmode,
    }
}

impl LatticeRenderData {
    pub fn verts_len(&self) -> i32 {
        debug_assert!(self.types & LR_DATATYPE_VERT != 0);
        self.vert_len
    }
    pub fn edges_len(&self) -> i32 {
        debug_assert!(self.types & LR_DATATYPE_EDGE != 0);
        self.edge_len
    }
    pub fn index(&self, u: i32, v: i32, w: i32) -> u32 {
        ((w * self.dims[1] + v) * self.dims[0] + u) as u32
    }
}

fn cache_valid(lt: &Lattice) -> bool {
    match &lt.cache {
        None => false,
        Some(c) => {
            !c.is_dirty
                && c.is_editmode == lt.is_editmode
                && c.dims == [lt.pntsu, lt.pntsv, lt.pntsw]
                && c.show_only_outside == lt.show_only_outside
        }
    }
}

fn cache_clear(lt: &mut Lattice) {
    if let Some(c) = &mut lt.cache {
        c.all_verts = None;
        c.all_edges = None;
        c.overlay_verts = None;
        c.overlay_data.clear();
        if c.pos.take().is_some() {
            c.uploads.push(UploadRequest::Discard { name: "pos" });
        }
        if c.edges.take().is_some() {
            c.uploads.push(UploadRequest::Discard { name: "edges" });
        }
    }
}

fn cache_init(lt: &mut Lattice) {
    let uploads = lt.cache.take().map(|c| c.uploads).unwrap_or_default();
    lt.cache = Some(LatticeBatchCache {
        dims: [lt.pntsu, lt.pntsv, lt.pntsw],
        show_only_outside: lt.show_only_outside,
        is_editmode: lt.is_editmode,
        is_dirty: false,
        uploads,
        ..Default::default()
    });
}

pub fn drw_lattice_batch_cache_validate(lt: &mut Lattice) {
    if !cache_valid(lt) {
        cache_clear(lt);
        cache_init(lt);
    }
}

pub fn drw_lattice_batch_cache_dirty_tag(lt: &mut Lattice, mode: i32) -> bool {
    match &mut lt.cache {
        None => false,
        Some(c) => match mode {
            BATCH_DIRTY_ALL => {
                c.is_dirty = true;
                true
            }
            BATCH_DIRTY_SELECT => {
                // No separate flag buffer upstream: drop the overlay.
                c.overlay_verts = None;
                c.overlay_data.clear();
                true
            }
            _ => false,
        },
    }
}

pub fn drw_lattice_batch_cache_free(lt: &mut Lattice) {
    cache_clear(lt);
    lt.cache = None;
}

pub fn find_weight(dvert: &[DeformWeight], group: i32) -> f32 {
    dvert
        .iter()
        .find(|(g, _)| *g == group)
        .map(|(_, w)| *w)
        .unwrap_or(0.0)
}

fn ensure_pos(lt: &mut Lattice, use_weight: bool, actdef: i32) {
    drw_lattice_batch_cache_validate(lt);
    if lt.cache.as_ref().map(|c| c.pos.is_some()).unwrap_or(false) {
        return;
    }
    let rdata = lattice_render_data_create(lt, LR_DATATYPE_VERT);
    let vert_len = rdata.verts_len().max(0) as usize;
    let mut pos = Vec::with_capacity(vert_len);
    for i in 0..vert_len {
        let bp = lt.def.get(i).copied().unwrap_or_default();
        let weight = if use_weight {
            Some(if actdef > -1 {
                lt.dvert.get(i).map(|d| find_weight(d, actdef)).unwrap_or(0.0)
            } else {
                NO_ACTIVE_WEIGHT
            })
        } else {
            None
        };
        pos.push((bp.vec, weight));
    }
    let cache = lt.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::VertBuf {
        name: "pos",
        format: if use_weight {
            "pos:SFLOAT_32_32_32,weight:SFLOAT_32"
        } else {
            "pos:SFLOAT_32_32_32"
        },
        vert_count: vert_len,
    });
    cache.pos = Some(pos);
}

/// Build the line index buffer. The buffer is sized for all edges;
/// with outside-only display the interior slots stay zero-filled.
pub fn build_edges(rdata: &LatticeRenderData) -> Vec<[u32; 2]> {
    let edge_len = rdata.edges_len().max(0) as usize;
    let mut data = vec![[0u32; 2]; edge_len];
    let [u_len, v_len, w_len] = rdata.dims;
    let mut line = 0usize;
    for w in 0..w_len {
        let w_extreme = w == 0 || w == w_len - 1;
        for v in 0..v_len {
            let v_extreme = v == 0 || v == v_len - 1;
            for u in 0..u_len {
                let u_extreme = u == 0 || u == u_len - 1;
                let outside = !rdata.show_only_outside;
                if w > 0 && (u_extreme || v_extreme || outside) && line < edge_len {
                    data[line] = [rdata.index(u, v, w - 1), rdata.index(u, v, w)];
                    line += 1;
                }
                if v > 0 && (u_extreme || w_extreme || outside) && line < edge_len {
                    data[line] = [rdata.index(u, v - 1, w), rdata.index(u, v, w)];
                    line += 1;
                }
                if u > 0 && (v_extreme || w_extreme || outside) && line < edge_len {
                    data[line] = [rdata.index(u - 1, v, w), rdata.index(u, v, w)];
                    line += 1;
                }
            }
        }
    }
    data
}

fn ensure_edges(lt: &mut Lattice) {
    drw_lattice_batch_cache_validate(lt);
    if lt.cache.as_ref().map(|c| c.edges.is_some()).unwrap_or(false) {
        return;
    }
    let rdata = lattice_render_data_create(lt, LR_DATATYPE_VERT | LR_DATATYPE_EDGE);
    let edges = build_edges(&rdata);
    let cache = lt.cache.as_mut().expect("validated");
    cache.uploads.push(UploadRequest::IndexBuf {
        name: "edges",
        prim: "lines",
        index_count: edges.len() * 2,
    });
    cache.edges = Some(edges);
}

pub fn drw_lattice_batch_cache_get_all_edges(
    lt: &mut Lattice,
    use_weight: bool,
    actdef: i32,
) -> Batch {
    ensure_pos(lt, use_weight, actdef);
    ensure_edges(lt);
    let cache = lt.cache.as_mut().expect("validated");
    if cache.all_edges.is_none() {
        cache.all_edges = Some(Batch {
            name: "all_edges",
            prim: "lines",
            vert_count: cache.pos.as_ref().map(|p| p.len()).unwrap_or(0),
            index_count: cache.edges.as_ref().map(|e| e.len() * 2).unwrap_or(0),
        });
    }
    cache.all_edges.clone().unwrap()
}

pub fn drw_lattice_batch_cache_get_all_verts(lt: &mut Lattice) -> Batch {
    ensure_pos(lt, false, -1);
    let cache = lt.cache.as_mut().expect("validated");
    if cache.all_verts.is_none() {
        cache.all_verts = Some(Batch {
            name: "all_verts",
            prim: "points",
            vert_count: cache.pos.as_ref().map(|p| p.len()).unwrap_or(0),
            index_count: 0,
        });
    }
    cache.all_verts.clone().unwrap()
}

/// Overlay (edit) verts: position plus active/selected flag word.
pub fn build_overlay(lt: &Lattice) -> Vec<(Vec3, u32)> {
    let rdata = lattice_render_data_create(lt, LR_DATATYPE_VERT | LR_DATATYPE_OVERLAY);
    let vert_len = rdata.verts_len().max(0) as usize;
    (0..vert_len)
        .map(|i| {
            let bp = lt.def.get(i).copied().unwrap_or_default();
            let mut vflag = 0u32;
            if bp.f1 & SELECT != 0 {
                vflag |= if i as i32 == rdata.actbp {
                    VFLAG_VERT_ACTIVE
                } else {
                    VFLAG_VERT_SELECTED
                };
            }
            (bp.vec, vflag)
        })
        .collect()
}

pub fn drw_lattice_batch_cache_get_edit_verts(lt: &mut Lattice) -> Batch {
    drw_lattice_batch_cache_validate(lt);
    if lt.cache.as_ref().map(|c| c.overlay_verts.is_none()).unwrap_or(true) {
        let data = build_overlay(lt);
        let cache = lt.cache.as_mut().expect("validated");
        cache.uploads.push(UploadRequest::VertBuf {
            name: "overlay_verts",
            format: "pos:SFLOAT_32_32_32,data:UINT_32",
            vert_count: data.len(),
        });
        cache.overlay_verts = Some(Batch {
            name: "overlay_verts",
            prim: "points",
            vert_count: data.len(),
            index_count: 0,
        });
        cache.overlay_data = data;
    }
    lt.cache.as_ref().unwrap().overlay_verts.clone().unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lattice(u: i32, v: i32, w: i32, outside: bool) -> Lattice {
        let n = vert_len_calc(u, v, w).max(0) as usize;
        Lattice {
            pntsu: u,
            pntsv: v,
            pntsw: w,
            def: (0..n).map(|i| BPoint { vec: [i as f32, 0.0, 0.0], f1: 0 }).collect(),
            show_only_outside: outside,
            ..Default::default()
        }
    }

    #[test]
    fn counts() {
        assert_eq!(vert_len_calc(2, 3, 4), 24);
        assert_eq!(vert_len_calc(0, 3, 4), 0);
        // ((1*3)+(2*2))*4 + 3*6 = 28 + 18
        assert_eq!(edge_len_calc(2, 3, 4), 46);
        assert_eq!(edge_len_calc(1, 1, 1), 0);
    }

    #[test]
    fn full_edges_fill_buffer() {
        let lt = lattice(3, 3, 3, false);
        let rdata = lattice_render_data_create(&lt, LR_DATATYPE_VERT | LR_DATATYPE_EDGE);
        let edges = build_edges(&rdata);
        assert_eq!(edges.len() as i32, edge_len_calc(3, 3, 3));
        assert!(edges.iter().all(|e| e[0] != e[1]));
    }

    #[test]
    fn outside_only_leaves_zero_slots() {
        let lt = lattice(4, 4, 4, true);
        let rdata = lattice_render_data_create(&lt, LR_DATATYPE_VERT | LR_DATATYPE_EDGE);
        let edges = build_edges(&rdata);
        assert!(edges.iter().any(|e| *e == [0, 0]));
        assert!(edges.iter().any(|e| *e != [0, 0]));
    }

    #[test]
    fn overlay_flags_and_weight_sentinel() {
        let mut lt = lattice(2, 1, 1, false);
        lt.def[0].f1 = SELECT;
        lt.def[1].f1 = SELECT;
        lt.actbp = 1;
        let _ = drw_lattice_batch_cache_get_edit_verts(&mut lt);
        let data = &lt.cache.as_ref().unwrap().overlay_data;
        assert_eq!(data[0].1, VFLAG_VERT_SELECTED);
        assert_eq!(data[1].1, VFLAG_VERT_ACTIVE);
        let mut lt2 = lattice(2, 1, 1, false);
        let _ = drw_lattice_batch_cache_get_all_edges(&mut lt2, true, -1);
        assert_eq!(lt2.cache.as_ref().unwrap().pos.as_ref().unwrap()[0].1, Some(NO_ACTIVE_WEIGHT));
    }
}
