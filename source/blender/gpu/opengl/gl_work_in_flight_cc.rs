//! Rust mirror of `source/blender/gpu/opengl/gl_work_in_flight.cc`.
//! Fence waits/creation are recorded as actions; the ring logic and the
//! timeout-retry loop are upstream's. Written, not run.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/opengl/gl_work_in_flight.cc";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str =
    "written-partial: real GLsync fences/driver waits replaced by recorded actions and supplied wait outcomes";

pub type GlSync = u64;
pub const GL_SYNC_GPU_COMMANDS_COMPLETE: u32 = 0x9117;
pub const GL_SYNC_FLUSH_COMMANDS_BIT: u32 = 0x0000_0001;
pub const GL_TIMEOUT_EXPIRED: u32 = 0x911B;
/// Per-attempt client wait timeout in nanoseconds (upstream passes 1000).
pub const WAIT_TIMEOUT_NS: u64 = 1000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GlAction {
    DeleteSync { fence: GlSync },
    ClientWaitSync { fence: GlSync, flags: u32, timeout_ns: u64 },
    FenceSync { condition: u32, flags: u32, fence: GlSync },
}

/// `GLWorkInFlight`: bounds GPU work in flight with a fence ring.
/// `begin_work` waits for the fence from `max_in_flight` submissions ago;
/// `end_work` plants a new fence and advances the ring.
#[derive(Clone, Debug)]
pub struct GlWorkInFlight {
    work_index: usize,
    async_fences: Vec<GlSync>,
    next_fence: GlSync,
    pub actions: Vec<GlAction>,
}
impl GlWorkInFlight {
    pub fn new(max_in_flight: u32) -> Self {
        Self { work_index: 0, async_fences: vec![0; max_in_flight as usize],
               next_fence: 1, actions: Vec::new() }
    }
    fn delete_fences(&mut self) {
        for fence in self.async_fences.iter().copied() {
            if fence != 0 {
                self.actions.push(GlAction::DeleteSync { fence });
            }
        }
    }
    /// Destructor.
    pub fn destroy(&mut self) { self.delete_fences(); }

    pub fn reset(&mut self) {
        self.delete_fences();
        self.async_fences.iter_mut().for_each(|f| *f = 0);
        self.work_index = 0;
    }

    /// `begin_work`: spin on `glClientWaitSync` (1us slices, flushing)
    /// until the previous fence in this slot signals. `wait_outcomes`
    /// supplies successive driver return codes for the stand-in.
    pub fn begin_work(&mut self, wait_outcomes: &mut dyn Iterator<Item = u32>) -> usize {
        let prev = self.async_fences[self.work_index];
        let mut waits = 0;
        if prev != 0 {
            loop {
                self.actions.push(GlAction::ClientWaitSync {
                    fence: prev, flags: GL_SYNC_FLUSH_COMMANDS_BIT,
                    timeout_ns: WAIT_TIMEOUT_NS });
                waits += 1;
                if wait_outcomes.next().unwrap_or(0) != GL_TIMEOUT_EXPIRED { break; }
            }
        }
        waits
    }

    /// `end_work`: fence the just-submitted work, advance the ring.
    pub fn end_work(&mut self) -> GlSync {
        let fence = self.next_fence;
        self.next_fence += 1;
        self.actions.push(GlAction::FenceSync {
            condition: GL_SYNC_GPU_COMMANDS_COMPLETE, flags: 0, fence });
        self.async_fences[self.work_index] = fence;
        self.work_index = (self.work_index + 1) % self.async_fences.len();
        fence
    }
    pub fn work_index(&self) -> usize { self.work_index }
    pub fn fences(&self) -> &[GlSync] { &self.async_fences }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ring_wraps_and_waits_on_old_fence() {
        let mut w = GlWorkInFlight::new(2);
        assert_eq!(w.begin_work(&mut std::iter::empty()), 0);
        let f0 = w.end_work();
        w.begin_work(&mut std::iter::empty());
        w.end_work();
        // Back to slot 0: must wait on f0, retrying through timeouts.
        let mut outcomes = [GL_TIMEOUT_EXPIRED, GL_TIMEOUT_EXPIRED, 0x911C].into_iter();
        assert_eq!(w.begin_work(&mut outcomes), 3);
        assert!(w.actions.contains(&GlAction::ClientWaitSync {
            fence: f0, flags: GL_SYNC_FLUSH_COMMANDS_BIT, timeout_ns: 1000 }));
        w.reset();
        assert_eq!(w.fences(), &[0, 0]);
        assert_eq!(w.work_index(), 0);
    }
}
