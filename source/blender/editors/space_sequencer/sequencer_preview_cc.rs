//! Sound-waveform preview job: a queue of sounds drained by worker tasks,
//! with progress, stop handling and requeue-on-not-running behaviour.
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_sequencer/sequencer_preview.cc";
pub const ORIGINAL_LINES: u32 = 214;
pub const STATUS: &str = "written-partial: WM job system, task pool threading and BKE waveform decoding omitted; queue/progress/stop state machine complete over callbacks";

use std::sync::{Condvar, Mutex};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PreviewJobAudio { pub main_id: u64, pub sound_id: u64 }
#[derive(Debug, Default)]
struct Inner {
    previews: Vec<PreviewJobAudio>,
    total: usize,
    processed: usize,
    running: bool,
}
#[derive(Debug, Default)]
pub struct PreviewJob {
    inner: Mutex<Inner>,
    suspend_cond: Condvar,
    pub scene_id: u64,
}
impl PreviewJob {
    pub fn new(scene_id: u64) -> Self {
        Self { inner: Mutex::new(Inner { running: true, ..Inner::default() }),
               suspend_cond: Condvar::default(), scene_id }
    }
    pub fn progress(&self) -> f32 {
        let g = self.inner.lock().unwrap();
        if g.total > 0 { g.processed as f32 / g.total as f32 } else { 1.0 }
    }
    pub fn is_running(&self) -> bool { self.inner.lock().unwrap().running }
    /// Queue a sound; false means the job finished and caller must clear
    /// the loading tag so a later draw retries.
    pub fn add_sound(&self, audio: PreviewJobAudio) -> bool {
        let queued = {
            let mut g = self.inner.lock().unwrap();
            if g.running { g.previews.push(audio); g.total += 1; true } else { false }
        };
        if queued { self.suspend_cond.notify_one(); }
        queued
    }
    fn take_batch(&self) -> Vec<PreviewJobAudio> {
        let mut g = self.inner.lock().unwrap();
        std::mem::take(&mut g.previews)
    }
    fn task_finished(&self) {
        { self.inner.lock().unwrap().processed += 1; }
        self.suspend_cond.notify_one();
    }
    fn finish(&self) { self.inner.lock().unwrap().running = false; }
    /// Worker loop body, synchronous form: drain batches until every
    /// queued item is processed or `stop` is set. On stop, queued sounds
    /// are reported through `on_clear_tag` and counters reset.
    pub fn run<F: FnMut(PreviewJobAudio, &bool), G: FnMut(PreviewJobAudio)>(
        &self, stop: &bool, mut read_waveform: F, mut on_clear_tag: G,
    ) {
        loop {
            let (empty, done) = {
                let g = self.inner.lock().unwrap();
                (g.previews.is_empty(), g.processed == g.total)
            };
            if done && empty { self.finish(); break; }
            if *stop {
                for audio in self.take_batch() { on_clear_tag(audio); }
                let mut g = self.inner.lock().unwrap();
                g.processed = 0; g.total = 0; g.running = false;
                break;
            }
            for audio in self.take_batch() {
                read_waveform(audio, stop);
                self.task_finished();
            }
        }
    }
}
pub struct ReadSoundWaveformTask {
    pub audio: PreviewJobAudio,
    pub stop: bool,
}
impl ReadSoundWaveformTask {
    pub fn execute<F: FnMut(PreviewJobAudio, &bool)>(&self, mut read: F) {
        read(self.audio, &self.stop);
    }
}
pub const JOB_NAME: &str = "Generating strip previews...";
pub const JOB_TIMER_SECONDS: f32 = 0.1;
/// Result of attempting to attach a sound to the (possibly new) job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddSoundResult { Queued, RetryNextDraw }
pub fn sequencer_preview_add_sound(job: &PreviewJob, main_id: u64, sound_id: u64) -> AddSoundResult {
    if job.add_sound(PreviewJobAudio { main_id, sound_id }) {
        AddSoundResult::Queued
    } else {
        AddSoundResult::RetryNextDraw
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn queue_drain_progress() {
        let job = PreviewJob::new(7);
        assert_eq!(sequencer_preview_add_sound(&job, 1, 2), AddSoundResult::Queued);
        job.add_sound(PreviewJobAudio { main_id: 1, sound_id: 3 });
        let mut seen = Vec::new();
        job.run(&false, |a, _| seen.push(a.sound_id), |_| {});
        assert_eq!(seen, vec![2, 3]);
        assert_eq!(job.progress(), 1.0);
        assert!(!job.is_running());
        assert_eq!(sequencer_preview_add_sound(&job, 1, 4), AddSoundResult::RetryNextDraw);
    }
    #[test] fn stop_clears_tags() {
        let job = PreviewJob::new(1);
        job.add_sound(PreviewJobAudio { main_id: 1, sound_id: 9 });
        let mut cleared = Vec::new();
        job.run(&true, |_, _| {}, |a| cleared.push(a.sound_id));
        assert_eq!(cleared, vec![9]);
    }
}
