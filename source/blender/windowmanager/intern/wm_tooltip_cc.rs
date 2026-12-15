//! Per-window tooltip state machine (stand-in port).
//! Timers, region creation/freeing and the clock are modelled as state;
//! the init callback is a closure returning the next pass description.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_tooltip.cc";
pub const ORIGINAL_LINES: u32 = 148;
pub const STATUS: &str = "written-partial: timer service, tooltip region UI and clock modelled as state/inputs";
pub const UI_TOOLTIP_DELAY: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipInitResult {
    pub region_created: bool, pub pass: i32, pub pass_delay: f64, pub exit_on_event: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmTooltipState {
    pub area_from: Option<u64>, pub region_from: Option<u64>,
    pub region: Option<u64>, pub timer: Option<u64>,
    pub pass: i32, pub exit_on_event: bool, pub event_xy: [i32; 2],
}
#[derive(Default)]
pub struct TooltipManager {
    pub tool_tip: Option<WmTooltipState>,
    pub time_closed: f64,
    next_timer: u64, next_region: u64,
    pub timers_removed: Vec<u64>, pub regions_freed: Vec<u64>,
}
impl TooltipManager {
    pub fn wm_tooltip_time_closed(&self) -> f64 { self.time_closed }
    fn ensure_state(&mut self) -> &mut WmTooltipState {
        self.tool_tip.get_or_insert_with(WmTooltipState::default)
    }
    fn add_timer(&mut self, delay: f64) -> (u64, f64) {
        self.next_timer += 1; (self.next_timer, delay)
    }
    pub fn wm_tooltip_timer_clear(&mut self) {
        if let Some(tt) = &mut self.tool_tip {
            if let Some(t) = tt.timer.take() { self.timers_removed.push(t); }
        }
    }
    /// Show immediately: clear timer, record origin, run init now.
    pub fn wm_tooltip_immediate_init<F: FnMut() -> TooltipInitResult>(
        &mut self, area: u64, region: u64, mouse_xy: [i32; 2], init: F,
    ) {
        self.wm_tooltip_timer_clear();
        { let tt = self.ensure_state(); tt.area_from = Some(area); tt.region_from = Some(region); }
        self.wm_tooltip_init(mouse_xy, init);
    }
    pub fn wm_tooltip_timer_init_ex(
        &mut self, area: u64, region: u64, mouse_xy: [i32; 2], delay: f64,
    ) -> f64 {
        self.wm_tooltip_timer_clear();
        let (timer, delay) = self.add_timer(delay);
        let tt = self.ensure_state();
        tt.area_from = Some(area); tt.region_from = Some(region);
        tt.timer = Some(timer); tt.event_xy = mouse_xy;
        delay
    }
    pub fn wm_tooltip_timer_init(&mut self, area: u64, region: u64, mouse_xy: [i32; 2]) -> f64 {
        self.wm_tooltip_timer_init_ex(area, region, mouse_xy, UI_TOOLTIP_DELAY)
    }
    /// Clear everything; closing time is recorded only if a region was open.
    pub fn wm_tooltip_clear(&mut self, now_seconds: f64) {
        self.wm_tooltip_timer_clear();
        if let Some(tt) = self.tool_tip.take() {
            if let Some(r) = tt.region {
                self.regions_freed.push(r);
                self.time_closed = now_seconds;
            }
        }
    }
    /// (Re)build the tooltip region via `init`. A changed pass schedules a
    /// timer for the next pass; no region means the tooltip clears itself.
    pub fn wm_tooltip_init<F: FnMut() -> TooltipInitResult>(
        &mut self, mouse_xy: [i32; 2], mut init: F,
    ) {
        self.wm_tooltip_timer_clear();
        let pass_prev = self.tool_tip.as_ref().map(|t| t.pass).unwrap_or(0);
        if let Some(tt) = &mut self.tool_tip {
            if let Some(r) = tt.region.take() { self.regions_freed.push(r); }
        }
        let result = init();
        self.next_region += 1;
        let region_id = self.next_region;
        let mut schedule: Option<f64> = None;
        {
            let tt = self.ensure_state();
            tt.pass = result.pass; tt.exit_on_event = result.exit_on_event;
            tt.event_xy = mouse_xy;
            tt.region = result.region_created.then_some(region_id);
            if pass_prev != tt.pass { schedule = Some(result.pass_delay); }
        }
        if let Some(delay) = schedule {
            let (timer, _) = self.add_timer(delay);
            if let Some(tt) = &mut self.tool_tip { tt.timer = Some(timer); }
        }
        if self.tool_tip.as_ref().map(|t| t.region.is_none()).unwrap_or(false) {
            // Original clears without touching the closed-time via region path
            // (region is already null), so pass the current stamp through.
            let stamp = self.time_closed;
            self.wm_tooltip_clear(stamp);
        }
    }
    pub fn wm_tooltip_refresh<F: FnMut() -> TooltipInitResult>(
        &mut self, mouse_xy: [i32; 2], init: F,
    ) {
        self.wm_tooltip_timer_clear();
        if self.tool_tip.is_some() {
            if let Some(tt) = &mut self.tool_tip {
                if let Some(r) = tt.region.take() { self.regions_freed.push(r); }
            }
            self.wm_tooltip_init(mouse_xy, init);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ok(pass: i32) -> TooltipInitResult {
        TooltipInitResult { region_created: true, pass, pass_delay: 0.25, exit_on_event: false }
    }
    #[test] fn timer_then_immediate() {
        let mut m = TooltipManager::default();
        assert_eq!(m.wm_tooltip_timer_init(1, 2, [3, 4]), 0.5);
        assert!(m.tool_tip.as_ref().unwrap().timer.is_some());
        m.wm_tooltip_immediate_init(1, 2, [5, 6], || ok(0));
        let tt = m.tool_tip.as_ref().unwrap();
        assert!(tt.region.is_some() && tt.timer.is_none() && tt.event_xy == [5, 6]);
        m.wm_tooltip_clear(123.0);
        assert_eq!(m.wm_tooltip_time_closed(), 123.0);
        assert!(m.tool_tip.is_none());
    }
    #[test] fn pass_change_schedules_and_empty_clears() {
        let mut m = TooltipManager::default();
        m.wm_tooltip_immediate_init(1, 2, [0, 0], || ok(1));
        assert!(m.tool_tip.as_ref().unwrap().timer.is_some());
        m.wm_tooltip_refresh([0, 0], || TooltipInitResult {
            region_created: false, pass: 1, pass_delay: 0.0, exit_on_event: false });
        assert!(m.tool_tip.is_none());
    }
}
