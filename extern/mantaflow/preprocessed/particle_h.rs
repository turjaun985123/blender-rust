//! Particle system interface (MantaFlow `particle.h`).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
//! Structure-of-arrays particle storage with named per-particle data
//! channels (pdata), buffered insertion and status flags.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/particle.h";
pub const ORIGINAL_LINES: u32 = 2705;
pub const STATUS: &str = "written-partial: PbClass/Python wrappers, grid-coupled advectInGrid/projectOutside kernels and templated ParticleDataImpl instantiations unported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn add(self, o: Self) -> Self { Self::new(self.x+o.x, self.y+o.y, self.z+o.z) }
    pub fn sub(self, o: Self) -> Self { Self::new(self.x-o.x, self.y-o.y, self.z-o.z) }
    pub fn scale(self, s: Real) -> Self { Self::new(self.x*s, self.y*s, self.z*s) }
    pub fn length(self) -> Real { (self.x*self.x + self.y*self.y + self.z*self.z).sqrt() }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemType { Basic, Index, Fluid, Spray }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdataType { Real, Vec3, Int }
/// Particle status bits (upstream `ParticleStatus`).
pub mod particle_status {
    pub const ACTIVE: i32 = 0;
    pub const DELETE: i32 = 1 << 0;
    pub const NEW: i32 = 1 << 1;
    pub const BUFFERED: i32 = 1 << 2;
    pub const LEAVE: i32 = 1 << 3;
}
/// One named data channel (upstream `ParticleDataBase`/`BasicParticleData`).
#[derive(Clone, Debug)]
pub enum Pdata {
    Real(Vec<Real>), Vec3(Vec<Vec3>), Int(Vec<i32>),
}
impl Pdata {
    pub fn new(kind: PdataType) -> Self {
        match kind { PdataType::Real => Self::Real(Vec::new()),
                     PdataType::Vec3 => Self::Vec3(Vec::new()),
                     PdataType::Int => Self::Int(Vec::new()) }
    }
    pub fn kind(&self) -> PdataType {
        match self { Self::Real(_) => PdataType::Real,
                     Self::Vec3(_) => PdataType::Vec3, Self::Int(_) => PdataType::Int }
    }
    pub fn len(&self) -> usize {
        match self { Self::Real(v) => v.len(), Self::Vec3(v) => v.len(),
                     Self::Int(v) => v.len() }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn push_default(&mut self) {
        match self { Self::Real(v) => v.push(0.0),
                     Self::Vec3(v) => v.push(Vec3::default()),
                     Self::Int(v) => v.push(0) }
    }
    pub fn swap_remove(&mut self, i: usize) {
        match self { Self::Real(v) => { v.swap_remove(i); }
                     Self::Vec3(v) => { v.swap_remove(i); }
                     Self::Int(v) => { v.swap_remove(i); } }
    }
    pub fn clear(&mut self) {
        match self { Self::Real(v) => v.clear(), Self::Vec3(v) => v.clear(),
                     Self::Int(v) => v.clear() }
    }
    pub fn resize(&mut self, n: usize) {
        while self.len() < n { self.push_default(); }
        match self { Self::Real(v) => v.truncate(n), Self::Vec3(v) => v.truncate(n),
                     Self::Int(v) => v.truncate(n) }
    }
    pub fn clamp_min_real(&mut self, lo: Real) {
        if let Self::Real(v) = self { for x in v { *x = x.max(lo); } }
    }
    pub fn clamp_max_real(&mut self, hi: Real) {
        if let Self::Real(v) = self { for x in v { *x = x.min(hi); } }
    }
    pub fn clamp_min_vec3(&mut self, lo: Vec3) {
        if let Self::Vec3(v) = self {
            for p in v { p.x = p.x.max(lo.x); p.y = p.y.max(lo.y); p.z = p.z.max(lo.z); }
        }
    }
    pub fn clamp_max_vec3(&mut self, hi: Vec3) {
        if let Self::Vec3(v) = self {
            for p in v { p.x = p.x.min(hi.x); p.y = p.y.min(hi.y); p.z = p.z.min(hi.z); }
        }
    }
}
#[derive(Clone, Debug)]
pub struct NamedPdata { pub name: String, pub data: Pdata }
/// Particle system base (upstream `ParticleBase`): positions, flags and
/// registered channels stay the same length at all times.
#[derive(Clone, Debug)]
pub struct ParticleBase {
    pub system_type: SystemType,
    pub pos: Vec<Vec3>,
    pub flag: Vec<i32>,
    pub channels: Vec<NamedPdata>,
    buffered: Vec<Vec3>,
}
impl ParticleBase {
    pub fn new(system_type: SystemType) -> Self {
        Self { system_type, pos: Vec::new(), flag: Vec::new(),
               channels: Vec::new(), buffered: Vec::new() }
    }
    pub fn size(&self) -> usize { self.pos.len() }
    pub fn is_empty(&self) -> bool { self.pos.is_empty() }
    pub fn check_part_index(&self, i: usize) -> bool { i < self.size() }
    pub fn register_pdata(&mut self, name: &str, kind: PdataType) -> usize {
        if let Some(i) = self.channels.iter().position(|c| c.name == name) { return i; }
        let mut data = Pdata::new(kind);
        data.resize(self.size());
        self.channels.push(NamedPdata { name: name.to_string(), data });
        self.channels.len() - 1
    }
    pub fn register_pdata_real(&mut self, name: &str) -> usize {
        self.register_pdata(name, PdataType::Real)
    }
    pub fn register_pdata_vec3(&mut self, name: &str) -> usize {
        self.register_pdata(name, PdataType::Vec3)
    }
    pub fn register_pdata_int(&mut self, name: &str) -> usize {
        self.register_pdata(name, PdataType::Int)
    }
    pub fn channel(&self, name: &str) -> Option<&Pdata> {
        self.channels.iter().find(|c| c.name == name).map(|c| &c.data)
    }
    pub fn channel_mut(&mut self, name: &str) -> Option<&mut Pdata> {
        self.channels.iter_mut().find(|c| c.name == name).map(|c| &mut c.data)
    }
    pub fn add(&mut self, pos: Vec3) -> usize {
        self.pos.push(pos);
        self.flag.push(particle_status::NEW);
        for c in &mut self.channels { c.data.push_default(); }
        self.size() - 1
    }
    pub fn add_buffered(&mut self, pos: Vec3) { self.buffered.push(pos); }
    pub fn buffered_count(&self) -> usize { self.buffered.len() }
    pub fn insert_buffered_particles(&mut self) -> usize {
        let pending = std::mem::take(&mut self.buffered);
        let n = pending.len();
        for p in pending { self.add(p); }
        n
    }
    pub fn kill(&mut self, i: usize) {
        if i < self.size() { self.flag[i] |= particle_status::DELETE; }
    }
    pub fn clear(&mut self) {
        self.pos.clear(); self.flag.clear(); self.buffered.clear();
        for c in &mut self.channels { c.data.clear(); }
    }
    /// Remove DELETE-flagged particles by swap-with-last (upstream
    /// `compress`); returns how many were removed. Order is not preserved.
    pub fn compress(&mut self) -> usize {
        let before = self.size();
        let mut i = 0;
        while i < self.size() {
            if self.flag[i] & particle_status::DELETE != 0 {
                self.pos.swap_remove(i); self.flag.swap_remove(i);
                for c in &mut self.channels { c.data.swap_remove(i); }
            } else { i += 1; }
        }
        before - self.size()
    }
    pub fn resize_all(&mut self, n: usize) {
        self.pos.resize(n, Vec3::default());
        self.flag.resize(n, particle_status::ACTIVE);
        for c in &mut self.channels { c.data.resize(n); }
    }
    pub fn transform_positions(&mut self, offset: Vec3, scale: Real) {
        for p in &mut self.pos { *p = p.scale(scale).add(offset); }
    }
    /// Keep particles inside [lo,hi] by clamping (upstream
    /// `projectOutOfBnd` without obstacle SDF).
    pub fn project_out_of_bnd(&mut self, lo: Vec3, hi: Vec3) {
        for p in &mut self.pos {
            p.x = p.x.clamp(lo.x, hi.x); p.y = p.y.clamp(lo.y, hi.y);
            p.z = p.z.clamp(lo.z, hi.z);
        }
    }
    /// RK2 advection through a sampled velocity field (upstream
    /// `advectInGrid` with the grid replaced by a sampler closure).
    pub fn advect<F: Fn(Vec3) -> Vec3>(&mut self, dt: Real, sample: F) {
        for p in &mut self.pos {
            let v1 = sample(*p);
            let mid = p.add(v1.scale(0.5 * dt));
            *p = p.add(sample(mid).scale(dt));
        }
    }
    pub fn clone_system(&self) -> Self { self.clone() }
    pub fn info_string(&self) -> String {
        format!("ParticleBase(type={:?}, size={}, channels={})",
                self.system_type, self.size(), self.channels.len())
    }
    pub fn active_count(&self) -> usize {
        self.flag.iter().filter(|f| **f & particle_status::DELETE == 0).count()
    }
}
/// Basic system with velocity channel (upstream `BasicParticleSystem`).
#[derive(Clone, Debug)]
pub struct BasicParticleSystem { pub base: ParticleBase }
impl BasicParticleSystem {
    pub fn new() -> Self {
        let mut base = ParticleBase::new(SystemType::Basic);
        base.register_pdata_vec3("vel");
        Self { base }
    }
    pub fn add(&mut self, pos: Vec3, vel: Vec3) -> usize {
        let i = self.base.add(pos);
        if let Some(Pdata::Vec3(v)) = self.base.channel_mut("vel") { v[i] = vel; }
        i
    }
    pub fn vel(&self, i: usize) -> Vec3 {
        match self.base.channel("vel") {
            Some(Pdata::Vec3(v)) => v.get(i).copied().unwrap_or_default(),
            _ => Vec3::default(),
        }
    }
}
impl Default for BasicParticleSystem { fn default() -> Self { Self::new() } }
/// Index system remembering each particle's source cell
/// (upstream `ParticleIndexSystem`/`ParticleIndexData`).
#[derive(Clone, Debug)]
pub struct ParticleIndexSystem { pub base: ParticleBase }
impl ParticleIndexSystem {
    pub fn new() -> Self {
        let mut base = ParticleBase::new(SystemType::Index);
        base.register_pdata_int("sourceIndex");
        Self { base }
    }
    pub fn add(&mut self, pos: Vec3, source: i32) -> usize {
        let i = self.base.add(pos);
        if let Some(Pdata::Int(v)) = self.base.channel_mut("sourceIndex") { v[i] = source; }
        i
    }
    pub fn source_index(&self, i: usize) -> i32 {
        match self.base.channel("sourceIndex") {
            Some(Pdata::Int(v)) => v.get(i).copied().unwrap_or(-1), _ => -1,
        }
    }
}
impl Default for ParticleIndexSystem { fn default() -> Self { Self::new() } }
/// Bisection backtrace: find t in [0,1] where segment a->b crosses the
/// zero level of `phi` (upstream `bisectBacktracePos`).
pub fn bisect_backtrace_pos<F: Fn(Vec3) -> Real>(a: Vec3, b: Vec3, phi: F) -> Vec3 {
    let (mut lo, mut hi) = (0.0 as Real, 1.0 as Real);
    let fa = phi(a);
    if fa * phi(b) > 0.0 { return b; }
    for _ in 0..32 {
        let mid = 0.5 * (lo + hi);
        let p = a.add(b.sub(a).scale(mid));
        if fa * phi(p) <= 0.0 { hi = mid; } else { lo = mid; }
    }
    a.add(b.sub(a).scale(0.5 * (lo + hi)))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn add_kill_compress_keeps_channels_in_sync() {
        let mut s = BasicParticleSystem::new();
        s.add(Vec3::new(0.0,0.0,0.0), Vec3::new(1.0,0.0,0.0));
        s.add(Vec3::new(1.0,0.0,0.0), Vec3::new(2.0,0.0,0.0));
        s.add(Vec3::new(2.0,0.0,0.0), Vec3::new(3.0,0.0,0.0));
        s.base.kill(0);
        assert_eq!(s.base.compress(), 1);
        assert_eq!(s.base.size(), 2);
        assert_eq!(s.base.channel("vel").unwrap().len(), 2);
    }
    #[test] fn buffered_and_clamp() {
        let mut b = ParticleBase::new(SystemType::Fluid);
        b.register_pdata_real("temp");
        b.add_buffered(Vec3::new(5.0, -1.0, 0.0));
        assert_eq!(b.insert_buffered_particles(), 1);
        b.project_out_of_bnd(Vec3::new(0.0,0.0,0.0), Vec3::new(4.0,4.0,4.0));
        assert_eq!(b.pos[0], Vec3::new(4.0, 0.0, 0.0));
    }
    #[test] fn bisect_crossing() {
        let p = bisect_backtrace_pos(Vec3::new(-1.0,0.0,0.0),
                                     Vec3::new(3.0,0.0,0.0), |v| v.x);
        assert!(p.x.abs() < 1e-5);
    }
    #[test] fn advect_constant_field() {
        let mut b = ParticleBase::new(SystemType::Basic);
        b.add(Vec3::default());
        b.advect(0.5, |_| Vec3::new(2.0, 0.0, 0.0));
        assert_eq!(b.pos[0].x, 1.0);
    }
}
