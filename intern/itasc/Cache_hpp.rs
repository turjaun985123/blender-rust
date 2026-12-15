//! Rust port of upstream Blender file `intern/itasc/Cache.hpp`.
//! Upstream commit: 7d892b4e. Cache declaration: constants, Timestamp, item/block/buffer/channel records, alignment macros as functions.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/Cache.hpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 228;
/// Conversion status of this file.
pub const STATUS: &str = "written";
pub const EPSILON: f64 = 0.000001;
pub const PI: f64 = 3.1415926535897932384626433832795;
pub fn sign(a: f64) -> f64 { if a < 0.0 { -1.0 } else { 1.0 } }
pub fn sqr(a: f64) -> f64 { a * a }
pub fn equal(a: f64, b: f64, eps: f64) -> bool { let t = a - b; eps > t && t > -eps }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vector { pub data: [f64; 3] }
impl Vector {
    pub fn new(x: f64, y: f64, z: f64) -> Self { Self { data: [x, y, z] } }
    pub fn zero() -> Self { Self::default() }
    pub fn x(&self) -> f64 { self.data[0] }
    pub fn y(&self) -> f64 { self.data[1] }
    pub fn z(&self) -> f64 { self.data[2] }
    pub fn norm(&self) -> f64 {
        // Overflow-safe scaled norm, as upstream.
        let a = [self.data[0].abs(), self.data[1].abs(), self.data[2].abs()];
        let m = a[0].max(a[1]).max(a[2]);
        if m == 0.0 { return 0.0; }
        m * (sqr(self.data[0] / m) + sqr(self.data[1] / m) + sqr(self.data[2] / m)).sqrt()
    }
    pub fn normalize(&mut self, eps: f64) -> f64 {
        let v = self.norm();
        if v < eps { *self = Vector::new(1.0, 0.0, 0.0); v }
        else { *self = *self / v; v }
    }
    pub fn dot(&self, o: &Vector) -> f64 {
        self.data[0] * o.data[0] + self.data[1] * o.data[1] + self.data[2] * o.data[2]
    }
    pub fn cross(&self, o: &Vector) -> Vector {
        Vector::new(self.data[1] * o.data[2] - self.data[2] * o.data[1],
                    self.data[2] * o.data[0] - self.data[0] * o.data[2],
                    self.data[0] * o.data[1] - self.data[1] * o.data[0])
    }
}
impl std::ops::Add for Vector { type Output = Vector;
    fn add(self, o: Vector) -> Vector { Vector::new(self.data[0]+o.data[0], self.data[1]+o.data[1], self.data[2]+o.data[2]) } }
impl std::ops::Sub for Vector { type Output = Vector;
    fn sub(self, o: Vector) -> Vector { Vector::new(self.data[0]-o.data[0], self.data[1]-o.data[1], self.data[2]-o.data[2]) } }
impl std::ops::Neg for Vector { type Output = Vector;
    fn neg(self) -> Vector { Vector::new(-self.data[0], -self.data[1], -self.data[2]) } }
impl std::ops::Mul<f64> for Vector { type Output = Vector;
    fn mul(self, s: f64) -> Vector { Vector::new(self.data[0]*s, self.data[1]*s, self.data[2]*s) } }
impl std::ops::Div<f64> for Vector { type Output = Vector;
    fn div(self, s: f64) -> Vector { Vector::new(self.data[0]/s, self.data[1]/s, self.data[2]/s) } }

/// Row-major 3x3 rotation matrix (data[row*3+col]), upstream layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation { pub data: [f64; 9] }
impl Default for Rotation { fn default() -> Self { Self::identity() } }
impl Rotation {
    pub fn identity() -> Self { Self { data: [1.0,0.0,0.0, 0.0,1.0,0.0, 0.0,0.0,1.0] } }
    pub fn new(xx:f64,yx:f64,zx:f64, xy:f64,yy:f64,zy:f64, xz:f64,yz:f64,zz:f64) -> Self {
        Self { data: [xx,yx,zx, xy,yy,zy, xz,yz,zz] } }
    pub fn get(&self, i: usize, j: usize) -> f64 { self.data[i*3+j] }
    pub fn inverse(&self) -> Rotation {
        let d = &self.data;
        Rotation { data: [d[0],d[3],d[6], d[1],d[4],d[7], d[2],d[5],d[8]] } }
    pub fn rot_x(a: f64) -> Rotation { let (s,c)=(a.sin(),a.cos());
        Rotation::new(1.0,0.0,0.0, 0.0,c,-s, 0.0,s,c) }
    pub fn rot_y(a: f64) -> Rotation { let (s,c)=(a.sin(),a.cos());
        Rotation::new(c,0.0,s, 0.0,1.0,0.0, -s,0.0,c) }
    pub fn rot_z(a: f64) -> Rotation { let (s,c)=(a.sin(),a.cos());
        Rotation::new(c,-s,0.0, s,c,0.0, 0.0,0.0,1.0) }
    pub fn rpy(roll: f64, pitch: f64, yaw: f64) -> Rotation {
        let (sa,ca)=(yaw.sin(),yaw.cos()); let (sb,cb)=(pitch.sin(),pitch.cos());
        let (sc,cc)=(roll.sin(),roll.cos());
        Rotation::new(ca*cb, ca*sb*sc-sa*cc, ca*sb*cc+sa*sc,
                      sa*cb, sa*sb*sc+ca*cc, sa*sb*cc-ca*sc,
                      -sb,   cb*sc,          cb*cc) }
    pub fn get_rpy(&self) -> (f64,f64,f64) {
        let d=&self.data;
        if d[6].abs() > 1.0 - EPSILON {
            (-sign(d[6]) * d[1].atan2(d[4]), -sign(d[6]) * PI / 2.0, 0.0)
        } else {
            (d[7].atan2(d[8]), (-d[6]).atan2((sqr(d[0])+sqr(d[3])).sqrt()), d[3].atan2(d[0]))
        } }
    pub fn euler_zyx(alfa: f64, beta: f64, gamma: f64) -> Rotation { Self::rpy(gamma, beta, alfa) }
    pub fn get_euler_zyx(&self) -> (f64,f64,f64) { let (g,b,a)=self.get_rpy(); (a,b,g) }
    pub fn apply(&self, v: &Vector) -> Vector {
        let d=&self.data;
        Vector::new(d[0]*v.data[0]+d[1]*v.data[1]+d[2]*v.data[2],
                    d[3]*v.data[0]+d[4]*v.data[1]+d[5]*v.data[2],
                    d[6]*v.data[0]+d[7]*v.data[1]+d[8]*v.data[2]) }
    pub fn apply_twist(&self, t: &Twist) -> Twist {
        Twist { vel: self.apply(&t.vel), rot: self.apply(&t.rot) } }
    pub fn inverse_twist(&self, t: &Twist) -> Twist { self.inverse().apply_twist(t) }
    pub fn get_rot(&self) -> Vector {
        let d=&self.data;
        let mut axis = Vector::new(d[7]-d[5], d[2]-d[6], d[3]-d[1]) / 2.0;
        let sa = axis.norm();
        let ca = (d[0]+d[4]+d[8]-1.0)/2.0;
        let alfa;
        if sa > EPSILON { alfa = sa.atan2(ca)/sa; }
        else if ca < 0.0 {
            alfa = PI;
            axis = if d[0] > 0.0 { Vector::new(1.0,0.0,0.0) }
                   else if d[4] > 0.0 { Vector::new(0.0,1.0,0.0) }
                   else { Vector::new(0.0,0.0,1.0) };
        } else { alfa = 0.0; }
        axis * alfa }
}
impl std::ops::Mul for Rotation { type Output = Rotation;
    fn mul(self, o: Rotation) -> Rotation {
        let mut r=[0.0;9];
        for i in 0..3 { for j in 0..3 {
            r[i*3+j]=self.data[i*3]*o.data[j]+self.data[i*3+1]*o.data[3+j]+self.data[i*3+2]*o.data[6+j];
        } }
        Rotation{data:r} } }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Twist { pub vel: Vector, pub rot: Vector }
impl Twist {
    pub fn zero() -> Self { Self::default() }
    pub fn get(&self, i: usize) -> f64 { if i<3 { self.vel.data[i] } else { self.rot.data[i-3] } }
    pub fn set(&mut self, i: usize, v: f64) {
        if i<3 { self.vel.data[i]=v; } else { self.rot.data[i-3]=v; } }
    /// Re-express at a point displaced by `base_ab` from the current origin:
    /// vel += rot x base_ab.
    pub fn ref_point(&self, base_ab: &Vector) -> Twist {
        Twist { vel: self.vel + self.rot.cross(base_ab), rot: self.rot } }
}
impl std::ops::Add for Twist { type Output=Twist;
    fn add(self,o:Twist)->Twist{ Twist{vel:self.vel+o.vel, rot:self.rot+o.rot} } }
impl std::ops::Sub for Twist { type Output=Twist;
    fn sub(self,o:Twist)->Twist{ Twist{vel:self.vel-o.vel, rot:self.rot-o.rot} } }
impl std::ops::Mul<f64> for Twist { type Output=Twist;
    fn mul(self,s:f64)->Twist{ Twist{vel:self.vel*s, rot:self.rot*s} } }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame { pub p: Vector, pub m: Rotation }
impl Default for Frame { fn default() -> Self { Self::identity() } }
impl Frame {
    pub fn identity() -> Self { Self { p: Vector::zero(), m: Rotation::identity() } }
    pub fn new(m: Rotation, p: Vector) -> Self { Self { p, m } }
    pub fn inverse(&self) -> Frame {
        let mi = self.m.inverse();
        Frame { p: -(mi.apply(&self.p)), m: mi } }
    pub fn apply_point(&self, v: &Vector) -> Vector { self.m.apply(v) + self.p }
    pub fn inverse_point(&self, v: &Vector) -> Vector { self.m.inverse().apply(&(*v - self.p)) }
    /// Frame * Twist: rotate both parts and shift the reference point.
    pub fn apply_twist(&self, t: &Twist) -> Twist {
        let r = self.m.apply_twist(t);
        Twist { vel: r.vel + self.p.cross(&r.rot), rot: r.rot } }
    pub fn inverse_twist(&self, t: &Twist) -> Twist {
        let shifted = Twist { vel: t.vel - self.p.cross(&t.rot), rot: t.rot };
        self.m.inverse().apply_twist(&shifted) }
    pub fn integrate(&mut self, t_this: &Twist, sample_frequency: f64) {
        // Upstream: small rotation -> p += M*(vel/freq); else compose with
        // Frame(Rot(rot, |rot|/freq), vel/freq) on the right.
        let n = t_this.rot.norm() / sample_frequency;
        if n < EPSILON {
            self.p = self.p + self.m.apply(&(t_this.vel / sample_frequency));
        } else {
            let step = Frame::new(Rotation::rot_axis_angle(&t_this.rot, n),
                                  t_this.vel / sample_frequency);
            *self = *self * step;
        }
    }
}
impl Rotation {
    pub fn rot_axis_angle(axis: &Vector, angle: f64) -> Rotation {
        let mut a = *axis; a.normalize(EPSILON);
        let (s,c) = (angle.sin(), angle.cos()); let v = 1.0 - c;
        let (x,y,z) = (a.data[0], a.data[1], a.data[2]);
        Rotation::new(c+v*x*x, -z*s+v*x*y, y*s+v*x*z,
                      z*s+v*y*x, c+v*y*y, -x*s+v*y*z,
                      -y*s+v*z*x, x*s+v*z*y, c+v*z*z) }
}
impl std::ops::Mul for Frame { type Output=Frame;
    fn mul(self,o:Frame)->Frame{ Frame{ p: self.m.apply(&o.p)+self.p, m: self.m*o.m } } }

pub fn diff_rotation(a: &Rotation, b: &Rotation, dt: f64) -> Vector {
    // Ra * log(Ra^-1 Rb) / dt, expressed in the common base.
    a.apply(&((a.inverse() * *b).get_rot())) / dt
}
pub fn diff_frame(a: &Frame, b: &Frame, dt: f64) -> Twist {
    Twist { vel: (b.p - a.p) / dt, rot: diff_rotation(&a.m, &b.m, dt) }
}
pub fn equal_frame(a: &Frame, b: &Frame, eps: f64) -> bool {
    (0..3).all(|i| equal(a.p.data[i], b.p.data[i], eps))
        && (0..9).all(|i| equal(a.m.data[i], b.m.data[i], eps))
}

/// Dense row-major matrix stand-in for Eigen::MatrixXd.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Matrix { pub rows: usize, pub cols: usize, pub data: Vec<f64> }
impl Matrix {
    pub fn zero(rows: usize, cols: usize) -> Self {
        Self { rows, cols, data: vec![0.0; rows*cols] } }
    pub fn identity(n: usize) -> Self {
        let mut m = Self::zero(n, n);
        for i in 0..n { m.set(i, i, 1.0); }
        m }
    pub fn get(&self, i: usize, j: usize) -> f64 { self.data[i*self.cols+j] }
    pub fn set(&mut self, i: usize, j: usize, v: f64) { self.data[i*self.cols+j] = v; }
    pub fn mul(&self, o: &Matrix) -> Matrix {
        assert_eq!(self.cols, o.rows);
        let mut r = Matrix::zero(self.rows, o.cols);
        for i in 0..self.rows { for k in 0..self.cols {
            let a = self.get(i, k);
            if a != 0.0 { for j in 0..o.cols {
                let v = r.get(i, j) + a * o.get(k, j); r.set(i, j, v);
            } }
        } }
        r }
    pub fn mul_vec(&self, v: &[f64]) -> Vec<f64> {
        assert_eq!(self.cols, v.len());
        (0..self.rows).map(|i| (0..self.cols).map(|j| self.get(i,j)*v[j]).sum()).collect() }
    pub fn transpose(&self) -> Matrix {
        let mut r = Matrix::zero(self.cols, self.rows);
        for i in 0..self.rows { for j in 0..self.cols { r.set(j, i, self.get(i, j)); } }
        r }
    pub fn col_dot(&self, j: usize, v: &[f64]) -> f64 {
        (0..self.rows).map(|i| self.get(i, j) * v[i]).sum() }
    pub fn col_max_abs(&self, j: usize) -> f64 {
        (0..self.rows).map(|i| self.get(i, j).abs()).fold(0.0, f64::max) }
    pub fn add_col_scaled(&self, j: usize, s: f64, out: &mut [f64]) {
        for i in 0..self.rows { out[i] += self.get(i, j) * s; } }
}
/// SVD via one-sided Jacobi rotations: returns (U, S descending, V) with
/// A = U * diag(S) * V^T. Stand-in for the Householder/Givens original;
/// singular values and the damped-least-squares result agree.
pub fn svd(a: &Matrix) -> (Matrix, Vec<f64>, Matrix) {
    let (m, n) = (a.rows, a.cols);
    let mut u = a.clone();
    let mut v = Matrix::identity(n);
    for _sweep in 0..100 {
        let mut off = 0.0;
        for p in 0..n { for q in (p+1)..n {
            let app: f64 = (0..m).map(|i| u.get(i,p)*u.get(i,p)).sum();
            let aqq: f64 = (0..m).map(|i| u.get(i,q)*u.get(i,q)).sum();
            let apq: f64 = (0..m).map(|i| u.get(i,p)*u.get(i,q)).sum();
            off += apq * apq;
            if apq.abs() <= 1e-15 * (app*aqq).sqrt().max(1e-300) { continue; }
            let tau = (aqq - app) / (2.0 * apq);
            let t = tau.signum() / (tau.abs() + (1.0 + tau*tau).sqrt());
            let c = 1.0 / (1.0 + t*t).sqrt();
            let s = c * t;
            for i in 0..m {
                let (up, uq) = (u.get(i,p), u.get(i,q));
                u.set(i, p, c*up - s*uq);
                u.set(i, q, s*up + c*uq);
            }
            for i in 0..n {
                let (vp, vq) = (v.get(i,p), v.get(i,q));
                v.set(i, p, c*vp - s*vq);
                v.set(i, q, s*vp + c*vq);
            }
        } }
        if off < 1e-30 { break; }
    }
    let mut svals: Vec<f64> = (0..n).map(|j| {
        (0..m).map(|i| u.get(i,j)*u.get(i,j)).sum::<f64>().sqrt() }).collect();
    for j in 0..n {
        if svals[j] > 0.0 { for i in 0..m { let x = u.get(i,j)/svals[j]; u.set(i,j,x); } }
    }
    // Sort descending, swapping U/V columns with the values.
    for i in 0..n {
        let mut best = i;
        for j in (i+1)..n { if svals[j] > svals[best] { best = j; } }
        if best != i {
            svals.swap(i, best);
            for r in 0..m { let (x,y)=(u.get(r,i),u.get(r,best)); u.set(r,i,y); u.set(r,best,x); }
            for r in 0..n { let (x,y)=(v.get(r,i),v.get(r,best)); v.set(r,i,y); v.set(r,best,x); }
        }
    }
    (u, svals, v)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]

use std::collections::BTreeMap;

/// Lookup-table entries per cache buffer.
pub const CACHE_LOOKUP_TABLE_SIZE: usize = 128;
/// Preferred buffer size in bytes.
pub const CACHE_DEFAULT_BUFFER_SIZE: u32 = 32768;
/// Channels allocated at a time when an entry grows.
pub const CACHE_CHANNEL_EXTEND_SIZE: usize = 10;
/// Largest accepted cache item, in bytes (just under 256 KiB).
pub const CACHE_MAX_ITEM_SIZE: u32 = 0x3FFF0;
/// Size of a `CacheItem` header (two u16 fields).
pub const CACHE_ITEM_HEADER_SIZE: usize = 4;
/// Channel names are truncated to fit this many bytes incl. NUL.
pub const CACHE_NAME_SIZE: usize = 32;

/// Cache timestamp: rounded time in milliseconds.
pub type CacheTs = u32;

/// Solver timestamp. Upstream packs the flags as bitfields
/// (numstep:8, five 1-bit flags, 19 dummy bits).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Timestamp {
    pub real_timestamp: f64,
    pub real_timestep: f64,
    pub cache_timestamp: CacheTs,
    pub numstep: u8,
    pub substep: bool,
    pub reiterate: bool,
    pub cache: bool,
    pub update: bool,
    pub interpolate: bool,
}

/// Convert seconds to the millisecond cache timestamp; out of the
/// representable range [0, 4294967.295] seconds maps to 0.
pub fn set_cache_timestamp(timestamp: &mut Timestamp) {
    if timestamp.real_timestamp < 0.0 || timestamp.real_timestamp > 4294967.295 {
        timestamp.cache_timestamp = 0;
    } else {
        timestamp.cache_timestamp =
            (timestamp.real_timestamp * 1000.0 + 0.5) as CacheTs;
    }
}

/// Alignment gap after an item header at address `item_addr`, so the
/// item data starts pointer-aligned (upstream CACHE_ITEM_GAPB).
pub fn cache_item_gapb(item_addr: usize) -> usize {
    (item_addr + CACHE_ITEM_HEADER_SIZE) & (std::mem::size_of::<usize>() - 1)
}
/// Offset of item data from the item header (CACHE_ITEM_DATA_POINTER).
pub fn cache_item_data_offset(item_addr: usize) -> usize {
    CACHE_ITEM_HEADER_SIZE + cache_item_gapb(item_addr)
}
/// Item size in 32-bit words including header, alignment gap and
/// 4-byte rounding of the payload (CACHE_ITEM_SIZEW).
pub fn cache_item_sizew(item_addr: usize, length: usize) -> usize {
    (CACHE_ITEM_HEADER_SIZE + cache_item_gapb(item_addr)
        + ((length + 3) & !0x3)) >> 2
}

/// Header of each item in a buffer: timestamp relative to the
/// buffer's first timestamp, and size in 32-bit words to the next
/// item header (padding included).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheItem {
    pub time_offset: u16,
    pub size_w: u16,
}

/// One lookup-table entry: last item starting in a block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CacheBlock {
    pub time_offset: u16,
    pub offset_w: u16,
}

/// Buffer header: linked-list link (index here), first/last
/// timestamps (span < 65536 ms), last-item and first-free positions
/// in words, and the block lookup table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheBufferHeader {
    pub next: Option<usize>,
    pub first_timestamp: u32,
    pub last_timestamp: u32,
    pub last_item_position_w: u32,
    pub first_free_position_w: u32,
    pub lookup: [CacheBlock; CACHE_LOOKUP_TABLE_SIZE],
}
impl Default for CacheBufferHeader {
    fn default() -> Self {
        Self { next: None, first_timestamp: 0, last_timestamp: 0,
               last_item_position_w: 0, first_free_position_w: 0,
               lookup: [CacheBlock::default(); CACHE_LOOKUP_TABLE_SIZE] }
    }
}

/// A cache buffer: header plus the first item, whose address marks
/// the start of the item area upstream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CacheBuffer {
    pub header: CacheBufferHeader,
    pub first_item: CacheItem,
}

/// One channel: items of at most `max_item_size_b` bytes in buffers
/// of `buffer_size_w` words, blocks of `block_size_w` words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheChannel {
    pub has_init_item: bool,
    pub first_buffer: Option<usize>,
    pub last_buffer: Option<usize>,
    pub name: String,
    pub busy: bool,
    pub position_to_block_shift_w: u8,
    pub position_to_offset_mask_w: u16,
    pub max_item_size_b: u32,
    pub buffer_size_w: u32,
    pub block_size_w: u32,
    pub last_timestamp: u32,
    pub last_item_position_w: u32,
}
impl Default for CacheChannel {
    fn default() -> Self {
        Self { has_init_item: false, first_buffer: None, last_buffer: None,
               name: String::new(), busy: false,
               position_to_block_shift_w: 0, position_to_offset_mask_w: 0,
               max_item_size_b: 0, buffer_size_w: 0, block_size_w: 0,
               last_timestamp: 0, last_item_position_w: 0 }
    }
}
impl CacheChannel {
    /// Block index of a word position in a buffer.
    pub fn block_of(&self, position_w: u32) -> u32 {
        position_w >> self.position_to_block_shift_w
    }
    /// Offset of a word position inside its block.
    pub fn offset_in_block(&self, position_w: u32) -> u32 {
        position_w & self.position_to_offset_mask_w as u32
    }
}

/// All channels of one device; the array grows by
/// `CACHE_CHANNEL_EXTEND_SIZE` slots at a time upstream.
#[derive(Clone, Debug, Default)]
pub struct CacheEntry {
    pub channel_array: Vec<CacheChannel>,
}
impl CacheEntry {
    pub fn count(&self) -> usize { self.channel_array.len() }
}

/// Top-level cache declaration. Devices are identified by an id
/// (upstream: the device pointer). Items are byte arrays ordered by
/// timestamp; writing an item clears all later items in its channel.
/// The operations themselves are implemented in Cache.cpp's port.
#[derive(Clone, Debug, Default)]
pub struct Cache {
    pub entries: BTreeMap<u64, CacheEntry>,
}
impl Cache {
    pub fn new() -> Self { Self::default() }
    pub fn device_count(&self) -> usize { self.entries.len() }
    pub fn has_device(&self, device: u64) -> bool {
        self.entries.contains_key(&device)
    }
}

/// The cache operations declared upstream (implemented in Cache.cpp).
pub trait CacheOps {
    /// Add a channel; name truncated at 31 chars, max item < 256 KiB.
    /// Returns the channel id, or -1 on error.
    fn add_channel(&mut self, device: u64, name: &str,
                   max_item_size: u32) -> i32;
    fn delete_channel(&mut self, device: u64, channel: i32) -> i32;
    fn delete_device(&mut self, device: u64) -> i32;
    /// Remove items at/after `timestamp` (all devices when `None`),
    /// keeping the special timestamp-0 item unless it is cleared too.
    fn clear_cache_from(&mut self, device: Option<u64>, timestamp: CacheTs);
    fn add_cache_item(&mut self, device: u64, channel: i32,
                      timestamp: CacheTs, data: &[u8]) -> bool;
    /// Item strictly before `timestamp`, with its actual timestamp.
    fn get_previous_cache_item(&self, device: Option<u64>, channel: i32,
                               timestamp: CacheTs) -> Option<(Vec<u8>, CacheTs)>;
    fn get_current_cache_item(&self, device: u64, channel: i32,
                              timestamp: CacheTs) -> Option<Vec<u8>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constants_verified() {
        assert_eq!(CACHE_LOOKUP_TABLE_SIZE, 128);
        assert_eq!(CACHE_DEFAULT_BUFFER_SIZE, 32768);
        assert_eq!(CACHE_CHANNEL_EXTEND_SIZE, 10);
        assert_eq!(CACHE_MAX_ITEM_SIZE, 0x3FFF0);
    }
    #[test]
    fn timestamp_conversion_bounds() {
        let mut t = Timestamp { real_timestamp: 1.2345, ..Default::default() };
        set_cache_timestamp(&mut t);
        assert_eq!(t.cache_timestamp, 1235);
        t.real_timestamp = -0.1;
        set_cache_timestamp(&mut t);
        assert_eq!(t.cache_timestamp, 0);
        t.real_timestamp = 4294967.296;
        set_cache_timestamp(&mut t);
        assert_eq!(t.cache_timestamp, 0);
        t.real_timestamp = 4294967.295;
        set_cache_timestamp(&mut t);
        assert_eq!(t.cache_timestamp, 4294967295);
    }
    #[test]
    fn item_size_words() {
        // Aligned item address: header 4 + gap (4 on 64-bit, 0 on
        // 32-bit) + payload rounded up to 4, all in words.
        let gap = cache_item_gapb(0);
        assert_eq!(cache_item_sizew(0, 8), (4 + gap + 8) / 4);
        assert_eq!(cache_item_sizew(0, 5), (4 + gap + 8) / 4);
        assert_eq!(cache_item_data_offset(0), 4 + gap);
    }
    #[test]
    fn channel_block_math() {
        let ch = CacheChannel { position_to_block_shift_w: 4,
                                position_to_offset_mask_w: 15,
                                ..Default::default() };
        assert_eq!(ch.block_of(0x2F), 2);
        assert_eq!(ch.offset_in_block(0x2F), 15);
    }
}
