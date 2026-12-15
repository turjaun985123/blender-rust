//! Rust port of upstream Blender file `source/blender/windowmanager/intern/wm_draw.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_draw.cc";
pub const ORIGINAL_LINES: u32 = 1902;
pub const STATUS: &str = "written-partial: GPU framebuffer/offscreen/blit, GHOST swap, stereo shaders, CSD titlebar";

//! Window drawing orchestration: software cursor, cursor overlays, region
//! offscreen buffers, stereo view sequencing, pixel readback choice and
//! the wm_draw_update test/clear cycle. GPU work is recorded as actions.
pub const WM_CAPABILITY_CURSOR_WARP: u32 = 1 << 0;
pub const WM_CAPABILITY_CURSOR_RGBA: u32 = 1 << 10;
pub const WM_CAPABILITY_GPU_FRONT_BUFFER_READ: u32 = 1 << 3;
pub const GHOST_GRAB_DISABLE: i32 = 0; pub const GHOST_GRAB_NORMAL: i32 = 1;
pub const GHOST_GRAB_WRAP: i32 = 2; pub const GHOST_GRAB_HIDE: i32 = 3;
pub const SPACE_VIEW3D: i16 = 1; pub const SPACE_IMAGE: i16 = 2;
pub const SPACE_NODE: i16 = 3; pub const SPACE_SEQ: i16 = 4; pub const SPACE_TYPE_ANY: i16 = -1;
pub const RGN_TYPE_WINDOW: i16 = 1; pub const RGN_TYPE_PREVIEW: i16 = 2; pub const RGN_TYPE_ANY: i16 = -1;
pub fn region_use_viewport_by_type(space_type: i16, region_type: i16) -> bool {
    (matches!(space_type, SPACE_VIEW3D | SPACE_IMAGE | SPACE_NODE) && region_type == RGN_TYPE_WINDOW)
        || (space_type == SPACE_SEQ && matches!(region_type, RGN_TYPE_PREVIEW | RGN_TYPE_WINDOW))
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawRegion { pub id: u64, pub region_type: i16, pub visible: bool, pub do_draw: bool,
    pub do_draw_cursor_overlay: bool, pub has_draw_buffer: bool, pub has_viewport: bool,
    pub has_overlay: bool, pub ime_cursor: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawArea { pub space_type: i16, pub regions: Vec<DrawRegion> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawScreen { pub do_draw: bool, pub do_refresh: bool, pub do_draw_gesture: bool,
    pub do_draw_cursor_overlay: bool, pub do_draw_drag: bool, pub areas: Vec<DrawArea>,
    pub active_region: Option<u64> }
#[derive(Clone, Debug, PartialEq)]
pub enum DrawAction { CursorOverlay { xy: [i32; 2] }, SoftwareCursorBitmap { xy: [i32; 2] },
    SoftwareCursorCrosshair { xy: [i32; 2] }, RegionOverlay(u64), RegionIme(u64),
    GizmoTestDraw { region: u64, test: bool }, RenderTestDraw(u64), XrTestDraw(u64),
    DrawCallback(u64), BufferCreate { region: u64, viewport: bool }, BufferFree(u64),
    RegionBind { region: u64, view: i32 }, RegionUnbind(u64), RegionBlit { region: u64, view: i32 },
    RegionBlend { region: u64, blend: bool }, AreaOffscreen(i16), WindowOffscreen { stereo: bool },
    WindowOnscreen { view: i32, mask_alpha: bool }, StereoSideBySide(i32), StereoTopBottom(i32),
    CsdTitlebar, CsdClearAlpha, CsdCornerMask, SurfaceDraw(u64), MakeDrawable, ClearDrawable,
    FrontbufferRead { size: [i32; 2] }, OffscreenRead { size: [i32; 2] },
    SampleRead { pos: [i32; 2], frontbuffer: bool }, DesktopCursorSample,
    SwapAcquire, SwapRelease, ShaderCompilePoll, RestoreGpuContext }
#[derive(Clone, Debug, Default)]
pub struct SoftwareCursor { pub enabled: i32, pub winid: i32, pub xy: [i32; 2] }
impl SoftwareCursor {
    pub fn new() -> Self { Self { enabled: -1, winid: -1, xy: [-1, -1] } }
    pub fn needed(&mut self, capabilities: u32) -> bool {
        if self.enabled == -1 { self.enabled = if capabilities & WM_CAPABILITY_CURSOR_WARP == 0 { 1 } else { 0 }; }
        self.enabled != 0
    }
    pub fn motion_test(&self, winid: i32, xy: [i32; 2]) -> bool { self.winid != winid || self.xy != xy }
    pub fn motion_update(&mut self, winid: i32, xy: [i32; 2]) { self.winid = winid; self.xy = xy; }
    pub fn motion_clear(&mut self) { self.winid = -1; self.xy = [-1, -1]; }
    pub fn motion_clear_with_window(&mut self, winid: i32) { if self.winid == winid { self.motion_clear(); } }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GrabState { pub mode: i32, pub wrap_axis_x: bool, pub wrap_axis_y: bool,
    pub bounds: [i32; 4], pub use_software_cursor: bool }
pub fn grab_warp_region_is_set(grabcursor: i32, bounds: [i32; 4]) -> bool {
    matches!(grabcursor, GHOST_GRAB_WRAP | GHOST_GRAB_HIDE) && (bounds[2] - bounds[0] != 0 || bounds[3] - bounds[1] != 0)
}
pub fn software_cursor_needed_for_window(cursor_visible: bool, grab: &GrabState) -> bool {
    cursor_visible && grab.use_software_cursor
}
/// Wrap event xy into grab bounds for the software cursor.
pub fn software_cursor_xy(event_xy: [i32; 2], grab: &GrabState, height: i32) -> [i32; 2] {
    let mut xy = event_xy;
    let wrap = |v: i32, min: i32, max: i32| if min == max { v } else {
        let span = max - min; min + (v - min).rem_euclid(span) };
    if grab.wrap_axis_x { xy[0] = wrap(xy[0], grab.bounds[0], grab.bounds[2]); }
    if grab.wrap_axis_y { xy[1] = wrap(xy[1], height - grab.bounds[3], height - grab.bounds[1]); }
    xy
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CursorOverlay { pub space_type: i16, pub region_type: i16, pub poll_ok: Option<bool> }
pub fn cursor_overlay_draw(overlays: &[CursorOverlay], interface_locked: bool, region_visible: bool,
                           is_active_region: bool, area_space: i16, region_type: i16,
                           xy: [i32; 2], actions: &mut Vec<DrawAction>) {
    if interface_locked || !region_visible || !is_active_region { return; }
    for pc in overlays {
        if pc.space_type != SPACE_TYPE_ANY && area_space != pc.space_type { continue; }
        if pc.region_type != RGN_TYPE_ANY && pc.region_type != region_type { continue; }
        if pc.poll_ok == Some(false) { continue; }
        actions.push(DrawAction::CursorOverlay { xy });
    }
}
#[derive(Clone, Debug, Default)]
pub struct DrawWindow { pub winid: i32, pub size: [i32; 2], pub screen: DrawScreen,
    pub grabcursor: i32, pub event_xy: [i32; 2], pub cursor_visible: bool,
    pub minimized: bool, pub is_csd: bool, pub stereo_mode: Option<&'static str>,
    pub draw_callbacks: Vec<u64>, pub actions: Vec<DrawAction> }
impl DrawWindow {
    pub fn draw_cb_activate(&mut self, id: u64) { self.draw_callbacks.push(id); }
    pub fn draw_cb_exit(&mut self, id: u64) { self.draw_callbacks.retain(|c| *c != id); }
    pub fn draw_callbacks_run(&mut self) {
        let cbs = self.draw_callbacks.clone();
        for id in cbs { self.actions.push(DrawAction::DrawCallback(id)); }
    }
    pub fn region_buffer_free(&mut self, region: &mut DrawRegion) {
        if region.has_draw_buffer { self.actions.push(DrawAction::BufferFree(region.id));
            region.has_draw_buffer = false; region.has_viewport = false; }
    }
    pub fn region_draw(&mut self, area_space: i16, region: &mut DrawRegion) {
        let viewport = region_use_viewport_by_type(area_space, region.region_type);
        self.actions.push(DrawAction::BufferCreate { region: region.id, viewport });
        region.has_draw_buffer = true; region.has_viewport = viewport;
        self.actions.push(DrawAction::RegionBind { region: region.id, view: 0 });
        if region.has_overlay { self.actions.push(DrawAction::RegionOverlay(region.id)); }
        if region.ime_cursor { self.actions.push(DrawAction::RegionIme(region.id)); }
        self.actions.push(DrawAction::RegionUnbind(region.id));
        region.do_draw = false;
    }
    pub fn draw_window(&mut self, csd_active: bool) {
        if csd_active && self.is_csd { self.actions.push(DrawAction::CsdTitlebar); }
        let stereo = self.stereo_mode.is_some();
        self.actions.push(DrawAction::WindowOffscreen { stereo });
        match self.stereo_mode {
            None => self.actions.push(DrawAction::WindowOnscreen { view: -1, mask_alpha: true }),
            Some("PAGEFLIP") => { self.actions.push(DrawAction::WindowOnscreen { view: 1, mask_alpha: true });
                self.actions.push(DrawAction::WindowOnscreen { view: 0, mask_alpha: true }); }
            Some("ANAGLYPH") | Some("INTERLACE") =>
                self.actions.push(DrawAction::WindowOnscreen { view: -1, mask_alpha: true }),
            Some("SIDEBYSIDE") => { for view in 0..2 {
                self.actions.push(DrawAction::WindowOnscreen { view, mask_alpha: false });
                self.actions.push(DrawAction::StereoSideBySide(view)); } }
            Some("TOPBOTTOM") => { for view in 0..2 {
                self.actions.push(DrawAction::WindowOnscreen { view, mask_alpha: false });
                self.actions.push(DrawAction::StereoTopBottom(view)); } }
            Some(_) => self.actions.push(DrawAction::WindowOnscreen { view: 0, mask_alpha: true }),
        }
        if csd_active && self.is_csd { self.actions.push(DrawAction::CsdCornerMask); }
        self.screen.do_draw = false;
    }
    pub fn draw_update_test(&mut self, software: &mut SoftwareCursor, capabilities: u32, grab: &GrabState) -> bool {
        let mut do_draw = false;
        for area in &mut self.screen.areas { for region in &mut area.regions {
            if region.do_draw_cursor_overlay { self.screen.do_draw_cursor_overlay = true; region.do_draw_cursor_overlay = false; }
            if region.visible && region.do_draw { do_draw = true;
                self.actions.push(DrawAction::GizmoTestDraw { region: region.id, test: true });
                self.actions.push(DrawAction::RenderTestDraw(region.id));
                self.actions.push(DrawAction::XrTestDraw(region.id)); }
        } }
        if do_draw || self.screen.do_refresh || self.screen.do_draw || self.screen.do_draw_gesture
            || self.screen.do_draw_cursor_overlay || self.screen.do_draw_drag { return true; }
        if software.needed(capabilities) {
            if software_cursor_needed_for_window(self.cursor_visible, grab) {
                if software.motion_test(self.winid, self.event_xy) { return true; }
            } else if software.winid == self.winid { return true; }
        }
        false
    }
    pub fn draw_update_clear(&mut self) {
        let region_ids: Vec<u64> = self.screen.areas.iter().flat_map(|a| a.regions.iter().map(|r| r.id)).collect();
        for id in region_ids { self.actions.push(DrawAction::GizmoTestDraw { region: id, test: false }); }
        self.screen.do_draw_gesture = false;
        self.screen.do_draw_cursor_overlay = false;
        self.screen.do_draw_drag = false;
    }
    pub fn cursor_overlay_tag_redraw(&mut self) { self.screen.do_draw_cursor_overlay = true; }
    pub fn draw_region_clear(&mut self) { self.screen.do_draw = true; }
    pub fn redraw_windows_tag(&mut self) { self.screen.do_draw = true;
        for area in &mut self.screen.areas { for r in &mut area.regions { r.do_draw = true; } } }
}
pub fn draw_surface(surface: u64, actions: &mut Vec<DrawAction>) {
    actions.push(DrawAction::ClearDrawable);
    actions.push(DrawAction::MakeDrawable);
    actions.push(DrawAction::SurfaceDraw(surface));
    actions.push(DrawAction::ClearDrawable);
}
pub fn pixels_read_use_frontbuffer(capabilities: u32, frontbuffer_workaround: bool) -> bool {
    capabilities & WM_CAPABILITY_GPU_FRONT_BUFFER_READ != 0 && !frontbuffer_workaround
}
pub fn window_pixels_read(win_size: [i32; 2], capabilities: u32, workaround: bool,
                          frontbuffer: &[u8], offscreen: &[u8], actions: &mut Vec<DrawAction>) -> Vec<u8> {
    if pixels_read_use_frontbuffer(capabilities, workaround) {
        actions.push(DrawAction::FrontbufferRead { size: win_size }); frontbuffer.to_vec()
    } else { actions.push(DrawAction::OffscreenRead { size: win_size }); offscreen.to_vec() }
}
pub fn window_pixels_read_sample(win_size: [i32; 2], pos: [i32; 2], capabilities: u32,
                                 workaround: bool, actions: &mut Vec<DrawAction>) -> bool {
    let front = pixels_read_use_frontbuffer(capabilities, workaround);
    if !front && !(pos[0] >= 0 && pos[0] < win_size[0] && pos[1] >= 0 && pos[1] < win_size[1]) { return false; }
    actions.push(DrawAction::SampleRead { pos, frontbuffer: front }); true
}
pub fn desktop_cursor_sample_read(available: Option<[f32; 3]>, actions: &mut Vec<DrawAction>) -> Option<[f32; 3]> {
    actions.push(DrawAction::DesktopCursorSample); available
}
/// wm_draw_update over all windows (minimized skipped on Windows upstream).
pub fn draw_update(windows: &mut [DrawWindow], software: &mut SoftwareCursor, capabilities: u32,
                   animation_playing: bool, grab: &GrabState) -> usize {
    let mut drawn = 0;
    for win in windows.iter_mut() {
        if win.minimized { continue; }
        if !animation_playing { win.actions.push(DrawAction::ShaderCompilePoll); }
        if win.draw_update_test(software, capabilities, grab) {
            win.actions.push(DrawAction::SwapAcquire);
            win.draw_window(false);
            win.draw_update_clear();
            win.actions.push(DrawAction::SwapRelease);
            drawn += 1;
        }
    }
    drawn
}
#[cfg(test)]
mod tests {
    use super::*;
    fn win() -> DrawWindow {
        DrawWindow { winid: 1, size: [800, 600], cursor_visible: true,
            screen: DrawScreen { areas: vec![DrawArea { space_type: SPACE_VIEW3D,
                regions: vec![DrawRegion { id: 1, region_type: RGN_TYPE_WINDOW, visible: true, do_draw: true, ..Default::default() }] }],
                ..Default::default() }, ..Default::default() }
    }
    #[test] fn viewport_rule() { assert!(region_use_viewport_by_type(SPACE_VIEW3D, RGN_TYPE_WINDOW));
        assert!(region_use_viewport_by_type(SPACE_SEQ, RGN_TYPE_PREVIEW));
        assert!(!region_use_viewport_by_type(SPACE_IMAGE, RGN_TYPE_PREVIEW)); }
    #[test] fn update_cycle() { let mut wins = vec![win()]; let mut sw = SoftwareCursor::new();
        assert_eq!(draw_update(&mut wins, &mut sw, WM_CAPABILITY_CURSOR_WARP, false, &GrabState::default()), 1);
        assert!(!wins[0].screen.do_draw); }
    #[test] fn stereo_pageflip_order() { let mut w = win(); w.stereo_mode = Some("PAGEFLIP"); w.draw_window(false);
        let views: Vec<i32> = w.actions.iter().filter_map(|a| match a { DrawAction::WindowOnscreen { view, .. } => Some(*view), _ => None }).collect();
        assert_eq!(views, vec![1, 0]); }
    #[test] fn pixel_read_choice() { let mut acts = Vec::new();
        assert_eq!(window_pixels_read([2, 2], 0, false, &[1], &[2], &mut acts), vec![2]);
        assert!(!window_pixels_read_sample([10, 10], [10, 0], 0, false, &mut acts)); }
    #[test] fn software_cursor_wrap() { let grab = GrabState { wrap_axis_x: true, bounds: [0, 0, 100, 100], ..Default::default() };
        assert_eq!(software_cursor_xy([150, 5], &grab, 100), [50, 5]); }
}
