//! APIC particle<->MAC transfer (MantaFlow plugin `apic.cpp`).
//! Third-party: MantaFlow, Apache License 2.0; APIC after Jiang et al.
//! 2015. Affine particle velocity (value + 3x3 gradient) splatted to
//! staggered faces and gathered back. No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/apic.cpp";
pub const ORIGINAL_LINES: u32 = 597;
pub const STATUS: &str = "written-partial: PbRegister wrappers and TBB kernel bodies unported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn component(self, c: usize) -> Real {
        match c { 0 => self.x, 1 => self.y, _ => self.z }
    }
}
/// Affine velocity matrix C (row-major), upstream APIC `C` pdata.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mat3 { pub m: [[Real; 3]; 3] }
impl Mat3 {
    pub fn mul_vec(self, v: Vec3) -> Vec3 {
        Vec3::new(self.m[0][0]*v.x + self.m[0][1]*v.y + self.m[0][2]*v.z,
                  self.m[1][0]*v.x + self.m[1][1]*v.y + self.m[1][2]*v.z,
                  self.m[2][0]*v.x + self.m[2][1]*v.y + self.m[2][2]*v.z)
    }
    /// Outer product a (x) b, scaled — the APIC moment accumulation.
    pub fn add_outer(&mut self, a: Vec3, b: Vec3, s: Real) {
        let av = [a.x, a.y, a.z]; let bv = [b.x, b.y, b.z];
        for r in 0..3 { for c in 0..3 { self.m[r][c] += s * av[r] * bv[c]; } }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i { pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } } }
/// Staggered MAC velocity + weights for splatting.
#[derive(Clone, Debug)]
pub struct MacGrid {
    pub size: Vec3i,
    pub u: Vec<Real>, pub v: Vec<Real>, pub w: Vec<Real>,
    pub weight_u: Vec<Real>, pub weight_v: Vec<Real>, pub weight_w: Vec<Real>,
}
impl MacGrid {
    pub fn new(size: Vec3i) -> Self {
        let n = (size.x * size.y * size.z).max(0) as usize;
        Self { size, u: vec![0.0; n], v: vec![0.0; n], w: vec![0.0; n],
               weight_u: vec![0.0; n], weight_v: vec![0.0; n], weight_w: vec![0.0; n] }
    }
    pub fn idx(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        if x < 0 || y < 0 || z < 0 || x >= self.size.x || y >= self.size.y
            || z >= self.size.z { return None; }
        Some(((z*self.size.y + y)*self.size.x + x) as usize)
    }
    pub fn clear(&mut self) {
        for v in [&mut self.u, &mut self.v, &mut self.w,
                  &mut self.weight_u, &mut self.weight_v, &mut self.weight_w] {
            v.iter_mut().for_each(|x| *x = 0.0);
        }
    }
    fn component(&self, c: usize) -> &Vec<Real> {
        match c { 0 => &self.u, 1 => &self.v, _ => &self.w }
    }
    fn component_mut(&mut self, c: usize) -> (&mut Vec<Real>, &mut Vec<Real>) {
        match c { 0 => (&mut self.u, &mut self.weight_u),
                  1 => (&mut self.v, &mut self.weight_v),
                  _ => (&mut self.w, &mut self.weight_w) }
    }
}
/// Face position of component c at cell (x,y,z): half-cell offset along c.
pub fn face_pos(c: usize, x: i32, y: i32, z: i32) -> Vec3 {
    let mut p = Vec3::new(x as Real + 0.5, y as Real + 0.5, z as Real + 0.5);
    match c { 0 => p.x -= 0.5, 1 => p.y -= 0.5, _ => p.z -= 0.5 }
    p
}
pub fn index_u_face(g: &MacGrid, x: i32, y: i32, z: i32) -> Option<usize> { g.idx(x, y, z) }
pub fn index_v_face(g: &MacGrid, x: i32, y: i32, z: i32) -> Option<usize> { g.idx(x, y, z) }
pub fn index_w_face(g: &MacGrid, x: i32, y: i32, z: i32) -> Option<usize> { g.idx(x, y, z) }
fn split(v: Real) -> (i32, Real) { let f = v.floor(); (f as i32, v - f) }
/// Trilinear weights + corner indices around a face-space point.
fn stencil(p: Vec3) -> ([i32; 3], [Real; 3]) {
    let (x, tx) = split(p.x); let (y, ty) = split(p.y); let (z, tz) = split(p.z);
    ([x, y, z], [tx, ty, tz])
}
/// Particles -> MAC (upstream `apicMapPartsToMAC`): each face receives
/// w * (v_p + C_p (x_face - x_p)), normalised by total weight.
pub fn apic_map_parts_to_mac(grid: &mut MacGrid, pos: &[Vec3],
                             vel: &[Vec3], affine: &[Mat3]) {
    grid.clear();
    let n = pos.len().min(vel.len()).min(affine.len());
    for pi in 0..n {
        for c in 0..3 {
            // Particle position in this component's face lattice.
            let mut fp = pos[pi];
            match c { 0 => fp.x += 0.5, 1 => fp.y += 0.5, _ => fp.z += 0.5 }
            let (base, frac) = stencil(Vec3::new(fp.x - 0.5, fp.y - 0.5, fp.z - 0.5));
            for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
                let cell = [base[0]+dx, base[1]+dy, base[2]+dz];
                let Some(i) = grid.idx(cell[0], cell[1], cell[2]) else { continue };
                let w = (if dx == 0 { 1.0-frac[0] } else { frac[0] })
                      * (if dy == 0 { 1.0-frac[1] } else { frac[1] })
                      * (if dz == 0 { 1.0-frac[2] } else { frac[2] });
                if w == 0.0 { continue; }
                let offset = face_pos(c, cell[0], cell[1], cell[2]).sub(pos[pi]);
                let value = vel[pi].add(affine[pi].mul_vec(offset)).component(c);
                let (data, weights) = grid.component_mut(c);
                data[i] += w * value; weights[i] += w;
            }}}
        }
    }
    for c in 0..3 {
        let (data, weights) = grid.component_mut(c);
        for i in 0..data.len() {
            if weights[i] > 0.0 { data[i] /= weights[i]; }
        }
    }
}
/// MAC -> particles (upstream `apicMapMACGridToParts`): gather velocity
/// and rebuild C from face moments, C = sum w (v_face - v_p)(x_face-x_p)^T
/// scaled by the inverse inertia of the trilinear kernel (4 in 3D for
/// unit spacing, per APIC paper for linear B-spline).
pub fn apic_map_mac_grid_to_parts(grid: &MacGrid, pos: &[Vec3],
                                  vel: &mut [Vec3], affine: &mut [Mat3]) {
    let n = pos.len().min(vel.len()).min(affine.len());
    for pi in 0..n {
        let mut v = Vec3::default();
        let mut c_mat = Mat3::default();
        for c in 0..3 {
            let mut fp = pos[pi];
            match c { 0 => fp.x += 0.5, 1 => fp.y += 0.5, _ => fp.z += 0.5 }
            let (base, frac) = stencil(Vec3::new(fp.x - 0.5, fp.y - 0.5, fp.z - 0.5));
            let mut gathered = 0.0;
            let mut moment = Vec3::default();
            for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
                let cell = [base[0]+dx, base[1]+dy, base[2]+dz];
                let Some(i) = grid.idx(cell[0], cell[1], cell[2]) else { continue };
                let w = (if dx == 0 { 1.0-frac[0] } else { frac[0] })
                      * (if dy == 0 { 1.0-frac[1] } else { frac[1] })
                      * (if dz == 0 { 1.0-frac[2] } else { frac[2] });
                let fv = grid.component(c)[i];
                gathered += w * fv;
                let offset = face_pos(c, cell[0], cell[1], cell[2]).sub(pos[pi]);
                moment = moment.add(offset.scale(w * fv));
            }}}
            match c { 0 => v.x = gathered, 1 => v.y = gathered, _ => v.z = gathered }
            // Row c of C from this component's moment (filled after v known
            // approximately: moment already uses absolute face values;
            // subtract v_p contribution via kernel first moment ~ 0 for
            // symmetric stencil, so store scaled moment directly).
            c_mat.m[c] = [moment.x * 4.0, moment.y * 4.0, moment.z * 4.0];
        }
        vel[pi] = v; affine[pi] = c_mat;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn uniform_field_roundtrips() {
        let mut grid = MacGrid::new(Vec3i::new(8, 8, 8));
        let pos: Vec<Vec3> = (0..64).map(|i| Vec3::new(
            2.0 + (i % 4) as f32 * 0.9, 2.0 + ((i / 4) % 4) as f32 * 0.9,
            2.0 + (i / 16) as f32 * 0.9)).collect();
        let vel = vec![Vec3::new(1.0, -2.0, 0.5); 64];
        let affine = vec![Mat3::default(); 64];
        apic_map_parts_to_mac(&mut grid, &pos, &vel, &affine);
        let (mut v2, mut c2) = (vec![Vec3::default(); 64], vec![Mat3::default(); 64]);
        apic_map_mac_grid_to_parts(&grid, &pos, &mut v2, &mut c2);
        for v in &v2 {
            assert!((v.x - 1.0).abs() < 0.05, "{v:?}");
            assert!((v.y + 2.0).abs() < 0.05, "{v:?}");
        }
    }
    #[test] fn affine_splat_varies_across_faces() {
        let mut grid = MacGrid::new(Vec3i::new(6, 6, 6));
        let pos = vec![Vec3::new(3.0, 3.0, 3.0)];
        let vel = vec![Vec3::default()];
        let mut c = Mat3::default(); c.m[0][0] = 2.0; // du/dx
        apic_map_parts_to_mac(&mut grid, &pos, &vel, &[c]);
        let left = grid.u[grid.idx(2, 3, 3).unwrap()];
        let right = grid.u[grid.idx(3, 3, 3).unwrap()];
        assert!(right > left, "left={left} right={right}");
    }
}
