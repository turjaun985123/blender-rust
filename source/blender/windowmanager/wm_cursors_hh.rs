// Rust equivalent of the window-manager cursor declarations.
// Cursor kinds keep their upstream numeric order (starting at 1).

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/wm_cursors.hh";
pub const ORIGINAL_LINES: u32 = 78;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct WmWindow { pub cursor: WmCursorType, pub size: [i32; 2], pub mouse_xy: [i32; 2] }

#[derive(Clone, Copy, Debug, Default)]
pub struct WmEvent { pub mouse_xy: [i32; 2] }

macro_rules! cursor_kinds {
    ($($name:ident = $value:expr),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        #[repr(i32)]
        pub enum WmCursorType { #[default] $($name = $value),+ }
        impl WmCursorType {
            pub const ALL: &'static [Self] = &[$(Self::$name),+];
            pub fn from_i32(value: i32) -> Option<Self> {
                Self::ALL.iter().copied().find(|c| *c as i32 == value)
            }
            pub fn is_valid(self) -> bool { self != Self::Num }
        }
    };
}
cursor_kinds! {
    Default = 1, TextEdit = 2, Wait = 3, Stop = 4, Edit = 5, Copy = 6,
    Move = 7, Hand = 8, HandClosed = 9, HandPoint = 10, Cross = 11,
    Paint = 12, Dot = 13, Crossc = 14, Knife = 15, Blade = 16,
    VertexLoop = 17, PaintBrush = 18, Eraser = 19, Eyedropper = 20,
    SwapArea = 21, XMove = 22, YMove = 23, HSplit = 24, VSplit = 25,
    NwArrow = 26, NsArrow = 27, EwArrow = 28, NArrow = 29, SArrow = 30,
    EArrow = 31, WArrow = 32, NsewScroll = 33, NsScroll = 34,
    EwScroll = 35, ZoomIn = 36, ZoomOut = 37, None = 38, Mute = 39,
    PickArea = 40, LeftHandle = 41, RightHandle = 42, BothHandles = 43,
    Slip = 44, Num = 45
}

pub const WM_CURSOR_NAMES: &[&str] = &[
    "WM_CURSOR_DEFAULT","WM_CURSOR_TEXT_EDIT","WM_CURSOR_WAIT","WM_CURSOR_STOP",
    "WM_CURSOR_EDIT","WM_CURSOR_COPY","WM_CURSOR_MOVE","WM_CURSOR_HAND",
    "WM_CURSOR_HAND_CLOSED","WM_CURSOR_HAND_POINT","WM_CURSOR_CROSS",
    "WM_CURSOR_PAINT","WM_CURSOR_DOT","WM_CURSOR_CROSSC","WM_CURSOR_KNIFE",
    "WM_CURSOR_BLADE","WM_CURSOR_VERTEX_LOOP","WM_CURSOR_PAINT_BRUSH",
    "WM_CURSOR_ERASER","WM_CURSOR_EYEDROPPER","WM_CURSOR_SWAP_AREA",
    "WM_CURSOR_X_MOVE","WM_CURSOR_Y_MOVE","WM_CURSOR_H_SPLIT","WM_CURSOR_V_SPLIT",
    "WM_CURSOR_NW_ARROW","WM_CURSOR_NS_ARROW","WM_CURSOR_EW_ARROW",
    "WM_CURSOR_N_ARROW","WM_CURSOR_S_ARROW","WM_CURSOR_E_ARROW","WM_CURSOR_W_ARROW",
    "WM_CURSOR_NSEW_SCROLL","WM_CURSOR_NS_SCROLL","WM_CURSOR_EW_SCROLL",
    "WM_CURSOR_ZOOM_IN","WM_CURSOR_ZOOM_OUT","WM_CURSOR_NONE","WM_CURSOR_MUTE",
    "WM_CURSOR_PICK_AREA","WM_CURSOR_LEFT_HANDLE","WM_CURSOR_RIGHT_HANDLE",
    "WM_CURSOR_BOTH_HANDLES","WM_CURSOR_SLIP","WM_CURSOR_NUM",
];

#[derive(Clone, Debug)]
pub struct CursorData { pub registered: [bool; WmCursorType::Num as usize] }
impl Default for CursorData {
    fn default() -> Self { Self { registered: [false; WmCursorType::Num as usize] } }
}

pub fn wm_init_cursor_data() -> CursorData {
    let mut data = CursorData::default();
    for cursor in WmCursorType::ALL {
        if cursor.is_valid() { data.registered[*cursor as usize - 1] = true; }
    }
    data
}

/// Clamp the pointer into the window; true when it actually moved.
pub fn wm_cursor_arrow_move(win: &mut WmWindow, event: &WmEvent) -> bool {
    let clamped = [
        event.mouse_xy[0].clamp(0, win.size[0].saturating_sub(1).max(0)),
        event.mouse_xy[1].clamp(0, win.size[1].saturating_sub(1).max(0)),
    ];
    let moved = clamped != win.mouse_xy;
    win.mouse_xy = clamped;
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn values_and_names() {
        assert_eq!(WmCursorType::Default as i32, 1);
        assert_eq!(WmCursorType::Num as i32, 45);
        assert_eq!(WM_CURSOR_NAMES.len(), WmCursorType::ALL.len());
        assert_eq!(WmCursorType::from_i32(38), Some(WmCursorType::None));
        assert_eq!(WmCursorType::from_i32(0), None);
    }
    #[test]
    fn init_and_move() {
        let data = wm_init_cursor_data();
        // WM_CURSOR_NUM is the count sentinel, not a registered cursor.
        assert!(data.registered[..44].iter().all(|r| *r));
        assert!(!data.registered[44]);
        let mut win = WmWindow { size: [100, 50], ..Default::default() };
        assert!(wm_cursor_arrow_move(&mut win, &WmEvent { mouse_xy: [200, -3] }));
        assert_eq!(win.mouse_xy, [99, 0]);
        assert!(!wm_cursor_arrow_move(&mut win, &WmEvent { mouse_xy: [99, 0] }));
    }
}
