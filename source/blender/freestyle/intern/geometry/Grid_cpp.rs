//! Grid.cpp: configure, insertOccluder, DDA ray walk, visitors.
pub const ORIGINAL_PATH: &str = "source/blender/freestyle/intern/geometry/Grid.cpp";
pub const ORIGINAL_LINES: u32 = 389;
pub const STATUS: &str = "written";
pub type Vec3r = [f64; 3]; pub type Vec3u = [u32; 3];
fn sub(a: Vec3r, b: Vec3r) -> Vec3r { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
fn dot(a: Vec3r, b: Vec3r) -> f64 { a[0]*b[0]+a[1]*b[1]+a[2]*b[2] }
fn norm(a: Vec3r) -> f64 { dot(a, a).sqrt() }
pub fn in_box(p: Vec3r, mn: Vec3r, mx: Vec3r) -> bool {
    p[0] >= mn[0] && p[0] < mx[0] && p[1] >= mn[1] && p[1] < mx[1]
        && p[2] >= mn[2] && p[2] < mx[2] }
#[derive(Clone, Debug, PartialEq)]
pub struct Occluder { pub id: u64, pub vertices: Vec<Vec3r>, pub normal: Vec3r,
    pub userdata2: Option<u32> }
impl Occluder {
    pub fn bbox(&self) -> (Vec3r, Vec3r) {
        let mut mn = self.vertices[0]; let mut mx = self.vertices[0];
        for p in &self.vertices[1..] { for i in 0..3 {
            mn[i] = mn[i].min(p[i]); mx[i] = mx[i].max(p[i]); } }
        (mn, mx) }
    pub fn ray_intersect(&self, orig: Vec3r, dir: Vec3r) -> Option<(f64, f64, f64)> {
        if self.vertices.len() < 3 { return None; }
        let (v0, v1, v2) = (self.vertices[0], self.vertices[1], self.vertices[2]);
        let e1 = sub(v1, v0); let e2 = sub(v2, v0);
        let pvec = [dir[1]*e2[2]-dir[2]*e2[1], dir[2]*e2[0]-dir[0]*e2[2], dir[0]*e2[1]-dir[1]*e2[0]];
        let det = dot(e1, pvec); if det.abs() < 1e-8 { return None; }
        let tvec = sub(orig, v0); let u = dot(tvec, pvec) / det;
        if !(0.0..=1.0).contains(&u) { return None; }
        let qvec = [tvec[1]*e1[2]-tvec[2]*e1[1], tvec[2]*e1[0]-tvec[0]*e1[2], tvec[0]*e1[1]-tvec[1]*e1[0]];
        let v = dot(dir, qvec) / det;
        if v < 0.0 || u + v > 1.0 { return None; }
        Some((dot(e2, qvec) / det, u, v)) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell { pub orig: Vec3r, pub occluders: Vec<u64> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Grid { pub timestamp: u32, pub cells_nb: Vec3u, pub cell_size: Vec3r,
    pub size: Vec3r, pub orig: Vec3r, pub ray_dir: Vec3r, pub current_cell: Vec3u,
    pub pt: Vec3r, pub t_end: f64, pub t: f64, pub occluders: Vec<Occluder>,
    pub cells: std::collections::BTreeMap<Vec3u, Cell> }
impl Grid {
    pub fn clear(&mut self) { self.occluders.clear(); self.cells.clear();
        self.size = [0.0; 3]; self.cell_size = [0.0; 3]; self.orig = [0.0; 3];
        self.cells_nb = [0; 3]; }
    pub fn configure(&mut self, orig: Vec3r, size: Vec3r, nb: u32) -> Result<(), String> {
        self.orig = orig; let mut tmp = size;
        let vol = size[0] * size[1] * size[2];
        if vol == 0.0 {
            let (mut min, mut index, mut nzeros) = (f64::MAX, 0usize, 0);
            for i in 0..3 { if size[i] == 0.0 { nzeros += 1; index = i; }
                if size[i] != 0.0 && min > size[i] { min = size[i]; } }
            if nzeros > 1 {
                return Err("Warning: the 3D grid has more than one null dimension".into()); }
            tmp[index] = min; self.orig[index] -= min / 2.0; }
        let edge = (vol / nb as f64).powf(1.0 / 3.0);
        for i in 0..3 { self.cells_nb[i] = (tmp[i] / edge).floor() as u32 + 1; }
        self.size = tmp;
        for i in 0..3 { self.cell_size[i] = self.size[i] / self.cells_nb[i] as f64; }
        Ok(()) }
    pub fn cell_coordinates(&self, p: Vec3r) -> Vec3u { let mut r = [0u32; 3];
        for i in 0..3 { let tmp = ((p[i] - self.orig[i]) / self.cell_size[i]) as i64;
            r[i] = if tmp < 0 { 0 } else if tmp as u32 >= self.cells_nb[i] {
                self.cells_nb[i] - 1 } else { tmp as u32 }; } r }
    pub fn cell_origin(&self, c: Vec3u) -> Vec3r {
        [self.orig[0]+c[0] as f64*self.cell_size[0],
         self.orig[1]+c[1] as f64*self.cell_size[1],
         self.orig[2]+c[2] as f64*self.cell_size[2]] }
    pub fn insert_occluder(&mut self, occ: Occluder) {
        if occ.vertices.is_empty() { return; }
        let id = occ.id; let (mn, mx) = occ.bbox();
        let (imin, imax) = (self.cell_coordinates(mn), self.cell_coordinates(mx));
        self.occluders.push(occ);
        for z in imin[2]..=imax[2] { for y in imin[1]..=imax[1] { for x in imin[0]..=imax[0] {
            let coord = [x, y, z]; let origin = self.cell_origin(coord);
            // Triangle case upstream additionally SAT-tests the cell box;
            // bbox-cell fill is the coarse superset kept here.
            self.cells.entry(coord).or_insert_with(|| Cell { orig: origin, occluders: Vec::new() })
                .occluders.push(id); } } } }
    pub fn next_ray_cell(&mut self) -> bool {
        let (mut t_min, mut coord) = (f32::MAX as f64, 0usize);
        for i in 0..3 { if self.ray_dir[i] == 0.0 { continue; }
            let t = if self.ray_dir[i] > 0.0 {
                (self.cell_size[i] - self.pt[i]) / self.ray_dir[i] }
                else { -self.pt[i] / self.ray_dir[i] };
            if t < t_min { t_min = t; coord = i; } }
        for i in 0..3 { self.pt[i] += t_min * self.ray_dir[i]; }
        if self.ray_dir[coord] > 0.0 {
            self.current_cell[coord] += 1;
            self.pt[coord] -= self.cell_size[coord];
            if self.current_cell[coord] >= self.cells_nb[coord] { return false; } }
        else {
            if self.current_cell[coord] == 0 { return false; }
            self.pt[coord] = self.cell_size[coord];
            self.current_cell[coord] -= 1; }
        self.t += t_min;
        self.t < self.t_end }
    pub fn init_ray(&mut self, orig: Vec3r, end: Vec3r, timestamp: u32) {
        self.ray_dir = sub(end, orig);
        self.t_end = norm(self.ray_dir); self.t = 0.0;
        let l = self.t_end; if l > 0.0 { self.ray_dir = self.ray_dir.map(|c| c / l); }
        self.timestamp = timestamp;
        for i in 0..3 {
            self.current_cell[i] = ((orig[i] - self.orig[i]) / self.cell_size[i]).floor() as u32;
            self.pt[i] = orig[i] - self.orig[i] - self.current_cell[i] as f64 * self.cell_size[i]; } }
    pub fn init_infinite_ray(&mut self, orig: Vec3r, dir: Vec3r, timestamp: u32) -> bool {
        let l = norm(dir); self.ray_dir = if l > 0.0 { dir.map(|c| c / l) } else { dir };
        self.t_end = f32::MAX as f64; self.t = 0.0; self.timestamp = timestamp;
        let bmin = self.orig;
        let bmax = [self.orig[0]+self.size[0], self.orig[1]+self.size[1], self.orig[2]+self.size[2]];
        let inside = (0..3).all(|i| orig[i] >= bmin[i] && orig[i] <= bmax[i]);
        let start = if inside { orig } else {
            // slab test
            let (mut tmin, mut tmax) = (f64::MIN, f64::MAX);
            for i in 0..3 { if self.ray_dir[i] == 0.0 {
                    if orig[i] < bmin[i] || orig[i] > bmax[i] { return false; } }
                else { let inv = 1.0 / self.ray_dir[i];
                    let (mut a, mut b) = ((bmin[i]-orig[i])*inv, (bmax[i]-orig[i])*inv);
                    if a > b { std::mem::swap(&mut a, &mut b); }
                    tmin = tmin.max(a); tmax = tmax.min(b); } }
            if tmax < tmin || tmax < 0.0 { return false; }
            [orig[0]+tmin*self.ray_dir[0], orig[1]+tmin*self.ray_dir[1], orig[2]+tmin*self.ray_dir[2]] };
        for i in 0..3 {
            self.current_cell[i] = ((start[i] - self.orig[i]) / self.cell_size[i]).floor() as u32;
            if self.current_cell[i] == self.cells_nb[i] {
                self.current_cell[i] = self.cells_nb[i] - 1; }
            self.pt[i] = start[i] - self.orig[i]
                - self.current_cell[i] as f64 * self.cell_size[i]; }
        true }
    fn walk(&mut self) -> Vec<u64> {
        let mut out: Vec<u64> = Vec::new();
        loop {
            if let Some(cell) = self.cells.get(&self.current_cell) {
                for id in &cell.occluders {
                    if let Some(occ) = self.occluders.iter_mut().find(|o| o.id == *id) {
                        if occ.userdata2 != Some(self.timestamp) {
                            occ.userdata2 = Some(self.timestamp); out.push(*id); } } } }
            if !self.next_ray_cell() { break; } }
        out }
    pub fn cast_ray(&mut self, orig: Vec3r, end: Vec3r, timestamp: u32) -> Vec<u64> {
        self.init_ray(orig, end, timestamp); self.walk() }
    pub fn cast_infinite_ray(&mut self, orig: Vec3r, dir: Vec3r, timestamp: u32) -> Vec<u64> {
        if !self.init_infinite_ray(orig, dir, timestamp) { return Vec::new(); }
        self.walk() }
    pub fn cast_ray_to_find_first_intersection(&mut self, orig: Vec3r, dir: Vec3r,
        timestamp: u32) -> Option<(u64, f64, f64, f64)> {
        if !self.init_infinite_ray(orig, dir, timestamp) { return None; }
        let ray_dir = self.ray_dir; let cell_size = self.cell_size;
        loop {
            let cell = self.cells.get(&self.current_cell).cloned();
            if let Some(cell) = cell {
                let mut best: Option<(u64, f64, f64, f64)> = None;
                for id in &cell.occluders {
                    let occ = match self.occluders.iter_mut().find(|o| o.id == *id) {
                        Some(o) => o, None => continue };
                    if occ.userdata2 == Some(timestamp) { continue; }
                    occ.userdata2 = Some(timestamp);
                    let (normal, hit) = (occ.normal, occ.ray_intersect(orig, ray_dir));
                    if let Some((t, u, v)) = hit {
                        if dot(ray_dir, normal).abs() > 0.0001 {
                            let dl = norm(ray_dir);
                            let p = [orig[0] + t * ray_dir[0] / dl,
                                     orig[1] + t * ray_dir[1] / dl,
                                     orig[2] + t * ray_dir[2] / dl];
                            let mx = [cell.orig[0]+cell_size[0], cell.orig[1]+cell_size[1],
                                      cell.orig[2]+cell_size[2]];
                            if in_box(p, cell.orig, mx)
                                && best.map(|b| t < b.1).unwrap_or(true) {
                                best = Some((*id, t, u, v)); } } } }
                if best.is_some() { return best; } }
            if !self.next_ray_cell() { return None; } } }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn logic() { let mut g = Grid::default();
        g.configure([0.0; 3], [2.0, 2.0, 2.0], 8).unwrap();
        assert_eq!(g.cells_nb, [3, 3, 3]);
        g.insert_occluder(Occluder { id: 1, normal: [0.0, 0.0, 1.0], userdata2: None,
            vertices: vec![[0.1,0.1,1.0],[0.5,0.1,1.0],[0.1,0.5,1.0]] });
        assert!(!g.cells.is_empty());
        let hits = g.cast_ray([0.2, 0.2, 0.0], [0.2, 0.2, 2.0], 1);
        assert_eq!(hits, vec![1]);
        let first = g.cast_ray_to_find_first_intersection([0.2,0.2,0.0],[0.0,0.0,1.0],2);
        assert_eq!(first.map(|f| f.0), Some(1));
        assert!(g.cast_infinite_ray([10.0, 10.0, 10.0], [1.0, 0.0, 0.0], 3).is_empty());
        assert!(in_box([0.5,0.5,0.5],[0.0;3],[1.0;3]));
        assert!(!in_box([1.0,0.5,0.5],[0.0;3],[1.0;3]));
        g.clear(); assert!(g.occluders.is_empty() && g.cells_nb == [0; 3]); } }
