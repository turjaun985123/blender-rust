//! Rust equivalent of the region drawing declarations; GPU objects
//! are local stand-ins recording the requested operations.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/wm_draw.hh";
pub const ORIGINAL_LINES: u32 = 39;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct GpuOffScreen { pub size: [i32; 2], pub bound: bool }
#[derive(Clone, Debug, Default)]
pub struct GpuViewport { pub size: [i32; 2], pub views: i32 }
#[derive(Clone, Debug, Default)]
pub struct GpuTexture { pub size: [i32; 2], pub view: i32 }

#[derive(Clone, Debug, Default)]
pub struct WmDrawBuffer {
    pub offscreen: Option<GpuOffScreen>,
    pub viewport: Option<GpuViewport>,
    pub stereo: bool,
    pub bound_view: i32,
}
impl WmDrawBuffer {
    pub fn view_count(&self) -> i32 { if self.stereo { 2 } else { 1 } }
    pub fn bind_view(&mut self, view: i32) -> bool {
        if view < 0 || view >= self.view_count() { return false; }
        self.bound_view = view;
        if let Some(off) = &mut self.offscreen { off.bound = true; }
        true
    }
}

#[derive(Clone, Debug, Default)]
pub struct ARegion {
    pub winx: i32, pub winy: i32,
    pub draw_buffer: Option<WmDrawBuffer>,
    pub blend: bool, pub cleared: bool, pub test_drawn: bool,
}
#[derive(Clone, Debug, Default)]
pub struct ScrArea { pub regions: Vec<ARegion> }
#[derive(Clone, Debug, Default)]
pub struct WmWindow { pub areas: Vec<ScrArea>, pub needs_draw: bool }
#[derive(Clone, Debug, Default)]
pub struct BContext { pub window: Option<WmWindow> }

pub fn wm_draw_update(ctx: &mut BContext) {
    if let Some(win) = &mut ctx.window { win.needs_draw = true; }
}
pub fn wm_draw_region_clear(_win: &mut WmWindow, region: &mut ARegion) {
    region.cleared = true;
    if let Some(buffer) = &mut region.draw_buffer { buffer.bound_view = 0; }
}
pub fn wm_draw_region_blend(region: &mut ARegion, view: i32, blend: bool) {
    let views = region.draw_buffer.as_ref().map_or(1, |b| b.view_count());
    if view >= 0 && view < views { region.blend = blend; }
}
pub fn wm_draw_region_test(_ctx: &mut BContext, _area: &mut ScrArea, region: &mut ARegion) {
    region.test_drawn = true;
    region.cleared = false;
}
pub fn wm_draw_region_texture(region: &ARegion, view: i32) -> Option<GpuTexture> {
    let buffer = region.draw_buffer.as_ref()?;
    if view < 0 || view >= buffer.view_count() { return None; }
    buffer.offscreen.as_ref().map(|off| GpuTexture { size: off.size, view })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn region(stereo: bool) -> ARegion {
        ARegion { winx: 64, winy: 32, draw_buffer: Some(WmDrawBuffer {
            offscreen: Some(GpuOffScreen { size: [64, 32], bound: false }),
            viewport: Some(GpuViewport { size: [64, 32], views: if stereo { 2 } else { 1 } }),
            stereo, bound_view: 0 }), ..Default::default() }
    }
    #[test]
    fn stereo_views() {
        let mut r = region(true);
        assert!(wm_draw_region_texture(&r, 1).is_some());
        assert!(wm_draw_region_texture(&r, 2).is_none());
        wm_draw_region_blend(&mut r, 1, true);
        wm_draw_region_blend(&mut r, 5, false);
        assert!(r.blend);
    }
    #[test]
    fn clear_test_update() {
        let mut ctx = BContext { window: Some(WmWindow::default()) };
        wm_draw_update(&mut ctx);
        assert!(ctx.window.as_ref().unwrap().needs_draw);
        let (mut win, mut area, mut r) = (WmWindow::default(), ScrArea::default(), region(false));
        wm_draw_region_clear(&mut win, &mut r);
        assert!(r.cleared);
        wm_draw_region_test(&mut ctx, &mut area, &mut r);
        assert!(r.test_drawn && !r.cleared);
    }
}
