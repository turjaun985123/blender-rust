//! Rust port of upstream Blender file `source/blender/gpu/GPU_work_in_flight.hh`.
//! Upstream commit: 7d892b4e. Bounded in-flight work slots (frame throttling).
//! Backend/device calls are recorded as actions over CPU stand-ins;
//! no GL/Vulkan/Metal call is issued. Original behaviour reimplemented
//! in own words; no copied upstream code. Written, unverified (no build).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/gpu/GPU_work_in_flight.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 48;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: backend fence/semaphore throttling omitted; slot accounting is CPU";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkInFlightAction { Create { max_in_flight: u32 }, Reset, BeginWork, EndWork }

/// Limits how many frames of work may be queued ahead of completion.
/// `begin_work` fails (instead of blocking) when all slots are taken.
#[derive(Clone, Debug)]
pub struct WorkInFlight {
    pub max_in_flight: u32,
    pub in_flight: u32,
    pub total_begun: u64,
    pub total_ended: u64,
    pub actions: Vec<WorkInFlightAction>,
}
impl WorkInFlight {
    pub fn create(max_in_flight: u32) -> Self {
        Self {
            max_in_flight: max_in_flight.max(1), in_flight: 0,
            total_begun: 0, total_ended: 0,
            actions: vec![WorkInFlightAction::Create {
                max_in_flight: max_in_flight.max(1) }],
        }
    }
    pub fn reset(&mut self) {
        self.in_flight = 0;
        self.actions.push(WorkInFlightAction::Reset);
    }
    /// Claim a slot; false when the limit is already reached.
    pub fn begin_work(&mut self) -> bool {
        if self.in_flight >= self.max_in_flight { return false; }
        self.in_flight += 1;
        self.total_begun += 1;
        self.actions.push(WorkInFlightAction::BeginWork);
        true
    }
    pub fn end_work(&mut self) {
        self.in_flight = self.in_flight.saturating_sub(1);
        self.total_ended += 1;
        self.actions.push(WorkInFlightAction::EndWork);
    }
    pub fn available(&self) -> u32 { self.max_in_flight - self.in_flight }
    pub fn is_saturated(&self) -> bool { self.available() == 0 }
}

/// Owning handle mirroring the deleter-based unique pointer.
#[derive(Clone, Debug, Default)]
pub struct WorkInFlightPtr {
    pub inner: Option<WorkInFlight>,
}
impl WorkInFlightPtr {
    pub fn create(max_in_flight: u32) -> Self {
        Self { inner: Some(WorkInFlight::create(max_in_flight)) }
    }
    pub fn discard(&mut self) { self.inner = None; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slot_accounting() {
        let mut work = WorkInFlight::create(2);
        assert!(work.begin_work());
        assert!(work.begin_work());
        assert!(!work.begin_work());
        assert!(work.is_saturated());
        work.end_work();
        assert!(work.begin_work());
        work.reset();
        assert_eq!(work.available(), 2);
    }
}
