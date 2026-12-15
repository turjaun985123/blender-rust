//! Rust port of upstream Blender file `intern/itasc/Cache.cpp`.
//! Upstream commit: 7d892b4e. Timestamped cache: channels, geometry, write-truncates-future items, previous/current lookup, vector-if-different.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/Cache.cpp";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 624;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: packed buffer/lookup-table storage modelled as sorted Vec per channel; item data returned by clone";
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
pub const CACHE_LOOKUP_TABLE_SIZE: u32 = 128;
/// Preferred buffer size in bytes.
pub const CACHE_DEFAULT_BUFFER_SIZE: u32 = 32768;
/// Channels allocated at a time when an entry grows.
pub const CACHE_CHANNEL_EXTEND_SIZE: usize = 10;
/// Largest accepted cache item, in bytes.
pub const CACHE_MAX_ITEM_SIZE: u32 = 0x3FFF0;

/// Cache timestamp: rounded time in milliseconds.
pub type CacheTs = u32;

/// One channel. Upstream stores items packed in linked buffers with a
/// block lookup table; here the same observable semantics (ordered
/// items, write truncates the future, special timestamp-0 item) are
/// kept over a sorted vector, while the buffer/block geometry that
/// `add_channel` computes is reproduced exactly.
#[derive(Clone, Debug, Default)]
pub struct CacheChannel {
    pub name: String,
    pub busy: bool,
    pub max_item_size_b: u32,
    pub buffer_size_w: u32,
    pub block_size_w: u32,
    pub position_to_block_shift_w: u8,
    pub position_to_offset_mask_w: u16,
    pub init_item: Option<Vec<u8>>,
    /// Non-zero-timestamp items, ascending by timestamp.
    pub items: Vec<(CacheTs, Vec<u8>)>,
}
impl CacheChannel {
    pub fn clear(&mut self) {
        self.items.clear();
        self.init_item = None;
    }
    pub fn last_timestamp(&self) -> CacheTs {
        self.items.last().map(|(ts, _)| *ts).unwrap_or(0)
    }
    /// Timestamp of the first item at or after `timestamp`
    /// (the init item answers timestamp 0), if any.
    pub fn find_item_or_later(&self, timestamp: CacheTs) -> Option<CacheTs> {
        if !self.busy { return None; }
        if timestamp == 0 && self.init_item.is_some() { return Some(0); }
        self.items.iter().map(|(ts, _)| *ts).find(|ts| *ts >= timestamp)
    }
    /// Timestamp of the last item strictly before `timestamp`,
    /// falling back to the init item (timestamp 0).
    pub fn find_item_earlier(&self, timestamp: CacheTs) -> Option<CacheTs> {
        if !self.busy || timestamp == 0 { return None; }
        match self.items.iter().map(|(ts, _)| *ts)
            .filter(|ts| *ts < timestamp).last() {
            Some(ts) => Some(ts),
            None => self.init_item.as_ref().map(|_| 0),
        }
    }
    fn item_at(&self, timestamp: CacheTs) -> Option<&[u8]> {
        if timestamp == 0 {
            self.init_item.as_deref()
        } else {
            self.items.iter().find(|(ts, _)| *ts == timestamp)
                .map(|(_, data)| data.as_slice())
        }
    }
}

/// All channel slots of one device (free slots have `busy == false`).
#[derive(Clone, Debug, Default)]
pub struct CacheEntry {
    pub channels: Vec<CacheChannel>,
}

/// The cache: device id (upstream device pointer) to its entry.
#[derive(Clone, Debug, Default)]
pub struct Cache {
    pub entries: BTreeMap<u64, CacheEntry>,
}

/// Buffer/block geometry for a channel, computed as upstream:
/// buffer holds up to ~1630 items, preferably 32 KiB, at least one
/// item; block is a power of two with at least one item per block
/// and at most 128 blocks per buffer. Returns
/// (buffer_size_w, block_size_w, shift, mask) in 32-bit words.
pub fn channel_geometry(max_item_size: u32) -> (u32, u32, u8, u16) {
    let mut buf_size = 1630 * (max_item_size + 4);
    if buf_size >= CACHE_DEFAULT_BUFFER_SIZE {
        buf_size = CACHE_DEFAULT_BUFFER_SIZE;
    }
    if buf_size < max_item_size + 16 {
        buf_size = max_item_size + 16;
    }
    buf_size = (buf_size + 3) & !0x3;
    let mut block_size = buf_size / CACHE_LOOKUP_TABLE_SIZE;
    if block_size < max_item_size + 12 {
        block_size = max_item_size + 12;
    }
    // Largest power of two not above block_size, doubled if below it.
    let mut pwr2_size = block_size;
    loop {
        let m = pwr2_size & (pwr2_size - 1);
        if m == 0 { break; }
        pwr2_size = m;
    }
    block_size = if pwr2_size < block_size { pwr2_size << 1 } else { pwr2_size };
    block_size >>= 2;
    let mask = (block_size - 1) as u16;
    let mut shift = 0u8;
    let mut b = block_size;
    while b != 1 {
        shift += 1;
        b >>= 1;
    }
    (buf_size >> 2, block_size, shift, mask)
}

impl Cache {
    pub fn new() -> Self { Self::default() }

    fn channel(&self, device: u64, id: i32) -> Option<&CacheChannel> {
        let entry = self.entries.get(&device)?;
        if id < 0 || id as usize >= entry.channels.len() { return None; }
        let ch = &entry.channels[id as usize];
        if ch.busy { Some(ch) } else { None }
    }
    fn channel_mut(&mut self, device: u64, id: i32) -> Option<&mut CacheChannel> {
        let entry = self.entries.get_mut(&device)?;
        if id < 0 || id as usize >= entry.channels.len() { return None; }
        let ch = &mut entry.channels[id as usize];
        if ch.busy { Some(ch) } else { None }
    }

    /// Add a channel (name truncated at 31 characters). A busy
    /// channel with the same name is deleted and its slot reused;
    /// otherwise the first free slot, growing by 10 when full.
    /// Returns the channel id or -1 (item size over the maximum).
    pub fn add_channel(&mut self, device: u64, name: &str,
                       max_item_size: u32) -> i32 {
        if max_item_size > CACHE_MAX_ITEM_SIZE {
            return -1;
        }
        let entry = self.entries.entry(device).or_default();
        // Locate a channel with the same name and reuse it.
        let truncated: String = name.chars().take(31).collect();
        let same = entry.channels.iter().position(|ch| ch.busy && ch.name == truncated);
        if let Some(id) = same {
            entry.channels[id].clear();
            entry.channels[id].busy = false;
        }
        let mut id = entry.channels.iter().position(|ch| !ch.busy);
        if id.is_none() {
            let old = entry.channels.len();
            entry.channels.resize_with(old + CACHE_CHANNEL_EXTEND_SIZE,
                                       CacheChannel::default);
            id = Some(old);
        }
        let id = id.unwrap();
        let (buffer_size_w, block_size_w, shift, mask) =
            channel_geometry(max_item_size);
        let ch = &mut entry.channels[id];
        *ch = CacheChannel {
            name: truncated, busy: true, max_item_size_b: max_item_size,
            buffer_size_w, block_size_w,
            position_to_block_shift_w: shift,
            position_to_offset_mask_w: mask,
            init_item: None, items: Vec::new(),
        };
        id as i32
    }

    pub fn delete_channel(&mut self, device: u64, id: i32) -> i32 {
        match self.channel_mut(device, id) {
            Some(ch) => { ch.clear(); ch.busy = false; 0 }
            None => -1,
        }
    }

    pub fn delete_device(&mut self, device: u64) -> i32 {
        if self.entries.remove(&device).is_some() { 0 } else { -1 }
    }

    /// Remove every item at or after `timestamp` in one device, or in
    /// all devices when `device` is `None`. Clearing from 0 also
    /// removes the special init item.
    pub fn clear_cache_from(&mut self, device: Option<u64>,
                            timestamp: CacheTs) {
        for (dev, entry) in self.entries.iter_mut() {
            if let Some(want) = device {
                if *dev != want { continue; }
            }
            for ch in entry.channels.iter_mut() {
                if !ch.busy { continue; }
                if timestamp == 0 {
                    ch.clear();
                } else {
                    ch.items.retain(|(ts, _)| *ts < timestamp);
                }
            }
            if device.is_some() { break; }
        }
    }

    /// Insert an item, clearing all items at/after its timestamp in
    /// the channel. Timestamp 0 replaces the init item and clears
    /// the channel. False on unknown device/channel or oversize.
    pub fn add_cache_item(&mut self, device: u64, id: i32,
                          timestamp: CacheTs, data: &[u8]) -> bool {
        let ch = match self.channel_mut(device, id) {
            Some(ch) => ch,
            None => return false,
        };
        if data.len() as u32 > ch.max_item_size_b {
            return false;
        }
        if timestamp == 0 {
            ch.clear();
            ch.init_item = Some(data.to_vec());
        } else {
            ch.items.retain(|(ts, _)| *ts < timestamp);
            ch.items.push((timestamp, data.to_vec()));
        }
        true
    }

    /// Item strictly before `timestamp`, with its actual timestamp
    /// (0 for the init item). `device: None` uses the first entry.
    pub fn get_previous_cache_item(&self, device: Option<u64>, id: i32,
                                   timestamp: CacheTs)
        -> Option<(Vec<u8>, CacheTs)> {
        let dev = match device {
            Some(d) => d,
            None => *self.entries.keys().next()?,
        };
        let ch = self.channel(dev, id)?;
        let actual = ch.find_item_earlier(timestamp)?;
        ch.item_at(actual).map(|data| (data.to_vec(), actual))
    }

    /// Item at exactly `timestamp` (init item for 0), if present.
    pub fn get_current_cache_item(&self, device: u64, id: i32,
                                  timestamp: CacheTs) -> Option<Vec<u8>> {
        self.channel(device, id)?.item_at(timestamp).map(|d| d.to_vec())
    }

    /// Add a vector of doubles. If an item of the same size already
    /// exists at `timestamp` and every value is within `threshold`,
    /// it is updated in place and the future cache is kept; otherwise
    /// the item is written normally, clearing later items.
    pub fn add_cache_vector_if_different(&mut self, device: u64, id: i32,
                                         timestamp: CacheTs, data: &[f64],
                                         threshold: f64) -> Option<Vec<f64>> {
        let bytes: Vec<u8> = data.iter()
            .flat_map(|v| v.to_le_bytes()).collect();
        let existing = self.get_current_cache_item(device, id, timestamp);
        let same_size = existing.as_ref()
            .map(|old| old.len() == bytes.len()).unwrap_or(false);
        if !same_size {
            if self.add_cache_item(device, id, timestamp, &bytes) {
                return Some(data.to_vec());
            }
            return None;
        }
        if data.is_empty() {
            return Some(Vec::new());
        }
        let old: Vec<f64> = existing.unwrap().chunks_exact(8)
            .map(|c| f64::from_le_bytes(c.try_into().unwrap())).collect();
        let mut updated = old.clone();
        let mut all_within = true;
        for i in 0..data.len() {
            if (data[i] - old[i]).abs() > threshold {
                all_within = false;
                break;
            }
            updated[i] = data[i];
        }
        if all_within {
            // In-place update: future items survive.
            let updated_bytes: Vec<u8> = updated.iter()
                .flat_map(|v| v.to_le_bytes()).collect();
            if let Some(ch) = self.channel_mut(device, id) {
                if timestamp == 0 {
                    ch.init_item = Some(updated_bytes);
                } else if let Some(slot) = ch.items.iter_mut()
                    .find(|(ts, _)| *ts == timestamp) {
                    slot.1 = updated_bytes;
                }
            }
            Some(updated)
        } else if self.add_cache_item(device, id, timestamp, &bytes) {
            Some(data.to_vec())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn geometry_matches_upstream_formula() {
        assert_eq!(channel_geometry(8), (4890, 64, 6, 63));
        assert_eq!(channel_geometry(100_000), (25004, 32768, 15, 32767));
        // 1630*(4+4)=13040 bytes -> 3260 words; block 101->128B=32W.
        assert_eq!(channel_geometry(4), (3260, 32, 5, 31));
    }
    #[test]
    fn add_channel_rules() {
        let mut c = Cache::new();
        assert_eq!(c.add_channel(1, "q", CACHE_MAX_ITEM_SIZE + 1), -1);
        assert_eq!(c.add_channel(1, "q", 64), 0);
        assert_eq!(c.add_channel(1, "y", 64), 1);
        // Same name reuses the slot and clears its items.
        assert!(c.add_cache_item(1, 0, 100, &[1, 2, 3]));
        assert_eq!(c.add_channel(1, "q", 64), 0);
        assert_eq!(c.get_current_cache_item(1, 0, 100), None);
        // Name truncation at 31 chars.
        let long = "x".repeat(40);
        let id = c.add_channel(1, &long, 8);
        assert_eq!(c.entries[&1].channels[id as usize].name.len(), 31);
        assert_eq!(c.delete_channel(1, 99), -1);
        assert_eq!(c.delete_device(42), -1);
        assert_eq!(c.delete_device(1), 0);
    }
    #[test]
    fn write_truncates_future_and_previous_lookup() {
        let mut c = Cache::new();
        let ch = c.add_channel(7, "q", 64);
        assert!(c.add_cache_item(7, ch, 0, &[9]));
        assert!(c.add_cache_item(7, ch, 100, &[1]));
        assert!(c.add_cache_item(7, ch, 200, &[2]));
        assert!(c.add_cache_item(7, ch, 300, &[3]));
        assert_eq!(c.get_previous_cache_item(Some(7), ch, 250),
                   Some((vec![2], 200)));
        assert_eq!(c.get_previous_cache_item(Some(7), ch, 100),
                   Some((vec![9], 0)));
        assert_eq!(c.get_previous_cache_item(Some(7), ch, 0), None);
        // Rewriting at 200 clears 300.
        assert!(c.add_cache_item(7, ch, 200, &[22]));
        assert_eq!(c.get_current_cache_item(7, ch, 300), None);
        assert_eq!(c.get_current_cache_item(7, ch, 200), Some(vec![22]));
        // Oversize rejected.
        assert!(!c.add_cache_item(7, ch, 400, &[0u8; 65]));
        // Clear from 150 keeps init + 100.
        c.clear_cache_from(Some(7), 150);
        assert_eq!(c.get_current_cache_item(7, ch, 200), None);
        assert_eq!(c.get_current_cache_item(7, ch, 0), Some(vec![9]));
        c.clear_cache_from(None, 0);
        assert_eq!(c.get_current_cache_item(7, ch, 0), None);
    }
    #[test]
    fn vector_if_different_keeps_future_when_close() {
        let mut c = Cache::new();
        let ch = c.add_channel(3, "q", 64);
        c.add_cache_vector_if_different(3, ch, 100, &[1.0, 2.0], 1e-6);
        c.add_cache_vector_if_different(3, ch, 200, &[3.0, 4.0], 1e-6);
        // Within threshold: in-place, 200 survives.
        let r = c.add_cache_vector_if_different(3, ch, 100,
                                                &[1.0 + 5e-7, 2.0], 1e-6);
        assert!(r.is_some());
        assert!(c.get_current_cache_item(3, ch, 200).is_some());
        // Beyond threshold: rewrite clears the future.
        c.add_cache_vector_if_different(3, ch, 100, &[9.0, 2.0], 1e-6);
        assert_eq!(c.get_current_cache_item(3, ch, 200), None);
        // Different length also rewrites.
        c.add_cache_vector_if_different(3, ch, 300, &[1.0], 1e-6);
        c.add_cache_vector_if_different(3, ch, 100, &[1.0, 2.0, 3.0], 1e-6);
        assert_eq!(c.get_current_cache_item(3, ch, 300), None);
    }
}
