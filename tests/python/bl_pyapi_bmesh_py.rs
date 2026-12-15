//! Rust port of upstream Blender test `tests/python/bl_pyapi_bmesh.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_bmesh.py";
pub const ORIGINAL_LINES: u32 = 1175;
pub const STATUS: &str = "written-partial: live bmesh module/operators omitted; mesh topology, UV-select sync/flush and spin modelled";
use std::collections::BTreeMap;
#[derive(Clone, Debug, Default)]
pub struct Vert { pub co: (f64, f64, f64), pub select: bool }
#[derive(Clone, Debug, Default)]
pub struct Edge { pub verts: (usize, usize), pub select: bool }
#[derive(Clone, Debug, Default)]
pub struct Loop {
    pub vert: usize,
    pub edge: usize,
    pub uv: (f64, f64),
    pub uv_select_vert: bool,
    pub uv_select_edge: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Face { pub loops: Vec<Loop>, pub select: bool, pub uv_select: bool }
impl Face {
    pub fn verts(&self) -> Vec<usize> { self.loops.iter().map(|l| l.vert).collect() }
}
#[derive(Clone, Debug, Default)]
pub struct BMesh {
    pub verts: Vec<Vert>,
    pub edges: Vec<Edge>,
    pub faces: Vec<Face>,
    pub uv_select_sync_valid: bool,
}
impl BMesh {
    pub fn new() -> Self { Self { uv_select_sync_valid: true, ..Default::default() } }
    pub fn vert_new(&mut self, co: (f64, f64, f64)) -> usize {
        self.verts.push(Vert { co, select: false });
        self.verts.len() - 1
    }
    pub fn edge_new(&mut self, a: usize, b: usize) -> usize {
        if let Some(i) = self.edges.iter().position(|e| e.verts == (a, b) || e.verts == (b, a)) {
            return i;
        }
        self.edges.push(Edge { verts: (a, b), select: false });
        self.edges.len() - 1
    }
    pub fn face_new(&mut self, verts: &[usize]) -> usize {
        let loops = verts.iter().enumerate().map(|(i, &v)| {
            let next = verts[(i + 1) % verts.len()];
            Loop { vert: v, edge: usize::MAX, uv: (0.0, 0.0),
                   uv_select_vert: false, uv_select_edge: false }
                .with_edge(next)
        }).collect::<Vec<_>>();
        // Resolve edge indices (creating edges as needed).
        let mut loops = loops;
        for i in 0..loops.len() {
            let (a, b) = (loops[i].vert, verts[(i + 1) % verts.len()]);
            loops[i].edge = self.edge_new(a, b);
        }
        self.faces.push(Face { loops, select: false, uv_select: false });
        self.faces.len() - 1
    }
    /// Grid in the XY plane with a UV layer from coordinates (upstream helper).
    pub fn grid(x_segments: usize, y_segments: usize) -> Self {
        let mut bm = BMesh::new();
        let mut index = vec![vec![0usize; x_segments + 1]; y_segments + 1];
        for y in 0..=y_segments {
            for x in 0..=x_segments {
                index[y][x] = bm.vert_new((x as f64 - x_segments as f64 / 2.0,
                                           y as f64 - y_segments as f64 / 2.0, 0.0));
            }
        }
        for y in 0..y_segments {
            for x in 0..x_segments {
                let face = bm.face_new(&[index[y][x], index[y][x + 1],
                                         index[y + 1][x + 1], index[y + 1][x]]);
                for lp in &mut bm.faces[face].loops {
                    let co = bm.verts[lp.vert].co;
                    lp.uv = (co.0 / x_segments as f64 + 0.5, co.1 / y_segments as f64 + 0.5);
                }
            }
        }
        bm
    }
    /// UV sphere: poles + rings. Segments 8 / rings 4 gives the upstream
    /// counts (34 verts, 72 edges, 40 faces) with triangle pole fans.
    pub fn uvsphere(segments: usize, rings: usize) -> Self {
        let mut bm = BMesh::new();
        let top = bm.vert_new((0.0, 0.0, 1.0));
        let mut ring_verts: Vec<Vec<usize>> = Vec::new();
        for ring in 1..=rings {
            let phi = std::f64::consts::PI * ring as f64 / (rings + 1) as f64;
            let mut row = Vec::new();
            for seg in 0..segments {
                let theta = std::f64::consts::TAU * seg as f64 / segments as f64;
                row.push(bm.vert_new((phi.sin() * theta.cos(), phi.sin() * theta.sin(), phi.cos())));
            }
            ring_verts.push(row);
        }
        let bottom = bm.vert_new((0.0, 0.0, -1.0));
        for seg in 0..segments {
            let next = (seg + 1) % segments;
            bm.face_new(&[top, ring_verts[0][next], ring_verts[0][seg]]);
        }
        for ring in 0..rings - 1 {
            for seg in 0..segments {
                let next = (seg + 1) % segments;
                bm.face_new(&[ring_verts[ring][seg], ring_verts[ring][next],
                              ring_verts[ring + 1][next], ring_verts[ring + 1][seg]]);
            }
        }
        for seg in 0..segments {
            let next = (seg + 1) % segments;
            bm.face_new(&[bottom, ring_verts[rings - 1][seg], ring_verts[rings - 1][next]]);
        }
        bm
    }
    pub fn select_all(&mut self, select: bool) {
        self.verts.iter_mut().for_each(|v| v.select = select);
        self.edges.iter_mut().for_each(|e| e.select = select);
        self.faces.iter_mut().for_each(|f| f.select = select);
    }
    pub fn uv_select_set_all(&mut self, select: bool) {
        for face in &mut self.faces {
            face.uv_select = select;
            for lp in &mut face.loops {
                lp.uv_select_vert = select;
                lp.uv_select_edge = select;
            }
        }
    }
    pub fn uv_select_reset(&mut self) {
        self.select_all(false);
        self.uv_select_set_all(false);
    }
    /// Sync UV selection from mesh selection.
    pub fn uv_select_sync_from_mesh(&mut self) {
        let vert_select: Vec<bool> = self.verts.iter().map(|v| v.select).collect();
        let edge_select: Vec<bool> = self.edges.iter().map(|e| e.select).collect();
        for face in &mut self.faces {
            face.uv_select = face.select;
            for lp in &mut face.loops {
                lp.uv_select_vert = vert_select[lp.vert];
                lp.uv_select_edge = edge_select[lp.edge];
            }
        }
        self.uv_select_sync_valid = true;
    }
    /// Sync mesh selection from UV selection.
    pub fn uv_select_sync_to_mesh(&mut self) {
        for v in &mut self.verts { v.select = false; }
        for e in &mut self.edges { e.select = false; }
        let mut vert_select = vec![false; self.verts.len()];
        let mut edge_select = vec![false; self.edges.len()];
        for face in &mut self.faces {
            face.select = face.uv_select;
            for lp in &face.loops {
                if lp.uv_select_vert { vert_select[lp.vert] = true; }
                if lp.uv_select_edge { edge_select[lp.edge] = true; }
            }
        }
        for (v, s) in self.verts.iter_mut().zip(vert_select) { v.select = s; }
        for (e, s) in self.edges.iter_mut().zip(edge_select) { e.select = s; }
        self.uv_select_sync_valid = true;
    }
    /// Flush UV selection within faces: a selected face selects its loops,
    /// and (contiguous mode) loops sharing a UV coordinate follow.
    pub fn uv_select_flush(&mut self, contiguous: bool) {
        if contiguous {
            let selected_uvs: Vec<(i64, i64)> = self.faces.iter()
                .flat_map(|f| f.loops.iter())
                .filter(|l| l.uv_select_vert)
                .map(|l| ((l.uv.0 * 1e6) as i64, (l.uv.1 * 1e6) as i64)).collect();
            for face in &mut self.faces {
                for lp in &mut face.loops {
                    let key = ((lp.uv.0 * 1e6) as i64, (lp.uv.1 * 1e6) as i64);
                    if selected_uvs.contains(&key) { lp.uv_select_vert = true; }
                }
            }
        }
        for face in &mut self.faces {
            if face.uv_select {
                for lp in &mut face.loops {
                    lp.uv_select_vert = true;
                    lp.uv_select_edge = true;
                }
            }
        }
    }
    /// `foreach_set` style bulk UV-select assignment from a flat bool buffer.
    pub fn uv_select_foreach_set(&mut self, values: &[bool]) -> Result<(), &'static str> {
        let total: usize = self.faces.iter().map(|f| f.loops.len()).sum();
        if values.len() != total { return Err("buffer size mismatch"); }
        let mut iter = values.iter();
        for face in &mut self.faces {
            for lp in &mut face.loops {
                let v = *iter.next().unwrap();
                lp.uv_select_vert = v;
                lp.uv_select_edge = v;
            }
            face.uv_select = face.loops.iter().all(|l| l.uv_select_vert);
        }
        Ok(())
    }
    pub fn face_center_median(&self, face: usize) -> (f64, f64, f64) {
        let verts = self.faces[face].verts();
        let n = verts.len() as f64;
        let sum = verts.iter().fold((0.0, 0.0, 0.0), |acc, &v| {
            let co = self.verts[v].co;
            (acc.0 + co.0, acc.1 + co.1, acc.2 + co.2)
        });
        (sum.0 / n, sum.1 / n, sum.2 / n)
    }
}
impl Loop {
    fn with_edge(self, _next: usize) -> Self { self }
}
/// ((uv vert, uv edge, uv face), (mesh vert, mesh edge, mesh face)) counts.
pub fn bm_loop_select_count_vert_edge_face(bm: &BMesh) -> ((usize, usize, usize), (usize, usize, usize)) {
    let uv_vert = bm.faces.iter().flat_map(|f| &f.loops).filter(|l| l.uv_select_vert).count();
    let uv_edge = bm.faces.iter().flat_map(|f| &f.loops).filter(|l| l.uv_select_edge).count();
    let uv_face = bm.faces.iter().filter(|f| f.uv_select).count();
    let mesh_vert = bm.verts.iter().filter(|v| v.select).count();
    let mesh_edge = bm.edges.iter().filter(|e| e.select).count();
    let mesh_face = bm.faces.iter().filter(|f| f.select).count();
    ((uv_vert, uv_edge, uv_face), (mesh_vert, mesh_edge, mesh_face))
}
/// Inconsistency report: empty when UV and mesh selection agree (sync mode).
pub fn bm_uv_select_check(bm: &BMesh, sync: bool) -> BTreeMap<&'static str, usize> {
    let mut report = BTreeMap::new();
    if !sync { return report; }
    let mut count = 0;
    for face in &bm.faces {
        if face.uv_select != face.select { count += 1; }
        for lp in &face.loops {
            if lp.uv_select_vert != bm.verts[lp.vert].select { count += 1; }
            if lp.uv_select_edge != bm.edges[lp.edge].select { count += 1; }
        }
    }
    if count > 0 { report.insert("count_mismatch", count); }
    report
}
pub fn bm_uv_select_assert_matches_mesh(bm: &BMesh) {
    assert!(bm_uv_select_check(bm, true).is_empty());
}
/// Spin operator: rotate selected verts around an axis in steps, bridging
/// consecutive rings with quads. `screw` adds a Z offset per full turn.
pub fn spin(bm: &mut BMesh, verts: &[usize], axis: (f64, f64, f64), angle: f64,
            steps: usize, screw: f64) -> Vec<usize> {
    let axis_len = (axis.0.powi(2) + axis.1.powi(2) + axis.2.powi(2)).sqrt();
    let axis = (axis.0 / axis_len, axis.1 / axis_len, axis.2 / axis_len);
    let rotate = |co: (f64, f64, f64), a: f64| {
        let (sin, cos) = a.sin_cos();
        let dot = axis.0 * co.0 + axis.1 * co.1 + axis.2 * co.2;
        let cross = (axis.1 * co.2 - axis.2 * co.1,
                     axis.2 * co.0 - axis.0 * co.2,
                     axis.0 * co.1 - axis.1 * co.0);
        (co.0 * cos + cross.0 * sin + axis.0 * dot * (1.0 - cos),
         co.1 * cos + cross.1 * sin + axis.1 * dot * (1.0 - cos),
         co.2 * cos + cross.2 * sin + axis.2 * dot * (1.0 - cos))
    };
    let mut rings: Vec<Vec<usize>> = vec![verts.to_vec()];
    for step in 1..=steps {
        let a = angle * step as f64 / steps as f64;
        let z_offset = screw * step as f64 / steps as f64;
        let ring: Vec<usize> = verts.iter().map(|&v| {
            let co = rotate(bm.verts[v].co, a);
            bm.vert_new((co.0, co.1, co.2 + z_offset))
        }).collect();
        rings.push(ring);
    }
    for step in 0..steps {
        for i in 0..verts.len().saturating_sub(1) {
            bm.face_new(&[rings[step][i], rings[step][i + 1],
                          rings[step + 1][i + 1], rings[step + 1][i]]);
        }
    }
    rings.into_iter().flatten().collect()
}
pub fn save_to_blend_file_for_testing() {}
pub fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_create_uvsphere() {
        let bm = BMesh::uvsphere(8, 4);
        assert_eq!(bm.verts.len(), 34);
        assert_eq!(bm.faces.len(), 40);
        // Euler characteristic for a closed sphere mesh.
        assert_eq!(bm.verts.len() as i64 - bm.edges.len() as i64 + bm.faces.len() as i64, 2);
    }
    #[test] fn test_uv_grid() {
        let bm = BMesh::grid(4, 3);
        assert_eq!(bm.verts.len(), 20);
        assert_eq!(bm.edges.len(), 31);
        assert_eq!(bm.faces.len(), 12);
        assert!(bm_uv_select_check(&bm, true).is_empty());
    }
    #[test] fn test_uv_contiguous_verts() {
        let mut bm = BMesh::grid(2, 2);
        assert_eq!((bm.verts.len(), bm.edges.len(), bm.faces.len()), (9, 12, 4));
        // Select one loop's UV vert; contiguous flush spreads to shared UVs.
        bm.faces[0].loops[0].uv_select_vert = true;
        bm.uv_select_flush(true);
        let ((uv_vert, _, _), _) = bm_loop_select_count_vert_edge_face(&bm);
        assert!(uv_vert > 1);
    }
    #[test] fn test_uv_select_check_sync_edge() {
        let mut bm = BMesh::grid(1, 1);
        assert_eq!((bm.verts.len(), bm.edges.len(), bm.faces.len()), (4, 4, 1));
        assert!(bm_uv_select_check(&bm, true).is_empty());
        bm.edges[0].select = true;
        assert!(!bm_uv_select_check(&bm, true).is_empty());
        bm.uv_select_sync_from_mesh();
        assert!(bm_uv_select_check(&bm, true).is_empty());
        bm.uv_select_reset();
        assert!(bm_uv_select_check(&bm, true).is_empty());
    }
    #[test] fn test_uv_select_flush_mode() {
        let mut bm = BMesh::grid(3, 3);
        assert_eq!(bm_loop_select_count_vert_edge_face(&bm), ((0, 0, 0), (0, 0, 0)));
        bm.select_all(true);
        bm.uv_select_sync_from_mesh();
        bm.uv_select_flush(false);
        assert_eq!(bm_loop_select_count_vert_edge_face(&bm), ((36, 36, 9), (16, 24, 9)));
        assert!(bm_uv_select_check(&bm, true).is_empty());
    }
    #[test] fn test_uv_select_flush() {
        let mut bm = BMesh::grid(3, 3);
        assert_eq!((bm.verts.len(), bm.edges.len(), bm.faces.len()), (16, 24, 9));
        assert_eq!(bm_loop_select_count_vert_edge_face(&bm), ((0, 0, 0), (0, 0, 0)));
        let center = (0..bm.faces.len())
            .find(|&f| bm.face_center_median(f) == (0.0, 0.0, 0.0)).unwrap();
        for lp in &mut bm.faces[center].loops { lp.uv_select_vert = true; }
        assert_eq!(bm_loop_select_count_vert_edge_face(&bm).0, (4, 0, 0));
        bm.faces[center].uv_select = true;
        bm.uv_select_flush(false);
        assert_eq!(bm_loop_select_count_vert_edge_face(&bm).0, (4, 4, 1));
        bm.uv_select_sync_to_mesh();
        assert_eq!(bm_loop_select_count_vert_edge_face(&bm), ((4, 4, 1), (4, 4, 1)));
        bm.uv_select_reset();
        assert_eq!(bm_loop_select_count_vert_edge_face(&bm), ((0, 0, 0), (0, 0, 0)));
        assert!(bm.uv_select_sync_valid);
    }
    #[test] fn test_uv_select_sync_from_mesh() {
        let mut bm = BMesh::grid(2, 2);
        bm.verts[0].select = true;
        bm.uv_select_sync_from_mesh();
        bm_uv_select_assert_matches_mesh(&bm);
        let ((uv_vert, _, _), _) = bm_loop_select_count_vert_edge_face(&bm);
        assert_eq!(uv_vert, 1);
    }
    #[test] fn test_uv_select_sync_to_mesh() {
        let mut bm = BMesh::grid(2, 2);
        bm.faces[0].loops[0].uv_select_vert = true;
        bm.uv_select_sync_to_mesh();
        assert!(bm.verts[bm.faces[0].loops[0].vert].select);
    }
    #[test] fn test_uv_select_sync_to_mesh_face_mode() {
        let mut bm = BMesh::grid(2, 2);
        bm.faces[1].uv_select = true;
        bm.uv_select_flush(false);
        bm.uv_select_sync_to_mesh();
        assert!(bm.faces[1].select);
        assert!(!bm.faces[0].select);
    }
    #[test] fn test_uv_select_foreach_set() {
        let mut bm = BMesh::grid(2, 2);
        let total: usize = bm.faces.iter().map(|f| f.loops.len()).sum();
        bm.uv_select_foreach_set(&vec![true; total]).unwrap();
        let ((uv_vert, uv_edge, uv_face), _) = bm_loop_select_count_vert_edge_face(&bm);
        assert_eq!((uv_vert, uv_edge, uv_face), (total, total, 4));
        assert!(bm.uv_select_foreach_set(&[true]).is_err());
    }
    #[test] fn test_uv_select_foreach_set_deselect_shared() {
        let mut bm = BMesh::grid(2, 2);
        bm.uv_select_set_all(true);
        let total: usize = bm.faces.iter().map(|f| f.loops.len()).sum();
        let mut values = vec![true; total];
        values[0] = false;
        bm.uv_select_foreach_set(&values).unwrap();
        assert!(!bm.faces[0].loops[0].uv_select_vert);
        assert!(!bm.faces[0].uv_select);
    }
    #[test] fn test_uv_select_foreach_set_from_mesh() {
        let mut bm = BMesh::grid(2, 2);
        bm.select_all(true);
        bm.uv_select_sync_from_mesh();
        bm_uv_select_assert_matches_mesh(&bm);
    }
    #[test] fn test_uv_select_foreach_set_from_mesh_select_mixed_mode() {
        let mut bm = BMesh::grid(2, 2);
        bm.verts[0].select = true;
        bm.faces[0].select = true;
        bm.uv_select_sync_from_mesh();
        bm_uv_select_assert_matches_mesh(&bm);
    }
    #[test] fn test_uv_select_foreach_set_from_mesh_edge_shared() {
        let mut bm = BMesh::grid(2, 2);
        // Shared edge between two faces syncs both loops.
        let shared = bm.faces[0].loops[1].edge;
        bm.edges[shared].select = true;
        bm.uv_select_sync_from_mesh();
        let count = bm.faces.iter().flat_map(|f| &f.loops)
            .filter(|l| l.edge == shared && l.uv_select_edge).count();
        assert_eq!(count, 2);
    }
    #[test] fn test_uv_select_foreach_set_from_mesh_deselect_mixed_mode() {
        let mut bm = BMesh::grid(2, 2);
        bm.select_all(true);
        bm.uv_select_sync_from_mesh();
        bm.verts[0].select = false;
        bm.uv_select_sync_from_mesh();
        bm_uv_select_assert_matches_mesh(&bm);
        assert!(!bm.faces[0].loops[0].uv_select_vert);
    }
    fn profile_bmesh() -> (BMesh, Vec<usize>) {
        let mut bm = BMesh::new();
        let verts: Vec<usize> = (0..4).map(|i| bm.vert_new((1.0, 0.0, i as f64))).collect();
        for i in 0..3 { bm.edge_new(verts[i], verts[i + 1]); }
        (bm, verts)
    }
    #[test] fn test_spin_primitive() {
        let (mut bm, verts) = profile_bmesh();
        let before = bm.verts.len();
        spin(&mut bm, &verts, (0.0, 0.0, 1.0), std::f64::consts::TAU, 8, 0.0);
        assert_eq!(bm.verts.len(), before + 8 * verts.len());
        assert_eq!(bm.faces.len(), 8 * 3);
    }
    #[test] fn test_spin_screw() {
        let (mut bm, verts) = profile_bmesh();
        spin(&mut bm, &verts, (0.0, 0.0, 1.0), std::f64::consts::TAU, 4, 2.0);
        let max_z = bm.verts.iter().map(|v| v.co.2).fold(f64::MIN, f64::max);
        assert!((max_z - 5.0).abs() < 1e-9);
    }
    #[test] fn test_spin_screw_complex() {
        let (mut bm, verts) = profile_bmesh();
        // Partial turn with screw: end ring is rotated and raised.
        spin(&mut bm, &verts, (0.0, 0.0, 1.0), std::f64::consts::PI, 2, 1.0);
        let last = bm.verts.last().unwrap().co;
        assert!((last.0 + 1.0).abs() < 1e-9);
        assert!((last.2 - 4.0).abs() < 1e-9);
    }
}
