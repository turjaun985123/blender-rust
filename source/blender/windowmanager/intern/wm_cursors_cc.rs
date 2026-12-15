//! Rust port of upstream Blender file `source/blender/windowmanager/intern/wm_cursors.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_cursors.cc";
pub const ORIGINAL_LINES: u32 = 1034;
pub const STATUS: &str = "written-partial: SVG rasterization, GHOST cursor calls, BLF text rendering, digit bitmaps";

//! Cursor shapes: wmCursorType table with SVG hotspot/invert data, GHOST
//! standard-cursor conversion, modal/wait/grab state, bitmap helpers
//! (flip-Y, RGBA->XBM), text/number/progress cursor formatting.
pub const CURSOR_TEXT_BUFFER_SIZE: usize = 24;
pub const CURSOR_HARDWARE_SIZE_MAX: i32 = 255;
pub const WM_CAPABILITY_CURSOR_RGBA: u32 = 1 << 10;
pub const WM_CAPABILITY_CURSOR_GENERATOR: u32 = 1 << 11;
pub const WM_CURSOR_WRAP_NONE: i32 = 0; pub const WM_CURSOR_WRAP_X: i32 = 1;
pub const WM_CURSOR_WRAP_Y: i32 = 2; pub const WM_CURSOR_WRAP_XY: i32 = 3;
pub const GHOST_GRAB_DISABLE: i32 = 0; pub const GHOST_GRAB_NORMAL: i32 = 1;
pub const GHOST_GRAB_WRAP: i32 = 2; pub const GHOST_GRAB_HIDE: i32 = 3;
macro_rules! cursors { ($($name:ident = $v:expr),* $(,)?) => { $(pub const $name: i32 = $v;)* } }
cursors!(WM_CURSOR_DEFAULT=1, WM_CURSOR_TEXT_EDIT=2, WM_CURSOR_WAIT=3, WM_CURSOR_STOP=4,
 WM_CURSOR_EDIT=5, WM_CURSOR_COPY=6, WM_CURSOR_MOVE=7, WM_CURSOR_HAND=8, WM_CURSOR_HAND_CLOSED=9,
 WM_CURSOR_HAND_POINT=10, WM_CURSOR_CROSS=11, WM_CURSOR_PAINT=12, WM_CURSOR_DOT=13,
 WM_CURSOR_CROSSC=14, WM_CURSOR_KNIFE=15, WM_CURSOR_BLADE=16, WM_CURSOR_VERTEX_LOOP=17,
 WM_CURSOR_PAINT_BRUSH=18, WM_CURSOR_ERASER=19, WM_CURSOR_EYEDROPPER=20, WM_CURSOR_SWAP_AREA=21,
 WM_CURSOR_X_MOVE=22, WM_CURSOR_Y_MOVE=23, WM_CURSOR_H_SPLIT=24, WM_CURSOR_V_SPLIT=25,
 WM_CURSOR_NW_ARROW=26, WM_CURSOR_NS_ARROW=27, WM_CURSOR_EW_ARROW=28, WM_CURSOR_N_ARROW=29,
 WM_CURSOR_S_ARROW=30, WM_CURSOR_E_ARROW=31, WM_CURSOR_W_ARROW=32, WM_CURSOR_NSEW_SCROLL=33,
 WM_CURSOR_NS_SCROLL=34, WM_CURSOR_EW_SCROLL=35, WM_CURSOR_ZOOM_IN=36, WM_CURSOR_ZOOM_OUT=37,
 WM_CURSOR_NONE=38, WM_CURSOR_MUTE=39, WM_CURSOR_PICK_AREA=40, WM_CURSOR_LEFT_HANDLE=41,
 WM_CURSOR_RIGHT_HANDLE=42, WM_CURSOR_BOTH_HANDLES=43, WM_CURSOR_SLIP=44, WM_CURSOR_NUM=45);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BCursor { pub svg: Option<&'static str>, pub hotspot: [f32; 2], pub can_invert: bool }
const fn bc(svg: &'static str, x: f32, y: f32) -> BCursor { BCursor { svg: Some(svg), hotspot: [x, y], can_invert: false } }
const fn bci(svg: &'static str) -> BCursor { BCursor { svg: Some(svg), hotspot: [0.0, 0.0], can_invert: true } }
/// wm_init_cursor_data table (index = wmCursorType; 0 unused).
pub fn init_cursor_data() -> Vec<BCursor> {
    let mut t = vec![BCursor { svg: None, hotspot: [0.0; 2], can_invert: false }; WM_CURSOR_NUM as usize];
    let mut add = |t: &mut Vec<BCursor>, c: i32, b: BCursor| t[c as usize] = b;
    add(&mut t, WM_CURSOR_DEFAULT, bci("cursor_pointer")); add(&mut t, WM_CURSOR_NW_ARROW, bci("cursor_pointer"));
    add(&mut t, WM_CURSOR_COPY, bci("cursor_pointer")); add(&mut t, WM_CURSOR_MOVE, bci("cursor_pointer"));
    add(&mut t, WM_CURSOR_TEXT_EDIT, bc("cursor_text_edit", 0.5, 0.5)); add(&mut t, WM_CURSOR_WAIT, bc("cursor_wait", 0.5, 0.5));
    add(&mut t, WM_CURSOR_STOP, bc("cursor_stop", 0.5, 0.5)); add(&mut t, WM_CURSOR_EDIT, bc("cursor_crosshair", 0.5, 0.5));
    add(&mut t, WM_CURSOR_HAND, bc("cursor_hand", 0.5, 0.5)); add(&mut t, WM_CURSOR_HAND_CLOSED, bc("cursor_hand_closed", 0.5, 0.5));
    add(&mut t, WM_CURSOR_HAND_POINT, bc("cursor_hand_point", 0.5, 0.5)); add(&mut t, WM_CURSOR_CROSS, bc("cursor_crosshair", 0.5, 0.5));
    add(&mut t, WM_CURSOR_PAINT, bc("cursor_paint", 0.5, 0.5)); add(&mut t, WM_CURSOR_DOT, bc("cursor_dot", 0.5, 0.5));
    add(&mut t, WM_CURSOR_CROSSC, bc("cursor_crossc", 0.5, 0.5)); add(&mut t, WM_CURSOR_KNIFE, bc("cursor_knife", 0.0, 1.0));
    add(&mut t, WM_CURSOR_BLADE, bc("cursor_blade", 0.0, 0.375)); add(&mut t, WM_CURSOR_VERTEX_LOOP, bc("cursor_vertex_loop", 0.0, 0.0));
    add(&mut t, WM_CURSOR_PAINT_BRUSH, bc("cursor_pencil", 0.0, 1.0)); add(&mut t, WM_CURSOR_ERASER, bc("cursor_eraser", 0.0, 1.0));
    add(&mut t, WM_CURSOR_EYEDROPPER, bc("cursor_eyedropper", 0.0, 1.0)); add(&mut t, WM_CURSOR_SWAP_AREA, bc("cursor_swap_area", 0.5, 0.5));
    add(&mut t, WM_CURSOR_X_MOVE, bc("cursor_x_move", 0.5, 0.5)); add(&mut t, WM_CURSOR_EW_ARROW, bc("cursor_x_move", 0.5, 0.5));
    add(&mut t, WM_CURSOR_Y_MOVE, bc("cursor_y_move", 0.5, 0.5)); add(&mut t, WM_CURSOR_NS_ARROW, bc("cursor_y_move", 0.5, 0.5));
    add(&mut t, WM_CURSOR_H_SPLIT, bc("cursor_h_split", 0.5, 0.5)); add(&mut t, WM_CURSOR_V_SPLIT, bc("cursor_v_split", 0.5, 0.5));
    add(&mut t, WM_CURSOR_N_ARROW, bc("cursor_n_arrow", 0.5, 0.5)); add(&mut t, WM_CURSOR_S_ARROW, bc("cursor_s_arrow", 0.5, 0.5));
    add(&mut t, WM_CURSOR_E_ARROW, bc("cursor_e_arrow", 0.5, 0.5)); add(&mut t, WM_CURSOR_W_ARROW, bc("cursor_w_arrow", 0.5, 0.5));
    add(&mut t, WM_CURSOR_NSEW_SCROLL, bc("cursor_nsew_scroll", 0.5, 0.5)); add(&mut t, WM_CURSOR_EW_SCROLL, bc("cursor_ew_scroll", 0.5, 0.5));
    add(&mut t, WM_CURSOR_NS_SCROLL, bc("cursor_ns_scroll", 0.5, 0.5)); add(&mut t, WM_CURSOR_ZOOM_IN, bc("cursor_zoom_in", 0.32, 0.32));
    add(&mut t, WM_CURSOR_ZOOM_OUT, bc("cursor_zoom_out", 0.32, 0.32)); add(&mut t, WM_CURSOR_MUTE, bc("cursor_mute", 0.59, 0.59));
    add(&mut t, WM_CURSOR_PICK_AREA, bc("cursor_pick_area", 0.22, 0.22)); add(&mut t, WM_CURSOR_BOTH_HANDLES, bc("cursor_both_handles", 0.5, 0.5));
    add(&mut t, WM_CURSOR_RIGHT_HANDLE, bc("cursor_right_handle", 0.5, 0.5)); add(&mut t, WM_CURSOR_LEFT_HANDLE, bc("cursor_left_handle", 0.5, 0.5));
    add(&mut t, WM_CURSOR_SLIP, bc("cursor_slip", 0.5, 0.5));
    t
}
pub fn convert_to_ghost_standard_cursor(curs: i32) -> &'static str {
    match curs {
        WM_CURSOR_DEFAULT => "Default", WM_CURSOR_WAIT => "Wait",
        WM_CURSOR_EDIT | WM_CURSOR_CROSS => "Crosshair", WM_CURSOR_MOVE => "Move",
        WM_CURSOR_X_MOVE => "LeftRight", WM_CURSOR_Y_MOVE => "UpDown", WM_CURSOR_COPY => "Copy",
        WM_CURSOR_HAND => "HandOpen", WM_CURSOR_HAND_CLOSED => "HandClosed",
        WM_CURSOR_HAND_POINT => "HandPoint", WM_CURSOR_H_SPLIT => "HorizontalSplit",
        WM_CURSOR_V_SPLIT => "VerticalSplit", WM_CURSOR_STOP => "Stop", WM_CURSOR_KNIFE => "Knife",
        WM_CURSOR_NSEW_SCROLL => "NSEWScroll", WM_CURSOR_NS_SCROLL => "NSScroll",
        WM_CURSOR_EW_SCROLL => "EWScroll", WM_CURSOR_EYEDROPPER => "Eyedropper",
        WM_CURSOR_N_ARROW => "UpArrow", WM_CURSOR_S_ARROW => "DownArrow",
        WM_CURSOR_PAINT => "CrosshairA", WM_CURSOR_DOT => "CrosshairB", WM_CURSOR_CROSSC => "CrosshairC",
        WM_CURSOR_ERASER => "Eraser", WM_CURSOR_ZOOM_IN => "ZoomIn", WM_CURSOR_ZOOM_OUT => "ZoomOut",
        WM_CURSOR_TEXT_EDIT => "Text", WM_CURSOR_PAINT_BRUSH => "Pencil",
        WM_CURSOR_E_ARROW => "RightArrow", WM_CURSOR_W_ARROW => "LeftArrow",
        WM_CURSOR_LEFT_HANDLE => "LeftHandle", WM_CURSOR_RIGHT_HANDLE => "RightHandle",
        WM_CURSOR_BOTH_HANDLES => "BothHandles", WM_CURSOR_BLADE => "Blade",
        WM_CURSOR_SLIP => "Slip", _ => "Custom",
    }
}
pub fn cursor_size(preferred_logical: f32, system_scale: f32) -> i32 { (preferred_logical * system_scale).round() as i32 }
pub fn cursor_bitmap_rgba_flip_y(buffer: &mut [u8], size: [usize; 2]) {
    let stride = size[0] * 4;
    if buffer.len() < stride * size[1] { return; }
    for y in 0..size[1] / 2 {
        let (top, bottom) = (y * stride, (size[1] - 1 - y) * stride);
        for i in 0..stride { buffer.swap(top + i, bottom + i); }
    }
}
/// SVG (1600-unit document) destination size, capped at cursor_size.
pub fn svg_dest_size(image_size: [f32; 2], cursor_size: i32) -> Option<[usize; 2]> {
    if image_size[0] == 0.0 || image_size[1] == 0.0 { return None; }
    let scale = cursor_size as f32 / 1600.0;
    Some([((image_size[0] * scale).ceil() as usize).min(cursor_size as usize),
          ((image_size[1] * scale).ceil() as usize).min(cursor_size as usize)])
}
pub fn hotspot_px(hotspot: [f32; 2], bitmap_size: [i32; 2]) -> [i32; 2] {
    [(hotspot[0] * (bitmap_size[0] - 1) as f32) as i32, (hotspot[1] * (bitmap_size[1] - 1) as f32) as i32]
}
pub fn cursor_rgba_to_xbm_32(rgba: &[u8], bitmap_size: [usize; 2]) -> ([u8; 128], [u8; 128]) {
    let (mut bitmap, mut mask) = ([0u8; 128], [0u8; 128]);
    for y in 0..bitmap_size[1].min(32) { for x in 0..bitmap_size[0].min(32) {
        let i = (y * bitmap_size[0] * 4) + x * 4;
        if i + 3 >= rgba.len() { continue; }
        let j = y * 4 + (x >> 3); let k = x % 8;
        if rgba[i + 3] > 128 { if rgba[i] > 128 { bitmap[j] |= 1 << k; } mask[j] |= 1 << k; }
    } }
    (bitmap, mask)
}
#[derive(Clone, Debug, PartialEq)]
pub enum CursorAction { SetVisibility(bool), SetShape(&'static str), SetCustomGenerator(String),
    SetCustomPixmap { svg: String, size: i32, rgba: bool }, SetCustomText { text: String, generator: bool },
    SetGrab { mode: i32, axis: &'static str, region: Option<[i32; 4]> }, Warp { xy: [i32; 2] },
    AssertInvalid(i32) }
#[derive(Clone, Debug, Default)]
pub struct CursorWindow {
    pub cursor: i32, pub modalcursor: i32, pub lastcursor: i32, pub grabcursor: i32,
    pub background: bool, pub capabilities: u32, pub ghost_has_shape: bool,
    pub custom_ok: bool, pub debug: bool, pub tablet_absolute: bool,
    pub pos: [i32; 2], pub actions: Vec<CursorAction>,
}
impl CursorWindow {
    pub fn set(&mut self, mut curs: i32, table: &[BCursor]) {
        if self.background { return; }
        if curs == WM_CURSOR_DEFAULT && self.modalcursor != 0 { self.lastcursor = curs; curs = self.modalcursor; }
        if curs == WM_CURSOR_NONE { self.actions.push(CursorAction::SetVisibility(false)); return; }
        self.actions.push(CursorAction::SetVisibility(true));
        if self.cursor == curs { return; }
        self.cursor = curs;
        if curs < 0 || curs >= WM_CURSOR_NUM { self.actions.push(CursorAction::AssertInvalid(curs)); return; }
        let ghost = convert_to_ghost_standard_cursor(curs);
        if ghost != "Custom" && self.ghost_has_shape { self.actions.push(CursorAction::SetShape(ghost)); return; }
        match table.get(curs as usize).and_then(|b| b.svg) {
            Some(svg) if self.custom_ok => {
                if self.capabilities & WM_CAPABILITY_CURSOR_GENERATOR != 0 {
                    self.actions.push(CursorAction::SetCustomGenerator(svg.into()));
                } else {
                    let rgba = self.capabilities & WM_CAPABILITY_CURSOR_RGBA != 0;
                    let size = if rgba { CURSOR_HARDWARE_SIZE_MAX } else { 32 };
                    self.actions.push(CursorAction::SetCustomPixmap { svg: svg.into(), size, rgba });
                }
            }
            _ => self.actions.push(CursorAction::SetShape("Default")),
        }
    }
    pub fn set_from_tool(&mut self, region_type: Option<&str>, tool_cursor: Option<i32>, table: &[BCursor]) -> bool {
        if let Some(r) = region_type { if r != "WINDOW" && r != "PREVIEW" { return false; } }
        if let Some(c) = tool_cursor { if c != WM_CURSOR_DEFAULT && self.modalcursor == 0 {
            self.set(c, table); self.cursor = c; return true; } }
        false
    }
    pub fn modal_is_set_ok(&self) -> bool { self.grabcursor == 0 && self.modalcursor == 0 }
    pub fn modal_set(&mut self, val: i32, table: &[BCursor]) {
        if self.lastcursor == 0 { self.lastcursor = self.cursor; }
        self.modalcursor = val; self.set(val, table);
    }
    pub fn modal_restore(&mut self, table: &[BCursor]) {
        self.modalcursor = 0;
        if self.lastcursor != 0 { let c = self.lastcursor; self.set(c, table); }
        self.lastcursor = 0;
    }
    pub fn grab_enable(&mut self, wrap: i32, wrap_region: Option<[i32; 4]>, hide: bool) {
        let (mode, axis) = if hide { (GHOST_GRAB_HIDE, "XY") }
            else if wrap != WM_CURSOR_WRAP_NONE {
                (GHOST_GRAB_WRAP, match wrap { WM_CURSOR_WRAP_X => "X", WM_CURSOR_WRAP_Y => "Y", _ => "XY" })
            } else { (GHOST_GRAB_NORMAL, "XY") };
        if !self.debug {
            if !self.tablet_absolute {
                let region = wrap_region.map(|r| [r[0], r[3], r[2], r[1]]);
                self.actions.push(CursorAction::SetGrab { mode, axis, region });
            }
            self.grabcursor = mode;
        }
    }
    pub fn grab_disable(&mut self, ungrab_xy: Option<[i32; 2]>) {
        if !self.debug {
            self.actions.push(CursorAction::SetGrab { mode: GHOST_GRAB_DISABLE, axis: "None", region: None });
            if let Some(xy) = ungrab_xy { self.actions.push(CursorAction::Warp { xy }); }
            self.grabcursor = GHOST_GRAB_DISABLE;
        }
    }
    pub fn arrow_move(&mut self, event_type: &str, val_press: bool, native_pixel_size: f32) -> bool {
        if !val_press { return false; }
        let fac = native_pixel_size as i32;
        let d = match event_type { "EVT_UPARROWKEY" => [0, fac], "EVT_DOWNARROWKEY" => [0, -fac],
            "EVT_LEFTARROWKEY" => [-fac, 0], "EVT_RIGHTARROWKEY" => [fac, 0], _ => return false };
        self.pos = [self.pos[0] + d[0], self.pos[1] + d[1]];
        self.actions.push(CursorAction::Warp { xy: self.pos }); true
    }
    pub fn cursor_text(&mut self, text: &str) {
        let truncated: String = text.chars().take(CURSOR_TEXT_BUFFER_SIZE - 1).collect();
        self.actions.push(CursorAction::SetCustomText { text: truncated,
            generator: self.capabilities & WM_CAPABILITY_CURSOR_GENERATOR != 0 });
    }
    pub fn cursor_number(&mut self, nr: i32, is_percentage: bool, size_px: i32) {
        if self.lastcursor == 0 { self.lastcursor = self.cursor; }
        let nr_abs = nr.unsigned_abs();
        if self.capabilities & WM_CAPABILITY_CURSOR_RGBA != 0 {
            let text = if is_percentage { format!("{:2}.{:02}", nr_abs / 100, nr_abs % 100) } else { format!("{nr_abs}") };
            self.cursor_text(&text);
        } else {
            // 1bpp digit bitmaps: large when size >= 24, else small (recorded).
            let kind = if size_px < 24 { "small" } else { "large" };
            self.actions.push(CursorAction::SetCustomText { text: format!("{kind}:{nr_abs}"), generator: false });
        }
    }
    pub fn cursor_time(&mut self, nr: i32, size_px: i32) { self.cursor_number(nr, false, size_px); }
    pub fn cursor_progress(&mut self, progress_factor: f32, size_px: i32) {
        let nr = ((progress_factor as f64 * 10000.0).round() as i32).clamp(0, 10000);
        self.cursor_number(nr, true, size_px);
    }
}
pub fn cursor_wait(windows: &mut [CursorWindow], val: bool, table: &[BCursor]) {
    for w in windows { if w.background { continue; }
        if val { w.modal_set(WM_CURSOR_WAIT, table); } else { w.modal_restore(table); } }
}
/// Text bitmap metrics: font 3/4 of cursor size, padding font/6.
pub fn text_bitmap_dims(text_units: i32, cursor_size: i32, fixed_width: i32, line_height: i32, descender: i32) -> ([i32; 2], i32) {
    let font_size = (cursor_size * 3) / 4;
    let padding = font_size / 6;
    ([fixed_width * text_units.max(1) + padding * 2, line_height + padding * 2 + descender], font_size)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn table_and_ghost() { let t = init_cursor_data(); assert_eq!(t.len(), 45);
        assert_eq!(t[WM_CURSOR_KNIFE as usize].hotspot, [0.0, 1.0]);
        assert!(t[WM_CURSOR_DEFAULT as usize].can_invert);
        assert_eq!(convert_to_ghost_standard_cursor(WM_CURSOR_EDIT), "Crosshair");
        assert_eq!(convert_to_ghost_standard_cursor(WM_CURSOR_VERTEX_LOOP), "Custom"); }
    #[test] fn modal_wait_restore() { let t = init_cursor_data();
        let mut w = CursorWindow { cursor: WM_CURSOR_DEFAULT, ghost_has_shape: true, ..Default::default() };
        w.modal_set(WM_CURSOR_WAIT, &t); assert_eq!(w.cursor, WM_CURSOR_WAIT);
        w.modal_restore(&t); assert_eq!(w.cursor, WM_CURSOR_DEFAULT); assert_eq!(w.lastcursor, 0); }
    #[test] fn bitmap_helpers() { let mut buf = vec![1,0,0,255, 2,0,0,255, 3,0,0,255, 4,0,0,255];
        cursor_bitmap_rgba_flip_y(&mut buf, [2, 2]); assert_eq!(buf[0], 3);
        let (bm, mask) = cursor_rgba_to_xbm_32(&[200, 0, 0, 200], [1, 1]); assert_eq!((bm[0], mask[0]), (1, 1)); }
    #[test] fn progress_text() { let mut w = CursorWindow { capabilities: WM_CAPABILITY_CURSOR_RGBA, ..Default::default() };
        w.cursor_progress(0.5, 32);
        assert!(matches!(&w.actions[0], CursorAction::SetCustomText { text, .. } if text == "50.00")); }
}
