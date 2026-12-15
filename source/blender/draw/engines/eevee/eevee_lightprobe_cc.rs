//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightprobe.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightprobe.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 373;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: DNA object sync and GPU probe capture omitted; probe sync bookkeeping, resolution mapping and atlas allocation mirrored";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeResolution { R64, R128, R256, R512, R1024, R2048 }
impl ProbeResolution {
    pub fn pixels(self) -> i32 {
        match self { Self::R64 => 64, Self::R128 => 128, Self::R256 => 256,
                     Self::R512 => 512, Self::R1024 => 1024, Self::R2048 => 2048 }
    }
    /// Subdivision level of the atlas for this resolution.
    pub fn subdivision_level(self, atlas_extent: i32) -> i32 {
        let mut level = 0;
        let mut size = atlas_extent;
        while size > self.pixels() && level < 16 { size /= 2; level += 1; }
        level
    }
}
pub fn resolution_to_probe_resolution_enum(pixels: i32) -> ProbeResolution {
    match pixels {
        i32::MIN..=64 => ProbeResolution::R64,
        65..=128 => ProbeResolution::R128,
        129..=256 => ProbeResolution::R256,
        257..=512 => ProbeResolution::R512,
        513..=1024 => ProbeResolution::R1024,
        _ => ProbeResolution::R2048,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProbeKind { Volume, Sphere, Planar }
#[derive(Debug, Clone, PartialEq)]
pub struct SyncedProbe {
    pub name: String, pub kind: ProbeKind,
    pub location: [f32; 3], pub scale: [f32; 3],
    pub influence_shape_cuboid: bool,
    pub parallax_distance: f32,
    pub resolution: ProbeResolution,
    pub atlas_offset: Option<[i32; 2]>,
    pub dirty: bool,
}
fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0]*v[0] + v[1]*v[1] + v[2]*v[2]).sqrt();
    if l <= 0.0 { [0.0, 0.0, 1.0] } else { [v[0]/l, v[1]/l, v[2]/l] }
}
impl SyncedProbe {
    /// Influence scale/bias pair uploaded to the probe data buffer.
    pub fn influence_scale_bias(&self) -> (f32, f32) {
        let radius = self.scale[0].abs().max(1e-6);
        let falloff = 0.25f32; // default influence falloff fraction
        let scale = 1.0 / (radius * falloff);
        (scale, 1.0 - scale * radius)
    }
    pub fn influence_weight(&self, point: [f32; 3]) -> f32 {
        let d = [point[0]-self.location[0], point[1]-self.location[1],
                 point[2]-self.location[2]];
        let dist = if self.influence_shape_cuboid {
            (d[0]/self.scale[0].max(1e-6)).abs()
                .max((d[1]/self.scale[1].max(1e-6)).abs())
                .max((d[2]/self.scale[2].max(1e-6)).abs())
        } else {
            let n = [d[0]/self.scale[0].max(1e-6), d[1]/self.scale[1].max(1e-6),
                     d[2]/self.scale[2].max(1e-6)];
            (n[0]*n[0] + n[1]*n[1] + n[2]*n[2]).sqrt()
        };
        (1.0 - dist).clamp(0.0, 1.0)
    }
    pub fn parallax_direction(&self, point: [f32; 3]) -> [f32; 3] {
        normalize3([point[0]-self.location[0], point[1]-self.location[1],
                    point[2]-self.location[2]])
    }
}

#[derive(Debug, Clone, Default)]
pub struct ProbeSync {
    pub probes: Vec<SyncedProbe>,
    pub world_synced: bool,
    pub atlas_extent: i32,
    syncing: bool,
}
impl ProbeSync {
    pub fn init(&mut self, atlas_extent: i32) { self.atlas_extent = atlas_extent; }
    pub fn begin_sync(&mut self) { self.syncing = true; self.probes.clear(); }
    pub fn sync_probe(&mut self, probe: SyncedProbe) { self.probes.push(probe); }
    pub fn sync_volume(&mut self, name: &str, location: [f32; 3], scale: [f32; 3]) {
        self.sync_probe(SyncedProbe { name: name.into(), kind: ProbeKind::Volume,
            location, scale, influence_shape_cuboid: true, parallax_distance: 0.0,
            resolution: ProbeResolution::R256, atlas_offset: None, dirty: true });
    }
    pub fn sync_sphere(&mut self, name: &str, location: [f32; 3], radius: f32,
                       resolution_px: i32) {
        self.sync_probe(SyncedProbe { name: name.into(), kind: ProbeKind::Sphere,
            location, scale: [radius; 3], influence_shape_cuboid: false,
            parallax_distance: radius,
            resolution: resolution_to_probe_resolution_enum(resolution_px),
            atlas_offset: None, dirty: true });
    }
    pub fn sync_planar(&mut self, name: &str, location: [f32; 3], scale: [f32; 3]) {
        self.sync_probe(SyncedProbe { name: name.into(), kind: ProbeKind::Planar,
            location, scale, influence_shape_cuboid: true, parallax_distance: 0.0,
            resolution: ProbeResolution::R512, atlas_offset: None, dirty: true });
    }
    pub fn sync_world(&mut self) { self.world_synced = true; }
    /// Assign atlas cells to sphere probes, largest first.
    pub fn allocate_atlas(&mut self) -> usize {
        let mut order: Vec<usize> = self.probes.iter().enumerate()
            .filter(|(_, p)| p.kind == ProbeKind::Sphere).map(|(i, _)| i).collect();
        order.sort_by_key(|&i| -self.probes[i].resolution.pixels());
        let mut cursor = [0i32; 2];
        let mut row_height = 0i32;
        let mut placed = 0;
        for i in order {
            let size = self.probes[i].resolution.pixels();
            if cursor[0] + size > self.atlas_extent {
                cursor[0] = 0; cursor[1] += row_height; row_height = 0;
            }
            if cursor[1] + size > self.atlas_extent { break; }
            self.probes[i].atlas_offset = Some(cursor);
            cursor[0] += size;
            row_height = row_height.max(size);
            placed += 1;
        }
        placed
    }
    pub fn end_sync(&mut self) {
        self.syncing = false;
        for p in &mut self.probes { p.dirty = false; }
    }
    pub fn count(&self, kind: ProbeKind) -> usize {
        self.probes.iter().filter(|p| p.kind == kind).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sync_and_allocate() {
        let mut s = ProbeSync::default();
        s.init(1024);
        s.begin_sync();
        s.sync_sphere("A", [0.0; 3], 2.0, 256);
        s.sync_sphere("B", [5.0, 0.0, 0.0], 2.0, 512);
        s.sync_volume("V", [0.0; 3], [4.0; 3]);
        assert_eq!(s.allocate_atlas(), 2);
        // Largest first: B at origin, A beside it.
        assert_eq!(s.probes[1].atlas_offset, Some([0, 0]));
        assert_eq!(s.probes[0].atlas_offset, Some([512, 0]));
        s.end_sync();
        assert!(s.probes.iter().all(|p| !p.dirty));
        assert_eq!(s.count(ProbeKind::Volume), 1);
    }
    #[test]
    fn influence_falloff() {
        let mut s = ProbeSync::default();
        s.sync_sphere("A", [0.0; 3], 2.0, 256);
        assert_eq!(s.probes[0].influence_weight([0.0; 3]), 1.0);
        assert_eq!(s.probes[0].influence_weight([4.0, 0.0, 0.0]), 0.0);
    }
}
