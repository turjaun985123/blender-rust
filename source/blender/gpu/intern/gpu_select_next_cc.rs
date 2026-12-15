//! Select-next glue: stores the pick rectangle, radius and mode for the
//! draw-engine selection pass, appends its hits to the result buffer and
//! reports the hit count (overflow is reported as u32::MAX, i.e. -1).

pub const ORIGINAL_PATH: &str = "source/blender/gpu/intern/gpu_select_next.cc";
pub const ORIGINAL_LINES: u32 = 95;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectMode {
    Invalid, All, PickAll, PickNearest, NearestFirstPass, NearestSecondPass,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect { pub xmin: i32, pub xmax: i32, pub ymin: i32, pub ymax: i32 }
impl Rect {
    pub fn size_x(&self) -> i32 { self.xmax - self.xmin }
    pub fn size_y(&self) -> i32 { self.ymax - self.ymin }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SelectResult {
    pub depth_min: u32,
    pub depth_max: u32,
    pub id: u32,
}

#[derive(Debug)]
pub struct SelectNextState {
    pub buffer: Vec<SelectResult>,
    pub rect: Rect,
    pub radius: i32,
    pub hits: u32,
    pub mode: SelectMode,
}
impl Default for SelectNextState {
    fn default() -> Self {
        Self { buffer: Vec::new(), rect: Rect::default(), radius: 0,
            hits: u32::MAX, mode: SelectMode::Invalid }
    }
}
impl SelectNextState {
    pub fn new() -> Self { Self::default() }
    pub fn begin(&mut self, rect: Rect, radius: i32, mode: SelectMode) {
        self.rect = rect;
        self.mode = mode;
        self.radius = radius;
        self.hits = u32::MAX;
    }
    pub fn pick_area_center(&self) -> [i32; 2] {
        [self.rect.size_x() / 2, self.rect.size_y() / 2]
    }
    pub fn get_mode(&self) -> SelectMode { self.mode }
    pub fn get_radius(&self) -> i32 { self.radius }
    /// Append the engine's hits. Nearest-pass modes are not supported by
    /// this engine and report overflow instead.
    pub fn set_result(&mut self, hits: &[SelectResult]) -> bool {
        match self.mode {
            SelectMode::All | SelectMode::PickAll | SelectMode::PickNearest => {
                self.buffer.extend_from_slice(hits);
                self.hits = hits.len() as u32;
                true
            }
            _ => {
                self.hits = u32::MAX;
                false
            }
        }
    }
    pub fn end(&self) -> u32 { self.hits }
    /// Whether a pick at `point` (relative to the rect) is inside the
    /// radius around the pick center; radius 0 means unrestricted.
    pub fn within_radius(&self, point: [i32; 2]) -> bool {
        if self.radius <= 0 { return true; }
        let center = self.pick_area_center();
        let dx = point[0] - center[0];
        let dy = point[1] - center[1];
        dx * dx + dy * dy <= self.radius * self.radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn begin_result_end() {
        let mut state = SelectNextState::new();
        state.begin(Rect { xmin: 0, xmax: 20, ymin: 0, ymax: 10 }, 4,
                    SelectMode::PickNearest);
        assert_eq!(state.pick_area_center(), [10, 5]);
        assert_eq!(state.get_radius(), 4);
        assert_eq!(state.get_mode(), SelectMode::PickNearest);
        let hits = [SelectResult { depth_min: 1, depth_max: 2, id: 7 }];
        assert!(state.set_result(&hits));
        assert_eq!(state.end(), 1);
        assert_eq!(state.buffer.len(), 1);
        assert!(state.within_radius([10, 5]));
        assert!(!state.within_radius([19, 5]));
    }
    #[test]
    fn unsupported_mode_overflows() {
        let mut state = SelectNextState::new();
        state.begin(Rect::default(), 0, SelectMode::NearestFirstPass);
        assert!(!state.set_result(&[]));
        assert_eq!(state.end(), u32::MAX);
    }
}
