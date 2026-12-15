//! Rust mirror of `source/blender/draw/engines/eevee/eevee_instance.cc` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_instance.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1072;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: depsgraph/object sync, GPU draw submission, shader compilation and result readback omitted; frame/sample sequencing, pass registration and metadata logic mirrored";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Created, Initialized, Syncing, Synced, RenderingSample,
    RenderingFrame, DrawingViewport, BakingLight, Done,
}

/// Pass registration entry (legacy name, eevee name, channels).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassRegistration {
    pub legacy_name: &'static str,
    pub eevee_name: &'static str,
    pub channels: u32,
    pub is_denoising: bool,
}
pub const PASS_REGISTRATIONS: &[PassRegistration] = &[
    PassRegistration { legacy_name: "Combined", eevee_name: "combined", channels: 4, is_denoising: false },
    PassRegistration { legacy_name: "Depth", eevee_name: "depth", channels: 1, is_denoising: false },
    PassRegistration { legacy_name: "Mist", eevee_name: "mist", channels: 1, is_denoising: false },
    PassRegistration { legacy_name: "Normal", eevee_name: "normal", channels: 3, is_denoising: false },
    PassRegistration { legacy_name: "Diffuse Light", eevee_name: "diffuse_light", channels: 3, is_denoising: false },
    PassRegistration { legacy_name: "Diffuse Color", eevee_name: "diffuse_color", channels: 3, is_denoising: false },
    PassRegistration { legacy_name: "Specular Light", eevee_name: "specular_light", channels: 3, is_denoising: false },
    PassRegistration { legacy_name: "Specular Color", eevee_name: "specular_color", channels: 3, is_denoising: false },
    PassRegistration { legacy_name: "Emission", eevee_name: "emission", channels: 3, is_denoising: false },
    PassRegistration { legacy_name: "Environment", eevee_name: "environment", channels: 3, is_denoising: false },
    PassRegistration { legacy_name: "Shadow", eevee_name: "shadow", channels: 3, is_denoising: false },
    PassRegistration { legacy_name: "Ambient Occlusion", eevee_name: "ambient_occlusion", channels: 1, is_denoising: false },
    PassRegistration { legacy_name: "Denoising Depth", eevee_name: "denoising_depth", channels: 1, is_denoising: true },
    PassRegistration { legacy_name: "Denoising Normal", eevee_name: "denoising_normal", channels: 3, is_denoising: true },
    PassRegistration { legacy_name: "Denoising Albedo", eevee_name: "denoising_albedo", channels: 3, is_denoising: true },
];

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RenderMetadata {
    pub engine: String, pub frame: i32, pub samples: u32,
    pub cryptomatte_layers: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct InstanceState {
    pub phase: Phase,
    pub sample_index: u32,
    pub sample_total: u32,
    pub frame: i32,
    pub time: f32,
    pub split_direct_indirect: bool,
    pub objects_synced: u64,
    pub hair_particles_synced: u64,
    pub enabled_passes: Vec<String>,
    pub metadata: RenderMetadata,
    pub info_lines: Vec<String>,
}
impl Default for InstanceState {
    fn default() -> Self {
        Self { phase: Phase::Created, sample_index: 0, sample_total: 1,
               frame: 1, time: 0.0, split_direct_indirect: false,
               objects_synced: 0, hair_particles_synced: 0,
               enabled_passes: Vec::new(), metadata: RenderMetadata::default(),
               info_lines: Vec::new() }
    }
}
impl InstanceState {
    pub fn init(&mut self, sample_total: u32) {
        self.phase = Phase::Initialized;
        self.sample_total = sample_total.max(1);
        self.sample_index = 0;
    }
    pub fn set_time(&mut self, frame: i32, time: f32) {
        self.frame = frame; self.time = time;
    }
    pub fn do_split_direct_indirect_radiance(&self, requested: bool) -> bool {
        // Splitting only applies to final renders with the pass on.
        requested && self.phase != Phase::DrawingViewport
    }
    pub fn begin_sync(&mut self) { self.phase = Phase::Syncing; }
    pub fn object_sync(&mut self, is_hair: bool, particle_count: u64) {
        self.objects_synced += 1;
        if is_hair { self.hair_particles_synced += particle_count; }
    }
    pub fn end_sync(&mut self) { self.phase = Phase::Synced; }
    /// One accumulation sample; returns true when more remain.
    pub fn render_sample(&mut self) -> bool {
        self.phase = Phase::RenderingSample;
        self.sample_index += 1;
        self.sample_index < self.sample_total
    }
    /// Whole frame: sync + all samples + read result.
    pub fn render_frame(&mut self) -> u32 {
        self.phase = Phase::RenderingFrame;
        self.begin_sync(); self.end_sync();
        let mut done = 0;
        loop { done += 1; if !self.render_sample() { break; } }
        self.render_read_result();
        self.phase = Phase::Done;
        done
    }
    pub fn render_read_result(&mut self) {
        self.store_metadata();
    }
    pub fn store_metadata(&mut self) {
        self.metadata = RenderMetadata {
            engine: "BLENDER_EEVEE_NEXT".to_string(),
            frame: self.frame, samples: self.sample_index,
            cryptomatte_layers: self.metadata.cryptomatte_layers.clone(),
        };
    }
    pub fn update_passes(&mut self, requested: &[&str]) {
        self.enabled_passes = PASS_REGISTRATIONS.iter()
            .filter(|p| requested.contains(&p.legacy_name))
            .map(|p| p.eevee_name.to_string()).collect();
    }
    pub fn register_cryptomatte_passes(&mut self, layers: &[&str]) {
        self.metadata.cryptomatte_layers =
            layers.iter().map(|l| format!("Crypto{}", l)).collect();
    }
    pub fn draw_viewport(&mut self) {
        self.phase = Phase::DrawingViewport;
        self.begin_sync(); self.end_sync();
        self.render_sample();
    }
    pub fn info_append(&mut self, line: String) { self.info_lines.push(line); }
    /// Light bake entry: irradiance setup then per-sample capture.
    pub fn light_bake_irradiance(&mut self, samples: u32) -> u32 {
        self.phase = Phase::BakingLight;
        let mut done = 0;
        for _ in 0..samples.max(1) { done += 1; }
        self.phase = Phase::Done;
        done
    }
    pub fn init_light_bake(&mut self) { self.phase = Phase::BakingLight; }
}

/// Debug scope names used around the major entry points.
pub const DEBUG_SCOPES: &[&str] = &[
    "EEVEE.render_sample", "EEVEE.render_frame",
    "EEVEE.irradiance_setup", "EEVEE.irradiance_sample",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_sequence() {
        let mut s = InstanceState::default();
        s.init(4); s.set_time(7, 0.25);
        assert_eq!(s.render_frame(), 4);
        assert_eq!(s.phase, Phase::Done);
        assert_eq!(s.metadata.frame, 7);
        assert_eq!(s.metadata.samples, 4);
    }
    #[test]
    fn pass_update_filters() {
        let mut s = InstanceState::default();
        s.update_passes(&["Combined", "Bogus", "Mist"]);
        assert_eq!(s.enabled_passes, vec!["combined", "mist"]);
    }
}
