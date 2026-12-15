//! Rust port of upstream Blender file `source/blender/sequencer/SEQ_prefetch.hh` (commit 7d892b4e).
//! Self-contained stand-ins replace DNA/ID/GPU/audio types; strip and
//! cache logic is ported, job/threading/GPU work is modelled as state.
//! Omissions: prefetch job threads modelled as state.

pub const ORIGINAL_PATH: &str = "source/blender/sequencer/SEQ_prefetch.hh";
pub const ORIGINAL_LINES: u32 = 27;
pub const STATUS: &str = "written-partial";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PrefetchJob {
    pub scene_id: u64,
    pub running: bool,
    pub stop_requested: bool,
    pub start_frame: i32,
    pub end_frame: i32,
    pub needs_redraw: bool,
}
#[derive(Clone, Debug, Default)]
pub struct PrefetchRegistry { pub jobs: Vec<PrefetchJob> }
impl PrefetchRegistry {
    pub fn start(&mut self, scene_id: u64, start_frame: i32, end_frame: i32) {
        self.prefetch_stop(scene_id);
        self.jobs.push(PrefetchJob { scene_id, running: true, stop_requested: false,
                                     start_frame, end_frame, needs_redraw: false });
    }
    pub fn prefetch_stop(&mut self, scene_id: u64) {
        for job in &mut self.jobs {
            if job.scene_id == scene_id { job.stop_requested = true; job.running = false; }
        }
        self.jobs.retain(|j| j.scene_id != scene_id);
    }
    pub fn prefetch_stop_all(&mut self) {
        for job in &mut self.jobs { job.stop_requested = true; job.running = false; }
        self.jobs.clear();
    }
    pub fn prefetch_need_redraw(&mut self, scene_id: u64) -> bool {
        match self.jobs.iter_mut().find(|j| j.scene_id == scene_id) {
            Some(job) => { let r = job.needs_redraw; job.needs_redraw = false; r }
            None => false,
        }
    }
    pub fn mark_progress(&mut self, scene_id: u64) {
        if let Some(job) = self.jobs.iter_mut().find(|j| j.scene_id == scene_id) {
            job.needs_redraw = true;
        }
    }
    /// Time range guarded during cache eviction; (min, min) when inactive.
    pub fn time_range(&self, scene_id: u64) -> (i32, i32) {
        self.jobs.iter().find(|j| j.scene_id == scene_id && j.running)
            .map_or((i32::MIN, i32::MIN), |j| (j.start_frame, j.end_frame))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lifecycle() {
        let mut r = PrefetchRegistry::default();
        r.start(1, 10, 20);
        r.mark_progress(1);
        assert!(r.prefetch_need_redraw(1));
        assert!(!r.prefetch_need_redraw(1));
        assert_eq!(r.time_range(1), (10, 20));
        r.prefetch_stop_all();
        assert_eq!(r.time_range(1), (i32::MIN, i32::MIN));
    }
}
