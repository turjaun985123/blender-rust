//! Volume module interface: pipelines, enable logic, draw plan.
//!
//! Own-word Rust mirror: shader/pass descriptors, binding and state
//! tables, and CPU-side logic over plain stand-in types. No GPU calls
//! are made here; a backend consumes these descriptions later.
//! Written, not verified (write-only program: no build was run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_volume.hh";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 226;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: pipeline/module structure mirrored; froxel GPU textures and compute dispatch are descriptors";

/// Which volume pipeline a draw belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumePipeline {
    Occupancy, Material, Scatter, Integration, Resolve, WorldScatter,
}
pub const VOLUME_PIPELINE_ORDER: &[VolumePipeline] = &[
    VolumePipeline::Occupancy, VolumePipeline::Material,
    VolumePipeline::WorldScatter, VolumePipeline::Scatter,
    VolumePipeline::Integration, VolumePipeline::Resolve,
];

/// World-volume pipeline facts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldVolumePipeline {
    pub has_scatter: bool,
    pub has_absorption: bool,
    pub has_emission: bool,
}
impl WorldVolumePipeline {
    pub fn is_active(&self) -> bool {
        self.has_scatter || self.has_absorption || self.has_emission
    }
}

/// Object-volume facts aggregated during sync.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ObjectVolumeFacts {
    pub object_count: usize,
    pub has_scatter: bool,
    pub has_absorption: bool,
}

/// Module state and enable decision.
#[derive(Debug, Default)]
pub struct VolumeModule {
    pub world: WorldVolumePipeline,
    pub objects: ObjectVolumeFacts,
    pub enabled: bool,
    pub history_frame_count: u32,
    pub tile_size: u32,
    pub step_count: u32,
}
impl VolumeModule {
    pub fn init(&mut self) { *self = Self::default(); self.tile_size = 8; }
    pub fn begin_sync(&mut self) {
        self.objects = ObjectVolumeFacts::default();
    }
    pub fn world_sync(&mut self, world: WorldVolumePipeline) { self.world = world; }
    pub fn object_sync(&mut self, has_scatter: bool, has_absorption: bool) {
        self.objects.object_count += 1;
        self.objects.has_scatter |= has_scatter;
        self.objects.has_absorption |= has_absorption;
    }
    /// Volumes run only when something actually scatters or absorbs;
    /// an empty volume pass would still cost a full froxel sweep.
    pub fn will_enable(&self) -> bool {
        self.world.is_active() || self.objects.has_scatter || self.objects.has_absorption
    }
    pub fn end_sync(&mut self) {
        self.enabled = self.will_enable();
        if !self.enabled { self.history_frame_count = 0; }
    }
    /// Shadow maps must be tagged for update when volumes sample them.
    pub fn needs_shadow_tagging(&self) -> bool {
        self.enabled && (self.world.has_scatter || self.objects.has_scatter)
    }
    /// Temporal history weight: grows toward 1 as frames accumulate,
    /// so early frames rely on the current frame only.
    pub fn history_opacity(&self) -> f32 {
        let n = self.history_frame_count as f32;
        n / (n + 1.0)
    }
    pub fn advance_history(&mut self) {
        if self.enabled { self.history_frame_count += 1; }
    }
    /// Draw plan split into the three submission phases.
    pub fn draw_prepass_plan(&self) -> Vec<VolumePipeline> {
        if self.enabled { vec![VolumePipeline::Occupancy, VolumePipeline::Material] }
        else { Vec::new() }
    }
    pub fn draw_compute_plan(&self) -> Vec<VolumePipeline> {
        if !self.enabled { return Vec::new(); }
        let mut plan = Vec::new();
        if self.world.is_active() { plan.push(VolumePipeline::WorldScatter); }
        plan.push(VolumePipeline::Scatter);
        plan.push(VolumePipeline::Integration);
        plan
    }
    pub fn draw_resolve_plan(&self) -> Vec<VolumePipeline> {
        if self.enabled { vec![VolumePipeline::Resolve] } else { Vec::new() }
    }
    pub fn full_plan(&self) -> Vec<VolumePipeline> {
        let mut plan = self.draw_prepass_plan();
        plan.extend(self.draw_compute_plan());
        plan.extend(self.draw_resolve_plan());
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn enable_logic() {
        let mut m = VolumeModule::default();
        m.init();
        m.end_sync();
        assert!(!m.enabled);
        assert!(m.full_plan().is_empty());
        m.object_sync(true, false);
        m.end_sync();
        assert!(m.enabled);
        assert!(m.needs_shadow_tagging());
        assert_eq!(m.full_plan().last(), Some(&VolumePipeline::Resolve));
    }
    #[test]
    fn history_weight_grows() {
        let mut m = VolumeModule::default();
        m.world_sync(WorldVolumePipeline { has_scatter: true, ..Default::default() });
        m.end_sync();
        assert_eq!(m.history_opacity(), 0.0);
        m.advance_history();
        assert_eq!(m.history_opacity(), 0.5);
    }
}
