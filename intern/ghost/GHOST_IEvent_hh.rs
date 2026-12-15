//! Conversion of upstream Blender file `intern/ghost/GHOST_IEvent.hh`.
//!
//! Event interface: type, generation time, originating window (stand-in id,
//! `None` for system events) and opaque payload. Ghost convention: logic
//! over stand-ins; no OS calls.

pub const ORIGINAL_PATH: &str = "intern/ghost/GHOST_IEvent.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written";

/// `GHOST_TEventType`, values verified in `GHOST_Types.hh`
/// (`GHOST_kNumEventTypes` = last + 1 = 28).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum EventType {
    Unknown = 0, CursorMove = 1, ButtonDown = 2, ButtonUp = 3, Wheel = 4,
    Trackpad = 5, NdofMotion = 6, NdofButton = 7, KeyDown = 8, KeyUp = 9,
    QuitRequest = 10, WindowClose = 11, WindowActivate = 12,
    WindowDeactivate = 13, WindowUpdate = 14, WindowUpdateDecor = 15,
    WindowSize = 16, WindowMove = 17, WindowDpiHintChanged = 18,
    DraggingEntered = 19, DraggingUpdated = 20, DraggingExited = 21,
    DraggingDropDone = 22, OpenMainFile = 23, NativeResolutionChange = 24,
    ImeCompositionStart = 25, ImeComposition = 26, ImeCompositionEnd = 27,
}
pub const NUM_EVENT_TYPES: i32 = EventType::ImeCompositionEnd as i32 + 1;

impl EventType {
    pub fn from_i32(v: i32) -> Option<Self> {
        use EventType::*;
        Some(match v {
            0 => Unknown, 1 => CursorMove, 2 => ButtonDown, 3 => ButtonUp,
            4 => Wheel, 5 => Trackpad, 6 => NdofMotion, 7 => NdofButton,
            8 => KeyDown, 9 => KeyUp, 10 => QuitRequest, 11 => WindowClose,
            12 => WindowActivate, 13 => WindowDeactivate, 14 => WindowUpdate,
            15 => WindowUpdateDecor, 16 => WindowSize, 17 => WindowMove,
            18 => WindowDpiHintChanged, 19 => DraggingEntered,
            20 => DraggingUpdated, 21 => DraggingExited, 22 => DraggingDropDone,
            23 => OpenMainFile, 24 => NativeResolutionChange,
            25 => ImeCompositionStart, 26 => ImeComposition, 27 => ImeCompositionEnd,
            _ => return None,
        })
    }
    pub fn is_window_event(self) -> bool {
        matches!(self, EventType::WindowClose | EventType::WindowActivate
            | EventType::WindowDeactivate | EventType::WindowUpdate
            | EventType::WindowUpdateDecor | EventType::WindowSize
            | EventType::WindowMove | EventType::WindowDpiHintChanged)
    }
    pub fn is_input_event(self) -> bool {
        matches!(self, EventType::CursorMove | EventType::ButtonDown
            | EventType::ButtonUp | EventType::Wheel | EventType::Trackpad
            | EventType::KeyDown | EventType::KeyUp)
    }
}

/// Stand-in window handle (`GHOST_IWindow *` upstream).
pub type WindowId = u64;
/// Opaque event payload (`GHOST_TEventDataPtr` = `const void *` upstream);
/// here owned bytes the consumer interprets per event type.
pub type EventData = Vec<u8>;

/// `GHOST_IEvent` interface.
pub trait IEvent {
    fn event_type(&self) -> EventType;
    fn time(&self) -> u64;
    /// Originating window, or `None` for a system event.
    fn window(&self) -> Option<WindowId>;
    fn data(&self) -> &[u8];
}

/// Concrete stand-in event.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    pub ty: EventType,
    pub time: u64,
    pub window: Option<WindowId>,
    pub data: EventData,
}
impl Event {
    pub fn new(ty: EventType, time: u64, window: Option<WindowId>, data: EventData) -> Self {
        Self { ty, time, window, data }
    }
    pub fn system(ty: EventType, time: u64) -> Self {
        Self::new(ty, time, None, Vec::new())
    }
    pub fn is_system_event(&self) -> bool { self.window.is_none() }
}
impl IEvent for Event {
    fn event_type(&self) -> EventType { self.ty }
    fn time(&self) -> u64 { self.time }
    fn window(&self) -> Option<WindowId> { self.window }
    fn data(&self) -> &[u8] { &self.data }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values_and_roundtrip() {
        assert_eq!(NUM_EVENT_TYPES, 28);
        assert_eq!(EventType::QuitRequest as i32, 10);
        for v in 0..NUM_EVENT_TYPES {
            assert_eq!(EventType::from_i32(v).unwrap() as i32, v);
        }
        assert_eq!(EventType::from_i32(28), None);
        assert!(EventType::WindowSize.is_window_event());
        assert!(EventType::KeyDown.is_input_event());
    }
    #[test]
    fn stand_in_event() {
        let e = Event::new(EventType::CursorMove, 42, Some(7), vec![1, 2]);
        assert_eq!(e.event_type(), EventType::CursorMove);
        assert_eq!((e.time(), e.window(), e.data()), (42, Some(7), &[1, 2][..]));
        assert!(Event::system(EventType::QuitRequest, 1).is_system_event());
    }
}
