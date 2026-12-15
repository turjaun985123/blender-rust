//! 4D grid implementation (`grid4d.cpp`): reductions, boundary setting
//! (Dirichlet/Neumann), region fill, time-slice extraction, component
//! split/merge, max-difference, and 4D interpolation resampling.
//! Third-party: MantaFlow, Apache License 2.0 (see extern/mantaflow/LICENSE).
//! No verbatim upstream code.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/grid4d.cpp";
pub const ORIGINAL_LINES: u32 = 1798;
pub const STATUS: &str =
    "written-partial: printGrid formatting, load/save file dispatch and \
     generated Python wrappers unported; numeric kernels ported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vec3i { pub x: i32, pub y: i32, pub z: i32 }
impl Vec3i {
    pub fn new(x: i32, y: i32, z: i32) -> Self { Self { x, y, z } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x * s, self.y * s, self.z * s) }
    pub fn comp(&self, c: usize) -> Real {
        match c { 0 => self.x, 1 => self.y, _ => self.z }
    }
}
impl std::ops::Add for Vec3 {
    type Output = Self;
    fn add(self, o: Self) -> Self { Self::new(self.x + o.x, self.y + o.y, self.z + o.z) }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec4 { pub x: Real, pub y: Real, pub z: Real, pub w: Real }
impl Vec4 {
    pub fn new(x: Real, y: Real, z: Real, w: Real) -> Self { Self { x, y, z, w } }
    pub fn scale(self, s: Real) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s, self.w * s)
    }
    pub fn comp(&self, c: usize) -> Real {
        match c { 0 => self.x, 1 => self.y, 2 => self.z, _ => self.w }
    }
    pub fn set_comp(&mut self, c: usize, v: Real) {
        match c { 0 => self.x = v, 1 => self.y = v, 2 => self.z = v,
                  _ => self.w = v }
    }
}
impl std::ops::Add for Vec4 {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z, self.w + o.w)
    }
}
/// Upstream `Grid4dBase::Grid4dType`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Grid4dType {
    TypeNone = 0, TypeReal = 1, TypeInt = 2, TypeVec3 = 4, TypeVec4 = 8,
}
pub trait Grid4dElem: Clone + Default {
    fn grid_type() -> Grid4dType;
    fn magnitude(&self) -> Real;
}
impl Grid4dElem for Real {
    fn grid_type() -> Grid4dType { Grid4dType::TypeReal }
    fn magnitude(&self) -> Real { *self }
}
impl Grid4dElem for i32 {
    fn grid_type() -> Grid4dType { Grid4dType::TypeInt }
    fn magnitude(&self) -> Real { *self as Real }
}
impl Grid4dElem for Vec3 {
    fn grid_type() -> Grid4dType { Grid4dType::TypeVec3 }
    fn magnitude(&self) -> Real {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
}
impl Grid4dElem for Vec4 {
    fn grid_type() -> Grid4dType { Grid4dType::TypeVec4 }
    fn magnitude(&self) -> Real {
        (self.x * self.x + self.y * self.y + self.z * self.z
            + self.w * self.w).sqrt()
    }
}
#[derive(Clone, Debug)]
pub struct Grid4d<T: Grid4dElem> {
    pub size: Vec3i,
    pub size_t: i32,
    pub ty: Grid4dType,
    pub data: Vec<T>,
}
impl<T: Grid4dElem> Grid4d<T> {
    pub fn new(size: Vec3i, size_t: i32) -> Self {
        let n = (size.x.max(0) as usize) * (size.y.max(0) as usize)
            * (size.z.max(0) as usize) * (size_t.max(0) as usize);
        Self { size, size_t, ty: T::grid_type(), data: vec![T::default(); n] }
    }
    pub fn lin_idx(&self, x: i32, y: i32, z: i32, t: i32) -> Option<usize> {
        let s = self.size;
        if x < 0 || y < 0 || z < 0 || t < 0 || x >= s.x || y >= s.y
            || z >= s.z || t >= self.size_t { return None; }
        Some(((t as usize * s.z as usize + z as usize) * s.y as usize
            + y as usize) * s.x as usize + x as usize)
    }
    pub fn get(&self, x: i32, y: i32, z: i32, t: i32) -> Option<&T> {
        self.lin_idx(x, y, z, t).map(|i| &self.data[i])
    }
    pub fn set(&mut self, x: i32, y: i32, z: i32, t: i32, v: T) {
        if let Some(i) = self.lin_idx(x, y, z, t) { self.data[i] = v; }
    }
    pub fn get_clamped(&self, x: i32, y: i32, z: i32, t: i32) -> T {
        let s = self.size;
        self.lin_idx(x.clamp(0, (s.x - 1).max(0)),
                     y.clamp(0, (s.y - 1).max(0)),
                     z.clamp(0, (s.z - 1).max(0)),
                     t.clamp(0, (self.size_t - 1).max(0)))
            .map(|i| self.data[i].clone()).unwrap_or_default()
    }
    pub fn clear(&mut self) {
        for v in &mut self.data { *v = T::default(); }
    }
    pub fn swap(&mut self, other: &mut Grid4d<T>) {
        std::mem::swap(&mut self.size, &mut other.size);
        std::mem::swap(&mut self.size_t, &mut other.size_t);
        std::mem::swap(&mut self.ty, &mut other.ty);
        std::mem::swap(&mut self.data, &mut other.data);
    }
    pub fn copy_from(&mut self, other: &Grid4d<T>, copy_type: bool) {
        if self.data.len() == other.data.len() {
            self.data.clone_from(&other.data);
        }
        if copy_type { self.ty = other.ty; }
    }
    /// Upstream getMax/getMin/getMaxAbs (kn4dMax*/kn4dMin* reductions).
    pub fn get_max(&self) -> Real {
        self.data.iter().map(|v| v.magnitude())
            .fold(Real::NEG_INFINITY, Real::max)
    }
    pub fn get_min(&self) -> Real {
        self.data.iter().map(|v| v.magnitude())
            .fold(Real::INFINITY, Real::min)
    }
    pub fn get_max_abs(&self) -> Real {
        self.data.iter().map(|v| v.magnitude().abs()).fold(0.0, Real::max)
    }
    fn in_boundary(&self, x: i32, y: i32, z: i32, t: i32, bnd: i32) -> bool {
        let s = self.size;
        x < bnd || y < bnd || z < bnd || t < bnd
            || x >= s.x - bnd || y >= s.y - bnd || z >= s.z - bnd
            || t >= self.size_t - bnd
    }
    /// Upstream `setBound(value, boundaryWidth)` (knSetBnd4d).
    pub fn set_bound(&mut self, value: T, boundary_width: i32) {
        let (s, st) = (self.size, self.size_t);
        for t in 0..st { for z in 0..s.z { for y in 0..s.y {
            for x in 0..s.x {
                if self.in_boundary(x, y, z, t, boundary_width) {
                    self.set(x, y, z, t, value.clone());
                }
            }
        }}}
    }
    /// Upstream `setBoundNeumann(boundaryWidth)` (knSetBnd4dNeumann):
    /// copy the nearest interior cell into the boundary layer.
    pub fn set_bound_neumann(&mut self, boundary_width: i32) {
        let (s, st) = (self.size, self.size_t);
        let src = self.data.clone();
        let clamp_i = |v: i32, lo: i32, hi: i32| v.clamp(lo, hi.max(lo));
        for t in 0..st { for z in 0..s.z { for y in 0..s.y {
            for x in 0..s.x {
                if !self.in_boundary(x, y, z, t, boundary_width) { continue; }
                let cx = clamp_i(x, boundary_width, s.x - 1 - boundary_width);
                let cy = clamp_i(y, boundary_width, s.y - 1 - boundary_width);
                let cz = clamp_i(z, boundary_width, s.z - 1 - boundary_width);
                let ct = clamp_i(t, boundary_width, st - 1 - boundary_width);
                if let (Some(dst), Some(src_i)) = (
                    self.lin_idx(x, y, z, t), self.lin_idx(cx, cy, cz, ct))
                {
                    self.data[dst] = src[src_i].clone();
                }
            }
        }}}
    }
}
impl Grid4d<Real> {
    fn zip_op(&mut self, other: &Grid4d<Real>, f: impl Fn(Real, Real) -> Real) {
        for (a, b) in self.data.iter_mut().zip(other.data.iter()) {
            *a = f(*a, *b);
        }
    }
    pub fn add(&mut self, o: &Grid4d<Real>) { self.zip_op(o, |a, b| a + b); }
    pub fn sub(&mut self, o: &Grid4d<Real>) { self.zip_op(o, |a, b| a - b); }
    pub fn mult(&mut self, o: &Grid4d<Real>) { self.zip_op(o, |a, b| a * b); }
    pub fn safe_divide(&mut self, o: &Grid4d<Real>) {
        self.zip_op(o, |a, b| if b == 0.0 { 0.0 } else { a / b });
    }
    pub fn add_scaled(&mut self, o: &Grid4d<Real>, factor: Real) {
        self.zip_op(o, |a, b| a + b * factor);
    }
    pub fn set_const(&mut self, v: Real) {
        for a in &mut self.data { *a = v; }
    }
    pub fn add_const(&mut self, v: Real) {
        for a in &mut self.data { *a += v; }
    }
    pub fn mult_const(&mut self, v: Real) {
        for a in &mut self.data { *a *= v; }
    }
    pub fn clamp(&mut self, lo: Real, hi: Real) {
        for a in &mut self.data { *a = a.clamp(lo, hi); }
    }
    pub fn interpolate(&self, px: Real, py: Real, pz: Real, pt: Real) -> Real {
        let (x0, fx) = (px.floor() as i32, px - px.floor());
        let (y0, fy) = (py.floor() as i32, py - py.floor());
        let (z0, fz) = (pz.floor() as i32, pz - pz.floor());
        let (t0, ft) = (pt.floor() as i32, pt - pt.floor());
        let mut sum = 0.0;
        for dt in 0..2 { for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
            let w = (if dx == 0 { 1.0 - fx } else { fx })
                * (if dy == 0 { 1.0 - fy } else { fy })
                * (if dz == 0 { 1.0 - fz } else { fz })
                * (if dt == 0 { 1.0 - ft } else { ft });
            sum += w * self.get_clamped(x0 + dx, y0 + dy, z0 + dz, t0 + dt);
        }}}}
        sum
    }
}
/// Upstream `getComp4d` / `setComp4d`: extract/inject one Vec4 component.
pub fn get_comp4d(src: &Grid4d<Vec4>, dst: &mut Grid4d<Real>, c: usize) {
    for (d, s) in dst.data.iter_mut().zip(src.data.iter()) {
        *d = s.comp(c);
    }
}
pub fn set_comp4d(src: &Grid4d<Real>, dst: &mut Grid4d<Vec4>, c: usize) {
    for (d, s) in dst.data.iter_mut().zip(src.data.iter()) {
        d.set_comp(c, *s);
    }
}
/// Upstream `grid4dMaxDiff*` family (magnitude form).
pub fn grid4d_max_diff<T: Grid4dElem>(g1: &Grid4d<T>, g2: &Grid4d<T>) -> Real {
    g1.data.iter().zip(g2.data.iter())
        .map(|(a, b)| (a.magnitude() - b.magnitude()).abs())
        .fold(0.0, Real::max)
}
/// Upstream `setRegion4d` (knSetRegion4d): fill an axis-aligned box
/// given by start/end corners (x, y, z, t).
pub fn set_region4d(dst: &mut Grid4d<Real>, start: Vec4, end: Vec4,
                    value: Real) {
    let (s, st) = (dst.size, dst.size_t);
    for t in 0..st { for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        if x as Real >= start.x && x as Real <= end.x
            && y as Real >= start.y && y as Real <= end.y
            && z as Real >= start.z && z as Real <= end.z
            && t as Real >= start.w && t as Real <= end.w
        {
            dst.set(x, y, z, t, value);
        }
    }}}}
}
pub fn set_region4d_vec4(dst: &mut Grid4d<Vec4>, start: Vec4, end: Vec4,
                         value: Vec4) {
    let (s, st) = (dst.size, dst.size_t);
    for t in 0..st { for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        if x as Real >= start.x && x as Real <= end.x
            && y as Real >= start.y && y as Real <= end.y
            && z as Real >= start.z && z as Real <= end.z
            && t as Real >= start.w && t as Real <= end.w
        {
            dst.set(x, y, z, t, value);
        }
    }}}}
}
/// Dense 3D slice target (upstream `Grid<Real>` / `Grid<Vec3>` shape).
#[derive(Clone, Debug)]
pub struct Grid3<T: Clone + Default> {
    pub size: Vec3i,
    pub data: Vec<T>,
}
impl<T: Clone + Default> Grid3<T> {
    pub fn new(size: Vec3i) -> Self {
        let n = (size.x.max(0) as usize) * (size.y.max(0) as usize)
            * (size.z.max(0) as usize);
        Self { size, data: vec![T::default(); n] }
    }
    pub fn lin_idx(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        let s = self.size;
        if x < 0 || y < 0 || z < 0 || x >= s.x || y >= s.y || z >= s.z {
            return None;
        }
        Some((z as usize * s.y as usize + y as usize) * s.x as usize
            + x as usize)
    }
}
/// Upstream `getSliceFrom4d`: copy time slice `srct` into a 3D grid.
pub fn get_slice_from4d(src: &Grid4d<Real>, srct: i32,
                        dst: &mut Grid3<Real>) {
    let s = src.size;
    for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        if let (Some(v), Some(i)) =
            (src.get(x, y, z, srct), dst.lin_idx(x, y, z))
        {
            dst.data[i] = *v;
        }
    }}}
}
/// Upstream `getSliceFrom4dVec`: xyz into a Vec3 grid, w into an
/// optional scalar grid.
pub fn get_slice_from4d_vec(src: &Grid4d<Vec4>, srct: i32,
                            dst: &mut Grid3<Vec3>,
                            dst_t: Option<&mut Grid3<Real>>) {
    let s = src.size;
    let mut dst_t = dst_t;
    for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        if let Some(v) = src.get(x, y, z, srct) {
            if let Some(i) = dst.lin_idx(x, y, z) {
                dst.data[i] = Vec3::new(v.x, v.y, v.z);
            }
            if let Some(dt) = dst_t.as_deref_mut() {
                if let Some(i) = dt.lin_idx(x, y, z) { dt.data[i] = v.w; }
            }
        }
    }}}
}
/// Resampling factor helper (upstream `gridFactor4d`).
pub fn grid_factor4d(src: Vec3i, src_t: i32, dst: Vec3i, dst_t: i32)
    -> (Real, Real, Real, Real)
{
    let f = |a: i32, b: i32| {
        if b > 1 { (a - 1).max(0) as Real / (b - 1) as Real } else { 0.0 }
    };
    (f(src.x, dst.x), f(src.y, dst.y), f(src.z, dst.z), f(src_t, dst_t))
}
/// Upstream `interpolateGrid4d` (knInterpol4d): resample `src` into
/// `target` extents by quadrilinear interpolation.
pub fn interpolate_grid4d(target: &mut Grid4d<Real>, src: &Grid4d<Real>) {
    let (fx, fy, fz, ft) = grid_factor4d(src.size, src.size_t,
                                         target.size, target.size_t);
    let (s, st) = (target.size, target.size_t);
    for t in 0..st { for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        let v = src.interpolate(x as Real * fx, y as Real * fy,
                                z as Real * fz, t as Real * ft);
        target.set(x, y, z, t, v);
    }}}}
}
pub fn interpolate_grid4d_vec(target: &mut Grid4d<Vec4>,
                              src: &Grid4d<Vec4>) {
    let (fx, fy, fz, ft) = grid_factor4d(src.size, src.size_t,
                                         target.size, target.size_t);
    let (s, st) = (target.size, target.size_t);
    for t in 0..st { for z in 0..s.z { for y in 0..s.y { for x in 0..s.x {
        let (px, py, pz, pt) = (x as Real * fx, y as Real * fy,
                                z as Real * fz, t as Real * ft);
        let (x0, ax) = (px.floor() as i32, px - px.floor());
        let (y0, ay) = (py.floor() as i32, py - py.floor());
        let (z0, az) = (pz.floor() as i32, pz - pz.floor());
        let (t0, at) = (pt.floor() as i32, pt - pt.floor());
        let mut sum = Vec4::default();
        for dt in 0..2 { for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
            let w = (if dx == 0 { 1.0 - ax } else { ax })
                * (if dy == 0 { 1.0 - ay } else { ay })
                * (if dz == 0 { 1.0 - az } else { az })
                * (if dt == 0 { 1.0 - at } else { at });
            sum = sum + src.get_clamped(x0 + dx, y0 + dy, z0 + dz, t0 + dt)
                .scale(w);
        }}}}
        target.set(x, y, z, t, sum);
    }}}}
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounds_and_region() {
        let mut g = Grid4d::<Real>::new(Vec3i::new(4, 4, 4), 2);
        g.set_const(1.0);
        g.set_bound(0.0, 1);
        assert_eq!(g.get(0, 0, 0, 0), Some(&0.0));
        assert_eq!(g.get(2, 2, 2, 0), Some(&0.0)); // t boundary
        g.set_bound_neumann(1);
        set_region4d(&mut g, Vec4::new(1.0, 1.0, 1.0, 0.0),
                     Vec4::new(2.0, 2.0, 2.0, 0.0), 5.0);
        assert_eq!(g.get(1, 1, 1, 0), Some(&5.0));
        assert_eq!(g.get_max(), 5.0);
    }
    #[test]
    fn slices_components_diff() {
        let mut src = Grid4d::<Vec4>::new(Vec3i::new(2, 1, 1), 2);
        src.set(1, 0, 0, 1, Vec4::new(1.0, 2.0, 3.0, 4.0));
        let mut comp = Grid4d::<Real>::new(Vec3i::new(2, 1, 1), 2);
        get_comp4d(&src, &mut comp, 3);
        assert_eq!(comp.get(1, 0, 0, 1), Some(&4.0));
        let mut dst = Grid3::<Vec3>::new(Vec3i::new(2, 1, 1));
        let mut dst_t = Grid3::<Real>::new(Vec3i::new(2, 1, 1));
        get_slice_from4d_vec(&src, 1, &mut dst, Some(&mut dst_t));
        assert_eq!(dst.data[1], Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(dst_t.data[1], 4.0);
        let mut slice = Grid3::<Real>::new(Vec3i::new(2, 1, 1));
        get_slice_from4d(&comp, 1, &mut slice);
        assert_eq!(slice.data[1], 4.0);
        assert!(grid4d_max_diff(&comp, &comp) == 0.0);
        let mut back = Grid4d::<Vec4>::new(Vec3i::new(2, 1, 1), 2);
        set_comp4d(&comp, &mut back, 0);
        assert_eq!(back.get(1, 0, 0, 1).unwrap().x, 4.0);
    }
    #[test]
    fn resample() {
        let mut src = Grid4d::<Real>::new(Vec3i::new(2, 1, 1), 1);
        src.data = vec![0.0, 2.0];
        let mut dst = Grid4d::<Real>::new(Vec3i::new(3, 1, 1), 1);
        interpolate_grid4d(&mut dst, &src);
        assert_eq!(dst.data, vec![0.0, 1.0, 2.0]);
        let mut vsrc = Grid4d::<Vec4>::new(Vec3i::new(2, 1, 1), 1);
        vsrc.data = vec![Vec4::default(), Vec4::new(2.0, 0.0, 0.0, 0.0)];
        let mut vdst = Grid4d::<Vec4>::new(Vec3i::new(3, 1, 1), 1);
        interpolate_grid4d_vec(&mut vdst, &vsrc);
        assert_eq!(vdst.data[1].x, 1.0);
        let mut region = Grid4d::<Vec4>::new(Vec3i::new(2, 2, 1), 1);
        set_region4d_vec4(&mut region, Vec4::new(0.0, 0.0, 0.0, 0.0),
                          Vec4::new(0.0, 1.0, 0.0, 0.0),
                          Vec4::new(9.0, 0.0, 0.0, 0.0));
        assert_eq!(region.get(0, 1, 0, 0).unwrap().x, 9.0);
    }
}
