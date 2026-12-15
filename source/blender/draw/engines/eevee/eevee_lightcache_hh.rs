//! Rust mirror of `source/blender/draw/engines/eevee/eevee_lightcache.hh` (Eevee draw engine).
//!
//! CPU-mirror conversion: descriptors, tables and host-side logic over
//! stand-in types. No GPU objects are created here; where the original
//! dispatches GPU work, this file records the pass/resource descriptor
//! and the CPU-side state transitions around it.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/draw/engines/eevee/eevee_lightcache.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 82;
/// Conversion status of this file.
pub const STATUS: &str = "written";

/// Opaque bake job data (hides eevee::LightBake in the original).
#[derive(Debug, Clone, PartialEq)]
pub struct LightBakeJobData {
    pub probe_names: Vec<String>,
    pub report: String,
    pub frame: i32,
    pub delay_ms: i32,
    pub asynchronous: bool,
    pub freed: bool,
    pub progress: f32,
    pub cancelled: bool,
}
impl LightBakeJobData {
    pub fn description(&self) -> String {
        format!("Bake Light Cache ({} probes, frame {})", self.probe_names.len(), self.frame)
    }
}

/// `EEVEE_lightbake_job_data_alloc`: validates inputs, allocates job
/// data. Depsgraph evaluation is deferred to the job run.
pub fn lightbake_job_data_alloc(probe_names: Vec<String>, frame: i32) -> Result<LightBakeJobData, String> {
    if probe_names.is_empty() {
        return Err("no light probes selected for baking".to_string());
    }
    Ok(LightBakeJobData {
        probe_names, report: String::new(), frame, delay_ms: 0,
        asynchronous: false, freed: false, progress: 0.0, cancelled: false,
    })
}

/// `EEVEE_lightbake_job_create`: asynchronous (modal) variant.
pub fn lightbake_job_create(probe_names: Vec<String>, frame: i32, delay_ms: i32)
    -> Result<LightBakeJobData, String> {
    let mut d = lightbake_job_data_alloc(probe_names, frame)?;
    d.asynchronous = true;
    d.delay_ms = delay_ms.max(0);
    Ok(d)
}

/// `EEVEE_lightbake_job_data_free`.
pub fn lightbake_job_data_free(data: &mut LightBakeJobData) {
    data.freed = true;
    data.probe_names.clear();
}

/// Worker status reported back to the job system.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkerStatus { pub progress: f32, pub do_update: bool, pub stop: bool }

/// `EEVEE_lightbake_update`: called per update step and at finish.
pub fn lightbake_update(data: &LightBakeJobData) -> WorkerStatus {
    WorkerStatus {
        progress: data.progress.clamp(0.0, 1.0),
        do_update: true,
        stop: data.cancelled || data.freed,
    }
}

/// `EEVEE_lightbake_job`: runs the bake steps (CPU sequencing mirror;
/// the GPU capture itself lives in the volume-probe module).
pub fn lightbake_job(data: &mut LightBakeJobData, steps: u32) -> WorkerStatus {
    let steps = steps.max(1);
    for i in 1..=steps {
        if data.cancelled { break; }
        data.progress = i as f32 / steps as f32;
    }
    lightbake_update(data)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn job_lifecycle() {
        assert!(lightbake_job_data_alloc(vec![], 1).is_err());
        let mut d = lightbake_job_create(vec!["Probe".into()], 3, 100).unwrap();
        assert!(d.asynchronous && d.delay_ms == 100);
        let s = lightbake_job(&mut d, 4);
        assert_eq!(s.progress, 1.0);
        lightbake_job_data_free(&mut d);
        assert!(lightbake_update(&d).stop);
    }
}
