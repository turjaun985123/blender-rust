//! Conversion of upstream Blender file `intern/ghost/intern/GHOST_GestureHandlerCocoa.mm`.
//!
//! Sidecar direct-touch gesture handling: contact observer (average
//! touch midpoint), custom pan recognizer (waits for required fingers,
//! cancels on extra touches), and the handler translating tap/press/
//! drag/pan/magnify/rotate into GHOST cursor/button/trackpad events.
//! AppKit recognizer objects are stand-ins; events are recorded.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/ghost/intern/GHOST_GestureHandlerCocoa.mm";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 574;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: AppKit gesture recognizers, retain/release and view/screen coordinate conversion are stand-ins; recognizer state logic and event translation converted";

/// `NSGestureRecognizerState` values used here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i32)]
pub enum RecognizerState {
    #[default]
    Possible = 0,
    Began = 1,
    Changed = 2,
    Ended = 3,
    Cancelled = 4,
    Failed = 5,
}

/// Point in view/screen coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// `BlenderContactObserver`: tracks direct-touch contacts separately
/// from gesture recognizers; average midpoint positions the cursor.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContactObserver {
    pub state: RecognizerState,
    average_contact_location: Point,
    touch_count: usize,
}
impl ContactObserver {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn touch_count(&self) -> usize {
        self.touch_count
    }
    fn update_touches(&mut self, touches: &[Point]) {
        self.touch_count = touches.len();
        if !touches.is_empty() {
            let sum = touches.iter().fold(Point::default(), |acc, p| Point {
                x: acc.x + p.x,
                y: acc.y + p.y,
            });
            self.average_contact_location = Point {
                x: sum.x / self.touch_count as f64,
                y: sum.y / self.touch_count as f64,
            };
        }
    }
    pub fn touches_began(&mut self, touches: &[Point]) {
        self.update_touches(touches);
        self.state = if self.state == RecognizerState::Possible {
            RecognizerState::Began
        } else {
            RecognizerState::Changed
        };
    }
    pub fn touches_moved(&mut self, touches: &[Point]) {
        self.update_touches(touches);
        self.state = RecognizerState::Changed;
    }
    pub fn touches_ended(&mut self, touches: &[Point]) {
        self.update_touches(touches);
        self.state = if self.touch_count == 0 {
            RecognizerState::Ended
        } else {
            RecognizerState::Changed
        };
    }
    pub fn touches_cancelled(&mut self, touches: &[Point]) {
        self.update_touches(touches);
        self.state = RecognizerState::Cancelled;
    }
    /// Last average contact location (kept across `reset`, since other
    /// recognizer actions may still need it).
    pub fn location(&self) -> Point {
        self.average_contact_location
    }
    pub fn reset(&mut self) {
        self.touch_count = 0;
        self.state = RecognizerState::Possible;
    }
}

/// `BlenderPanRecognizer`: stays pending until enough fingers arrive;
/// extra touches fail (possible) or cancel (began/changed) the gesture,
/// letting a one-finger drag become a two-finger pan.
#[derive(Clone, Copy, Debug)]
pub struct PanRecognizer {
    pub state: RecognizerState,
    pub number_of_touches_required: usize,
}
impl PanRecognizer {
    pub fn new(number_of_touches_required: usize) -> Self {
        Self { state: RecognizerState::Possible, number_of_touches_required }
    }
    /// Returns whether the superclass handler should run.
    pub fn touches_began(&mut self, active_touch_count: usize) -> bool {
        if active_touch_count > self.number_of_touches_required {
            match self.state {
                RecognizerState::Possible => self.state = RecognizerState::Failed,
                RecognizerState::Began | RecognizerState::Changed => {
                    self.state = RecognizerState::Cancelled
                }
                _ => {}
            }
            return false;
        }
        true
    }
    /// While possible with too few fingers, keep tracking silently.
    pub fn touches_moved(&mut self, active_touch_count: usize) -> bool {
        !(self.state == RecognizerState::Possible
            && active_touch_count < self.number_of_touches_required)
    }
}

/// Recognizer kinds the handler installs, in installation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecognizerKind {
    ContactObserver,
    Tap,
    Press,
    Drag,
    Pan,
    Magnify,
    Rotate,
}

/// Press recognizer tuning (UIKit long-press defaults).
pub const PRESS_MINIMUM_DURATION: f64 = 0.5;
pub const PRESS_ALLOWABLE_MOVEMENT: f64 = 10.0;
/// Magnification scale shared with trackpad handling in SystemCocoa.
pub const MAGNIFY_SCALE: f64 = 125.0;
/// Rotation scale: degrees, inverted, times five.
pub const ROTATE_SCALE: f64 = -5.0;

/// Recorded GHOST events / window actions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GestureEvent {
    OrderWindowTop,
    CursorMove { x: i32, y: i32 },
    ButtonDown,
    ButtonUp,
    TrackpadScroll { x: i32, y: i32, dx: i32, dy: i32, inverted: bool },
    TrackpadMagnify { x: i32, y: i32, delta: i32 },
    TrackpadRotate { x: i32, y: i32, delta: i32 },
}

/// Delegate answers: only direct touch is attempted (mouse/trackpad
/// rejected — upstream returns NO unconditionally, relying on
/// `allowedTouchTypes = direct`); tap requires press/drag failure;
/// all recognizers may run simultaneously.
pub fn should_attempt_to_recognize() -> bool {
    false
}
pub fn should_require_failure(
    recognizer: RecognizerKind,
    other: RecognizerKind,
    other_is_handler: bool,
) -> bool {
    recognizer == RecognizerKind::Tap
        && other_is_handler
        && matches!(other, RecognizerKind::Press | RecognizerKind::Drag)
}
pub fn should_recognize_simultaneously() -> bool {
    true
}

/// `GHOST_GestureHandlerCocoa` model.
#[derive(Clone, Debug)]
pub struct GestureHandlerCocoa {
    pub system_id: u64,
    pub window_id: u64,
    pub recognizers: Vec<RecognizerKind>,
    pub contact_observer: ContactObserver,
    left_click_pressed: bool,
    magnify_prev: f64,
    rotate_prev: f64,
    pan_rem: [f64; 2],
    magnify_rem: f64,
    rotate_rem: f64,
    /// Screen position of the contact midpoint (stand-in conversion).
    pub contact_screen_position: Point,
    pub events: Vec<GestureEvent>,
}
impl GestureHandlerCocoa {
    pub fn new(system_id: u64, window_id: u64) -> Self {
        Self {
            system_id,
            window_id,
            recognizers: vec![
                RecognizerKind::ContactObserver,
                RecognizerKind::Tap,
                RecognizerKind::Press,
                RecognizerKind::Drag,
                RecognizerKind::Pan,
                RecognizerKind::Magnify,
                RecognizerKind::Rotate,
            ],
            contact_observer: ContactObserver::new(),
            left_click_pressed: false,
            magnify_prev: 0.0,
            rotate_prev: 0.0,
            pan_rem: [0.0, 0.0],
            magnify_rem: 0.0,
            rotate_rem: 0.0,
            contact_screen_position: Point::default(),
            events: Vec::new(),
        }
    }

    /// `computeGestureDelta`: whole part out, fraction carried over.
    pub fn compute_gesture_delta(delta: f64, remainder: &mut f64) -> i32 {
        let value = delta + *remainder;
        let whole = value as i32;
        *remainder = value - whole as f64;
        whole
    }

    fn move_cursor_to_contact(&mut self) {
        self.events.push(GestureEvent::CursorMove {
            x: self.contact_screen_position.x as i32,
            y: self.contact_screen_position.y as i32,
        });
    }
    fn press_left_click(&mut self) {
        if !self.left_click_pressed {
            self.events.push(GestureEvent::ButtonDown);
        }
        self.left_click_pressed = true;
    }
    fn release_left_click(&mut self) {
        if self.left_click_pressed {
            self.events.push(GestureEvent::ButtonUp);
            self.left_click_pressed = false;
        }
    }
    pub fn left_click_pressed(&self) -> bool {
        self.left_click_pressed
    }

    /// `contactObserverAction`: order window front (Sidecar touch does
    /// not focus it), release click when a second finger lands, then
    /// move the cursor to the contact midpoint.
    pub fn contact_observer_action(&mut self, state: RecognizerState, touch_count: usize) {
        self.events.push(GestureEvent::OrderWindowTop);
        match state {
            RecognizerState::Began | RecognizerState::Changed => {
                if touch_count == 0 {
                    return;
                }
                if touch_count > 1 {
                    self.release_left_click();
                }
                self.move_cursor_to_contact();
            }
            _ => {}
        }
    }

    /// `tapAction`: press and release.
    pub fn tap_action(&mut self) {
        self.press_left_click();
        self.release_left_click();
    }

    /// `pressAction` / `dragAction`: press on began, release on
    /// ended/cancelled. Cursor movement is the contact observer's job.
    pub fn press_or_drag_action(&mut self, state: RecognizerState) {
        match state {
            RecognizerState::Began => self.press_left_click(),
            RecognizerState::Ended | RecognizerState::Cancelled => {
                self.release_left_click()
            }
            _ => {}
        }
    }

    /// `panAction`: two-finger pan as trackpad scroll. `translation`
    /// is in backing pixels with Y already reversed by the caller
    /// conversion; fractional remainders carry to the next update.
    pub fn pan_action(&mut self, state: RecognizerState, translation: Point) {
        match state {
            RecognizerState::Began => {
                self.pan_rem = [0.0, 0.0];
                return;
            }
            RecognizerState::Changed => {}
            _ => return,
        }
        let dx = Self::compute_gesture_delta(translation.x, &mut self.pan_rem[0]);
        let dy = Self::compute_gesture_delta(translation.y, &mut self.pan_rem[1]);
        self.events.push(GestureEvent::TrackpadScroll {
            x: self.contact_screen_position.x as i32,
            y: self.contact_screen_position.y as i32,
            dx,
            dy,
            inverted: true,
        });
    }

    /// `magnifyAction`.
    pub fn magnify_action(&mut self, state: RecognizerState, magnification: f64) {
        match state {
            RecognizerState::Began => {
                self.magnify_prev = magnification;
                self.magnify_rem = 0.0;
                return;
            }
            RecognizerState::Changed | RecognizerState::Ended => {}
            _ => return,
        }
        let delta = magnification - self.magnify_prev;
        self.magnify_prev = magnification;
        let whole = Self::compute_gesture_delta(delta * MAGNIFY_SCALE, &mut self.magnify_rem);
        if whole != 0 {
            self.events.push(GestureEvent::TrackpadMagnify {
                x: self.contact_screen_position.x as i32,
                y: self.contact_screen_position.y as i32,
                delta: whole,
            });
        }
        if state == RecognizerState::Ended {
            self.magnify_rem = 0.0;
        }
    }

    /// `rotateAction`: radians to scaled degrees, inverted.
    pub fn rotate_action(&mut self, state: RecognizerState, rotation: f64) {
        match state {
            RecognizerState::Began => {
                self.rotate_prev = rotation;
                self.rotate_rem = 0.0;
                return;
            }
            RecognizerState::Changed | RecognizerState::Ended => {}
            _ => return,
        }
        let delta = rotation - self.rotate_prev;
        self.rotate_prev = rotation;
        let whole = Self::compute_gesture_delta(
            delta * (180.0 / std::f64::consts::PI) * ROTATE_SCALE,
            &mut self.rotate_rem,
        );
        if whole != 0 {
            self.events.push(GestureEvent::TrackpadRotate {
                x: self.contact_screen_position.x as i32,
                y: self.contact_screen_position.y as i32,
                delta: whole,
            });
        }
        if state == RecognizerState::Ended {
            self.rotate_rem = 0.0;
        }
    }

    /// `dealloc`: detach recognizers from the view.
    pub fn shutdown(&mut self) {
        self.recognizers.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contact_observer_states() {
        let mut o = ContactObserver::new();
        o.touches_began(&[Point { x: 0.0, y: 0.0 }, Point { x: 10.0, y: 20.0 }]);
        assert_eq!(o.state, RecognizerState::Began);
        assert_eq!(o.location(), Point { x: 5.0, y: 10.0 });
        o.touches_ended(&[Point { x: 10.0, y: 20.0 }]);
        assert_eq!(o.state, RecognizerState::Changed);
        o.touches_ended(&[]);
        assert_eq!(o.state, RecognizerState::Ended);
        o.reset();
        assert_eq!(o.touch_count(), 0);
        assert_eq!(o.location(), Point { x: 10.0, y: 20.0 });
    }
    #[test]
    fn pan_recognizer_gating() {
        let mut drag = PanRecognizer::new(1);
        assert!(drag.touches_began(1));
        assert!(!drag.touches_began(2));
        assert_eq!(drag.state, RecognizerState::Failed);
        let mut pan = PanRecognizer::new(2);
        assert!(!pan.touches_moved(1));
        assert!(pan.touches_moved(2));
    }
    #[test]
    fn handler_translation() {
        let mut h = GestureHandlerCocoa::new(1, 2);
        h.contact_screen_position = Point { x: 100.0, y: 50.0 };
        h.tap_action();
        assert_eq!(h.events, vec![GestureEvent::ButtonDown, GestureEvent::ButtonUp]);
        h.press_or_drag_action(RecognizerState::Began);
        h.contact_observer_action(RecognizerState::Changed, 2);
        assert!(!h.left_click_pressed());
        h.pan_action(RecognizerState::Began, Point::default());
        h.pan_action(RecognizerState::Changed, Point { x: 1.6, y: -0.4 });
        h.pan_action(RecognizerState::Changed, Point { x: 0.6, y: -0.7 });
        let scrolls: Vec<_> = h
            .events
            .iter()
            .filter(|e| matches!(e, GestureEvent::TrackpadScroll { .. }))
            .collect();
        assert_eq!(scrolls.len(), 2);
        assert!(matches!(scrolls[1], GestureEvent::TrackpadScroll { dx: 1, dy: -1, .. }));
        h.magnify_action(RecognizerState::Began, 0.0);
        h.magnify_action(RecognizerState::Changed, 0.08);
        assert!(h.events.iter().any(|e| matches!(
            e,
            GestureEvent::TrackpadMagnify { delta: 10, .. }
        )));
    }
}
