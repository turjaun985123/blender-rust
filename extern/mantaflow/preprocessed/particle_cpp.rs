//! Particle system implementation (MantaFlow `particle.cpp`).
//! Third-party: MantaFlow, Apache License 2.0. No verbatim upstream code.
//! Channel registry, min/max reductions, text/raw serialisation.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/particle.cpp";
pub const ORIGINAL_LINES: u32 = 1650;
pub const STATUS: &str = "written-partial: gzip raw writers (writeParticlesRaw*Gz), PbClass clone/deregister plumbing and TBB clamp kernels unported";
pub type Real = f32;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 { pub x: Real, pub y: Real, pub z: Real }
impl Vec3 {
    pub fn new(x: Real, y: Real, z: Real) -> Self { Self { x, y, z } }
    pub fn component_min(self, o: Self) -> Self {
        Self::new(self.x.min(o.x), self.y.min(o.y), self.z.min(o.z))
    }
    pub fn component_max(self, o: Self) -> Self {
        Self::new(self.x.max(o.x), self.y.max(o.y), self.z.max(o.z))
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PdataType { Real, Vec3, Int }
#[derive(Clone, Debug)]
pub enum Pdata { Real(Vec<Real>), Vec3(Vec<Vec3>), Int(Vec<i32>) }
impl Pdata {
    pub fn len(&self) -> usize {
        match self { Self::Real(v) => v.len(), Self::Vec3(v) => v.len(),
                     Self::Int(v) => v.len() }
    }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    fn push_default(&mut self) {
        match self { Self::Real(v) => v.push(0.0),
                     Self::Vec3(v) => v.push(Vec3::default()),
                     Self::Int(v) => v.push(0) }
    }
    fn swap_remove(&mut self, i: usize) {
        match self { Self::Real(v) => { v.swap_remove(i); }
                     Self::Vec3(v) => { v.swap_remove(i); }
                     Self::Int(v) => { v.swap_remove(i); } }
    }
    /// Byte size of stored data (upstream `getSizeSlow`).
    pub fn size_slow(&self) -> usize {
        match self { Self::Real(v) => v.len() * 4, Self::Vec3(v) => v.len() * 12,
                     Self::Int(v) => v.len() * 4 }
    }
    pub fn add_entry(&mut self) { self.push_default(); }
    pub fn clamp_min_vec3(&mut self, lo: Vec3) {
        if let Self::Vec3(v) = self { for p in v { *p = Vec3::new(
            p.x.max(lo.x), p.y.max(lo.y), p.z.max(lo.z)); } }
    }
    pub fn clamp_max_vec3(&mut self, hi: Vec3) {
        if let Self::Vec3(v) = self { for p in v { *p = Vec3::new(
            p.x.min(hi.x), p.y.min(hi.y), p.z.min(hi.z)); } }
    }
}
/// Reductions (upstream `CompPdata_Min/Max[Vec3]`).
pub fn pdata_min(data: &[Real]) -> Option<Real> {
    data.iter().copied().reduce(Real::min)
}
pub fn pdata_max(data: &[Real]) -> Option<Real> {
    data.iter().copied().reduce(Real::max)
}
pub fn pdata_min_vec3(data: &[Vec3]) -> Option<Vec3> {
    data.iter().copied().reduce(Vec3::component_min)
}
pub fn pdata_max_vec3(data: &[Vec3]) -> Option<Vec3> {
    data.iter().copied().reduce(Vec3::component_max)
}
#[derive(Clone, Debug)]
pub struct NamedPdata { pub name: String, pub data: Pdata }
/// Particle container (upstream `ParticleBase`/`BasicParticleSystem` impl).
#[derive(Clone, Debug, Default)]
pub struct ParticleSystem {
    pub pos: Vec<Vec3>, pub flag: Vec<i32>, pub channels: Vec<NamedPdata>,
}
pub const FLAG_DELETE: i32 = 1;
impl ParticleSystem {
    pub fn new() -> Self { Self::default() }
    pub fn size(&self) -> usize { self.pos.len() }
    pub fn register_pdata(&mut self, name: &str, kind: PdataType) -> usize {
        if let Some(i) = self.channels.iter().position(|c| c.name == name) { return i; }
        let mut data = match kind { PdataType::Real => Pdata::Real(Vec::new()),
            PdataType::Vec3 => Pdata::Vec3(Vec::new()),
            PdataType::Int => Pdata::Int(Vec::new()) };
        for _ in 0..self.size() { data.push_default(); }
        self.channels.push(NamedPdata { name: name.to_string(), data });
        self.channels.len() - 1
    }
    pub fn register_pdata_real(&mut self, n: &str) -> usize {
        self.register_pdata(n, PdataType::Real)
    }
    pub fn register_pdata_vec3(&mut self, n: &str) -> usize {
        self.register_pdata(n, PdataType::Vec3)
    }
    pub fn register_pdata_int(&mut self, n: &str) -> usize {
        self.register_pdata(n, PdataType::Int)
    }
    pub fn deregister(&mut self, name: &str) -> bool {
        match self.channels.iter().position(|c| c.name == name) {
            Some(i) => { self.channels.remove(i); true } None => false,
        }
    }
    pub fn channel(&self, name: &str) -> Option<&Pdata> {
        self.channels.iter().find(|c| c.name == name).map(|c| &c.data)
    }
    pub fn channel_mut(&mut self, name: &str) -> Option<&mut Pdata> {
        self.channels.iter_mut().find(|c| c.name == name).map(|c| &mut c.data)
    }
    pub fn add(&mut self, pos: Vec3) -> usize {
        self.pos.push(pos); self.flag.push(0);
        for c in &mut self.channels { c.data.add_entry(); }
        self.size() - 1
    }
    /// Append every particle of `other`, matching channels by name
    /// (upstream `addAllPdata` + particle copy).
    pub fn add_all(&mut self, other: &ParticleSystem) {
        for (i, p) in other.pos.iter().enumerate() {
            let j = self.add(*p);
            self.flag[j] = other.flag[i];
            for oc in &other.channels {
                if let Some(mc) = self.channel_mut(&oc.name) {
                    match (mc, &oc.data) {
                        (Pdata::Real(a), Pdata::Real(b)) => a[j] = b[i],
                        (Pdata::Vec3(a), Pdata::Vec3(b)) => a[j] = b[i],
                        (Pdata::Int(a), Pdata::Int(b)) => a[j] = b[i],
                        _ => {}
                    }
                }
            }
        }
    }
    pub fn clone_particle_data(&self) -> Self { self.clone() }
    pub fn compress(&mut self) -> usize {
        let before = self.size(); let mut i = 0;
        while i < self.size() {
            if self.flag[i] & FLAG_DELETE != 0 {
                self.pos.swap_remove(i); self.flag.swap_remove(i);
                for c in &mut self.channels { c.data.swap_remove(i); }
            } else { i += 1; }
        }
        before - self.size()
    }
    pub fn info_string(&self) -> String {
        let names: Vec<&str> = self.channels.iter().map(|c| c.name.as_str()).collect();
        format!("particles={} channels=[{}]", self.size(), names.join(","))
    }
    pub fn print_parts(&self, max: usize) -> String {
        let mut s = String::new();
        for (i, p) in self.pos.iter().take(max).enumerate() {
            s.push_str(&format!("{i}: ({:.4},{:.4},{:.4}) flag={}\n",
                                p.x, p.y, p.z, self.flag[i]));
        }
        s
    }
    /// Text dump, one `x y z` per line (upstream `writeParticlesText`).
    pub fn write_particles_text(&self) -> String {
        let mut s = format!("{}\n", self.size());
        for p in &self.pos { s.push_str(&format!("{} {} {}\n", p.x, p.y, p.z)); }
        s
    }
    /// Raw little-endian f32 positions (uncompressed body of the
    /// upstream gzip writer).
    pub fn write_particles_raw_positions(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.size() * 12);
        for p in &self.pos {
            for v in [p.x, p.y, p.z] { out.extend_from_slice(&v.to_le_bytes()); }
        }
        out
    }
    pub fn write_particles_raw_velocity(&self) -> Option<Vec<u8>> {
        match self.channel("vel") {
            Some(Pdata::Vec3(v)) => {
                let mut out = Vec::with_capacity(v.len() * 12);
                for p in v { for c in [p.x, p.y, p.z] {
                    out.extend_from_slice(&c.to_le_bytes()); } }
                Some(out)
            }
            _ => None,
        }
    }
    /// Parse the text format back (upstream `readParticles`/`load`).
    pub fn read_particles_text(&mut self, text: &str) -> Result<usize, String> {
        let mut lines = text.lines();
        let count: usize = lines.next().ok_or("empty")?.trim()
            .parse().map_err(|_| "bad count".to_string())?;
        let mut added = 0;
        for line in lines.take(count) {
            let v: Vec<Real> = line.split_whitespace()
                .filter_map(|t| t.parse().ok()).collect();
            if v.len() != 3 { return Err(format!("bad line: {line}")); }
            self.add(Vec3::new(v[0], v[1], v[2])); added += 1;
        }
        if added != count { return Err("truncated".to_string()); }
        Ok(added)
    }
    pub fn save(&self) -> String { self.write_particles_text() }
    pub fn load(&mut self, text: &str) -> Result<usize, String> {
        self.pos.clear(); self.flag.clear();
        for c in &mut self.channels {
            match &mut c.data { Pdata::Real(v) => v.clear(),
                                Pdata::Vec3(v) => v.clear(),
                                Pdata::Int(v) => v.clear() }
        }
        self.read_particles_text(text)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reductions_and_clamps() {
        assert_eq!(pdata_min(&[3.0, 1.0, 2.0]), Some(1.0));
        assert_eq!(pdata_max_vec3(&[Vec3::new(1.0,5.0,0.0),
                                    Vec3::new(2.0,4.0,9.0)]),
                   Some(Vec3::new(2.0,5.0,9.0)));
        let mut d = Pdata::Vec3(vec![Vec3::new(-1.0, 10.0, 0.5)]);
        d.clamp_min_vec3(Vec3::new(0.0,0.0,0.0));
        d.clamp_max_vec3(Vec3::new(1.0,1.0,1.0));
        assert!(matches!(d, Pdata::Vec3(v) if v[0] == Vec3::new(0.0,1.0,0.5)));
    }
    #[test] fn text_roundtrip_and_raw() {
        let mut s = ParticleSystem::new();
        s.register_pdata_vec3("vel");
        s.add(Vec3::new(1.0,2.0,3.0)); s.add(Vec3::new(4.0,5.0,6.0));
        assert_eq!(s.write_particles_raw_positions().len(), 24);
        assert_eq!(s.write_particles_raw_velocity().unwrap().len(), 24);
        let text = s.save();
        let mut t = ParticleSystem::new();
        assert_eq!(t.load(&text).unwrap(), 2);
        assert_eq!(t.pos[1], Vec3::new(4.0,5.0,6.0));
    }
    #[test] fn add_all_matches_channels() {
        let mut a = ParticleSystem::new(); a.register_pdata_real("temp");
        let mut b = ParticleSystem::new(); b.register_pdata_real("temp");
        let i = b.add(Vec3::new(1.0,0.0,0.0));
        if let Some(Pdata::Real(v)) = b.channel_mut("temp") { v[i] = 42.0; }
        a.add_all(&b);
        assert!(matches!(a.channel("temp"), Some(Pdata::Real(v)) if v[0] == 42.0));
        assert!(a.deregister("temp"));
    }
}
