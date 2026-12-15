//! Rust equivalent of upstream `intern/cycles/subd/dice.cpp`.
//! DX11-style edge dicing: inner grids stitched to independently diced
//! edges with smallest-diagonal strip triangulation (watertight in T).
pub const ORIGINAL_PATH: &str = "intern/cycles/subd/dice.cpp";
pub const ORIGINAL_LINES: u32 = 699;
pub const STATUS: &str = "written-partial: DiagSplit/shared edge vertex ownership replaced by per-subpatch vertex allocation; attribute interp callbacks counted, not invoked; parallel_for sequential";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 { pub x: f32, pub y: f32 }
impl Float2 {
    pub fn new(x: f32, y: f32) -> Self { Self { x, y } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float3 { pub x: f32, pub y: f32, pub z: f32 }
impl Float3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: f32) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn cross(self, o: Self) -> Self {
        Self::new(self.y*o.z-self.z*o.y, self.z*o.x-self.x*o.z, self.x*o.y-self.y*o.x)
    }
    pub fn len(self) -> f32 { self.len_squared().sqrt() }
    pub fn len_squared(self) -> f32 { self.x*self.x + self.y*self.y + self.z*self.z }
    pub fn normalize(self) -> Self {
        let l = self.len();
        if l > 0.0 { self.scale(1.0 / l) } else { Self::new(0.0, 0.0, 1.0) }
    }
    pub fn interp(a: Self, b: Self, t: f32) -> Self { a.add(b.sub(a).scale(t)) }
}
pub fn triangle_area(a: Float3, b: Float3, c: Float3) -> f32 {
    0.5 * b.sub(a).cross(c.sub(a)).len()
}
/// Bilinear/bicubic patch hull evaluation (patch stand-in).
#[derive(Clone, Debug, PartialEq)]
pub enum PatchKind { LinearQuad([Float3; 4]), Bicubic([Float3; 16]) }
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    pub patch_index: i32, pub shader: i32, pub smooth: bool, pub from_ngon: bool,
    pub kind: PatchKind,
}
impl Patch {
    pub fn linear_quad(hull: [Float3; 4]) -> Self {
        Self { patch_index: 0, shader: 0, smooth: true, from_ngon: false,
               kind: PatchKind::LinearQuad(hull) }
    }
    pub fn eval(&self, u: f32, v: f32) -> (Float3, Float3, Float3, Float3) {
        match &self.kind {
            PatchKind::LinearQuad(h) => {
                let p = Float3::interp(Float3::interp(h[0], h[1], u),
                                       Float3::interp(h[2], h[3], u), v);
                let du = Float3::interp(h[1].sub(h[0]), h[3].sub(h[2]), v);
                let dv = Float3::interp(h[2].sub(h[0]), h[3].sub(h[1]), u);
                (p, du, dv, du.cross(dv).normalize())
            }
            PatchKind::Bicubic(h) => {
                fn cubic(cp: &[Float3; 4], t: f32) -> (Float3, Float3) {
                    let d0 = Float3::interp(cp[0], cp[1], t);
                    let d1 = Float3::interp(cp[1], cp[2], t);
                    let d2 = Float3::interp(cp[2], cp[3], t);
                    let e0 = Float3::interp(d0, d1, t);
                    let e1 = Float3::interp(d1, d2, t);
                    (Float3::interp(e0, e1, t), e1.sub(e0))
                }
                let mut ucp = [Float3::default(); 4];
                let mut utn = [Float3::default(); 4];
                for row in 0..4 {
                    let c = [h[row*4], h[row*4+1], h[row*4+2], h[row*4+3]];
                    let (p, d) = cubic(&c, u);
                    ucp[row] = p; utn[row] = d;
                }
                let (p, dv) = cubic(&ucp, v);
                let (du, _) = cubic(&utn, v);
                (p, du, dv, du.cross(dv).normalize())
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transform { pub rows: [[f32; 4]; 3] }
impl Transform {
    pub fn identity() -> Self {
        Self { rows: [[1.,0.,0.,0.],[0.,1.,0.,0.],[0.,0.,1.,0.]] }
    }
    pub fn apply(&self, p: Float3) -> Float3 {
        Float3::new(
            self.rows[0][0]*p.x + self.rows[0][1]*p.y + self.rows[0][2]*p.z + self.rows[0][3],
            self.rows[1][0]*p.x + self.rows[1][1]*p.y + self.rows[1][2]*p.z + self.rows[1][3],
            self.rows[2][0]*p.x + self.rows[2][1]*p.y + self.rows[2][2]*p.z + self.rows[2][3])
    }
    /// Perspective divide using row 3 as (w coefficients) stand-in: uses z.
    pub fn apply_perspective(&self, p: Float3) -> Float3 {
        let q = self.apply(p);
        if q.z != 0.0 { Float3::new(q.x / q.z, q.y / q.z, q.z) } else { q }
    }
}
#[derive(Clone, Debug)]
pub struct SubdParams {
    pub ptex: bool, pub test_steps: i32, pub split_threshold: i32,
    pub dicing_rate: f32, pub max_level: i32,
    pub camera_world_to_raster: Option<Transform>,
    pub object_to_world: Transform,
}
impl Default for SubdParams {
    fn default() -> Self { Self { ptex: false, test_steps: 3, split_threshold: 1,
        dicing_rate: 1.0, max_level: 12, camera_world_to_raster: None,
        object_to_world: Transform::identity() } }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubPatchShape { Triangle, Quad }
#[derive(Clone, Debug)]
pub struct SubPatch {
    pub patch: Patch, pub face_index: i32, pub corner: i32,
    pub shape: SubPatchShape,
    /// Edge segment counts T for edges 0..4 (3 used for triangles).
    pub edge_t: [i32; 4],
    pub uvs: [Float2; 4],
}
impl SubPatch {
    pub fn quad(patch: Patch, edge_t: [i32; 4]) -> Self {
        Self { patch, face_index: 0, corner: 0, shape: SubPatchShape::Quad,
            edge_t, uvs: [Float2::new(0.,0.), Float2::new(1.,0.),
                          Float2::new(1.,1.), Float2::new(0.,1.)] }
    }
    pub fn triangle(patch: Patch, edge_t: [i32; 3]) -> Self {
        Self { patch, face_index: 0, corner: 0, shape: SubPatchShape::Triangle,
            edge_t: [edge_t[0], edge_t[1], edge_t[2], 1],
            uvs: [Float2::new(0.,0.), Float2::new(1.,0.),
                  Float2::new(0.,1.), Float2::new(0.,0.)] }
    }
    /// Map unit-square uv into patch uv (bilinear over corner uvs).
    pub fn map_uv(&self, uv: Float2) -> Float2 {
        let bottom = Float2::new(
            self.uvs[0].x + (self.uvs[1].x - self.uvs[0].x) * uv.x,
            self.uvs[0].y + (self.uvs[1].y - self.uvs[0].y) * uv.x);
        let top = Float2::new(
            self.uvs[3].x + (self.uvs[2].x - self.uvs[3].x) * uv.x,
            self.uvs[3].y + (self.uvs[2].y - self.uvs[3].y) * uv.x);
        Float2::new(bottom.x + (top.x - bottom.x) * uv.y,
                    bottom.y + (top.y - bottom.y) * uv.y)
    }
    pub fn calc_num_inner_verts(&self) -> i32 {
        match self.shape {
            SubPatchShape::Triangle => {
                let m = self.edge_t[..3].iter().max().copied().unwrap_or(1);
                if m <= 2 { 0 } else { m * (m - 1) / 2 }
            }
            SubPatchShape::Quad => {
                let mu = self.edge_t[0].max(self.edge_t[2]);
                let mv = self.edge_t[3].max(self.edge_t[1]);
                (mu - 1) * (mv - 1)
            }
        }
    }
}

#[derive(Debug)]
pub struct EdgeDice {
    pub params: SubdParams,
    pub positions: Vec<Float3>, pub normals: Vec<Float3>,
    pub triangles: Vec<[i32; 3]>, pub tri_shader: Vec<i32>,
    pub tri_smooth: Vec<bool>,
    pub ptex_face_id: Vec<f32>, pub ptex_uv: Vec<Float2>,
    /// Attribute interpolation callbacks: (patch_index, face, corner, verts, uvs)
    pub vertex_attr_count: usize, pub triangle_attr_count: usize,
}
impl EdgeDice {
    pub fn new(params: SubdParams) -> Self {
        Self { params, positions: Vec::new(), normals: Vec::new(),
            triangles: Vec::new(), tri_shader: Vec::new(), tri_smooth: Vec::new(),
            ptex_face_id: Vec::new(), ptex_uv: Vec::new(),
            vertex_attr_count: 0, triangle_attr_count: 0 }
    }
    pub fn eval_projected(&self, sub: &SubPatch, uv: Float2) -> Float3 {
        let (p, _, _, _) = sub.patch.eval(uv.x, uv.y);
        match &self.params.camera_world_to_raster {
            Some(t) => t.apply_perspective(p),
            None => p,
        }
    }
    pub fn quad_area(a: Float3, b: Float3, c: Float3, d: Float3) -> f32 {
        triangle_area(a, b, d) + triangle_area(a, d, c)
    }
    pub fn scale_factor(&self, sub: &SubPatch, mu: i32, mv: i32) -> f32 {
        let mut p = [[Float3::default(); 3]; 3];
        for i in 0..3 { for j in 0..3 {
            p[i][j] = self.eval_projected(sub,
                sub.map_uv(Float2::new(i as f32 * 0.5, j as f32 * 0.5)));
        } }
        let a_patch = Self::quad_area(p[0][0], p[1][0], p[0][1], p[1][1])
            .max(Self::quad_area(p[1][0], p[2][0], p[1][1], p[2][1]))
            .max(Self::quad_area(p[0][1], p[1][1], p[0][2], p[1][2]))
            .max(Self::quad_area(p[1][1], p[2][1], p[1][2], p[2][2])) * 4.0;
        let a_tri = self.params.dicing_rate * self.params.dicing_rate * 0.5;
        let n_tris = a_patch / a_tri;
        let n = 0.5 * (n_tris - sub.edge_t.iter().sum::<i32>() as f32);
        let (mu_f, mv_f) = (mu as f32, mv as f32);
        let d = 4.0 * n * mu_f * mv_f + (mu_f + mv_f) * (mu_f + mv_f);
        (mu_f + mv_f + d.max(0.0).sqrt()) / (2.0 * mu_f * mv_f)
    }
    fn add_vertex(&mut self, sub: &SubPatch, uv: Float2) -> i32 {
        let mapped = sub.map_uv(uv);
        let (p, _, _, n) = sub.patch.eval(mapped.x, mapped.y);
        self.positions.push(p);
        self.normals.push(n);
        (self.positions.len() - 1) as i32
    }
    fn set_triangle(&mut self, sub: &SubPatch, v: [i32; 3], uv: [Float2; 3]) {
        self.triangles.push(v);
        self.tri_shader.push(sub.patch.shader);
        self.tri_smooth.push(sub.patch.smooth);
        if self.params.ptex {
            self.ptex_face_id.push(sub.patch.patch_index as f32);
            self.ptex_uv.extend_from_slice(&uv);
        }
    }
    /// Vertices along a quad edge, corner to corner.
    fn quad_edge_verts(&mut self, sub: &SubPatch, edge: usize) -> Vec<i32> {
        let t = sub.edge_t[edge].max(1);
        (0..=t).map(|i| {
            let f = i as f32 / t as f32;
            let uv = match edge {
                0 => Float2::new(f, 0.0),
                1 => Float2::new(1.0, f),
                2 => Float2::new(1.0 - f, 1.0),
                _ => Float2::new(0.0, 1.0 - f),
            };
            self.add_vertex(sub, uv)
        }).collect()
    }
    /// Stitch two vertex strips (inner ring vs outer edge) choosing the
    /// smaller diagonal at each step, as upstream.
    fn stitch(&mut self, sub: &SubPatch, inner: &[i32], outer: &[i32],
              inner_uv: &[Float2], outer_uv: &[Float2]) {
        let (inner_t, outer_t) = (inner.len() - 1, outer.len() - 1);
        let (mut i, mut j) = (0usize, 0usize);
        while i < inner_t || j < outer_t {
            let (v0, v1) = (inner[i], outer[j]);
            let (uv0, uv1) = (inner_uv[i], outer_uv[j]);
            let (v2, uv2);
            if j == outer_t {
                i += 1; v2 = inner[i]; uv2 = inner_uv[i];
            } else if i == inner_t {
                j += 1; v2 = outer[j]; uv2 = outer_uv[j];
            } else {
                let len_a = self.positions[v0 as usize]
                    .sub(self.positions[outer[j + 1] as usize]).len_squared();
                let len_b = self.positions[v1 as usize]
                    .sub(self.positions[inner[i + 1] as usize]).len_squared();
                if len_a < len_b {
                    j += 1; v2 = outer[j]; uv2 = outer_uv[j];
                } else {
                    i += 1; v2 = inner[i]; uv2 = inner_uv[i];
                }
            }
            self.set_triangle(sub, [v0, v1, v2], [uv0, uv1, uv2]);
        }
    }
    pub fn quad_dice(&mut self, sub: &SubPatch) {
        let mu = sub.edge_t[0].max(sub.edge_t[2]).max(1);
        let mv = sub.edge_t[3].max(sub.edge_t[1]).max(1);
        if mv == 1 || mu == 1 {
            self.add_triangle_strip(sub);
            return;
        }
        self.add_grid_triangles_and_stitch(sub, mu, mv);
    }
    fn add_triangle_strip(&mut self, sub: &SubPatch) {
        // One direction has T=1: stitch opposite edges directly.
        let (left_edge, right_edge) =
            if sub.edge_t[0].max(sub.edge_t[2]) == 1 { (3, 1) } else { (2, 0) };
        let left = self.quad_edge_verts(sub, left_edge);
        let right = self.quad_edge_verts(sub, right_edge);
        let uv_of = |edge: usize, n: usize| -> Vec<Float2> {
            (0..n).map(|i| {
                let f = i as f32 / (n - 1).max(1) as f32;
                match edge {
                    0 => Float2::new(f, 0.0), 1 => Float2::new(1.0, f),
                    2 => Float2::new(1.0 - f, 1.0), _ => Float2::new(0.0, 1.0 - f),
                }
            }).collect()
        };
        // Left strip is traversed in reverse in upstream stitching.
        let left_rev: Vec<i32> = left.iter().rev().copied().collect();
        let left_uv: Vec<Float2> = uv_of(left_edge, left.len()).into_iter().rev().collect();
        let right_uv = uv_of(right_edge, right.len());
        self.stitch(sub, &left_rev, &right, &left_uv, &right_uv);
    }
    pub fn add_grid_triangles_and_stitch(&mut self, sub: &SubPatch, mu: i32, mv: i32) {
        let (du, dv) = (1.0 / mu as f32, 1.0 / mv as f32);
        // Inner grid vertices (i in 1..mu, j in 1..mv).
        let mut grid: Vec<Vec<i32>> = Vec::new();
        for j in 1..mv {
            let mut row = Vec::new();
            for i in 1..mu {
                row.push(self.add_vertex(sub,
                    Float2::new(i as f32 * du, j as f32 * dv)));
            }
            grid.push(row);
        }
        for j in 0..grid.len().saturating_sub(1) {
            for i in 0..grid[j].len().saturating_sub(1) {
                let (i1, i2, i3, i4) =
                    (grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]);
                let uv = |x: usize, y: usize| Float2::new(
                    (x + 1) as f32 * du, (y + 1) as f32 * dv);
                self.set_triangle(sub, [i1, i2, i3], [uv(i, j), uv(i + 1, j), uv(i + 1, j + 1)]);
                self.set_triangle(sub, [i1, i3, i4], [uv(i, j), uv(i + 1, j + 1), uv(i, j + 1)]);
            }
        }
        // Stitch inner ring to each outer edge.
        let edges: Vec<Vec<i32>> = (0..4).map(|e| self.quad_edge_verts(sub, e)).collect();
        let ring = |grid: &Vec<Vec<i32>>, edge: usize| -> Vec<i32> {
            match edge {
                0 => grid[0].clone(),
                1 => grid.iter().map(|row| *row.last().unwrap()).collect(),
                2 => grid.last().unwrap().iter().rev().copied().collect(),
                _ => grid.iter().rev().map(|row| row[0]).collect(),
            }
        };
        for edge in 0..4 {
            let inner = ring(&grid, edge);
            let inner_uv: Vec<Float2> = {
                let (mut u, mut v, step) = match edge {
                    0 => (du, dv, Float2::new(du, 0.0)),
                    1 => (1.0 - du, dv, Float2::new(0.0, dv)),
                    2 => (1.0 - du, 1.0 - dv, Float2::new(-du, 0.0)),
                    _ => (du, 1.0 - dv, Float2::new(0.0, -dv)),
                };
                (0..inner.len()).map(|_| {
                    let cur = Float2::new(u, v);
                    u += step.x; v += step.y;
                    cur
                }).collect()
            };
            let t = sub.edge_t[edge].max(1);
            let outer_uv: Vec<Float2> = (0..=t).map(|i| {
                let f = i as f32 / t as f32;
                match edge {
                    0 => Float2::new(f, 0.0), 1 => Float2::new(1.0, f),
                    2 => Float2::new(1.0 - f, 1.0), _ => Float2::new(0.0, 1.0 - f),
                }
            }).collect();
            // Corner triangles are covered by extending strips with the
            // corner vertices of the adjacent edges: stitch ring+corner.
            let mut inner_ext = vec![edges[(edge + 3) % 4][edges[(edge + 3) % 4].len() - 1]];
            inner_ext.extend_from_slice(&inner);
            inner_ext.push(edges[(edge + 1) % 4][0]);
            let corner_uv = [Float2::new(0.,0.), Float2::new(1.,0.),
                             Float2::new(1.,1.), Float2::new(0.,1.)];
            let mut inner_uv_ext = vec![corner_uv[edge]];
            inner_uv_ext.extend_from_slice(&inner_uv);
            inner_uv_ext.push(corner_uv[(edge + 1) % 4]);
            self.stitch(sub, &inner_ext, &edges[edge], &inner_uv_ext, &outer_uv);
        }
    }
    fn tri_edge_verts(&mut self, sub: &SubPatch, edge: usize) -> Vec<i32> {
        let t = sub.edge_t[edge].max(1);
        (0..=t).map(|i| {
            let f = i as f32 / t as f32;
            let uv = match edge {
                0 => Float2::new(f, 0.0),
                1 => Float2::new(1.0 - f, f),
                _ => Float2::new(0.0, 1.0 - f),
            };
            self.add_vertex(sub, uv)
        }).collect()
    }
    pub fn tri_dice(&mut self, sub: &SubPatch) {
        let m = sub.edge_t[..3].iter().max().copied().unwrap_or(1).max(1);
        let edges: Vec<Vec<i32>> = (0..3).map(|e| self.tri_edge_verts(sub, e)).collect();
        let corners = [edges[0][0], edges[1][0], edges[2][0]];
        let corner_uv = [Float2::new(0.,0.), Float2::new(1.,0.), Float2::new(0.,1.)];
        if m == 1 {
            self.set_triangle(sub, corners, corner_uv);
            return;
        }
        if m == 2 {
            // Midpoints (real or corner duplicates when T=1).
            let mid = |e: usize| if sub.edge_t[e] == 2 { edges[e][1] } else { edges[e][0] };
            let mid_v = [mid(0), mid(1), mid(2)];
            let mid_uv = [Float2::new(0.5, 0.0), Float2::new(0.5, 0.5), Float2::new(0.0, 0.5)];
            let num_split = sub.edge_t[..3].iter().filter(|&&t| t == 2).count();
            if num_split == 3 {
                self.set_triangle(sub, [corners[0], mid_v[0], mid_v[2]],
                                  [corner_uv[0], mid_uv[0], mid_uv[2]]);
                self.set_triangle(sub, [corners[1], mid_v[1], mid_v[0]],
                                  [corner_uv[1], mid_uv[1], mid_uv[0]]);
                self.set_triangle(sub, [corners[2], mid_v[2], mid_v[1]],
                                  [corner_uv[2], mid_uv[2], mid_uv[1]]);
                self.set_triangle(sub, mid_v, mid_uv);
                return;
            }
            let mut split_0 = sub.edge_t[..3].iter().position(|&t| t == 2).unwrap_or(0);
            if split_0 == 0 && sub.edge_t[2] == 2 { split_0 = 2; }
            let (s1, s2) = ((split_0 + 1) % 3, (split_0 + 2) % 3);
            self.set_triangle(sub, [corners[split_0], mid_v[split_0], corners[s2]],
                              [corner_uv[split_0], mid_uv[split_0], corner_uv[s2]]);
            if num_split == 1 {
                self.set_triangle(sub, [mid_v[split_0], corners[s1], corners[s2]],
                                  [mid_uv[split_0], corner_uv[s1], corner_uv[s2]]);
            } else {
                self.set_triangle(sub, [mid_v[split_0], corners[s1], mid_v[s1]],
                                  [mid_uv[split_0], corner_uv[s1], mid_uv[s1]]);
                self.set_triangle(sub, [mid_v[split_0], mid_v[s1], corners[s2]],
                                  [mid_uv[split_0], mid_uv[s1], corner_uv[s2]]);
            }
            return;
        }
        // Inner triangular grid + stitch to edges.
        let d = 1.0 / (m + 1) as f32;
        let inner_m = m - 2;
        let mut grid: Vec<Vec<i32>> = Vec::new();
        for j in 0..inner_m {
            let mut row = Vec::new();
            for i in 0..=j {
                let uv = Float2::new(d + i as f32 * d, d + (j - i) as f32 * d);
                row.push(self.add_vertex(sub, uv));
            }
            grid.push(row);
        }
        let grid_uv = |i: i32, j: i32| Float2::new(d + i as f32 * d, d + (j - i) as f32 * d);
        for j in 0..inner_m - 1 {
            for i in 0..=j {
                let v0 = grid[j as usize][i as usize];
                let v1 = grid[(j + 1) as usize][(i + 1) as usize];
                let v2 = grid[(j + 1) as usize][i as usize];
                self.set_triangle(sub, [v0, v1, v2],
                    [grid_uv(i, j), grid_uv(i + 1, j + 1), grid_uv(i, j + 1)]);
                if i < j {
                    let v3 = grid[j as usize][(i + 1) as usize];
                    self.set_triangle(sub, [v0, v3, v1],
                        [grid_uv(i, j), grid_uv(i + 1, j), grid_uv(i + 1, j + 1)]);
                }
            }
        }
        // Stitch each edge: inner strip is the corresponding grid boundary
        // extended with corners.
        let strips: [Vec<i32>; 3] = [
            {
                let mut s = vec![corners[0]];
                s.extend(grid.iter().map(|row| row[0]));
                s.push(corners[1]); s
            },
            {
                let mut s = vec![corners[1]];
                s.extend(grid.iter().rev().map(|row| *row.last().unwrap()));
                s.push(corners[2]); s
            },
            {
                let mut s = vec![corners[2]];
                s.extend(grid.last().unwrap().iter().rev().copied());
                s.push(corners[0]); s
            },
        ];
        for edge in 0..3 {
            let t = sub.edge_t[edge].max(1);
            let outer_uv: Vec<Float2> = (0..=t).map(|i| {
                let f = i as f32 / t as f32;
                match edge {
                    0 => Float2::new(f, 0.0),
                    1 => Float2::new(1.0 - f, f),
                    _ => Float2::new(0.0, 1.0 - f),
                }
            }).collect();
            let inner_uv: Vec<Float2> = (0..strips[edge].len()).map(|i| {
                let f = i as f32 / (strips[edge].len() - 1).max(1) as f32;
                match edge {
                    0 => Float2::new(f, 0.0),
                    1 => Float2::new(1.0 - f, f),
                    _ => Float2::new(0.0, 1.0 - f),
                }
            }).collect();
            self.stitch(sub, &strips[edge], &edges[edge], &inner_uv, &outer_uv);
        }
    }
    pub fn dice(&mut self, subpatches: &[SubPatch]) {
        for sub in subpatches {
            match sub.shape {
                SubPatchShape::Triangle => self.tri_dice(sub),
                SubPatchShape::Quad => self.quad_dice(sub),
            }
        }
    }
}

#[cfg(test)]
mod tests { use super::*;
    fn unit_patch() -> Patch {
        Patch::linear_quad([Float3::new(0.,0.,0.), Float3::new(1.,0.,0.),
                            Float3::new(0.,1.,0.), Float3::new(1.,1.,0.)])
    }
    #[test] fn quad_uniform_grid() {
        let mut dice = EdgeDice::new(SubdParams::default());
        dice.dice(&[SubPatch::quad(unit_patch(), [2, 2, 2, 2])]);
        // 2x2 cells -> 8 triangles.
        assert_eq!(dice.triangles.len(), 8);
        assert!(dice.positions.iter().all(|p| p.z == 0.0));
    }
    #[test] fn quad_mismatched_edges_stitch() {
        let mut dice = EdgeDice::new(SubdParams::default());
        dice.dice(&[SubPatch::quad(unit_patch(), [4, 1, 2, 1])]);
        assert!(!dice.triangles.is_empty());
        for tri in &dice.triangles {
            for &v in tri { assert!((v as usize) < dice.positions.len()); }
        }
    }
    #[test] fn triangle_cases() {
        for t in [[1,1,1], [2,2,2], [2,1,1], [4,4,4]] {
            let mut dice = EdgeDice::new(SubdParams::default());
            dice.dice(&[SubPatch::triangle(unit_patch(), t)]);
            assert!(!dice.triangles.is_empty(), "T={:?}", t);
        }
        let mut dice = EdgeDice::new(SubdParams::default());
        dice.dice(&[SubPatch::triangle(unit_patch(), [1, 1, 1])]);
        assert_eq!(dice.triangles.len(), 1);
        let mut dice = EdgeDice::new(SubdParams::default());
        dice.dice(&[SubPatch::triangle(unit_patch(), [2, 2, 2])]);
        assert_eq!(dice.triangles.len(), 4);
    }
    #[test] fn scale_factor_positive() {
        let dice = EdgeDice::new(SubdParams::default());
        let sub = SubPatch::quad(unit_patch(), [2, 2, 2, 2]);
        assert!(dice.scale_factor(&sub, 2, 2) > 0.0);
    }
}
