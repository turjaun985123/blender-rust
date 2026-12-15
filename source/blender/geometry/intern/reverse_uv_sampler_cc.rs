//! Reverse UV lookup: given a UV coordinate, find the mesh triangle
//! containing it and the barycentric weights, accelerated by a uniform
//! grid over UV space (rows of cells, triangles sorted into rows).
pub const ORIGINAL_PATH: &str = "source/blender/geometry/intern/reverse_uv_sampler.cc";
pub const ORIGINAL_LINES: u32 = 320;
pub const STATUS: &str = "written";
pub type Vec2 = [f32; 2];
#[derive(Clone, Copy, Debug, Default)]
pub struct Row { pub x_min: i32, pub x_max: i32, pub tris_start: i32, pub tris_end: i32 }
#[derive(Clone, Copy, Debug)]
pub struct TriWithRange { pub tri: i32, pub x_min: i32, pub x_max: i32 }
#[derive(Clone, Copy, Debug)]
pub struct Sample { pub tri: i32, pub barycentric: [f32; 3] }

pub struct ReverseUVSampler {
    uv_map: Vec<Vec2>,          // per corner
    corner_tris: Vec<[i32; 3]>, // corner indices per triangle
    resolution: i32,
    rows: Vec<Row>,
    /// Triangles sorted by row, each with its cell-x range.
    sorted_tris: Vec<TriWithRange>,
}
pub fn uv_to_cell(uv: Vec2, resolution: i32) -> [i32; 2] {
    [(uv[0] * resolution as f32).floor() as i32,
     (uv[1] * resolution as f32).floor() as i32]
}
pub fn tri_to_cell_bounds(tri: [i32; 3], uv_map: &[Vec2], resolution: i32) -> ([i32;2], [i32;2]) {
    let cells: Vec<[i32;2]> = tri.iter().map(|&c| uv_to_cell(uv_map[c as usize], resolution)).collect();
    let min = [cells.iter().map(|c| c[0]).min().unwrap(), cells.iter().map(|c| c[1]).min().unwrap()];
    let max = [cells.iter().map(|c| c[0]).max().unwrap(), cells.iter().map(|c| c[1]).max().unwrap()];
    (min, max)
}
impl ReverseUVSampler {
    pub fn new(uv_map: Vec<Vec2>, corner_tris: Vec<[i32;3]>) -> Self {
        // Resolution heuristic: roughly sqrt(triangles) cells per axis.
        let resolution = ((corner_tris.len() as f32).sqrt() as i32).clamp(1, 512);
        Self::with_resolution(uv_map, corner_tris, resolution)
    }
    pub fn with_resolution(uv_map: Vec<Vec2>, corner_tris: Vec<[i32;3]>, resolution: i32) -> Self {
        let (rows, sorted_tris) = sort_tris_into_rows(&uv_map, &corner_tris, resolution);
        Self { uv_map, corner_tris, resolution, rows, sorted_tris }
    }
    pub fn resolution(&self) -> i32 { self.resolution }
    fn lookup_tris_in_cell(&self, cell: [i32;2]) -> impl Iterator<Item = i32> + '_ {
        let row = if cell[1] >= 0 && (cell[1] as usize) < self.rows.len() {
            Some(self.rows[cell[1] as usize])
        } else { None };
        let range = row.map(|r| r.tris_start as usize..r.tris_end as usize).unwrap_or(0..0);
        self.sorted_tris[range].iter()
            .filter(move |t| cell[0] >= t.x_min && cell[0] <= t.x_max)
            .map(|t| t.tri)
    }
    pub fn sample(&self, uv: Vec2) -> Option<Sample> {
        let cell = uv_to_cell(uv, self.resolution);
        // Grid only covers rows that contain triangles; outside means miss,
        // but UVs outside [0,1] can still hit wrapped/tiling triangles, so
        // fall back to scanning candidates from the clamped row if needed.
        let candidates: Vec<i32> = self.lookup_tris_in_cell(cell).collect();
        let iter: Box<dyn Iterator<Item = i32>> = if candidates.is_empty()
            && (cell[1] < 0 || cell[1] as usize >= self.rows.len()) {
            Box::new(0..self.corner_tris.len() as i32)
        } else { Box::new(candidates.into_iter()) };
        for tri in iter {
            if let Some(bary) = barycentric(uv, self.tri_uvs(tri)) {
                return Some(Sample { tri, barycentric: bary });
            }
        }
        None
    }
    pub fn sample_many(&self, uvs: &[Vec2]) -> Vec<Option<Sample>> {
        uvs.iter().map(|&uv| self.sample(uv)).collect()
    }
    fn tri_uvs(&self, tri: i32) -> [Vec2; 3] {
        let c = self.corner_tris[tri as usize];
        [self.uv_map[c[0] as usize], self.uv_map[c[1] as usize], self.uv_map[c[2] as usize]]
    }
}
pub fn barycentric(p: Vec2, tri: [Vec2;3]) -> Option<[f32;3]> {
    let (a,b,c) = (tri[0], tri[1], tri[2]);
    let denom = (b[1]-c[1])*(a[0]-c[0]) + (c[0]-b[0])*(a[1]-c[1]);
    if denom.abs() < 1e-12 { return None; }
    let w0 = ((b[1]-c[1])*(p[0]-c[0]) + (c[0]-b[0])*(p[1]-c[1])) / denom;
    let w1 = ((c[1]-a[1])*(p[0]-c[0]) + (a[0]-c[0])*(p[1]-c[1])) / denom;
    let w2 = 1.0 - w0 - w1;
    if w0 >= -1e-6 && w1 >= -1e-6 && w2 >= -1e-6 { Some([w0,w1,w2]) } else { None }
}
/// Bucket triangles into rows by their cell-y span; a triangle appears in
/// every row it overlaps, with its x-range recorded for cell filtering.
pub fn sort_tris_into_rows(uv_map: &[Vec2], corner_tris: &[[i32;3]], resolution: i32)
    -> (Vec<Row>, Vec<TriWithRange>) {
    let mut per_row: Vec<Vec<TriWithRange>> = Vec::new();
    for (i, &tri) in corner_tris.iter().enumerate() {
        let (min, max) = tri_to_cell_bounds(tri, uv_map, resolution);
        for y in min[1]..=max[1] {
            if y < 0 { continue; }
            if per_row.len() <= y as usize { per_row.resize_with(y as usize+1, Vec::new); }
            per_row[y as usize].push(TriWithRange { tri: i as i32, x_min: min[0], x_max: max[0] });
        }
    }
    finish_rows(per_row)
}
pub fn finish_rows(per_row: Vec<Vec<TriWithRange>>) -> (Vec<Row>, Vec<TriWithRange>) {
    let mut rows = Vec::with_capacity(per_row.len());
    let mut sorted = Vec::new();
    for mut tris in per_row {
        tris.sort_by_key(|t| t.x_min);
        let start = sorted.len() as i32;
        let x_min = tris.iter().map(|t| t.x_min).min().unwrap_or(0);
        let x_max = tris.iter().map(|t| t.x_max).max().unwrap_or(-1);
        sorted.extend(tris);
        rows.push(Row { x_min, x_max, tris_start: start, tris_end: sorted.len() as i32 });
    }
    (rows, sorted)
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn sample_quad() {
        let uv = vec![[0.,0.],[1.,0.],[1.,1.],[0.,1.]];
        let sampler = ReverseUVSampler::with_resolution(uv, vec![[0,1,2],[0,2,3]], 4);
        let s = sampler.sample([0.25, 0.25]).unwrap();
        assert_eq!(s.tri, 0);
        assert!((s.barycentric.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert_eq!(sampler.sample([0.25, 0.75]).unwrap().tri, 1);
        assert!(sampler.sample([2.0, 2.0]).is_none());
        assert_eq!(sampler.sample_many(&[[0.5,0.5],[9.,9.]]).iter().filter(|s| s.is_some()).count(), 1);
    }
}
