//! Sync module interface: object/world handles, material pass routing.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_sync.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 99;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: handles and module interface mirrored; draw-pass submission is a descriptor";

/// Identity shared by every synced thing: a stable id plus the
/// recalculation flags that say what changed since last sync.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BaseHandle {
    pub id: i32,
    pub recalc_geometry: bool,
    pub recalc_transform: bool,
    pub recalc_shading: bool,
}
impl BaseHandle {
    pub fn needs_resync(&self) -> bool {
        self.recalc_geometry || self.recalc_transform || self.recalc_shading
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectHandle {
    pub base: BaseHandle,
    pub object_type: ObjectKind,
    pub is_shadow_caster: bool,
    pub is_holdout: bool,
    pub visible_in_camera: bool,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ObjectKind {
    #[default] Mesh, Curves, PointCloud, Volume, GreasePencil, Light, Camera, Empty,
}
impl ObjectKind {
    pub fn has_geometry(self) -> bool {
        matches!(self, Self::Mesh | Self::Curves | Self::PointCloud
                       | Self::Volume | Self::GreasePencil)
    }
    pub fn uses_material_passes(self) -> bool {
        matches!(self, Self::Mesh | Self::Curves | Self::PointCloud)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldHandle { pub base: BaseHandle }

/// Which pass family a material instance is routed into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaterialPass {
    Deferred, Forward, Shadow, Prepass, Volume, Occupancy, Capture,
}
impl MaterialPass {
    pub fn is_transparent_family(self) -> bool { matches!(self, Self::Forward) }
}

/// A resolved material: the passes it participates in, decided once
/// at sync time from its features.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Material {
    pub name: String,
    pub passes: Vec<MaterialPass>,
    pub has_transparency: bool,
    pub has_volume: bool,
}
impl Material {
    pub fn participates(&self, pass: MaterialPass) -> bool {
        self.passes.contains(&pass)
    }
}

/// Per-hair-system info needed while syncing curves from particles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HairParticleInfo {
    pub particle_count: u32,
    pub steps: u32,
    pub use_hair_bsdf: bool,
}
impl HairParticleInfo {
    pub fn vertex_estimate(&self) -> u64 {
        self.particle_count as u64 * (self.steps as u64 + 1)
    }
}

/// Sync routing decisions, kept pure so they can be tested without a
/// scene: given an object and its material, which passes get a draw?
pub fn passes_for_object(obj: &ObjectHandle, mat: &Material) -> Vec<MaterialPass> {
    if !obj.visible_in_camera && !obj.is_shadow_caster { return Vec::new(); }
    let mut passes = Vec::new();
    if obj.is_shadow_caster { passes.push(MaterialPass::Shadow); }
    if !obj.visible_in_camera { return passes; }
    if obj.object_type == ObjectKind::Volume || mat.has_volume {
        passes.push(MaterialPass::Volume);
        passes.push(MaterialPass::Occupancy);
    }
    if mat.has_transparency {
        passes.push(MaterialPass::Forward);
    } else if obj.object_type.uses_material_passes() {
        passes.push(MaterialPass::Deferred);
        passes.push(MaterialPass::Prepass);
    }
    passes
}

/// Module book-keeping: counts of what was synced this frame.
#[derive(Debug, Default)]
pub struct SyncModule {
    pub objects_synced: usize,
    pub worlds_synced: usize,
    pub draws_submitted: usize,
}
impl SyncModule {
    pub fn begin_sync(&mut self) { *self = Self::default(); }
    pub fn record_object(&mut self, draws: usize) {
        self.objects_synced += 1;
        self.draws_submitted += draws;
    }
    pub fn record_world(&mut self) { self.worlds_synced += 1; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn routing_respects_visibility_and_transparency() {
        let mut obj = ObjectHandle { visible_in_camera: true, is_shadow_caster: true,
                                     ..ObjectHandle::default() };
        let opaque = Material::default();
        let passes = passes_for_object(&obj, &opaque);
        assert!(passes.contains(&MaterialPass::Deferred));
        assert!(passes.contains(&MaterialPass::Shadow));
        let glass = Material { has_transparency: true, ..Material::default() };
        let passes = passes_for_object(&obj, &glass);
        assert!(passes.contains(&MaterialPass::Forward));
        assert!(!passes.contains(&MaterialPass::Deferred));
        obj.visible_in_camera = false;
        assert_eq!(passes_for_object(&obj, &opaque), vec![MaterialPass::Shadow]);
    }
    #[test]
    fn hair_vertex_estimate() {
        let h = HairParticleInfo { particle_count: 100, steps: 4, use_hair_bsdf: false };
        assert_eq!(h.vertex_estimate(), 500);
    }
}
