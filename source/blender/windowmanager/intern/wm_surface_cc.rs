//! Off-window drawing surfaces registry (stand-in port).
//! GPU context binding is modelled as recorded actions on each surface.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_surface.cc";
pub const ORIGINAL_LINES: u32 = 145;
pub const STATUS: &str = "written-partial: GPU/system context activation modelled as recorded actions";
pub const VIRTUAL_PIXEL_NATIVE: i32 = 0;

/// User-preference DPI fields the constant-DPI setup writes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UserDefDpi {
    pub dpi: f32, pub pixelsize: f32, pub virtual_pixel: i32,
    pub scale_factor: f32, pub inv_scale_factor: f32, pub widget_unit: i32,
}
/// Surfaces always draw at base constant pixel size, host-independent.
pub fn wm_surface_constant_dpi_set_userpref() -> UserDefDpi {
    let scale_factor = 1.0f32; let pixelsize = 1.0f32;
    UserDefDpi { dpi: 72.0, pixelsize, virtual_pixel: VIRTUAL_PIXEL_NATIVE,
        scale_factor, inv_scale_factor: 1.0,
        widget_unit: (18.0 * scale_factor).round() as i32 + (2.0 * pixelsize) as i32 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmSurface {
    pub id: u64,
    pub system_gpu_context: u64,
    pub blender_gpu_context: u64,
    pub has_activate: bool, pub has_deactivate: bool, pub has_do_depsgraph: bool,
    /// Recorded side effects, in order.
    pub actions: Vec<&'static str>,
}
#[derive(Default)]
pub struct SurfaceRegistry {
    pub surfaces: Vec<WmSurface>,
    pub drawable: Option<u64>,
    pub active_gpu_context: Option<u64>,
    pub userpref: Option<UserDefDpi>,
}
impl SurfaceRegistry {
    fn get_mut(&mut self, id: u64) -> Option<&mut WmSurface> {
        self.surfaces.iter_mut().find(|s| s.id == id)
    }
    pub fn wm_surface_add(&mut self, surface: WmSurface) { self.surfaces.push(surface); }
    pub fn wm_surfaces_iter(&mut self, mut cb: impl FnMut(&mut WmSurface)) {
        for s in &mut self.surfaces { cb(s); }
    }
    pub fn wm_surfaces_do_depsgraph(&mut self) {
        self.wm_surfaces_iter(|s| if s.has_do_depsgraph { s.actions.push("do_depsgraph"); });
    }
    pub fn wm_surface_clear_drawable(&mut self) {
        if let Some(id) = self.drawable.take() {
            self.active_gpu_context = None;
            if let Some(s) = self.get_mut(id) {
                s.actions.push("release_system_context");
                if s.has_deactivate { s.actions.push("deactivate"); }
            }
        }
    }
    pub fn wm_surface_set_drawable(&mut self, id: u64, activate: bool) {
        debug_assert!(self.drawable.is_none() || self.drawable == Some(id));
        self.drawable = Some(id);
        let ctx = self.get_mut(id).map(|s| {
            if activate {
                if s.has_activate { s.actions.push("activate"); }
                s.actions.push("activate_system_context");
            }
            s.blender_gpu_context
        });
        self.active_gpu_context = ctx;
    }
    pub fn wm_surface_make_drawable(&mut self, id: u64) {
        if self.drawable != Some(id) {
            self.wm_surface_clear_drawable();
            self.wm_surface_set_drawable(id, true);
            self.userpref = Some(wm_surface_constant_dpi_set_userpref());
        }
    }
    pub fn wm_surface_reset_drawable(&mut self) {
        if let Some(id) = self.drawable {
            self.wm_surface_clear_drawable();
            self.wm_surface_set_drawable(id, true);
        }
    }
    /// Remove: make drawable (so GPU resources can be freed), free data,
    /// clear drawable, drop the record. Returns the removed surface.
    pub fn wm_surface_remove(&mut self, id: u64) -> Option<WmSurface> {
        let pos = self.surfaces.iter().position(|s| s.id == id)?;
        self.wm_surface_make_drawable(id);
        if let Some(s) = self.get_mut(id) { s.actions.push("free_data"); }
        self.wm_surface_clear_drawable();
        Some(self.surfaces.remove(pos))
    }
    pub fn wm_surfaces_free(&mut self) {
        while let Some(first) = self.surfaces.first() {
            let id = first.id; self.wm_surface_remove(id);
        }
        debug_assert!(self.surfaces.is_empty());
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn surf(id: u64) -> WmSurface {
        WmSurface { id, system_gpu_context: id + 100, blender_gpu_context: id + 200,
            has_activate: true, has_deactivate: true, has_do_depsgraph: true, actions: vec![] }
    }
    #[test] fn dpi_constant() {
        let u = wm_surface_constant_dpi_set_userpref();
        assert_eq!((u.dpi, u.widget_unit), (72.0, 20));
    }
    #[test] fn drawable_lifecycle() {
        let mut r = SurfaceRegistry::default();
        r.wm_surface_add(surf(1)); r.wm_surface_add(surf(2));
        r.wm_surface_make_drawable(1);
        assert_eq!(r.active_gpu_context, Some(201));
        r.wm_surface_make_drawable(2);
        assert_eq!(r.drawable, Some(2));
        let removed = r.wm_surface_remove(2).unwrap();
        assert!(removed.actions.contains(&"free_data"));
        assert!(r.drawable.is_none());
        r.wm_surfaces_free(); assert!(r.surfaces.is_empty());
    }
}
