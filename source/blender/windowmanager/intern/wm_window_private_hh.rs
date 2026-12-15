//! Rust equivalent of the private window declarations: message box,
//! GPU-backend context choice, and client-side decoration (CSD) layout.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_window_private.hh";
pub const ORIGINAL_LINES: u32 = 157;
pub const STATUS: &str =
    "written-partial: GHOST dialog/CSD rasterisation recorded as data, not executed";

pub const WM_WINDOW_CSD_RESIZE_MARGIN_SIZE: i32 = 10;
pub const WM_WINDOW_CSD_CORNER_RADIUS: i32 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GpuBackendType { #[default] None, OpenGl, Vulkan, Metal }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GhostDrawingContextType {
    #[default] None, OpenGl, Vulkan, Metal,
}

pub fn wm_ghost_drawing_context_type(backend: GpuBackendType) -> GhostDrawingContextType {
    match backend {
        GpuBackendType::None => GhostDrawingContextType::None,
        GpuBackendType::OpenGl => GhostDrawingContextType::OpenGl,
        GpuBackendType::Vulkan => GhostDrawingContextType::Vulkan,
        GpuBackendType::Metal => GhostDrawingContextType::Metal,
    }
}

#[derive(Clone, Debug, Default)]
pub struct MessageBox {
    pub title: String,
    pub message: String,
    pub help_label: Option<String>,
    pub continue_label: Option<String>,
    pub link: Option<String>,
    pub dialog_options: u32,
}

/// Recorded instead of shown: only for unsupported-platform reporting.
pub fn wm_ghost_show_message_box(
    title: &str, message: &str, help_label: Option<&str>,
    continue_label: Option<&str>, link: Option<&str>, dialog_options: u32,
) -> MessageBox {
    MessageBox {
        title: title.into(), message: message.into(),
        help_label: help_label.map(Into::into),
        continue_label: continue_label.map(Into::into),
        link: link.map(Into::into), dialog_options,
    }
}

#[derive(Clone, Debug, Default)]
pub struct BContext { pub gpu_backend: GpuBackendType, pub fallback_tested: bool }

/// Returns the backend to fall back to, if the current one is unusable.
pub fn wm_test_gpu_backend_fallback(ctx: &mut BContext) -> Option<GpuBackendType> {
    ctx.fallback_tested = true;
    match ctx.gpu_backend {
        GpuBackendType::None => None,
        _ => Some(GpuBackendType::OpenGl),
    }
}

#[derive(Clone, Debug, Default)]
pub struct BScreen { pub name: String, pub header_space: i32, pub header_region: i32 }

#[derive(Clone, Debug, Default)]
pub struct WmWindow {
    pub size: [i32; 2],
    pub state: i8,
    pub is_active: bool,
    pub dpi: u16,
    pub title: Option<String>,
    pub has_alpha: bool,
    pub maximized: bool,
    pub fullscreen: bool,
    pub titlebar_space: i32,
    pub titlebar_region: i32,
    pub alpha_cleared: bool,
    pub corner_mask_drawn: bool,
}

pub fn wm_window_titlebar_theme_context_set(win: &mut WmWindow, screen: Option<&BScreen>) {
    match screen {
        Some(screen) => {
            win.titlebar_space = screen.header_space;
            win.titlebar_region = screen.header_region;
        }
        None => { win.titlebar_space = 0; win.titlebar_region = 0; }
    }
}

/// CSD element kinds in layout order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsdElemKind { Titlebar, Minimize, Maximize, Close, ResizeBorder }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CsdElem {
    pub kind: CsdElemKind,
    pub rect: [i32; 4], // xmin, ymin, xmax, ymax
}

#[derive(Clone, Debug)]
pub struct GhostCsdLayout {
    pub titlebar_height: i32,
    pub button_width: i32,
    pub button_count: i32,
    pub corner_radius: i32,
    pub resize_margin: i32,
}
impl Default for GhostCsdLayout {
    fn default() -> Self {
        Self { titlebar_height: 32, button_width: 46, button_count: 3,
               corner_radius: WM_WINDOW_CSD_CORNER_RADIUS,
               resize_margin: WM_WINDOW_CSD_RESIZE_MARGIN_SIZE }
    }
}

pub fn wm_window_csd_layout_get() -> GhostCsdLayout { GhostCsdLayout::default() }

/// Apply a fractional scale given as numerator/denominator.
pub fn wm_window_csd_fractional_scale_apply(value: i32, fractional_scale: [i32; 2]) -> i32 {
    if fractional_scale[1] == 0 { return value; }
    (value as i64 * fractional_scale[0] as i64 / fractional_scale[1] as i64) as i32
}

/// Lay out titlebar + buttons; returns the element count written.
/// Maximized/fullscreen windows get no resize border or corner radius.
pub fn wm_window_csd_layout_callback(
    window_size: [i32; 2], fractional_scale: [i32; 2], window_state: i8,
    csd_layout: Option<&GhostCsdLayout>, elems: &mut Vec<CsdElem>,
) -> i32 {
    elems.clear();
    let scale = |v: i32| wm_window_csd_fractional_scale_apply(v, fractional_scale);
    let layout = csd_layout.cloned().unwrap_or_default();
    let titlebar_h = scale(layout.titlebar_height);
    elems.push(CsdElem { kind: CsdElemKind::Titlebar,
                         rect: [0, window_size[1] - titlebar_h, window_size[0], window_size[1]] });
    if csd_layout.is_some() {
        let kinds = [CsdElemKind::Minimize, CsdElemKind::Maximize, CsdElemKind::Close];
        for (i, kind) in kinds.iter().take(layout.button_count.max(0) as usize).enumerate() {
            let xmax = window_size[0] - scale(layout.button_width) * i as i32;
            elems.push(CsdElem { kind: *kind,
                rect: [xmax - scale(layout.button_width),
                       window_size[1] - titlebar_h, xmax, window_size[1]] });
        }
    }
    let _ = window_state;
    elems.len() as i32
}

#[derive(Clone, Debug, PartialEq)]
pub struct CsdTitlebarDraw {
    pub win_size: [i32; 2],
    pub win_state: i8,
    pub is_active: bool,
    pub dpi: u16,
    pub title: Option<String>,
    pub font_id: i32,
    pub font_size: i32,
    pub border_color: Option<[u8; 3]>,
    pub text_color: Option<[u8; 3]>,
    pub alpha: f32,
}

#[allow(clippy::too_many_arguments)]
pub fn wm_window_csd_draw_titlebar_ex(
    win_size: [i32; 2], win_state: i8, _layout: Option<&GhostCsdLayout>,
    is_active: bool, dpi: u16, title: Option<&str>, font_id: i32, font_size: i32,
    border_color: Option<[u8; 3]>, text_color: Option<[u8; 3]>, alpha: f32,
) -> CsdTitlebarDraw {
    CsdTitlebarDraw { win_size, win_state, is_active, dpi,
        title: title.map(Into::into), font_id, font_size,
        border_color, text_color, alpha: alpha.clamp(0.0, 1.0) }
}

pub fn wm_window_csd_draw_titlebar(win: &WmWindow) -> CsdTitlebarDraw {
    wm_window_csd_draw_titlebar_ex(win.size, win.state, None, win.is_active,
        win.dpi, win.title.as_deref(), 0, 12, None, None, 1.0)
}

/// No-op unless the framebuffer has alpha and the window is windowed.
pub fn wm_window_csd_draw_corner_mask(win: &mut WmWindow) -> bool {
    if !win.has_alpha || win.maximized || win.fullscreen { return false; }
    win.corner_mask_drawn = true;
    true
}

pub fn wm_window_csd_clear_alpha(win: &mut WmWindow) -> bool {
    if !win.has_alpha { return false; }
    win.alpha_cleared = true;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scale_and_layout() {
        assert_eq!(wm_window_csd_fractional_scale_apply(100, [3, 2]), 150);
        assert_eq!(wm_window_csd_fractional_scale_apply(100, [1, 0]), 100);
        let layout = wm_window_csd_layout_get();
        let mut elems = Vec::new();
        let n = wm_window_csd_layout_callback([800, 600], [1, 1], 0, Some(&layout), &mut elems);
        assert_eq!(n, 4);
        assert_eq!(elems[0].kind, CsdElemKind::Titlebar);
        let n = wm_window_csd_layout_callback([800, 600], [1, 1], 0, None, &mut elems);
        assert_eq!(n, 1);
    }
    #[test]
    fn corner_mask_rules() {
        let mut win = WmWindow { has_alpha: true, ..Default::default() };
        assert!(wm_window_csd_draw_corner_mask(&mut win));
        win.maximized = true;
        assert!(!wm_window_csd_draw_corner_mask(&mut win));
        assert!(wm_window_csd_clear_alpha(&mut win));
        assert_eq!(wm_ghost_drawing_context_type(GpuBackendType::Vulkan),
                   GhostDrawingContextType::Vulkan);
    }
}
