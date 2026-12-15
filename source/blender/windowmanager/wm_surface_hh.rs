//! Rust equivalent of the off-screen surface declarations. The
//! registry replaces the upstream intrusive list and global drawable.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/wm_surface.hh";
pub const ORIGINAL_LINES: u32 = 64;
pub const STATUS: &str = "written";

#[derive(Clone, Debug, Default)]
pub struct BContext { pub depsgraph_evaluations: u32 }

pub type SurfaceDrawFn = fn(&mut BContext, &mut WmSurface);
pub type SurfaceDepsgraphFn = fn(&mut BContext, &mut WmSurface);
pub type SurfaceFreeDataFn = fn(&mut WmSurface);
pub type SurfaceActivateFn = fn(&mut WmSurface);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuContextHandle(pub u64);

#[derive(Clone, Debug, Default)]
pub struct WmSurface {
    pub system_gpu_context: Option<GpuContextHandle>,
    pub blender_gpu_context: Option<GpuContextHandle>,
    pub customdata: Option<Box<str>>,
    pub draw: Option<SurfaceDrawFn>,
    pub do_depsgraph: Option<SurfaceDepsgraphFn>,
    pub free_data: Option<SurfaceFreeDataFn>,
    pub activate: Option<SurfaceActivateFn>,
    pub deactivate: Option<SurfaceActivateFn>,
    pub drawable: bool,
    pub freed: bool,
}

#[derive(Default)]
pub struct SurfaceRegistry {
    pub surfaces: Vec<WmSurface>,
    pub active: Option<usize>,
}
impl SurfaceRegistry {
    pub fn wm_surface_add(&mut self, surface: WmSurface) -> usize {
        self.surfaces.push(surface);
        self.surfaces.len() - 1
    }
    pub fn wm_surface_remove(&mut self, index: usize) -> Option<WmSurface> {
        if index >= self.surfaces.len() { return None; }
        if self.active == Some(index) { self.wm_surface_clear_drawable(); }
        let mut surface = self.surfaces.remove(index);
        if let Some(free) = surface.free_data { free(&mut surface); }
        surface.freed = true;
        if let Some(active) = self.active {
            if active > index { self.active = Some(active - 1); }
        }
        Some(surface)
    }
    pub fn wm_surfaces_free(&mut self) {
        while !self.surfaces.is_empty() { self.wm_surface_remove(0); }
        self.active = None;
    }
    pub fn wm_surfaces_iter<F: FnMut(&mut BContext, &mut WmSurface)>(
        &mut self, ctx: &mut BContext, mut cb: F) {
        for surface in &mut self.surfaces { cb(ctx, surface); }
    }
    pub fn wm_surfaces_do_depsgraph(&mut self, ctx: &mut BContext) {
        for surface in &mut self.surfaces {
            if let Some(eval) = surface.do_depsgraph { eval(ctx, surface); }
        }
    }
    pub fn wm_surface_make_drawable(&mut self, index: usize) {
        self.wm_surface_set_drawable(index, true);
    }
    pub fn wm_surface_clear_drawable(&mut self) {
        if let Some(index) = self.active.take() {
            if let Some(surface) = self.surfaces.get_mut(index) {
                surface.drawable = false;
                if let Some(deactivate) = surface.deactivate { deactivate(surface); }
            }
        }
    }
    pub fn wm_surface_set_drawable(&mut self, index: usize, activate: bool) {
        if !activate {
            if self.active == Some(index) { self.wm_surface_clear_drawable(); }
            return;
        }
        if index >= self.surfaces.len() { return; }
        if self.active != Some(index) {
            self.wm_surface_clear_drawable();
            self.active = Some(index);
            let surface = &mut self.surfaces[index];
            surface.drawable = true;
            if let Some(on) = surface.activate { on(surface); }
        }
    }
    pub fn wm_surface_reset_drawable(&mut self) {
        if let Some(index) = self.active {
            let surface = &mut self.surfaces[index];
            surface.drawable = true;
            if let Some(on) = surface.activate { on(surface); }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn surface(name: &str) -> WmSurface {
        WmSurface { customdata: Some(name.into()), ..Default::default() }
    }
    #[test]
    fn add_activate_remove() {
        let mut reg = SurfaceRegistry::default();
        let a = reg.wm_surface_add(surface("a"));
        let b = reg.wm_surface_add(surface("b"));
        reg.wm_surface_make_drawable(a);
        reg.wm_surface_make_drawable(b);
        assert!(!reg.surfaces[a].drawable && reg.surfaces[b].drawable);
        reg.wm_surface_set_drawable(b, false);
        assert_eq!(reg.active, None);
        assert!(reg.wm_surface_remove(a).unwrap().freed);
        reg.wm_surfaces_free();
        assert!(reg.surfaces.is_empty());
    }
    #[test]
    fn depsgraph_iter() {
        fn eval(ctx: &mut BContext, _s: &mut WmSurface) { ctx.depsgraph_evaluations += 1; }
        let mut reg = SurfaceRegistry::default();
        let mut s = surface("x");
        s.do_depsgraph = Some(eval);
        reg.wm_surface_add(s);
        reg.wm_surface_add(surface("y"));
        let mut ctx = BContext::default();
        reg.wm_surfaces_do_depsgraph(&mut ctx);
        assert_eq!(ctx.depsgraph_evaluations, 1);
        reg.wm_surface_make_drawable(1);
        reg.wm_surface_reset_drawable();
        assert!(reg.surfaces[1].drawable);
    }
}
