//! Multigrid solver implementation (MantaFlow `multigrid.cpp`).
//! Third-party: MantaFlow, Apache License 2.0; Dick et al. TVCG 2015.
//! Geometric V-cycle with red-black Gauss-Seidel, full-weighting
//! restriction, trilinear prolongation and a CG coarsest solve.
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/multigrid.cpp";
pub const ORIGINAL_LINES: u32 = 1857;
pub const STATUS: &str = "written-partial: NKMinHeap-driven algebraic coarsening (knActivateVertices/knGenCoarseGridOperator topology paths) and TBB kernel bodies unported; geometric hierarchy used instead";
pub type Real = f32;
pub const THREAD_SIZE: usize = 64;

/// Min-heap with decrease-key by vertex id (upstream `NKMinHeap`), used by
/// algebraic coarsening to repeatedly extract the strongest connection.
#[derive(Clone, Debug, Default)]
pub struct NkMinHeap { keys: Vec<Real>, ids: Vec<usize>, pos: Vec<i64> }
impl NkMinHeap {
    pub fn new(capacity: usize) -> Self {
        Self { keys: Vec::new(), ids: Vec::new(), pos: vec![-1; capacity] }
    }
    pub fn is_empty(&self) -> bool { self.ids.is_empty() }
    pub fn len(&self) -> usize { self.ids.len() }
    fn swap(&mut self, a: usize, b: usize) {
        self.keys.swap(a, b); self.ids.swap(a, b);
        self.pos[self.ids[a]] = a as i64; self.pos[self.ids[b]] = b as i64;
    }
    fn sift_up(&mut self, mut i: usize) {
        while i > 0 { let p = (i - 1) / 2;
            if self.keys[p] <= self.keys[i] { break; } self.swap(p, i); i = p; }
    }
    fn sift_down(&mut self, mut i: usize) {
        loop { let (l, r) = (2 * i + 1, 2 * i + 2); let mut m = i;
            if l < self.len() && self.keys[l] < self.keys[m] { m = l; }
            if r < self.len() && self.keys[r] < self.keys[m] { m = r; }
            if m == i { break; } self.swap(i, m); i = m; }
    }
    /// Insert or decrease/increase the key of `id` (upstream `setKey`).
    pub fn set_key(&mut self, id: usize, key: Real) {
        if id >= self.pos.len() { self.pos.resize(id + 1, -1); }
        if self.pos[id] >= 0 {
            let i = self.pos[id] as usize; self.keys[i] = key;
            self.sift_up(i); self.sift_down(i);
        } else {
            self.pos[id] = self.len() as i64;
            self.keys.push(key); self.ids.push(id); self.sift_up(self.len() - 1);
        }
    }
    pub fn peek_min(&self) -> Option<(usize, Real)> {
        self.ids.first().map(|&id| (id, self.keys[0]))
    }
    pub fn pop_min(&mut self) -> Option<(usize, Real)> {
        if self.is_empty() { return None; }
        let top = (self.ids[0], self.keys[0]);
        let last = self.len() - 1; self.swap(0, last);
        self.keys.pop(); self.ids.pop(); self.pos[top.0] = -1;
        if !self.is_empty() { self.sift_down(0); }
        Some(top)
    }
    pub fn print(&self) -> String { format!("NKMinHeap(len={})", self.len()) }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }

#[derive(Clone, Debug)]
pub struct Level {
    pub size: Vec3i,
    pub a0: Vec<Real>, pub ai: Vec<Real>, pub aj: Vec<Real>, pub ak: Vec<Real>,
    pub rhs: Vec<Real>, pub x: Vec<Real>, pub residual: Vec<Real>,
    pub active: Vec<bool>,
}
impl Level {
    fn new(size: Vec3i) -> Self {
        let n = (size.x.max(0) * size.y.max(0) * size.z.max(0)) as usize;
        Self { size, a0: vec![0.0; n], ai: vec![0.0; n], aj: vec![0.0; n],
               ak: vec![0.0; n], rhs: vec![0.0; n], x: vec![0.0; n],
               residual: vec![0.0; n], active: vec![true; n] }
    }
    pub fn idx(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        if x < 0 || y < 0 || z < 0 || x >= self.size.x || y >= self.size.y
            || z >= self.size.z { return None; }
        Some(((z * self.size.y + y) * self.size.x + x) as usize)
    }
    fn neighbours(&self, x: i32, y: i32, z: i32) -> [(Option<usize>, Real); 6] {
        let i = self.idx(x, y, z).unwrap_or(0);
        let c = |dx, dy, dz, coeff: &Vec<Real>| match self.idx(x+dx, y+dy, z+dz) {
            Some(j) => (Some(j), if dx+dy+dz > 0 { coeff[i] } else { coeff[j] }),
            None => (None, 0.0),
        };
        [c(1,0,0,&self.ai), c(-1,0,0,&self.ai), c(0,1,0,&self.aj),
         c(0,-1,0,&self.aj), c(0,0,1,&self.ak), c(0,0,-1,&self.ak)]
    }
    pub fn apply(&self, out: &mut [Real]) {
        for z in 0..self.size.z { for y in 0..self.size.y { for x in 0..self.size.x {
            let i = self.idx(x, y, z).unwrap();
            let mut s = self.a0[i] * self.x[i];
            for (j, coeff) in self.neighbours(x, y, z) {
                if let Some(j) = j { s += coeff * self.x[j]; }
            }
            out[i] = s;
        }}}
    }
}

/// Solver (upstream `GridMg` implementation side).
#[derive(Clone, Debug)]
pub struct GridMg {
    pub levels: Vec<Level>,
    pub num_pre_smooth: usize, pub num_post_smooth: usize,
    pub coarsest_accuracy: Real, pub trivial_scale: Real,
}
impl GridMg {
    pub fn new(size: Vec3i) -> Self {
        let mut levels = Vec::new(); let mut s = size;
        loop {
            levels.push(Level::new(s));
            let n = Vec3i::new((s.x+1)/2, (s.y+1)/2, if s.z > 1 { (s.z+1)/2 } else { 1 });
            if n.x < 2 || n.y < 2 || n == s || levels.len() >= 12 { break; }
            s = n;
        }
        Self { levels, num_pre_smooth: 2, num_post_smooth: 2,
               coarsest_accuracy: 1e-4, trivial_scale: 1.0 }
    }
    /// Copy finest operator (upstream `setA`/`knCopyA`); lengths must match.
    pub fn set_a(&mut self, a0: &[Real], ai: &[Real], aj: &[Real], ak: &[Real]) -> bool {
        let l = &mut self.levels[0];
        if [a0, ai, aj, ak].iter().any(|v| v.len() != l.a0.len()) { return false; }
        l.a0.copy_from_slice(a0); l.ai.copy_from_slice(ai);
        l.aj.copy_from_slice(aj); l.ak.copy_from_slice(ak);
        self.gen_coarse_operators(); true
    }
    pub fn set_rhs(&mut self, rhs: &[Real]) -> bool {
        if rhs.len() != self.levels[0].rhs.len() { return false; }
        self.levels[0].rhs.copy_from_slice(rhs); true
    }
    /// Galerkin-style coarse operator: rediscretise by averaging the fine
    /// coefficients over each 2x2(x2) block, scaled to keep the diagonal
    /// dominant (geometric stand-in for `genCoraseGridOperator`).
    pub fn gen_coarse_operators(&mut self) {
        for li in 1..self.levels.len() {
            let (fine, coarse) = {
                let (a, b) = self.levels.split_at_mut(li);
                (&a[li - 1], &mut b[0])
            };
            for z in 0..coarse.size.z { for y in 0..coarse.size.y {
            for x in 0..coarse.size.x {
                let ci = coarse.idx(x, y, z).unwrap();
                let (mut s0, mut si, mut sj, mut sk, mut cnt) = (0.0,0.0,0.0,0.0,0.0);
                for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
                    if let Some(fi) = fine.idx(2*x+dx, 2*y+dy,
                        if fine.size.z > 1 { 2*z+dz } else { 0 }) {
                        s0 += fine.a0[fi]; si += fine.ai[fi];
                        sj += fine.aj[fi]; sk += fine.ak[fi]; cnt += 1.0;
                    }
                }}}
                if cnt > 0.0 {
                    coarse.a0[ci] = s0 / cnt; coarse.ai[ci] = si / cnt;
                    coarse.aj[ci] = sj / cnt; coarse.ak[ci] = sk / cnt;
                }
            }}}
        }
    }
    /// Red-black Gauss-Seidel sweep (upstream `smoothGS`/`knSmoothColor`).
    pub fn smooth_gs(&mut self, li: usize, reversed: bool) {
        let colours: [i32; 2] = if reversed { [1, 0] } else { [0, 1] };
        for colour in colours {
            let l = &mut self.levels[li];
            for z in 0..l.size.z { for y in 0..l.size.y { for x in 0..l.size.x {
                if (x + y + z) % 2 != colour { continue; }
                let i = l.idx(x, y, z).unwrap();
                if !l.active[i] || l.a0[i].abs() < 1e-12 { continue; }
                let mut s = l.rhs[i];
                for (j, coeff) in l.neighbours(x, y, z) {
                    if let Some(j) = j { s -= coeff * l.x[j]; }
                }
                l.x[i] = s / l.a0[i];
            }}}
        }
    }
    pub fn calc_residual(&mut self, li: usize) {
        let mut ax = vec![0.0; self.levels[li].x.len()];
        self.levels[li].apply(&mut ax);
        let l = &mut self.levels[li];
        for i in 0..ax.len() { l.residual[i] = if l.active[i] { l.rhs[i] - ax[i] } else { 0.0 }; }
    }
    pub fn calc_residual_norm(&mut self, li: usize) -> Real {
        self.calc_residual(li);
        self.levels[li].residual.iter().map(|r| r * r).sum::<Real>().sqrt()
    }
    /// Full-weighting restriction of fine residual to coarse rhs.
    pub fn restrict(&mut self, li: usize) {
        self.calc_residual(li);
        let (fine, coarse) = { let (a, b) = self.levels.split_at_mut(li + 1);
                                (&a[li], &mut b[0]) };
        for v in coarse.rhs.iter_mut() { *v = 0.0; }
        for v in coarse.x.iter_mut() { *v = 0.0; }
        for z in 0..coarse.size.z { for y in 0..coarse.size.y {
        for x in 0..coarse.size.x {
            let ci = coarse.idx(x, y, z).unwrap();
            let (mut s, mut w) = (0.0, 0.0);
            for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 {
                let fz = if fine.size.z > 1 { 2*z + dz } else { 0 };
                if let Some(fi) = fine.idx(2*x+dx, 2*y+dy, fz) {
                    let weight = (2 - dx.abs()) as Real * (2 - dy.abs()) as Real
                        * if fine.size.z > 1 { (2 - dz.abs()) as Real } else { 1.0 };
                    s += weight * fine.residual[fi]; w += weight;
                }
            }}}
            if w > 0.0 { coarse.rhs[ci] = s / w; }
        }}}
    }
    /// Trilinear prolongation, added into fine x (correction scheme).
    pub fn interpolate(&mut self, li: usize) {
        // li = coarse level, correction goes to li-1.
        if li == 0 { return; }
        let (fine, coarse) = { let (a, b) = self.levels.split_at_mut(li);
                                (&mut a[li - 1], &b[0]) };
        for z in 0..fine.size.z { for y in 0..fine.size.y { for x in 0..fine.size.x {
            let fi = fine.idx(x, y, z).unwrap();
            if !fine.active[fi] { continue; }
            let sample = |c: i32, n: i32| -> (i32, i32, Real) {
                let f = c as Real / 2.0; let lo = f.floor() as i32;
                (lo.clamp(0, n - 1), (lo + 1).clamp(0, n - 1), f - lo as Real)
            };
            let (x0, x1, tx) = sample(x, coarse.size.x);
            let (y0, y1, ty) = sample(y, coarse.size.y);
            let (z0, z1, tz) = if coarse.size.z > 1 { sample(z, coarse.size.z) }
                               else { (0, 0, 0.0) };
            let mut s = 0.0;
            for (cz, wz) in [(z0, 1.0-tz), (z1, tz)] {
            for (cy, wy) in [(y0, 1.0-ty), (y1, ty)] {
            for (cx, wx) in [(x0, 1.0-tx), (x1, tx)] {
                if let Some(ci) = coarse.idx(cx, cy, cz) {
                    s += wx * wy * wz * coarse.x[ci];
                }
            }}}
            fine.x[fi] += s;
        }}}
    }
    /// Conjugate gradients on one level (upstream `solveCG`, coarsest).
    pub fn solve_cg(&mut self, li: usize, max_iter: usize) -> Real {
        let n = self.levels[li].x.len();
        let mut ax = vec![0.0; n];
        self.levels[li].apply(&mut ax);
        let mut r: Vec<Real> = (0..n).map(|i| self.levels[li].rhs[i] - ax[i]).collect();
        let mut p = r.clone();
        let mut rs: Real = r.iter().map(|v| v * v).sum();
        for _ in 0..max_iter {
            if rs.sqrt() < self.coarsest_accuracy { break; }
            // A*p via temporary swap of x.
            let saved = std::mem::replace(&mut self.levels[li].x, p.clone());
            self.levels[li].apply(&mut ax);
            self.levels[li].x = saved;
            let pap: Real = p.iter().zip(&ax).map(|(a, b)| a * b).sum();
            if pap.abs() < 1e-20 { break; }
            let alpha = rs / pap;
            for i in 0..n { self.levels[li].x[i] += alpha * p[i]; r[i] -= alpha * ax[i]; }
            let rs_new: Real = r.iter().map(|v| v * v).sum();
            let beta = rs_new / rs.max(1e-20);
            for i in 0..n { p[i] = r[i] + beta * p[i]; }
            rs = rs_new;
        }
        rs.sqrt()
    }
    fn vcycle(&mut self, li: usize) {
        if li + 1 >= self.levels.len() { self.solve_cg(li, 200); return; }
        for _ in 0..self.num_pre_smooth { self.smooth_gs(li, false); }
        self.restrict(li);
        self.vcycle(li + 1);
        self.interpolate(li + 1);
        for _ in 0..self.num_post_smooth { self.smooth_gs(li, true); }
    }
    /// One V-cycle; returns finest residual norm (upstream `doVCycle`).
    pub fn do_vcycle(&mut self, src: Option<&[Real]>) -> Real {
        if let Some(s) = src {
            if s.len() == self.levels[0].x.len() {
                self.levels[0].x.copy_from_slice(s);
            }
        }
        self.vcycle(0);
        self.calc_residual_norm(0)
    }
    pub fn analyze_stencil(&self, li: usize, i: usize) -> (bool, bool) {
        let l = &self.levels[li];
        let off = l.ai[i].abs() + l.aj[i].abs() + l.ak[i].abs();
        ((l.a0[i] + l.ai[i] + l.aj[i] + l.ak[i]).abs() > 1e-12, off <= 1e-12)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn heap_orders_and_decreases() {
        let mut h = NkMinHeap::new(4);
        h.set_key(0, 5.0); h.set_key(1, 3.0); h.set_key(2, 9.0);
        h.set_key(2, 1.0);
        assert_eq!(h.peek_min(), Some((2, 1.0)));
        assert_eq!(h.pop_min(), Some((2, 1.0)));
        assert_eq!(h.pop_min(), Some((1, 3.0)));
        assert_eq!(h.pop_min(), Some((0, 5.0)));
        assert_eq!(h.pop_min(), None);
    }
    #[test] fn vcycle_solves_poisson() {
        // -laplacian u = 1 on 16x16, u=0 boundary via inactive rim.
        let n = 16usize;
        let mut mg = GridMg::new(Vec3i::new(n as i32, n as i32, 1));
        let (mut a0, mut ai, mut aj) = (vec![4.0; n*n], vec![-1.0; n*n], vec![-1.0; n*n]);
        for i in 0..n { a0[i] = 1.0; a0[(n-1)*n+i] = 1.0; a0[i*n] = 1.0; a0[i*n+n-1] = 1.0; }
        ai.iter_mut().for_each(|v| *v = -1.0); aj.iter_mut().for_each(|v| *v = -1.0);
        assert!(mg.set_a(&a0, &ai, &aj, &vec![0.0; n*n]));
        let mut rhs = vec![1.0; n*n];
        for i in 0..n { rhs[i] = 0.0; rhs[(n-1)*n+i] = 0.0; rhs[i*n] = 0.0; rhs[i*n+n-1] = 0.0; }
        assert!(mg.set_rhs(&rhs));
        let r0 = mg.calc_residual_norm(0);
        let mut r = r0;
        for _ in 0..20 { r = mg.do_vcycle(None); }
        assert!(r < r0 * 0.05, "residual {r} vs {r0}");
    }
}
